//! Unified overlay panel showing both background tasks and subagents in a single interleaved list.
//!
//! It replaces the separate `BgTaskPane` and `SubagentPane`.
//! Items are sorted running-first, then by start time (newest first).
//! A nested subagent is listed under the subagent that spawned it and indented two more spaces per level.
//! Each entry dispatches to the correct action type (kill task vs kill agent, view output vs view session) based on its variant.
use super::list_pane::{
    ListItem, ListPane, ListPaneConfig, ListPaneState, ListPaneStyle, WrapMode,
};
use super::overlay::OverlayState;
use crate::app::agent::{BgTaskState, BgTaskStatus, ScheduledTaskInfo};
use crate::app::subagent::{SubagentInfo, format_context_badge, format_subagent_label};
use crate::appearance::LayoutConfig;
use crate::scrollback::layout::HorizontalLayout;
use crate::syntax::get_syntect;
use crate::theme::{Theme, ThemeKind};
use crate::util::format_duration;
use chrono::{DateTime, Utc};
use crossterm::event::{KeyEvent, MouseEventKind};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::StatefulWidget;
use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::time::{Instant, SystemTime};
use unicode_width::UnicodeWidthStr;
const SPINNER_DIVISOR: u64 = 4;
/// Highlight a shell command string into styled spans. Uses syntect with the best available grammar
/// for the platform: tries "powershell" first on Windows, falls back to "bash". Returns plain
/// `theme.command` color if no grammar matches. Results should be cached.
pub fn highlight_bash_command(command: &str) -> Vec<Span<'static>> {
    let syntect = get_syntect();
    let grammar = if cfg!(windows) { "powershell" } else { "bash" };
    let Some(mut hl) = syntect
        .highlight_lines_for_token(grammar)
        .or_else(|| syntect.highlight_lines_for_token("bash"))
    else {
        let theme = Theme::current();
        return vec![Span::styled(
            command.to_string(),
            Style::default().fg(theme.command),
        )];
    };
    let line = format!("{command}\n");
    match hl.highlight_line(&line, &syntect.syntax_set) {
        Ok(ranges) => {
            let mut spans = Vec::new();
            for (style, segment) in ranges {
                let mut text = segment.to_owned();
                while text.ends_with('\n') || text.ends_with('\r') {
                    text.pop();
                }
                if text.is_empty() {
                    continue;
                }
                spans.push(Span::styled(
                    text,
                    crate::syntax::syntect_to_ratatui_fg(style),
                ));
            }
            if spans.is_empty() {
                let theme = Theme::current();
                vec![Span::styled(
                    command.to_string(),
                    Style::default().fg(theme.command),
                )]
            } else {
                spans
            }
        }
        Err(_) => {
            let theme = Theme::current();
            vec![Span::styled(
                command.to_string(),
                Style::default().fg(theme.command),
            )]
        }
    }
}
/// Dim highlighted spans by blending each color toward background.
fn dim_spans(spans: &[Span<'static>], blend_factor: f32) -> Vec<Span<'static>> {
    let theme = Theme::current();
    spans
        .iter()
        .map(|span| {
            let fg = span
                .style
                .fg
                .and_then(|fg| crate::render::color::blend_color(theme.bg_base, fg, blend_factor))
                .or(span.style.fg);
            let style = Style::default().fg(fg.unwrap_or(theme.gray));
            Span::styled(span.content.clone(), style)
        })
        .collect()
}
/// Format an stdout line count as a compact `(N)` badge with SI scaling. Truncation (not rounding)
/// is used throughout so the badge never overstates the count. When `truncated` is `true`, a `+` is
/// inserted before the closing paren (`(2.0k+)`) to signal "at least this many".
fn format_line_count_badge(count: usize, truncated: bool) -> String {
    if count == 0 {
        return String::new();
    }
    let suffix = if truncated { "+" } else { "" };
    if count < 1_000 {
        return format!("({count}{suffix})");
    }
    if count < 10_000 {
        let tenths = count / 100;
        return format!("({}.{}k{suffix})", tenths / 10, tenths % 10);
    }
    if count < 1_000_000 {
        return format!("({}k{suffix})", count / 1_000);
    }
    if count < 10_000_000 {
        let tenths = count / 100_000;
        return format!("({}.{}M{suffix})", tenths / 10, tenths % 10);
    }
    format!("({}M{suffix})", count / 1_000_000)
}

/// Blank when a stopped shell has no recorded end. A live shell still shows its timer.
fn bg_task_duration_text(task: &BgTaskState) -> String {
    task.display_elapsed()
        .map(|elapsed| format!("{} ", format_duration(elapsed)))
        .unwrap_or_default()
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TaskEntryId {
    BgTask(String),
    Agent(String),
    Scheduled(String),
    Workflow(String),
}
/// Logical group a [`TaskEntry`] belongs to.
/// Drives both the sort order (so each kind is contiguous) and the collapsible group headers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GroupKind {
    Workflows,
    Subagents,
    Tasks,
    /// Recurring background processes: `monitor` tasks and `/loop` scheduled tasks share one section.
    /// They stay contiguous (monitors first, then loops) via [`TaskEntry::type_order`].
    Watchers,
}
const GROUP_KIND_COUNT: usize = 4;
impl GroupKind {
    /// Display label shown in the group header.
    fn label(self) -> &'static str {
        match self {
            GroupKind::Workflows => "Workflows",
            GroupKind::Subagents => "Subagents",
            GroupKind::Tasks => "Tasks",
            GroupKind::Watchers => "Watchers",
        }
    }
    fn order(self) -> u8 {
        match self {
            GroupKind::Workflows => 0,
            GroupKind::Subagents => 1,
            GroupKind::Tasks => 2,
            GroupKind::Watchers => 3,
        }
    }
}
#[derive(Debug, Clone)]
pub enum TaskEntry {
    BgTask {
        id: u64,
        task_id: String,
        label: String,
        styled: Line<'static>,
        running: bool,
        start_time: SystemTime,
        /// True for `monitor` tool tasks, which sort into their own contiguous group (separate from one-shot bg commands).
        is_monitor: bool,
    },
    Agent {
        id: u64,
        subagent_id: String,
        child_session_id: String,
        label: String,
        styled: Line<'static>,
        running: bool,
        started_at: Instant,
        /// Capitalized persona / role / tag label (e.g. `Reviewer`, `Subagent`).
        /// Used to order subagents by display label within their group.
        type_label: String,
        /// Spawning session, when this row should sit under that agent.
        parent_session_id: Option<String>,
        /// Indent levels under the parent row. Zero is a top-level subagent.
        depth: u8,
    },
    Scheduled {
        id: u64,
        task_id: String,
        label: String,
        styled: Line<'static>,
        started_at: Instant,
        linked_subagent: Option<String>,
    },
    Workflow {
        id: u64,
        name: String,
        label: String,
        styled: Line<'static>,
        running: bool,
        stoppable: bool,
        started_at: Instant,
    },
    /// Collapsible group header row (e.g. `▾ Subagents 2`).
    /// Not a task: selecting it and pressing Enter (or clicking it) toggles the group's collapse state.
    Header {
        group: GroupKind,
        styled: Line<'static>,
    },
}

/// Scheduled-task prompts share the column budget with ASCII text: 60 display columns, cut with `…`.
const SCHEDULED_PROMPT_PREVIEW_WIDTH: usize = 60;

fn scheduled_prompt_preview(prompt: &str) -> String {
    crate::util::truncate_to_width(prompt, SCHEDULED_PROMPT_PREVIEW_WIDTH).into_owned()
}

impl TaskEntry {
    fn from_bg_task(
        task: &BgTaskState,
        highlight_cache: &mut HashMap<String, Vec<Span<'static>>>,
    ) -> Self {
        let description = task
            .description
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty());
        let running = task.status == BgTaskStatus::Running;
        let (label, styled) = if task.is_monitor {
            let theme = Theme::current();
            let text = description
                .map(|d| d.replace('\n', " "))
                .unwrap_or_else(|| task.command.trim().replace('\n', " "));
            let tag = task.display_kind();
            let desc_style = if running {
                Style::default().fg(theme.text_secondary)
            } else {
                Style::default().fg(theme.gray_bright)
            };
            let label = format!("{tag} {text}");
            let styled = Line::from(vec![
                Span::styled(format!("{tag} "), Style::default().fg(theme.accent_system)),
                Span::styled(text, desc_style),
            ]);
            (label, styled)
        } else if let Some(desc) = description {
            let one_line = desc.replace('\n', " ");
            let theme = Theme::current();
            const PREFIX: &str = "Task ";
            let desc_style = if running {
                Style::default().fg(theme.text_primary)
            } else {
                Style::default().fg(theme.gray_bright)
            };
            let label = format!("{PREFIX}{one_line}");
            let styled = Line::from(vec![
                Span::styled(PREFIX, Style::default().fg(theme.text_secondary)),
                Span::styled(one_line, desc_style),
            ]);
            (label, styled)
        } else {
            let trimmed = task.command.trim();
            let label = if let Some(nl) = trimmed.find('\n') {
                match trimmed.get(..nl) {
                    Some(first_line) => format!("{}\u{2026}", first_line.trim_end()),
                    None => trimmed.to_string(),
                }
            } else {
                trimmed.to_string()
            };
            let base_spans = highlight_cache
                .entry(label.clone())
                .or_insert_with(|| highlight_bash_command(&label))
                .clone();
            let spans = if running {
                base_spans
            } else {
                dim_spans(&base_spans, 0.45)
            };
            (label, Line::from(spans))
        };
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        task.task_id.hash(&mut hasher);
        let id = hasher.finish();
        TaskEntry::BgTask {
            id,
            task_id: task.task_id.clone(),
            label,
            styled,
            running,
            start_time: task.start_time,
            is_monitor: task.is_monitor,
        }
    }
    fn from_subagent(info: &SubagentInfo) -> Self {
        let theme = Theme::current();
        let (type_label, description) = format_subagent_label(info);
        let model_suffix = info
            .attempt
            .model
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or("");
        let raw_type_color = if info.attempt.pending_kill {
            theme.accent_error
        } else if info.is_running() {
            theme.accent_running
        } else if info.attempt.status.as_deref() == Some("completed") {
            theme.accent_success
        } else {
            theme.accent_error
        };
        let type_color = if info.is_running() || info.attempt.pending_kill {
            raw_type_color
        } else {
            crate::render::color::blend_color(theme.bg_base, raw_type_color, 0.45)
                .unwrap_or(raw_type_color)
        };
        let type_style = Style::default().fg(type_color);
        let desc_style = if info.is_running() {
            Style::default().fg(theme.text_primary)
        } else {
            Style::default().fg(theme.gray_bright)
        };
        const ACTIVITY_DESC_MAX_WIDTH: usize = 40;
        let activity = info
            .is_running()
            .then_some(info.attempt.activity_label.as_deref())
            .flatten()
            .map(str::trim)
            .filter(|s| !s.is_empty());
        let shown_desc = match activity {
            Some(_) => {
                crate::render::line_utils::truncate_str(&description, ACTIVITY_DESC_MAX_WIDTH)
            }
            None => description.clone(),
        };
        let type_sep = if description.is_empty() { "" } else { " " };
        let mut spans = vec![
            Span::styled(format!("{type_label}{type_sep}"), type_style),
            Span::styled(shown_desc, desc_style),
        ];
        if let Some(activity) = activity {
            spans.push(Span::styled(
                format!(" \u{00b7} {activity}"),
                Style::default().fg(theme.gray),
            ));
        }
        let label = match (description.is_empty(), model_suffix.is_empty()) {
            (true, true) => type_label.clone(),
            (true, false) => format!("{type_label} {model_suffix}"),
            (false, true) => format!("{type_label} {description}"),
            (false, false) => format!("{type_label} {description} {model_suffix}"),
        };
        let styled = Line::from(spans);
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        "agent:".hash(&mut hasher);
        info.child_session_id.hash(&mut hasher);
        let id = hasher.finish();
        TaskEntry::Agent {
            id,
            subagent_id: info.subagent_id.to_string(),
            child_session_id: info.child_session_id.to_string(),
            label,
            styled,
            running: info.is_running(),
            started_at: info.attempt.started_at,
            type_label,
            parent_session_id: info.parent_session_id.as_deref().map(str::to_owned),
            depth: 0,
        }
    }
    fn from_workflow_run(run: &crate::views::workflows::WorkflowRunSnapshot) -> Self {
        let theme = Theme::current();
        let running = run.is_active();
        let raw_tag_color = if running {
            theme.accent_running
        } else if run.status == "complete" {
            theme.accent_success
        } else if run.is_terminal() {
            theme.accent_error
        } else {
            theme.warning
        };
        let tag_color = if running {
            raw_tag_color
        } else {
            crate::render::color::blend_color(theme.bg_base, raw_tag_color, 0.45)
                .unwrap_or(raw_tag_color)
        };
        let name_style = if running {
            Style::default().fg(theme.text_primary)
        } else {
            Style::default().fg(theme.gray_bright)
        };
        let suffix = run.activity_label();
        let mut spans = vec![
            Span::styled("Workflow ".to_string(), Style::default().fg(tag_color)),
            Span::styled(run.name.clone(), name_style),
        ];
        if !suffix.is_empty() {
            spans.push(Span::styled(
                format!(" \u{00b7} {suffix}"),
                Style::default().fg(theme.gray),
            ));
        }
        let label = format!("Workflow {} {suffix}", run.name);
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        "workflow:".hash(&mut hasher);
        run.run_id.hash(&mut hasher);
        let id = hasher.finish();
        TaskEntry::Workflow {
            id,
            name: run.name.clone(),
            label,
            styled: Line::from(spans),
            running,
            stoppable: run.can_stop(),
            started_at: Instant::now()
                .checked_sub(std::time::Duration::from_millis(run.live_elapsed_ms()))
                .unwrap_or_else(Instant::now),
        }
    }

    fn from_scheduled(
        info: &ScheduledTaskInfo,
        linked: Option<(String, bool)>,
        now: DateTime<Utc>,
    ) -> Self {
        let linked_running = linked.as_ref().is_some_and(|(_, running)| *running);
        let theme = Theme::current();
        let prompt_preview = scheduled_prompt_preview(&info.prompt);
        let is_provisional = info.task_id.starts_with("provisional-");
        let suffix = if linked_running {
            " (running)".to_owned()
        } else if is_provisional {
            " (starting)".to_owned()
        } else {
            super::scheduled_next::next_suffix(info, now)
        };
        let tag_display = {
            let mut chars = info.tag.chars();
            match chars.next() {
                Some(first) => first.to_uppercase().chain(chars).collect::<String>(),
                None => String::new(),
            }
        };
        let label = format!(
            "{} {} \u{b7} {}{}",
            tag_display, info.human_schedule, &prompt_preview, &suffix
        );
        let schedule_style = format!("{} \u{b7} ", info.human_schedule);
        let neutral = Style::default().fg(theme.text_secondary);
        let styled = Line::from(vec![
            Span::styled(
                format!("{} ", tag_display),
                Style::default().fg(theme.accent_system),
            ),
            Span::styled(schedule_style, neutral),
            Span::styled(prompt_preview, neutral),
            if !suffix.is_empty() {
                Span::styled(suffix, neutral)
            } else {
                Span::raw("")
            },
        ]);
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        "sched:".hash(&mut hasher);
        info.task_id.hash(&mut hasher);
        let id = hasher.finish();
        TaskEntry::Scheduled {
            id,
            task_id: info.task_id.clone(),
            label,
            styled,
            started_at: info.created_at,
            linked_subagent: linked.map(|(sid, _)| sid),
        }
    }
    /// Build a collapsible group header row, e.g. `▾ Subagents 2` (expanded) or `▸ Subagents 2` (collapsed).
    /// The chevron and count are baked into the styled line.
    /// The label aligns with item labels (chevron plus space is the same width as an item's 2-space indent).
    fn header(group: GroupKind, count: usize, collapsed: bool) -> Self {
        let theme = Theme::current();
        let mark = if collapsed {
            crate::glyphs::disclosure_closed()
        } else {
            crate::glyphs::disclosure_open()
        };
        // Glyph plus a space matches an item's 2-space indent. Legacy ConHost draws ">" / "v".
        let chevron = format!("{mark} ");
        let styled = Line::from(vec![
            Span::styled(chevron, Style::default().fg(theme.gray)),
            Span::styled(
                group.label(),
                Style::default()
                    .fg(theme.gray_bright)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(format!(" {count}"), Style::default().fg(theme.gray)),
        ]);
        TaskEntry::Header { group, styled }
    }
    /// Which collapsible group this entry belongs to.
    fn group_kind(&self) -> GroupKind {
        match self {
            TaskEntry::Agent { .. } => GroupKind::Subagents,
            TaskEntry::BgTask {
                is_monitor: false, ..
            } => GroupKind::Tasks,
            TaskEntry::BgTask {
                is_monitor: true, ..
            } => GroupKind::Watchers,
            TaskEntry::Scheduled { .. } => GroupKind::Watchers,
            TaskEntry::Workflow { .. } => GroupKind::Workflows,
            TaskEntry::Header { group, .. } => *group,
        }
    }
    fn is_running(&self) -> bool {
        match self {
            TaskEntry::BgTask { running, .. }
            | TaskEntry::Agent { running, .. }
            | TaskEntry::Workflow { running, .. } => *running,
            TaskEntry::Scheduled { .. } => true,
            TaskEntry::Header { .. } => false,
        }
    }
    /// Fine-grained sort rank, distinct per task kind so each renders as a contiguous block.
    /// The order is subagents (0), one-shot bg tasks (1), monitors (2), scheduled/loops (3).
    /// Monitors and loops share the `Watchers` group/header but keep distinct ranks so monitors always sort before loops within that section.
    fn type_order(&self) -> u8 {
        match self {
            TaskEntry::Workflow { .. } => 0,
            TaskEntry::Agent { .. } => 1,
            TaskEntry::BgTask {
                is_monitor: false, ..
            } => 2,
            TaskEntry::BgTask {
                is_monitor: true, ..
            } => 3,
            TaskEntry::Scheduled { .. } => 4,
            TaskEntry::Header { group, .. } => group.order(),
        }
    }
}
impl ListItem for TaskEntry {
    fn content(&self) -> &Line<'_> {
        match self {
            TaskEntry::BgTask { styled, .. }
            | TaskEntry::Agent { styled, .. }
            | TaskEntry::Scheduled { styled, .. }
            | TaskEntry::Workflow { styled, .. }
            | TaskEntry::Header { styled, .. } => styled,
        }
    }
    fn prefix(&self) -> Option<Line<'_>> {
        match self {
            TaskEntry::Header { .. } => None,
            TaskEntry::Agent { depth, .. } => Some(Line::from(Span::raw(subagent_indent(*depth)))),
            _ => Some(Line::from(Span::raw("  "))),
        }
    }
    fn stable_id(&self) -> u64 {
        match self {
            TaskEntry::BgTask { id, .. }
            | TaskEntry::Agent { id, .. }
            | TaskEntry::Scheduled { id, .. }
            | TaskEntry::Workflow { id, .. } => *id,
            TaskEntry::Header { group, .. } => {
                let mut hasher = std::collections::hash_map::DefaultHasher::new();
                "header:".hash(&mut hasher);
                group.order().hash(&mut hasher);
                hasher.finish()
            }
        }
    }
    fn is_selectable(&self) -> bool {
        true
    }
    fn search_text(&self) -> &str {
        match self {
            TaskEntry::BgTask { label, .. }
            | TaskEntry::Agent { label, .. }
            | TaskEntry::Scheduled { label, .. }
            | TaskEntry::Workflow { label, .. } => label,
            TaskEntry::Header { group, .. } => group.label(),
        }
    }
}

/// Deepest extra indent stored on a row. Deeper chains stay in order and keep this indent.
const MAX_SUBAGENT_INDENT_DEPTH: u8 = 8;

fn subagent_indent(depth: u8) -> &'static str {
    const INDENTS: [&str; 9] = [
        "  ",
        "    ",
        "      ",
        "        ",
        "          ",
        "            ",
        "              ",
        "                ",
        "                  ",
    ];
    let index = usize::from(depth.min(MAX_SUBAGENT_INDENT_DEPTH));
    INDENTS[index]
}

/// Reorder the already-sorted subagent slice so each child follows its parent.
/// A parent that is not in the slice (the root session, a hidden row, a workflow) stays a top-level row.
/// A cycle is listed once, with the first sorted row as the top of that cycle.
fn nest_subagent_rows(items: &mut Vec<TaskEntry>) {
    let Some(start) = items
        .iter()
        .position(|item| matches!(item, TaskEntry::Agent { .. }))
    else {
        return;
    };
    let count = items[start..]
        .iter()
        .take_while(|item| matches!(item, TaskEntry::Agent { .. }))
        .count();
    if count == 0 {
        return;
    }
    let mut agents: Vec<TaskEntry> = items.drain(start..start + count).collect();
    let mut index_of: HashMap<&str, usize> = HashMap::with_capacity(agents.len());
    for (index, agent) in agents.iter().enumerate() {
        let TaskEntry::Agent {
            child_session_id, ..
        } = agent
        else {
            continue;
        };
        index_of.entry(child_session_id.as_str()).or_insert(index);
    }
    let mut children: Vec<Vec<usize>> = vec![Vec::new(); agents.len()];
    let mut roots: Vec<usize> = Vec::new();
    for (index, agent) in agents.iter().enumerate() {
        let TaskEntry::Agent {
            parent_session_id, ..
        } = agent
        else {
            roots.push(index);
            continue;
        };
        let parent = parent_session_id
            .as_deref()
            .and_then(|id| index_of.get(id).copied())
            .filter(|parent| *parent != index);
        if let Some(parent) = parent {
            children[parent].push(index);
        } else {
            roots.push(index);
        }
    }
    let mut depths = vec![0u8; agents.len()];
    let mut order = Vec::with_capacity(agents.len());
    let mut seen = vec![0u8; agents.len()];
    fn walk(
        index: usize,
        depth: u8,
        children: &[Vec<usize>],
        depths: &mut [u8],
        order: &mut Vec<usize>,
        seen: &mut [u8],
    ) {
        if seen[index] != 0 {
            return;
        }
        seen[index] = 1;
        depths[index] = depth;
        order.push(index);
        let next = depth.saturating_add(1).min(MAX_SUBAGENT_INDENT_DEPTH);
        for &child in &children[index] {
            walk(child, next, children, depths, order, seen);
        }
        seen[index] = 2;
    }
    for &root in &roots {
        walk(
            root,
            0,
            &children,
            &mut depths,
            &mut order,
            &mut seen,
        );
    }
    for index in 0..agents.len() {
        if seen[index] == 0 {
            walk(
                index,
                0,
                &children,
                &mut depths,
                &mut order,
                &mut seen,
            );
        }
    }
    for (index, agent) in agents.iter_mut().enumerate() {
        if let TaskEntry::Agent { depth, .. } = agent {
            *depth = depths[index];
        }
    }
    let mut slots: Vec<Option<TaskEntry>> = agents.into_iter().map(Some).collect();
    let nested: Vec<TaskEntry> = order
        .into_iter()
        .filter_map(|index| slots[index].take())
        .collect();
    items.splice(start..start, nested);
}
/// Temporary data for the overlay pass (avoids borrowing entries during mutation).
fn overlay_entry_data(entry: &TaskEntry) -> Option<OverlayEntryData> {
    match entry {
        TaskEntry::BgTask { task_id, .. } => Some(OverlayEntryData::BgTask(task_id.clone())),
        TaskEntry::Agent {
            subagent_id,
            child_session_id,
            ..
        } => Some(OverlayEntryData::Agent(
            subagent_id.clone(),
            child_session_id.clone(),
        )),
        TaskEntry::Scheduled {
            task_id,
            linked_subagent,
            ..
        } => Some(OverlayEntryData::Scheduled(
            task_id.clone(),
            linked_subagent.clone(),
        )),
        TaskEntry::Workflow { name, .. } => Some(OverlayEntryData::Workflow(name.clone())),
        TaskEntry::Header { .. } => None,
    }
}

enum OverlayEntryData {
    BgTask(String),
    Agent(String, String),
    Scheduled(String, Option<String>),
    Workflow(String),
}
const MAX_TASKS_HEIGHT: u16 = 8;
const MAX_TASKS_FRACTION: f32 = 0.15;
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct TaskStatusCounts {
    pub(crate) running: usize,
    pub(crate) paused_workflows: usize,
}
pub struct TasksPane {
    /// Display list: sorted `items` with group headers inserted and collapsed groups' items removed.
    /// This is what the `ListPane` renders.
    entries: Vec<TaskEntry>,
    /// Sorted task items only (no headers).
    /// `entries` is derived from this by [`Self::rebuild_entries`].
    /// It is kept so collapse toggles can rebuild the display list without re-reading the live task data.
    items: Vec<TaskEntry>,
    /// Groups the user has collapsed (header shown, items hidden).
    collapsed_groups: std::collections::HashSet<GroupKind>,
    pub list_state: ListPaneState,
    list_style: ListPaneStyle,
    show_done: bool,
    pub overlay: OverlayState,
    tick: u64,
    pub kill_button_rects: Vec<(TaskEntryId, Rect)>,
    pub view_button_rects: Vec<(TaskEntryId, Rect)>,
    pub hovered_kill: Option<TaskEntryId>,
    pub hovered_view: Option<TaskEntryId>,
    prev_running_count: usize,
    opened_by_auto: bool,
    highlight_cache: HashMap<String, Vec<Span<'static>>>,
    last_theme: ThemeKind,
    workflow_runs: Vec<crate::views::workflows::WorkflowRunSnapshot>,
}
impl Default for TasksPane {
    fn default() -> Self {
        Self::new()
    }
}
/// Clear a reused frame's cells in `area`, keeping the background already painted behind the pane.
/// A shorter activity label would otherwise leave the previous label's letters on the row.
fn blank_content_keeping_background(buf: &mut Buffer, area: Rect) {
    for y in area.y..area.bottom() {
        for x in area.x..area.right() {
            let Some(cell) = buf.cell_mut((x, y)) else {
                continue;
            };
            let bg = cell.bg;
            cell.reset();
            cell.set_bg(bg);
        }
    }
}

/// The status icon occupies this many columns at the left of a task row.
const STATUS_ICON_WIDTH: u16 = 2;

fn status_icon_end(area: Rect) -> u16 {
    area.x.saturating_add(STATUS_ICON_WIDTH).min(area.right())
}

/// Reserve `width` columns ending at `rx`. The span stays to the right of `floor`
/// (the status icon). A span that would cover the icon is left unpainted.
fn take_right_slot(rx: &mut u16, width: u16, floor: u16) -> Option<u16> {
    if width == 0 {
        return Some(*rx);
    }
    let start = rx.checked_sub(width)?;
    if start < floor {
        return None;
    }
    *rx = start;
    Some(start)
}

/// Fill overlay cells with spaces so label text doesn't bleed through. The user then sees that the
/// row was truncated rather than just clipped silently. `left_limit` keeps the status icon.
fn clear_overlay_area(buf: &mut Buffer, area: Rect, y: u16, overlay_w: u16, left_limit: u16) {
    if area.width == 0 || overlay_w == 0 {
        return;
    }
    let right = area.right();
    let mut clear_x = right.saturating_sub(overlay_w.min(area.width));
    if clear_x < left_limit {
        clear_x = left_limit;
    }
    if clear_x >= right {
        return;
    }
    let clamped = right - clear_x;
    let needs_ellipsis = clear_x > left_limit
        && buf
            .cell((clear_x, y))
            .map(|c| !c.symbol().trim().is_empty())
            .unwrap_or(false);
    let ellipsis_style = if needs_ellipsis {
        buf.cell((clear_x - 1, y))
            .map(|c| c.style())
            .unwrap_or_default()
    } else {
        Style::default()
    };
    let blanks = " ".repeat(clamped as usize);
    buf.set_span(clear_x, y, &Span::raw(blanks), clamped);
    if needs_ellipsis {
        buf.set_span(clear_x - 1, y, &Span::styled("\u{2026}", ellipsis_style), 1);
    }
}
/// Up and down arrow rows reserved when the entry list is taller than the pane.
/// `(top, bottom)` are 0 or 1. The list of tasks starts `top` rows below the content area.
fn scroll_chrome(entry_count: usize, height: u16, scroll: usize) -> (u16, u16) {
    let scrollable = entry_count > height as usize && height >= 3;
    let top = u16::from(scrollable && scroll > 0);
    let rows_without_bottom = height.saturating_sub(top) as usize;
    let bottom = u16::from(scrollable && scroll + rows_without_bottom < entry_count);
    (top, bottom)
}

/// Draw a single scroll indicator glyph centered on row `y`, blanking the rest of the row so it reads as a dedicated indicator row.
/// The glyphs are the same ▲/▼ as the corner indicators, just centered for visibility.
fn draw_centered_arrow(buf: &mut Buffer, area: Rect, y: u16, arrow: &str, color: Color) {
    if area.width == 0 {
        return;
    }
    let blanks = " ".repeat(area.width as usize);
    buf.set_span(area.x, y, &Span::raw(blanks), area.width);
    let cx = area.x + area.width / 2;
    buf.set_span(
        cx,
        y,
        &Span::styled(arrow.to_string(), Style::default().fg(color)),
        1,
    );
}
impl TasksPane {
    pub fn new() -> Self {
        let config = ListPaneConfig {
            follow_enabled: false,
            wrap_toggle_enabled: false,
            search_enabled: true,
            copy_enabled: true,
            show_selection_when_unfocused: false,
            visual_select_enabled: false,
            filter_enabled: true,
            goto_line_enabled: false,
        };
        let mut list_state = ListPaneState::new_with_config(WrapMode::NoWrap, false, config);
        list_state.set_clipboard_provider(Box::new(crate::clipboard::SystemClipboard));
        let list_style = ListPaneStyle {
            show_corner_indicators: false,
            ..ListPaneStyle::default()
        };
        Self {
            entries: Vec::new(),
            items: Vec::new(),
            collapsed_groups: std::collections::HashSet::new(),
            list_state,
            list_style,
            show_done: false,
            overlay: OverlayState::hidden(),
            tick: 0,
            kill_button_rects: Vec::new(),
            view_button_rects: Vec::new(),
            hovered_kill: None,
            hovered_view: None,
            prev_running_count: 0,
            opened_by_auto: false,
            highlight_cache: HashMap::new(),
            last_theme: Theme::current_kind(),
            workflow_runs: Vec::new(),
        }
    }
    pub fn sync(
        &mut self,
        bg_tasks: &std::collections::BTreeMap<String, BgTaskState>,
        subagents: &HashMap<String, SubagentInfo>,
        scheduled: &HashMap<String, ScheduledTaskInfo>,
        workflow_runs: &[crate::views::workflows::WorkflowRunSnapshot],
    ) {
        let current_theme = Theme::current_kind();
        if current_theme != self.last_theme {
            self.last_theme = current_theme;
            self.list_style = ListPaneStyle {
                show_corner_indicators: false,
                ..ListPaneStyle::default()
            };
            self.highlight_cache.clear();
        }
        self.items.clear();
        for task in bg_tasks.values() {
            if self.show_done || task.status == BgTaskStatus::Running {
                self.items
                    .push(TaskEntry::from_bg_task(task, &mut self.highlight_cache));
            }
        }
        for info in subagents.values() {
            if info.attempt.workflow_run_id.is_some() {
                continue;
            }
            if self.show_done || info.is_running() {
                self.items.push(TaskEntry::from_subagent(info));
            }
        }
        let now = Utc::now();
        for info in scheduled.values() {
            let linked = info.last_subagent_id.as_deref().and_then(|sid| {
                subagents
                    .values()
                    .find(|s| s.subagent_id.as_ref() == sid)
                    .map(|s| (sid.to_string(), s.is_running()))
            });
            self.items
                .push(TaskEntry::from_scheduled(info, linked, now));
        }
        self.workflow_runs = workflow_runs.to_vec();
        for run in workflow_runs {
            if self.show_done || !run.is_terminal() {
                self.items.push(TaskEntry::from_workflow_run(run));
            }
        }
        self.items.sort_by(|a, b| {
            a.type_order()
                .cmp(&b.type_order())
                .then_with(|| b.is_running().cmp(&a.is_running()))
                .then_with(|| match (a, b) {
                    (
                        TaskEntry::Agent {
                            type_label: ta,
                            started_at: sa,
                            ..
                        },
                        TaskEntry::Agent {
                            type_label: tb,
                            started_at: sb,
                            ..
                        },
                    ) => ta.cmp(tb).then_with(|| sb.cmp(sa)),
                    (
                        TaskEntry::Scheduled { started_at: a, .. },
                        TaskEntry::Scheduled { started_at: b, .. },
                    ) => b.cmp(a),
                    (
                        TaskEntry::BgTask { start_time: a, .. },
                        TaskEntry::BgTask { start_time: b, .. },
                    ) => b.cmp(a),
                    (
                        TaskEntry::Workflow { started_at: a, .. },
                        TaskEntry::Workflow { started_at: b, .. },
                    ) => b.cmp(a),
                    _ => std::cmp::Ordering::Equal,
                })
                .then_with(|| a.stable_id().cmp(&b.stable_id()))
        });
        // Parents keep the order above. Each child is placed directly under its parent.
        nest_subagent_rows(&mut self.items);
        if !self.collapsed_groups.is_empty() {
            let mut present = [false; GROUP_KIND_COUNT];
            for it in &self.items {
                if let Some(slot) = present.get_mut(it.group_kind().order() as usize) {
                    *slot = true;
                }
            }
            self.collapsed_groups
                .retain(|g| present.get(g.order() as usize).copied().unwrap_or(false));
        }
        self.rebuild_entries();
        // Same length is not "same rows": a running task can be replaced without the count changing.
        // The open search or filter has to match the new text, and the bar stays up.
        if self.list_state.matcher().is_some() {
            self.list_state.mark_items_changed();
        }
        let counts = Self::status_counts_from(bg_tasks, subagents, scheduled, workflow_runs);
        let running_count = counts.running.saturating_sub(
            bg_tasks
                .values()
                .filter(|task| task.status == BgTaskStatus::Running && task.restored_from_replay)
                .count(),
        );
        if running_count > 0 && self.prev_running_count == 0 {
            self.overlay.show();
            self.opened_by_auto = true;
        }
        if running_count == 0
            && counts.paused_workflows == 0
            && self.overlay.visible
            && !self.overlay.focused
            && self.opened_by_auto
            && !self.show_done
        {
            self.overlay.visible = false;
            self.opened_by_auto = false;
        }
        self.prev_running_count = running_count;
    }
    /// Rebuild the display `entries` from the sorted `items`.
    /// Insert a header at each group boundary (with the group's item count), and include a group's items only when the group is not collapsed.
    /// Relies on `items` already being sorted so each group is contiguous.
    fn rebuild_entries(&mut self) {
        self.entries.clear();
        let mut counts: [usize; GROUP_KIND_COUNT] = [0; GROUP_KIND_COUNT];
        for it in &self.items {
            if let Some(count) = counts.get_mut(it.group_kind().order() as usize) {
                *count += 1;
            }
        }
        let mut last: Option<GroupKind> = None;
        for it in &self.items {
            let group = it.group_kind();
            if last != Some(group) {
                let collapsed = self.collapsed_groups.contains(&group);
                self.entries.push(TaskEntry::header(
                    group,
                    counts.get(group.order() as usize).copied().unwrap_or(0),
                    collapsed,
                ));
                last = Some(group);
            }
            if !self.collapsed_groups.contains(&group) {
                self.entries.push(it.clone());
            }
        }
    }
    /// Toggle a group's collapse state (used by Enter / Ctrl-F / click).
    pub fn toggle_group(&mut self, group: GroupKind) {
        let collapsed = self.collapsed_groups.contains(&group);
        self.set_group_collapsed(group, !collapsed);
    }
    /// Explicitly set a group's collapse state (used by Left / Right, which collapse and expand respectively rather than toggle).
    /// When the state changes, rebuild the display list and keep the group's header selected so the cursor doesn't jump.
    /// Returns `true` if the state actually changed.
    pub fn set_group_collapsed(&mut self, group: GroupKind, collapsed: bool) -> bool {
        let changed = if collapsed {
            self.collapsed_groups.insert(group)
        } else {
            self.collapsed_groups.remove(&group)
        };
        if changed {
            self.rebuild_entries();
            if let Some(header) = self
                .entries
                .iter()
                .find(|e| matches!(e, TaskEntry::Header { group: g, .. } if *g == group))
            {
                let id = header.stable_id();
                self.list_state.select_by_id(id);
            }
        }
        changed
    }
    /// If the selected entry is a group header, return its group.
    pub fn selected_header_group(&self) -> Option<GroupKind> {
        match self.selected_entry()? {
            TaskEntry::Header { group, .. } => Some(*group),
            _ => None,
        }
    }
    pub(crate) fn status_counts(
        &self,
        bg_tasks: &std::collections::BTreeMap<String, BgTaskState>,
        subagents: &HashMap<String, SubagentInfo>,
        scheduled: &HashMap<String, ScheduledTaskInfo>,
        workflow_runs: &[crate::views::workflows::WorkflowRunSnapshot],
    ) -> TaskStatusCounts {
        Self::status_counts_from(bg_tasks, subagents, scheduled, workflow_runs)
    }
    fn status_counts_from(
        bg_tasks: &std::collections::BTreeMap<String, BgTaskState>,
        subagents: &HashMap<String, SubagentInfo>,
        scheduled: &HashMap<String, ScheduledTaskInfo>,
        workflow_runs: &[crate::views::workflows::WorkflowRunSnapshot],
    ) -> TaskStatusCounts {
        TaskStatusCounts {
            running: bg_tasks
                .values()
                .filter(|task| task.status == BgTaskStatus::Running)
                .count()
                + subagents
                    .values()
                    .filter(|subagent| {
                        subagent.is_running() && subagent.attempt.workflow_run_id.is_none()
                    })
                    .count()
                + scheduled.len()
                + workflow_runs.iter().filter(|run| run.is_active()).count(),
            paused_workflows: workflow_runs
                .iter()
                .filter(|run| !run.is_active() && !run.is_terminal())
                .count(),
        }
    }
    pub fn show_done(&self) -> bool {
        self.show_done
    }
    pub fn toggle_show_done(&mut self) {
        self.show_done = !self.show_done;
    }
    pub fn is_visible(&self) -> bool {
        self.overlay.visible
    }
    pub fn on_state_change(&mut self) {
        if !self.overlay.visible {
            self.list_state.close_input_bar();
        }
        self.opened_by_auto = false;
    }
    pub fn desired_height(&self, view_height: u16) -> u16 {
        if !self.overlay.visible {
            return 0;
        }
        if view_height < 12 {
            return 0;
        }
        let count = self.entries.len();
        if count == 0 {
            return 1;
        }
        let fraction_cap = (view_height as f32 * MAX_TASKS_FRACTION).floor() as u16;
        let max = MAX_TASKS_HEIGHT.min(fraction_cap).max(1);
        let bar = u16::from(
            self.list_state.input_mode().is_some() || self.list_state.matcher().is_some(),
        );
        (count as u16).min(max).max(1) + bar
    }
    /// Advance the spinner clock. The glyph changes every [`SPINNER_DIVISOR`]
    /// ticks, and a closed pane is not on screen, so the frames in between
    /// do not ask for a redraw.
    pub fn tick(&mut self) -> bool {
        self.tick = self.tick.wrapping_add(1);
        self.overlay.visible
            && self.tick % SPINNER_DIVISOR == 0
            && self.entries.iter().any(|e| e.is_running())
    }
    pub fn tick_count(&self) -> u64 {
        self.tick
    }
    /// A closed list does not keep the frame loop awake.
    pub fn needs_tick(&self) -> bool {
        self.overlay.visible && self.entries.iter().any(|e| e.is_running())
    }
    pub fn handle_key(&mut self, key: &KeyEvent) -> bool {
        if crate::key!('h').matches(key) && self.list_state.input_mode().is_none() {
            self.show_done = !self.show_done;
            return true;
        }
        if self.entries.is_empty() {
            return false;
        }
        self.list_state.handle_key_event(key, &self.entries)
    }
    pub fn handle_paste(&mut self, text: &str) -> bool {
        self.list_state.handle_paste(text, &self.entries)
    }
    pub fn handle_scroll(&mut self, lines: i32, col: u16, row: u16) {
        let max = match self.list_state.viewport_height() {
            0..=5 => 1,
            6..=10 => 2,
            _ => lines.unsigned_abs() as i32,
        };
        let capped = lines.signum() * lines.abs().min(max);
        self.list_state
            .handle_scroll_event(capped, col, row, &self.entries);
    }
    pub fn handle_mouse(&mut self, kind: MouseEventKind, col: u16, row: u16, area: Rect) -> bool {
        if self.entries.is_empty() {
            return false;
        }
        // Clicks use the rows the list actually paints. The up arrow sits above those rows once
        // the pane is scrolled, and the list's y math would otherwise select the next task.
        let hit = self.item_hit_area(area);
        if hit.height == 0 || row < hit.y || row >= hit.bottom() {
            return false;
        }
        self.list_state
            .handle_mouse_event(kind, col, row, hit, &self.entries)
    }
    /// Screen rows that paint task entries: below the up arrow, above the down arrow and the filter bar.
    fn item_hit_area(&self, area: Rect) -> Rect {
        let (top, bottom) = scroll_chrome(
            self.entries.len(),
            area.height,
            self.list_state.scroll_offset(),
        );
        let list_height = area.height.saturating_sub(top).saturating_sub(bottom);
        let bar = self.list_state.bottom_bar_height(list_height);
        Rect {
            y: area.y.saturating_add(top),
            height: list_height.saturating_sub(bar),
            ..area
        }
    }
    pub fn selected_entry(&self) -> Option<&TaskEntry> {
        // `selected_index` is a visible-list index. A filter's vis map is not identity,
        // so Enter, x, and y have to resolve the highlighted row back to `entries`.
        let sel = self.list_state.selected_index()?;
        self.entries.get(self.list_state.to_physical(sel))
    }
    /// Get the task_id if the selected entry is a BgTask.
    pub fn selected_task_id(&self) -> Option<&str> {
        match self.selected_entry()? {
            TaskEntry::BgTask { task_id, .. } => Some(task_id),
            _ => None,
        }
    }
    /// Get the subagent_id if the selected entry is an Agent.
    pub fn selected_subagent_id(&self) -> Option<&str> {
        match self.selected_entry()? {
            TaskEntry::Agent { subagent_id, .. } => Some(subagent_id),
            _ => None,
        }
    }
    /// Get the child_session_id if the selected entry is an Agent.
    pub fn selected_child_session_id(&self) -> Option<&str> {
        match self.selected_entry()? {
            TaskEntry::Agent {
                child_session_id, ..
            } => Some(child_session_id),
            _ => None,
        }
    }
    fn content_area(area: Rect, layout_cfg: &LayoutConfig) -> Rect {
        let pad_left = HorizontalLayout::ACCENT + layout_cfg.block_pad_left;
        let pad_right = layout_cfg.block_pad_right;
        Rect {
            x: area.x + pad_left,
            y: area.y,
            width: area.width.saturating_sub(pad_left + pad_right),
            height: area.height,
        }
    }
    #[allow(clippy::too_many_arguments)]
    pub fn render(
        &mut self,
        area: Rect,
        buf: &mut Buffer,
        focused: bool,
        layout_cfg: &LayoutConfig,
        bg_tasks: &std::collections::BTreeMap<String, BgTaskState>,
        subagents: &HashMap<String, SubagentInfo>,
        scheduled: &HashMap<String, ScheduledTaskInfo>,
    ) {
        let inner = Self::content_area(area, layout_cfg);
        blank_content_keeping_background(buf, inner);
        if self.entries.is_empty() {
            if inner.height > 0 && inner.width > 0 {
                let theme = Theme::current();
                if self.show_done {
                    let span = Span::styled(
                        "No tasks or agents.",
                        Style::default().fg(theme.gray_bright),
                    );
                    buf.set_span(inner.x, inner.y, &span, inner.width);
                } else {
                    let muted = Style::default().fg(theme.gray_bright);
                    let key_style = Style::default()
                        .fg(theme.text_primary)
                        .add_modifier(Modifier::BOLD);
                    let line = Line::from(vec![
                        Span::styled("No running tasks. Press ", muted),
                        Span::styled("h", key_style),
                        Span::styled(" to show done.", muted),
                    ]);
                    buf.set_line(inner.x, inner.y, &line, inner.width);
                }
            }
            return;
        }
        let total = self.entries.len();
        let scroll = self.list_state.scroll_offset();
        let (top, bottom) = scroll_chrome(total, inner.height, scroll);
        let reserve_top = top > 0;
        let reserve_bottom = bottom > 0;
        let list_area = Rect {
            x: inner.x,
            y: inner.y + top,
            width: inner.width,
            height: inner.height - top - bottom,
        };
        self.list_state
            .prepare_layout(&self.entries, list_area.width, list_area.height);
        let needs_scrollbar = total > list_area.height as usize;
        let lp_area = if needs_scrollbar && list_area.right() < area.right() {
            Rect {
                width: list_area.width + 1,
                ..list_area
            }
        } else {
            list_area
        };
        ListPane::new(&self.entries)
            .focused(focused)
            .style(self.list_style)
            .render(lp_area, buf, &mut self.list_state);
        let arrow_color = self.list_style.indicator_fg;
        if reserve_top {
            draw_centered_arrow(buf, inner, inner.y, "\u{25B2}", arrow_color);
        }
        if reserve_bottom {
            draw_centered_arrow(
                buf,
                inner,
                inner.y + inner.height - 1,
                "\u{25BC}",
                arrow_color,
            );
        }
        let bar_height = self.list_state.bottom_bar_height(list_area.height);
        let overlay_area = Rect {
            height: list_area.height.saturating_sub(bar_height),
            ..list_area
        };
        self.render_overlay(overlay_area, buf, bg_tasks, subagents, scheduled);
    }
    /// Rows that receive status chrome, in the same order and at the same `y` as `ListPane` paints those items.
    /// A filter's visible map drops hidden entries, so this does not walk `entries` from `scroll_offset`.
    /// The icon lives on an item's first line; a scrolled-off first line does not get chrome on the continuation.
    fn overlay_rows(&self, area: Rect) -> Vec<(u16, OverlayEntryData)> {
        let visible = self.list_state.visible_range();
        if visible.is_empty() || area.height == 0 {
            return Vec::new();
        }
        let skip_rows = self.list_state.first_item_skip_rows();
        let first_vi = visible.start;
        let mut cursor_y = area.y;
        let viewport_bottom = area.y.saturating_add(area.height);
        let mut placed = Vec::new();
        for vi in visible {
            if cursor_y >= viewport_bottom {
                break;
            }
            let pi = self.list_state.to_physical(vi);
            let Some(entry) = self.entries.get(pi) else {
                continue;
            };
            let item_h = self.list_state.layout().item_height(vi);
            let skip = if vi == first_vi { skip_rows } else { 0 };
            let visible_h = item_h.saturating_sub(skip);
            let rows_available = viewport_bottom.saturating_sub(cursor_y);
            let rows_to_render = visible_h.min(rows_available);
            if rows_to_render == 0 {
                continue;
            }
            if skip == 0 && let Some(data) = overlay_entry_data(entry) {
                placed.push((cursor_y, data));
            }
            cursor_y = cursor_y.saturating_add(rows_to_render);
        }
        placed
    }
    fn render_overlay(
        &mut self,
        area: Rect,
        buf: &mut Buffer,
        bg_tasks: &std::collections::BTreeMap<String, BgTaskState>,
        subagents: &HashMap<String, SubagentInfo>,
        _scheduled: &HashMap<String, ScheduledTaskInfo>,
    ) {
        let theme = Theme::current();
        self.kill_button_rects.clear();
        self.view_button_rects.clear();
        // The list paints `visible_range()` (filter hides non-matches; search does not).
        // Chrome has to use that same walk. Skipping `scroll_offset` entries paints the
        // icon, timer, and buttons on a hidden row once a filter drops earlier items.
        let visible = self.overlay_rows(area);
        for (y, data) in visible {
            match data {
                OverlayEntryData::BgTask(ref task_id) => {
                    let Some(task) = bg_tasks.get(task_id) else {
                        continue;
                    };
                    self.render_bg_task_overlay(area, buf, y, task_id, task, &theme);
                }
                OverlayEntryData::Agent(ref subagent_id, ref child_session_id) => {
                    let Some(info) = subagents.get(child_session_id) else {
                        continue;
                    };
                    self.render_agent_overlay(area, buf, y, subagent_id, info, &theme);
                }
                OverlayEntryData::Scheduled(ref task_id, ref linked_subagent) => {
                    self.render_scheduled_overlay(
                        area,
                        buf,
                        y,
                        task_id,
                        linked_subagent.as_deref(),
                        &theme,
                    );
                }
                OverlayEntryData::Workflow(ref name) => {
                    let Some(run) = self.workflow_runs.iter().find(|r| r.name == *name).cloned()
                    else {
                        continue;
                    };
                    self.render_workflow_overlay(area, buf, y, &run, &theme);
                }
            }
        }
    }
    fn render_workflow_overlay(
        &mut self,
        area: Rect,
        buf: &mut Buffer,
        y: u16,
        run: &crate::views::workflows::WorkflowRunSnapshot,
        theme: &Theme,
    ) {
        let running = run.is_active();
        let stoppable = run.can_stop();
        let elapsed = format_duration(std::time::Duration::from_millis(run.live_elapsed_ms()));
        let (icon, icon_style) = if running {
            let frames = crate::glyphs::dot_spinner_frames();
            let frame_idx = (self.tick / SPINNER_DIVISOR) as usize % frames.len();
            (
                frames.get(frame_idx).copied().unwrap_or(""),
                Style::default().fg(theme.accent_running),
            )
        } else if run.status == "complete" {
            (
                crate::glyphs::check_mark(),
                Style::default().fg(theme.accent_success),
            )
        } else if run.is_terminal() {
            (
                crate::glyphs::ballot_x(),
                Style::default().fg(theme.accent_error),
            )
        } else {
            (
                crate::glyphs::pause_mark(),
                Style::default().fg(theme.warning),
            )
        };
        let right_text = format!("{elapsed} ");
        let right_text_w = right_text.width() as u16;
        let kill_w: u16 = if stoppable { 3 } else { 0 };
        let overlay_w = kill_w + right_text_w + 1;
        let floor = status_icon_end(area);
        clear_overlay_area(buf, area, y, overlay_w, floor);
        let mut rx = area.right();
        if stoppable && let Some(x) = take_right_slot(&mut rx, 3, floor) {
            let is_hovered = matches!(
                &self.hovered_kill,
                Some(TaskEntryId::Workflow(n)) if n == &run.name
            );
            let kill_style = if is_hovered {
                Style::default().fg(theme.accent_error)
            } else {
                Style::default().fg(theme.gray)
            };
            buf.set_span(
                x,
                y,
                &Span::styled(crate::glyphs::ballot_x_button(), kill_style),
                3,
            );
            self.kill_button_rects.push((
                TaskEntryId::Workflow(run.name.clone()),
                Rect::new(x, y, 3, 1),
            ));
        }
        if let Some(x) = take_right_slot(&mut rx, right_text_w, floor) {
            buf.set_span(
                x,
                y,
                &Span::styled(right_text, Style::default().fg(theme.gray)),
                right_text_w,
            );
        }
        buf.set_span(area.x, y, &Span::styled(icon, icon_style), STATUS_ICON_WIDTH);
    }
    fn render_bg_task_overlay(
        &mut self,
        area: Rect,
        buf: &mut Buffer,
        y: u16,
        task_id: &str,
        task: &BgTaskState,
        theme: &Theme,
    ) {
        let (icon, icon_style, right_text, right_style) = if task.pending_kill {
            let frames = crate::glyphs::dot_spinner_frames();
            let frame_idx = (self.tick / SPINNER_DIVISOR) as usize % frames.len();
            (
                frames.get(frame_idx).copied().unwrap_or(""),
                Style::default().fg(theme.accent_error),
                "killing\u{2026} ".to_string(),
                Style::default().fg(theme.accent_error),
            )
        } else {
            match task.status {
                BgTaskStatus::Running => {
                    let frames = crate::glyphs::dot_spinner_frames();
                    let frame_idx = (self.tick / SPINNER_DIVISOR) as usize % frames.len();
                    (
                        frames.get(frame_idx).copied().unwrap_or(""),
                        Style::default().fg(theme.accent_running),
                        bg_task_duration_text(task),
                        Style::default().fg(theme.gray),
                    )
                }
                BgTaskStatus::Done => (
                    crate::glyphs::check_mark(),
                    Style::default().fg(theme.accent_success),
                    bg_task_duration_text(task),
                    Style::default().fg(theme.gray),
                ),
                BgTaskStatus::Failed if task.quit_cancelled() => (
                    crate::glyphs::idle_mark(),
                    Style::default().fg(theme.gray),
                    bg_task_duration_text(task),
                    Style::default().fg(theme.gray),
                ),
                BgTaskStatus::Failed => (
                    crate::glyphs::ballot_x(),
                    Style::default().fg(theme.accent_error),
                    bg_task_duration_text(task),
                    Style::default().fg(theme.gray),
                ),
            }
        };
        let badge = format_line_count_badge(task.stdout_line_count, task.truncated);
        let lines_text = if badge.is_empty() {
            String::new()
        } else {
            format!("{badge} ")
        };
        let lines_w = lines_text.width() as u16;
        let right_text_w = right_text.width() as u16;
        let bg_kill_w: u16 = if task.status == BgTaskStatus::Running {
            3
        } else {
            0
        };
        let bg_overlay_w = bg_kill_w + 3 + right_text_w + lines_w + 1;
        let floor = status_icon_end(area);
        clear_overlay_area(buf, area, y, bg_overlay_w, floor);
        let mut rx = area.right();
        if task.status == BgTaskStatus::Running
            && let Some(x) = take_right_slot(&mut rx, 3, floor)
        {
            let is_hovered = matches!(
                &self.hovered_kill,
                Some(TaskEntryId::BgTask(tid)) if tid == task_id
            );
            let kill_style = if is_hovered {
                Style::default().fg(theme.accent_error)
            } else {
                Style::default().fg(theme.gray)
            };
            buf.set_span(
                x,
                y,
                &Span::styled(crate::glyphs::ballot_x_button(), kill_style),
                3,
            );
            self.kill_button_rects.push((
                TaskEntryId::BgTask(task_id.to_string()),
                Rect::new(x, y, 3, 1),
            ));
        }
        if let Some(x) = take_right_slot(&mut rx, 3, floor) {
            let is_view_hovered = matches!(
                &self.hovered_view,
                Some(TaskEntryId::BgTask(tid)) if tid == task_id
            );
            let view_style = if is_view_hovered {
                Style::default().fg(theme.text_primary)
            } else {
                Style::default().fg(theme.gray)
            };
            buf.set_span(
                x,
                y,
                &Span::styled(crate::glyphs::enlarge_button(), view_style),
                3,
            );
            self.view_button_rects.push((
                TaskEntryId::BgTask(task_id.to_string()),
                Rect::new(x, y, 3, 1),
            ));
        }
        let right_width = right_text.width() as u16;
        if let Some(x) = take_right_slot(&mut rx, right_width, floor) {
            buf.set_span(x, y, &Span::styled(right_text, right_style), right_width);
        }
        if lines_w > 0 && let Some(x) = take_right_slot(&mut rx, lines_w, floor) {
            buf.set_span(
                x,
                y,
                &Span::styled(lines_text, Style::default().fg(theme.gray)),
                lines_w,
            );
        }
        if rx > floor {
            buf.set_span(rx - 1, y, &Span::raw(" "), 1);
        }
        buf.set_span(area.x, y, &Span::styled(icon, icon_style), STATUS_ICON_WIDTH);
    }
    fn render_agent_overlay(
        &mut self,
        area: Rect,
        buf: &mut Buffer,
        y: u16,
        subagent_id: &str,
        info: &SubagentInfo,
        theme: &Theme,
    ) {
        let (icon, icon_style, right_text, right_style) = if info.attempt.pending_kill {
            let frames = crate::glyphs::dot_spinner_frames();
            let frame_idx = (self.tick / SPINNER_DIVISOR) as usize % frames.len();
            (
                frames.get(frame_idx).copied().unwrap_or(""),
                Style::default().fg(theme.accent_error),
                "killing\u{2026} ".to_string(),
                Style::default().fg(theme.accent_error),
            )
        } else if info.is_running() {
            let frames = crate::glyphs::dot_spinner_frames();
            let frame_idx = (self.tick / SPINNER_DIVISOR) as usize % frames.len();
            let elapsed = format_duration(info.display_elapsed());
            (
                frames.get(frame_idx).copied().unwrap_or(""),
                Style::default().fg(theme.accent_running),
                format!("{elapsed} "),
                Style::default().fg(theme.gray),
            )
        } else if info.attempt.status.as_deref() == Some("completed") {
            let elapsed = format_duration(info.display_elapsed());
            (
                crate::glyphs::check_mark(),
                Style::default().fg(theme.accent_success),
                format!("{elapsed} "),
                Style::default().fg(theme.gray),
            )
        } else {
            let elapsed = format_duration(info.display_elapsed());
            (
                crate::glyphs::ballot_x(),
                Style::default().fg(theme.accent_error),
                format!("{elapsed} "),
                Style::default().fg(theme.gray),
            )
        };
        let badge = format_context_badge(info);
        let model_text = info
            .attempt
            .model
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or("");
        let right_text_w = right_text.width() as u16;
        let kill_w: u16 = if info.is_running() { 3 } else { 0 };
        let badge_w: u16 = if badge.is_empty() {
            0
        } else {
            badge.width() as u16 + 1
        };
        let model_w: u16 = if model_text.is_empty() {
            0
        } else {
            model_text.width() as u16 + 1
        };
        let overlay_w = kill_w + 3 + right_text_w + model_w + badge_w + 1;
        let floor = status_icon_end(area);
        clear_overlay_area(buf, area, y, overlay_w, floor);
        let mut rx = area.right();
        if info.is_running() && let Some(x) = take_right_slot(&mut rx, 3, floor) {
            let is_hovered = matches!(
                &self.hovered_kill,
                Some(TaskEntryId::Agent(sid)) if sid == subagent_id
            );
            let kill_style = if is_hovered {
                Style::default().fg(theme.accent_error)
            } else {
                Style::default().fg(theme.gray)
            };
            buf.set_span(
                x,
                y,
                &Span::styled(crate::glyphs::ballot_x_button(), kill_style),
                3,
            );
            self.kill_button_rects.push((
                TaskEntryId::Agent(subagent_id.to_string()),
                Rect::new(x, y, 3, 1),
            ));
        }
        if let Some(x) = take_right_slot(&mut rx, 3, floor) {
            let is_view_hovered = matches!(
                &self.hovered_view,
                Some(TaskEntryId::Agent(sid)) if sid == subagent_id
            );
            let view_style = if is_view_hovered {
                Style::default().fg(theme.text_primary)
            } else {
                Style::default().fg(theme.gray)
            };
            buf.set_span(
                x,
                y,
                &Span::styled(crate::glyphs::enlarge_button(), view_style),
                3,
            );
            self.view_button_rects.push((
                TaskEntryId::Agent(subagent_id.to_string()),
                Rect::new(x, y, 3, 1),
            ));
        }
        let right_width = right_text.width() as u16;
        if let Some(x) = take_right_slot(&mut rx, right_width, floor) {
            buf.set_span(x, y, &Span::styled(right_text, right_style), right_width);
        }
        if !model_text.is_empty() && let Some(x) = take_right_slot(&mut rx, model_w, floor) {
            let mstyle = Style::default().fg(theme.gray);
            buf.set_span(
                x,
                y,
                &Span::styled(format!("{model_text} "), mstyle),
                model_w,
            );
        }
        if !badge.is_empty() && let Some(x) = take_right_slot(&mut rx, badge_w, floor) {
            let bstyle = Style::default().fg(theme.gray).add_modifier(Modifier::DIM);
            buf.set_span(x, y, &Span::styled(format!("{badge} "), bstyle), badge_w);
        }
        if rx > floor {
            buf.set_span(rx - 1, y, &Span::raw(" "), 1);
        }
        buf.set_span(area.x, y, &Span::styled(icon, icon_style), STATUS_ICON_WIDTH);
    }
    fn render_scheduled_overlay(
        &mut self,
        area: Rect,
        buf: &mut Buffer,
        y: u16,
        task_id: &str,
        linked_subagent: Option<&str>,
        theme: &Theme,
    ) {
        let frames = crate::glyphs::dot_spinner_frames();
        let frame_idx = (self.tick / SPINNER_DIVISOR) as usize % frames.len();
        let icon = frames.get(frame_idx).copied().unwrap_or("");
        let overlay_cols = if linked_subagent.is_some() { 7 } else { 4 };
        let floor = status_icon_end(area);
        clear_overlay_area(buf, area, y, overlay_cols, floor);
        let mut rx = area.right();
        if let Some(x) = take_right_slot(&mut rx, 3, floor) {
            let is_hovered = matches!(
                &self.hovered_kill,
                Some(TaskEntryId::Scheduled(tid)) if tid == task_id
            );
            let kill_style = if is_hovered {
                Style::default().fg(theme.accent_error)
            } else {
                Style::default().fg(theme.gray)
            };
            buf.set_span(
                x,
                y,
                &Span::styled(crate::glyphs::ballot_x_button(), kill_style),
                3,
            );
            self.kill_button_rects.push((
                TaskEntryId::Scheduled(task_id.to_string()),
                Rect::new(x, y, 3, 1),
            ));
        }
        if linked_subagent.is_some() && let Some(x) = take_right_slot(&mut rx, 3, floor) {
            let is_view_hovered = matches!(
                &self.hovered_view,
                Some(TaskEntryId::Scheduled(tid)) if tid == task_id
            );
            let view_style = if is_view_hovered {
                Style::default().fg(theme.text_primary)
            } else {
                Style::default().fg(theme.gray)
            };
            buf.set_span(
                x,
                y,
                &Span::styled(crate::glyphs::enlarge_button(), view_style),
                3,
            );
            self.view_button_rects.push((
                TaskEntryId::Scheduled(task_id.to_string()),
                Rect::new(x, y, 3, 1),
            ));
        }
        if rx > floor {
            buf.set_span(rx - 1, y, &Span::raw(" "), 1);
        }
        buf.set_span(
            area.x,
            y,
            &Span::styled(icon, Style::default().fg(theme.accent_running)),
            STATUS_ICON_WIDTH,
        );
    }
}
#[cfg(test)]
#[path = "tasks_pane_status_tests.rs"]
mod status_tests;
#[cfg(test)]
impl TasksPane {
    pub(crate) fn agent_indent_rows(&self) -> Vec<(String, String)> {
        self.entries
            .iter()
            .filter_map(|entry| {
                let TaskEntry::Agent {
                    child_session_id, ..
                } = entry
                else {
                    return None;
                };
                let indent = entry.prefix().map(|line| {
                    line.spans
                        .iter()
                        .map(|span| span.content.as_ref())
                        .collect::<String>()
                });
                Some((
                    child_session_id.clone(),
                    indent.unwrap_or_default(),
                ))
            })
            .collect()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::{BTreeMap, HashMap};
    use std::sync::Arc;
    use std::time::Instant;
    fn pane_item(pane: &TasksPane, i: usize) -> &TaskEntry {
        let Some(item) = pane.items.get(i) else {
            panic!("items[{i}] missing, have {}", pane.items.len());
        };
        item
    }
    fn pane_entry(pane: &TasksPane, i: usize) -> &TaskEntry {
        let Some(entry) = pane.entries.get(i) else {
            panic!("entries[{i}] missing, have {}", pane.entries.len());
        };
        entry
    }
    fn make_info() -> SubagentInfo {
        let now = Instant::now();
        SubagentInfo {
            subagent_id: Arc::from("sa-1"),
            child_session_id: Arc::from("cs-1"),
            parent_session_id: None,
            description: Arc::from("Find API endpoints"),
            subagent_type: Arc::from("explore"),
            attempt: crate::app::subagent::SubagentAttemptInfo {
                lifecycle: crate::app::subagent::SubagentLifecycleState::running_legacy_for_test(),
                persona: None,
                role: None,
                model: None,
                context_source: None,
                resumed_from: None,
                capability_mode: None,
                workflow_run_id: None,
                context_normalized: false,
                parent_prompt_id: None,
                started_at: now,
                last_progress_at: now,
                status: None,
                error: None,
                duration_ms: None,
                tool_calls: None,
                turns: None,
                turn_count: None,
                tool_call_count: None,
                tokens_used: None,
                context_window_tokens: None,
                context_usage_pct: None,
                tools_used: Vec::new(),
                error_count: None,
                activity_label: None,
                is_background: false,
                pending_kill: false,
                kill_requested_at: None,
                scrollback_entry_id: None,
                terminal_entry_id: None,
            },
            completed_attempt_tokens: 0,
            sealed_attempt_tokens: Default::default(),
            prompt: None,
            child_cwd: None,
            worktree_path: None,
            transcript: Default::default(),
        }
    }
    fn make_bg_task(task_id: &str, command: &str, status: BgTaskStatus) -> BgTaskState {
        BgTaskState {
            task_id: task_id.into(),
            tool_call_id: String::new(),
            command: command.into(),
            description: None,
            cwd: String::new(),
            output_file: String::new(),
            status,
            start_time: SystemTime::now(),
            end_time: None,
            exit_code: None,
            signal: None,
            stdout: String::new(),
            stdout_line_count: 0,
            truncated: false,
            pending_kill: false,
            kill_requested_at: None,
            scrollback_entry_id: None,
            is_monitor: false,
            restored_from_replay: false,
        }
    }
    /// The tasks spinner steps every fourth tick. A closed pane is not on
    /// screen, so it neither redraws nor keeps the frame loop awake.
    #[test]
    fn running_task_row_redraws_on_spinner_frames() {
        let mut pane = TasksPane::new();
        let mut subs = HashMap::new();
        subs.insert("sa-1".into(), make_info());
        pane.sync(&BTreeMap::new(), &subs, &HashMap::new(), &[]);
        assert!(pane.is_visible(), "a new running subagent opens the pane");
        assert!(pane.needs_tick());
        let mut redraws = 0u32;
        let frames = SPINNER_DIVISOR * 3;
        for _ in 0..frames {
            if pane.tick() {
                redraws += 1;
            }
        }
        assert_eq!(redraws, 3, "spinner frames only, not all {frames} ticks");
        assert_eq!(pane.tick_count(), u64::from(frames));
        pane.overlay.hide();
        assert!(!pane.needs_tick(), "a closed pane must not demand wakes");
        assert!(!pane.tick(), "a closed pane must not request a redraw");
    }

    #[test]
    fn line_badge_empty_for_zero() {
        assert_eq!(format_line_count_badge(0, false), "");
        assert_eq!(format_line_count_badge(0, true), "");
    }
    #[test]
    fn line_badge_raw_under_thousand() {
        assert_eq!(format_line_count_badge(1, false), "(1)");
        assert_eq!(format_line_count_badge(42, false), "(42)");
        assert_eq!(format_line_count_badge(999, false), "(999)");
    }
    #[test]
    fn line_badge_decimal_thousands() {
        assert_eq!(format_line_count_badge(1_000, false), "(1.0k)");
        assert_eq!(format_line_count_badge(1_234, false), "(1.2k)");
        assert_eq!(format_line_count_badge(1_999, false), "(1.9k)");
        assert_eq!(format_line_count_badge(9_999, false), "(9.9k)");
    }
    #[test]
    fn line_badge_whole_thousands() {
        assert_eq!(format_line_count_badge(10_000, false), "(10k)");
        assert_eq!(format_line_count_badge(99_999, false), "(99k)");
        assert_eq!(format_line_count_badge(123_456, false), "(123k)");
        assert_eq!(format_line_count_badge(999_999, false), "(999k)");
    }
    #[test]
    fn line_badge_decimal_millions() {
        assert_eq!(format_line_count_badge(1_000_000, false), "(1.0M)");
        assert_eq!(format_line_count_badge(1_234_567, false), "(1.2M)");
        assert_eq!(format_line_count_badge(9_999_999, false), "(9.9M)");
    }
    #[test]
    fn line_badge_whole_millions() {
        assert_eq!(format_line_count_badge(10_000_000, false), "(10M)");
        assert_eq!(format_line_count_badge(123_456_789, false), "(123M)");
        assert_eq!(format_line_count_badge(999_999_999, false), "(999M)");
    }
    #[test]
    fn line_badge_truncated_appends_plus_suffix() {
        assert_eq!(format_line_count_badge(42, true), "(42+)");
        assert_eq!(format_line_count_badge(1_234, true), "(1.2k+)");
        assert_eq!(format_line_count_badge(123_456, true), "(123k+)");
        assert_eq!(format_line_count_badge(1_234_567, true), "(1.2M+)");
        assert_eq!(format_line_count_badge(123_456_789, true), "(123M+)");
    }
    #[test]
    fn bg_task_label_single_line() {
        let task = make_bg_task("t1", "cargo test --release", BgTaskStatus::Running);
        let mut cache = HashMap::new();
        let entry = TaskEntry::from_bg_task(&task, &mut cache);
        let label = match &entry {
            TaskEntry::BgTask { label, .. } => label.as_str(),
            _ => panic!("expected BgTask variant"),
        };
        assert_eq!(label, "cargo test --release");
    }
    #[test]
    fn bg_task_label_multiline_truncated() {
        let task = make_bg_task("t2", "echo hello\necho world", BgTaskStatus::Done);
        let mut cache = HashMap::new();
        let entry = TaskEntry::from_bg_task(&task, &mut cache);
        let label = match &entry {
            TaskEntry::BgTask { label, .. } => label.as_str(),
            _ => panic!("expected BgTask variant"),
        };
        assert!(
            label.ends_with('\u{2026}'),
            "multiline command should be truncated with ellipsis: {label}",
        );
        assert!(
            !label.contains('\n'),
            "label should be single line: {label}",
        );
    }
    #[test]
    fn bg_task_label_prefers_description_over_command() {
        let mut task = make_bg_task("t3", "cargo test --release", BgTaskStatus::Running);
        task.description = Some("Run release tests".into());
        let mut cache = HashMap::new();
        let entry = TaskEntry::from_bg_task(&task, &mut cache);
        let label = match &entry {
            TaskEntry::BgTask { label, .. } => label.as_str(),
            _ => panic!("expected BgTask variant"),
        };
        assert_eq!(label, "Task Run release tests");
    }
    #[test]
    fn bg_task_styled_prefix_uses_secondary_color() {
        let mut task = make_bg_task("t3a", "cargo test --release", BgTaskStatus::Running);
        task.description = Some("Run release tests".into());
        let mut cache = HashMap::new();
        let entry = TaskEntry::from_bg_task(&task, &mut cache);
        let styled = match &entry {
            TaskEntry::BgTask { styled, .. } => styled,
            _ => panic!("expected BgTask variant"),
        };
        let theme = Theme::current();
        assert_eq!(styled.spans.len(), 2);
        let [prefix, desc] = styled.spans.as_slice() else {
            panic!("expected two spans: {:?}", styled.spans);
        };
        assert_eq!(prefix.content.as_ref(), "Task ");
        assert_eq!(prefix.style.fg, Some(theme.text_secondary));
        assert_eq!(desc.content.as_ref(), "Run release tests");
        assert_eq!(desc.style.fg, Some(theme.text_primary));
    }
    #[test]
    fn monitor_task_styled_with_monitor_tag() {
        let mut task = make_bg_task("mon1", "python -u counter.py", BgTaskStatus::Running);
        task.is_monitor = true;
        task.description = Some("incrementing event counter every 3s".into());
        let mut cache = HashMap::new();
        let entry = TaskEntry::from_bg_task(&task, &mut cache);
        let (label, styled) = match &entry {
            TaskEntry::BgTask { label, styled, .. } => (label.as_str(), styled),
            _ => panic!("expected BgTask variant"),
        };
        let theme = Theme::current();
        let tag = "Monitor";
        assert_eq!(label, format!("{tag} incrementing event counter every 3s"));
        assert_eq!(styled.spans.len(), 2);
        let [prefix, desc] = styled.spans.as_slice() else {
            panic!("expected two spans: {:?}", styled.spans);
        };
        assert_eq!(prefix.content.as_ref(), format!("{tag} "));
        assert_eq!(prefix.style.fg, Some(theme.accent_system));
        assert_eq!(desc.content.as_ref(), "incrementing event counter every 3s");
        assert_eq!(desc.style.fg, Some(theme.text_secondary));
    }
    #[test]
    fn bg_task_no_prefix_when_no_description() {
        let task = make_bg_task("t3b", "ls -la", BgTaskStatus::Running);
        let mut cache = HashMap::new();
        let entry = TaskEntry::from_bg_task(&task, &mut cache);
        let (label, styled) = match &entry {
            TaskEntry::BgTask { label, styled, .. } => (label.as_str(), styled),
            _ => panic!("expected BgTask variant"),
        };
        assert_eq!(label, "ls -la");
        let joined: String = styled.spans.iter().map(|s| s.content.as_ref()).collect();
        assert!(
            !joined.starts_with("Task "),
            "no description ⇒ no prefix, got: {joined:?}"
        );
    }
    #[test]
    fn bg_task_label_falls_back_to_command_for_blank_description() {
        let mut task = make_bg_task("t4", "ls -la", BgTaskStatus::Running);
        task.description = Some("   ".into());
        let mut cache = HashMap::new();
        let entry = TaskEntry::from_bg_task(&task, &mut cache);
        let label = match &entry {
            TaskEntry::BgTask { label, .. } => label.as_str(),
            _ => panic!("expected BgTask variant"),
        };
        assert_eq!(label, "ls -la");
    }
    #[test]
    fn bg_task_label_collapses_description_newlines() {
        let mut task = make_bg_task("t5", "ls", BgTaskStatus::Running);
        task.description = Some("First line\nSecond line".into());
        let mut cache = HashMap::new();
        let entry = TaskEntry::from_bg_task(&task, &mut cache);
        let label = match &entry {
            TaskEntry::BgTask { label, .. } => label.as_str(),
            _ => panic!("expected BgTask variant"),
        };
        assert_eq!(label, "Task First line Second line");
        assert!(!label.contains('\n'));
    }
    #[test]
    fn bg_task_stable_id_deterministic() {
        let task = make_bg_task("t1", "ls", BgTaskStatus::Running);
        let mut cache = HashMap::new();
        let e1 = TaskEntry::from_bg_task(&task, &mut cache);
        let e2 = TaskEntry::from_bg_task(&task, &mut cache);
        assert_eq!(e1.stable_id(), e2.stable_id());
    }
    #[test]
    fn bg_task_and_agent_ids_differ() {
        let task = make_bg_task("shared-id", "ls", BgTaskStatus::Running);
        let mut cache = HashMap::new();
        let bg = TaskEntry::from_bg_task(&task, &mut cache);
        let mut info = make_info();
        info.child_session_id = "shared-id".into();
        let agent = TaskEntry::from_subagent(&info);
        assert_ne!(
            bg.stable_id(),
            agent.stable_id(),
            "bg task and agent with same string id should have different stable_ids",
        );
    }
    /// Render `pane` to a fresh buffer of the given size and return the concatenated character content for every row.
    /// Lets tests do a `joined.contains("(N)")`-style assertion without depending on cell styling details.
    fn render_pane_to_strings(
        pane: &mut TasksPane,
        bg_tasks: &std::collections::BTreeMap<String, BgTaskState>,
        width: u16,
        height: u16,
    ) -> Vec<String> {
        let area = Rect::new(0, 0, width, height);
        let mut buf = Buffer::empty(area);
        let layout = crate::appearance::LayoutConfig::default();
        pane.render(
            area,
            &mut buf,
            false,
            &layout,
            bg_tasks,
            &HashMap::new(),
            &HashMap::new(),
        );
        (0..height)
            .map(|y| {
                (0..width)
                    .filter_map(|x| buf.cell((x, y)).map(|c| c.symbol().to_string()))
                    .collect::<String>()
            })
            .collect()
    }
    #[test]
    fn render_shows_line_count_badge_for_bg_task_with_stdout() {
        let mut pane = TasksPane::new();
        pane.overlay.show();
        let mut task = make_bg_task("t1", "ls", BgTaskStatus::Running);
        task.set_stdout((0..42).map(|i| format!("line {i}\n")).collect::<String>());
        assert_eq!(task.stdout.lines().count(), 42);
        assert_eq!(task.stdout_line_count, 42);
        let mut bg_tasks = std::collections::BTreeMap::new();
        bg_tasks.insert("t1".into(), task);
        pane.sync(&bg_tasks, &HashMap::new(), &HashMap::new(), &[]);
        let lines = render_pane_to_strings(&mut pane, &bg_tasks, 80, 16);
        let joined = lines.join("\n");
        assert!(
            joined.contains("(42)"),
            "expected `(42)` badge in rendered buffer, got:\n{joined}",
        );
    }
    /// Resume regression: bg tasks restored from a `session/load` replay are historical context and must not auto-open the overlay.
    /// On cold resumes they die again within the same load; the open/close flash looked like tasks "loading then failing".
    /// A genuinely new live task must still trigger the auto-show edge.
    #[test]
    fn restored_running_tasks_do_not_auto_show() {
        let mut pane = TasksPane::new();
        let mut restored = make_bg_task("t-restored", "tail -f deploy.log", BgTaskStatus::Running);
        restored.restored_from_replay = true;
        let mut bg_tasks = std::collections::BTreeMap::new();
        bg_tasks.insert("t-restored".to_string(), restored);
        pane.sync(&bg_tasks, &HashMap::new(), &HashMap::new(), &[]);
        assert!(
            !pane.is_visible(),
            "replay-restored running tasks must not auto-open the tasks pane"
        );
        bg_tasks.insert(
            "t-live".to_string(),
            make_bg_task("t-live", "cargo build", BgTaskStatus::Running),
        );
        pane.sync(&bg_tasks, &HashMap::new(), &HashMap::new(), &[]);
        assert!(
            pane.is_visible(),
            "a new live running task must still auto-open the tasks pane"
        );
    }
    #[test]
    fn render_shows_plus_suffix_when_truncated() {
        let mut pane = TasksPane::new();
        pane.overlay.show();
        let mut task = make_bg_task("t1", "ls", BgTaskStatus::Running);
        task.set_stdout((0..42).map(|i| format!("line {i}\n")).collect::<String>());
        task.truncated = true;
        let mut bg_tasks = std::collections::BTreeMap::new();
        bg_tasks.insert("t1".into(), task);
        pane.sync(&bg_tasks, &HashMap::new(), &HashMap::new(), &[]);
        let lines = render_pane_to_strings(&mut pane, &bg_tasks, 80, 16);
        let joined = lines.join("\n");
        assert!(
            joined.contains("(42+)"),
            "expected `(42+)` badge in rendered buffer, got:\n{joined}",
        );
    }
    #[test]
    fn stopped_shell_without_an_end_does_not_show_an_invented_duration() {
        let mut pane = TasksPane::new();
        pane.overlay.show();
        pane.show_done = true;
        let mut stopped = make_bg_task("t-dead", "bash -c exit", BgTaskStatus::Failed);
        stopped.start_time = SystemTime::now() - std::time::Duration::from_secs(7200);
        stopped.end_time = None;
        stopped.signal = Some("session_restart".into());
        let running = make_bg_task("t-live", "sleep 30", BgTaskStatus::Running);
        let mut bg_tasks = std::collections::BTreeMap::new();
        bg_tasks.insert("t-dead".into(), stopped);
        bg_tasks.insert("t-live".into(), running);
        pane.sync(&bg_tasks, &HashMap::new(), &HashMap::new(), &[]);
        let lines = render_pane_to_strings(&mut pane, &bg_tasks, 80, 16);
        let dead = lines
            .iter()
            .find(|row| row.contains("bash -c exit"))
            .expect("stopped shell row");
        assert!(
            !dead.contains("2h"),
            "stopped shell invented a duration: {dead}"
        );
        let live = lines
            .iter()
            .find(|row| row.contains("sleep 30"))
            .expect("running shell row");
        assert!(
            live.contains('s'),
            "a running shell still shows its timer: {live}"
        );
    }
    #[test]
    #[serial_test::serial]
    fn narrow_tasks_row_keeps_buttons_and_timer_off_the_status_icon() {
        let _guard = crate::theme::cache::pin_theme();
        crate::theme::cache::set_terminal_native_lock(false);
        let mut pane = TasksPane::new();
        pane.overlay.show();
        let mut bg_tasks = std::collections::BTreeMap::new();
        bg_tasks.insert(
            "t1".into(),
            make_bg_task("t1", "sleep", BgTaskStatus::Running),
        );
        pane.sync(&bg_tasks, &HashMap::new(), &HashMap::new(), &[]);

        let wide = render_pane_to_strings(&mut pane, &bg_tasks, 80, 8);
        let wide_row = wide
            .iter()
            .find(|row| row.contains("sleep"))
            .expect("wide row");
        assert!(
            wide_row.contains('s') && wide_row.contains('['),
            "a wide row still shows the timer and a button, got {wide_row:?}"
        );

        let width = 11u16;
        let height = 8u16;
        let area = Rect::new(0, 0, width, height);
        let mut buf = Buffer::empty(area);
        let layout = crate::appearance::LayoutConfig::default();
        pane.render(
            area,
            &mut buf,
            false,
            &layout,
            &bg_tasks,
            &HashMap::new(),
            &HashMap::new(),
        );
        let content_x = HorizontalLayout::ACCENT + layout.block_pad_left;
        let icon = crate::glyphs::dot_spinner_frames()
            .first()
            .copied()
            .unwrap_or("");
        let row_y = (0..height).find(|y| {
            buf.cell((content_x, *y))
                .map(|cell| cell.symbol() == icon)
                .unwrap_or(false)
        });
        let Some(row_y) = row_y else {
            let rows: Vec<String> = (0..height)
                .map(|y| {
                    (0..width)
                        .filter_map(|x| buf.cell((x, y)).map(|cell| cell.symbol().to_string()))
                        .collect()
                })
                .collect();
            panic!("narrow pane did not paint the status icon: {rows:?}");
        };
        let icon_cell = buf
            .cell((content_x, row_y))
            .map(|cell| cell.symbol().to_string())
            .unwrap_or_default();
        assert_eq!(
            icon_cell, icon,
            "the status icon stays in the first column"
        );
        for x in content_x..content_x + STATUS_ICON_WIDTH {
            let symbol = buf
                .cell((x, row_y))
                .map(|cell| cell.symbol().to_string())
                .unwrap_or_default();
            assert!(
                !symbol.contains('[') && !symbol.chars().any(|ch| ch.is_ascii_digit()),
                "column {x} of the status icon holds chrome {symbol:?}"
            );
        }
        for (_id, rect) in pane
            .kill_button_rects
            .iter()
            .chain(pane.view_button_rects.iter())
        {
            assert!(
                rect.x >= content_x + STATUS_ICON_WIDTH,
                "button {rect:?} covers the status icon at {content_x}"
            );
        }
    }

    /// A filter hides non-matching rows. The status icon, elapsed time, and buttons stay on the row that still shows that task.
    #[test]
    fn filtered_tasks_row_keeps_its_icon_time_and_buttons() {
        let mut pane = TasksPane::new();
        pane.overlay.show();
        let mut bg_tasks = std::collections::BTreeMap::new();
        bg_tasks.insert(
            "hidden".into(),
            make_bg_task("hidden", "echo hidden-alpha", BgTaskStatus::Running),
        );
        bg_tasks.insert(
            "shown".into(),
            make_bg_task("shown", "echo visible-needle", BgTaskStatus::Running),
        );
        pane.sync(&bg_tasks, &HashMap::new(), &HashMap::new(), &[]);
        assert!(
            pane.handle_key(&crate::key!('f').to_key_event()),
            "f opens the tasks filter",
        );
        assert!(pane.handle_paste("visible-needle"));

        let width = 80u16;
        let height = 12u16;
        let area = Rect::new(0, 0, width, height);
        let mut buf = Buffer::empty(area);
        let layout = crate::appearance::LayoutConfig::default();
        pane.render(
            area,
            &mut buf,
            false,
            &layout,
            &bg_tasks,
            &HashMap::new(),
            &HashMap::new(),
        );
        let rows: Vec<String> = (0..height)
            .map(|y| {
                (0..width)
                    .filter_map(|x| buf.cell((x, y)).map(|cell| cell.symbol().to_string()))
                    .collect()
            })
            .collect();
        let joined = rows.join("\n");
        assert!(
            joined.contains("filter:"),
            "the filter bar must be open, got:\n{joined}"
        );
        assert!(
            !joined.contains("hidden-alpha"),
            "the filter must hide the other task, got:\n{joined}"
        );
        let icon = crate::glyphs::dot_spinner_frames()
            .first()
            .copied()
            .unwrap_or("");
        let kill = crate::glyphs::ballot_x_button();
        let view = crate::glyphs::enlarge_button();
        let needle_y = rows.iter().position(|row| row.contains("visible-needle"));
        let Some(needle_y) = needle_y else {
            panic!("filtered pane did not paint the matching task:\n{joined}");
        };
        let needle = &rows[needle_y];
        assert!(
            needle.contains(icon),
            "status icon left the filtered row {needle:?}"
        );
        assert!(
            needle.contains(kill) && needle.contains(view),
            "buttons left the filtered row {needle:?}"
        );
        assert!(
            needle.chars().any(|ch| ch.is_ascii_digit()),
            "elapsed time left the filtered row {needle:?}"
        );
        let icon_rows: Vec<usize> = rows
            .iter()
            .enumerate()
            .filter(|(_, row)| row.contains(icon))
            .map(|(y, _)| y)
            .collect();
        assert_eq!(
            icon_rows,
            vec![needle_y],
            "spinner painted off the matching row:\n{joined}"
        );
        assert_eq!(pane.kill_button_rects.len(), 1, "{:?}", pane.kill_button_rects);
        assert_eq!(pane.view_button_rects.len(), 1, "{:?}", pane.view_button_rects);
        assert_eq!(pane.kill_button_rects[0].1.y, needle_y as u16);
        assert_eq!(pane.view_button_rects[0].1.y, needle_y as u16);
    }

    /// Filter hides earlier rows. j and the selection helpers follow the highlighted row, not that row's visual index in `entries`.
    #[test]
    fn filtered_tasks_keys_follow_the_highlighted_row() {
        let mut pane = TasksPane::new();
        pane.overlay.show();
        let mut older = make_bg_task("older", "echo hidden-alpha", BgTaskStatus::Running);
        older.start_time = std::time::SystemTime::UNIX_EPOCH;
        let mut mid = make_bg_task("mid", "echo needle-mid", BgTaskStatus::Running);
        mid.start_time = std::time::SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(10);
        let mut newest = make_bg_task("newest", "echo needle-new", BgTaskStatus::Running);
        newest.start_time = std::time::SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(20);
        let mut bg_tasks = std::collections::BTreeMap::new();
        bg_tasks.insert("older".into(), older);
        bg_tasks.insert("mid".into(), mid);
        bg_tasks.insert("newest".into(), newest);
        pane.sync(&bg_tasks, &HashMap::new(), &HashMap::new(), &[]);
        assert!(pane.handle_key(&crate::key!('f').to_key_event()));
        assert!(pane.handle_paste("needle"));
        let _ = render_pane_to_strings(&mut pane, &bg_tasks, 80, 12);
        assert!(
            pane.selected_header_group().is_none(),
            "the highlight is a task, not the Tasks header"
        );
        assert_eq!(pane.selected_task_id(), Some("newest"));
        assert!(pane.handle_key(&crate::key!(Enter).to_key_event()));
        assert!(pane.handle_key(&crate::key!('j').to_key_event()));
        assert_eq!(
            pane.selected_task_id(),
            Some("mid"),
            "j moves to the next visible task"
        );
        assert_ne!(pane.selected_task_id(), Some("older"));
    }

    /// Once the list is scrolled, the up arrow occupies the first row. A click selects the task painted on that row.
    #[test]
    fn scrolled_tasks_click_selects_the_row_under_the_pointer() {
        use crossterm::event::MouseButton;
        let mut pane = TasksPane::new();
        pane.overlay.show();
        let mut bg_tasks = std::collections::BTreeMap::new();
        for i in 0..8u64 {
            let mut task = make_bg_task(&format!("t{i}"), &format!("cmd {i}"), BgTaskStatus::Running);
            task.start_time = std::time::SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(i);
            bg_tasks.insert(format!("t{i}"), task);
        }
        pane.sync(&bg_tasks, &HashMap::new(), &HashMap::new(), &[]);
        let width = 40u16;
        let height = 6u16;
        let area = Rect::new(0, 0, width, height);
        let _ = render_pane_to_strings(&mut pane, &bg_tasks, width, height);
        pane.list_state.set_scroll_offset(3);
        let rows = render_pane_to_strings(&mut pane, &bg_tasks, width, height);
        let joined = rows.join("\n");
        assert!(
            joined.contains('\u{25B2}'),
            "a scrolled pane paints the up arrow, got:\n{joined}"
        );
        let click = |pane: &mut TasksPane, y: u16| {
            pane.handle_mouse(MouseEventKind::Down(MouseButton::Left), 4, y, area);
        };
        let row_of = |needle: &str| {
            rows.iter()
                .position(|row| row.contains(needle))
                .unwrap_or_else(|| panic!("{needle} not painted:\n{joined}")) as u16
        };
        click(&mut pane, row_of("cmd 5"));
        assert_eq!(pane.selected_task_id(), Some("t5"), "rows:\n{joined}");
        click(&mut pane, row_of("cmd 4"));
        assert_eq!(pane.selected_task_id(), Some("t4"), "rows:\n{joined}");
        click(&mut pane, row_of("\u{25B2}"));
        assert_eq!(
            pane.selected_task_id(),
            Some("t4"),
            "the up arrow is not a task row:\n{joined}"
        );
    }

    /// Replacing the task list without changing its length must reapply the filter. The bar stays, and a row that no longer matches disappears.
    #[test]
    fn filter_update_keeps_the_bar_and_drops_stale_rows() {
        let mut pane = TasksPane::new();
        pane.overlay.show();
        let mut first = std::collections::BTreeMap::new();
        let mut alpha = make_bg_task("a", "alpha-one", BgTaskStatus::Running);
        alpha.start_time = std::time::SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(2);
        let mut beta = make_bg_task("b", "beta-two", BgTaskStatus::Running);
        beta.start_time = std::time::SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(1);
        first.insert("a".into(), alpha);
        first.insert("b".into(), beta);
        pane.sync(&first, &HashMap::new(), &HashMap::new(), &[]);
        assert!(pane.handle_key(&crate::key!('f').to_key_event()));
        assert!(pane.handle_paste("alpha"));
        let before = render_pane_to_strings(&mut pane, &first, 60, 8);
        let before_joined = before.join("\n");
        assert!(
            before_joined.contains("filter:"),
            "filter bar open:\n{before_joined}"
        );
        assert!(before_joined.contains("alpha-one"), "{before_joined}");
        assert!(
            !before_joined.contains("beta-two"),
            "filter hides beta:\n{before_joined}"
        );

        let mut next = std::collections::BTreeMap::new();
        let mut gamma = make_bg_task("a", "gamma-three", BgTaskStatus::Running);
        gamma.start_time = std::time::SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(2);
        let mut still = make_bg_task("b", "alpha-four", BgTaskStatus::Running);
        still.start_time = std::time::SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(1);
        next.insert("a".into(), gamma);
        next.insert("b".into(), still);
        pane.sync(&next, &HashMap::new(), &HashMap::new(), &[]);
        let after = render_pane_to_strings(&mut pane, &next, 60, 8);
        let joined = after.join("\n");
        assert!(
            joined.contains("filter:"),
            "filter bar stays after the task list changes:\n{joined}"
        );
        assert!(
            joined.contains("alpha-four"),
            "the new match is shown:\n{joined}"
        );
        assert!(
            !joined.contains("gamma-three"),
            "a replaced row that no longer matches stays hidden:\n{joined}"
        );
        assert!(
            !joined.contains("alpha-one"),
            "the old match text is gone:\n{joined}"
        );
    }

    /// The search and filter status row is not a task. Clicking it leaves the highlight where it was.
    #[test]
    fn status_row_click_does_not_select_a_hidden_task() {
        use crossterm::event::MouseButton;
        let mut pane = TasksPane::new();
        pane.overlay.show();
        let mut bg_tasks = std::collections::BTreeMap::new();
        let mut shown = make_bg_task("shown", "echo visible-needle", BgTaskStatus::Running);
        shown.start_time = std::time::SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(2);
        let mut hidden = make_bg_task("hidden", "echo hidden-alpha", BgTaskStatus::Running);
        hidden.start_time = std::time::SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(1);
        bg_tasks.insert("shown".into(), shown);
        bg_tasks.insert("hidden".into(), hidden);
        pane.sync(&bg_tasks, &HashMap::new(), &HashMap::new(), &[]);
        assert!(pane.handle_key(&crate::key!('f').to_key_event()));
        assert!(pane.handle_paste("visible-needle"));
        let width = 60u16;
        let height = 8u16;
        let area = Rect::new(0, 0, width, height);
        let rows = render_pane_to_strings(&mut pane, &bg_tasks, width, height);
        let joined = rows.join("\n");
        let filter_y = rows
            .iter()
            .position(|row| row.contains("filter:"))
            .unwrap_or_else(|| panic!("filter bar missing:\n{joined}")) as u16;
        assert_eq!(pane.selected_task_id(), Some("shown"), "{joined}");
        pane.handle_mouse(
            MouseEventKind::Down(MouseButton::Left),
            4,
            filter_y,
            area,
        );
        assert_eq!(
            pane.selected_task_id(),
            Some("shown"),
            "clicking the filter row must not select the hidden task:\n{joined}"
        );
        assert!(pane.handle_key(&crate::key!(Enter).to_key_event()));
        let accepted = render_pane_to_strings(&mut pane, &bg_tasks, width, height);
        let accepted_joined = accepted.join("\n");
        let status_y = accepted
            .iter()
            .position(|row| row.contains("[filter:"))
            .unwrap_or_else(|| panic!("accepted filter status missing:\n{accepted_joined}"))
            as u16;
        pane.handle_mouse(
            MouseEventKind::Down(MouseButton::Left),
            width.saturating_sub(2),
            status_y,
            area,
        );
        assert_eq!(
            pane.selected_task_id(),
            Some("shown"),
            "clicking the filter status must not select the hidden task:\n{accepted_joined}"
        );

        let mut search_pane = TasksPane::new();
        search_pane.overlay.show();
        let mut many = std::collections::BTreeMap::new();
        for i in 0..8u64 {
            let mut task = make_bg_task(&format!("s{i}"), &format!("cmd {i}"), BgTaskStatus::Running);
            task.start_time = std::time::SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(i);
            many.insert(format!("s{i}"), task);
        }
        search_pane.sync(&many, &HashMap::new(), &HashMap::new(), &[]);
        let _ = render_pane_to_strings(&mut search_pane, &many, width, height);
        search_pane.list_state.set_scroll_offset(3);
        assert!(search_pane.handle_key(&crate::key!('/').to_key_event()));
        let search_rows = render_pane_to_strings(&mut search_pane, &many, width, height);
        let search_joined = search_rows.join("\n");
        let search_y = search_rows
            .iter()
            .position(|row| row.contains("search:"))
            .unwrap_or_else(|| panic!("search bar missing:\n{search_joined}")) as u16;
        let before = search_pane.selected_task_id().map(str::to_string);
        search_pane.handle_mouse(
            MouseEventKind::Down(MouseButton::Left),
            4,
            search_y,
            area,
        );
        assert_eq!(
            search_pane.selected_task_id().map(str::to_string),
            before,
            "clicking the search row must not move onto a scrolled-off task:\n{search_joined}"
        );
    }

    #[test]
    fn render_hides_badge_when_stdout_empty() {
        let mut pane = TasksPane::new();
        pane.overlay.show();
        let task = make_bg_task("t1", "ls", BgTaskStatus::Running);
        assert!(task.stdout.is_empty());
        let mut bg_tasks = std::collections::BTreeMap::new();
        bg_tasks.insert("t1".into(), task);
        pane.sync(&bg_tasks, &HashMap::new(), &HashMap::new(), &[]);
        let lines = render_pane_to_strings(&mut pane, &bg_tasks, 80, 16);
        let joined = lines.join("\n");
        assert!(
            !joined.contains("()"),
            "should not render empty `()` badge, got:\n{joined}",
        );
    }
    #[test]
    fn search_bar_not_overwritten_by_task_overlay() {
        let mut pane = TasksPane::new();
        pane.overlay.show();
        let mut bg_tasks = std::collections::BTreeMap::new();
        for i in 0..3 {
            bg_tasks.insert(
                format!("t{i}"),
                make_bg_task(
                    &format!("t{i}"),
                    &format!("sleep {i}"),
                    BgTaskStatus::Running,
                ),
            );
        }
        pane.sync(&bg_tasks, &HashMap::new(), &HashMap::new(), &[]);
        assert!(pane.handle_key(&crate::key!('/').to_key_event()));
        assert!(
            pane.list_state.input_mode().is_some(),
            "`/` should open the search input bar",
        );
        let lines = render_pane_to_strings(&mut pane, &bg_tasks, 60, 4);
        let joined = lines.join("\n");
        assert!(
            joined.contains("search:"),
            "search bar prompt must render intact (not clobbered by the task \
             overlay spinner), got:\n{joined}",
        );
        let bar_row = lines
            .iter()
            .find(|l| l.contains("search:"))
            .expect("a rendered row containing the search bar");
        assert!(
            bar_row.trim_start().starts_with("search:"),
            "search bar row should begin with the prompt, not an overlay \
             glyph: {bar_row:?}",
        );
    }
    #[test]
    fn search_bar_adds_a_line_keeping_last_entry_visible() {
        let mut pane = TasksPane::new();
        pane.overlay.show();
        let mut bg_tasks = std::collections::BTreeMap::new();
        for i in 0..3 {
            bg_tasks.insert(
                format!("t{i}"),
                make_bg_task(
                    &format!("t{i}"),
                    &format!("sleep {i}"),
                    BgTaskStatus::Running,
                ),
            );
        }
        pane.sync(&bg_tasks, &HashMap::new(), &HashMap::new(), &[]);
        let view_height = 40u16;
        let h_before = pane.desired_height(view_height);
        assert!(pane.handle_key(&crate::key!('/').to_key_event()));
        let h_after = pane.desired_height(view_height);
        assert_eq!(
            h_after,
            h_before + 1,
            "opening search should add exactly one row for the bar",
        );
        let lines = render_pane_to_strings(&mut pane, &bg_tasks, 60, h_after);
        let joined = lines.join("\n");
        assert!(joined.contains("sleep 0"), "first task visible:\n{joined}");
        assert!(joined.contains("sleep 1"), "second task visible:\n{joined}");
        assert!(
            joined.contains("sleep 2"),
            "last task must remain visible after opening search:\n{joined}",
        );
        assert!(joined.contains("search:"), "search bar visible:\n{joined}");
    }
    #[test]
    fn render_loop_row_truncates_before_kill_button() {
        let mut pane = TasksPane::new();
        pane.overlay.show();
        let mut scheduled = HashMap::new();
        scheduled.insert(
            "l1".into(),
            make_scheduled_info(
                "l1",
                "every 1m",
                "do a very long thing that definitely overflows the row width several times",
                None,
            ),
        );
        pane.sync(&BTreeMap::new(), &HashMap::new(), &scheduled, &[]);
        let area = Rect::new(0, 0, 40, 10);
        let mut buf = Buffer::empty(area);
        let layout = crate::appearance::LayoutConfig::default();
        pane.render(
            area,
            &mut buf,
            false,
            &layout,
            &BTreeMap::new(),
            &HashMap::new(),
            &scheduled,
        );
        let mut found = false;
        for y in 0..area.height {
            let row: Vec<String> = (0..area.width)
                .map(|x| {
                    buf.cell((x, y))
                        .map(|c| c.symbol().to_string())
                        .unwrap_or_default()
                })
                .collect();
            if let Some(x) = row.iter().position(|s| s == "\u{2717}") {
                found = true;
                let Some(tail) = row.get(x + 2..) else {
                    panic!("cells after kill glyph missing: {row:?}");
                };
                for cell in tail {
                    assert!(
                        cell.trim().is_empty(),
                        "non-blank cell after `[✗]` on loop row: {row:?}",
                    );
                }
            }
        }
        assert!(found, "expected a `✗` kill button on the loop row");
    }
    #[test]
    fn render_shows_centered_down_arrow_when_overflowing() {
        let mut pane = TasksPane::new();
        pane.overlay.show();
        let mut bg_tasks = std::collections::BTreeMap::new();
        for i in 0..20 {
            bg_tasks.insert(
                format!("t{i}"),
                make_bg_task(&format!("t{i}"), &format!("cmd {i}"), BgTaskStatus::Running),
            );
        }
        pane.sync(&bg_tasks, &HashMap::new(), &HashMap::new(), &[]);
        let lines = render_pane_to_strings(&mut pane, &bg_tasks, 40, 6);
        let joined = lines.join("\n");
        assert!(
            joined.contains('\u{25BC}'),
            "expected centered ▼ when the list overflows, got:\n{joined}"
        );
    }
    #[test]
    fn render_hides_down_arrow_at_bottom() {
        let mut pane = TasksPane::new();
        pane.overlay.show();
        let mut bg_tasks = std::collections::BTreeMap::new();
        for i in 0..20 {
            bg_tasks.insert(
                format!("t{i}"),
                make_bg_task(&format!("t{i}"), &format!("cmd {i}"), BgTaskStatus::Running),
            );
        }
        pane.sync(&bg_tasks, &HashMap::new(), &HashMap::new(), &[]);
        let _ = render_pane_to_strings(&mut pane, &bg_tasks, 40, 6);
        pane.list_state.set_scroll_offset(1000);
        let lines = render_pane_to_strings(&mut pane, &bg_tasks, 40, 6);
        let joined = lines.join("\n");
        assert!(
            joined.contains('\u{25B2}'),
            "expected ▲ when scrolled down, got:\n{joined}"
        );
        assert!(
            !joined.contains('\u{25BC}'),
            "▼ must hide at the bottom of the list, got:\n{joined}"
        );
    }
    #[test]
    fn sync_sorts_running_before_done() {
        let mut pane = TasksPane::new();
        pane.show_done = true;
        let mut bg_tasks = std::collections::BTreeMap::new();
        bg_tasks.insert(
            "done".into(),
            make_bg_task("done", "echo done", BgTaskStatus::Done),
        );
        bg_tasks.insert(
            "running".into(),
            make_bg_task("running", "sleep 99", BgTaskStatus::Running),
        );
        pane.sync(&bg_tasks, &HashMap::new(), &HashMap::new(), &[]);
        assert!(pane.items.len() >= 2);
        assert!(
            pane_item(&pane, 0).is_running(),
            "first entry should be running",
        );
        assert!(
            !pane_item(&pane, 1).is_running(),
            "second entry should be done",
        );
    }
    #[test]
    fn sync_groups_agents_before_bg_tasks() {
        let mut pane = TasksPane::new();
        pane.show_done = true;
        let mut bg_tasks = std::collections::BTreeMap::new();
        bg_tasks.insert("t1".into(), make_bg_task("t1", "ls", BgTaskStatus::Done));
        let mut subagents = HashMap::new();
        let mut info = make_info();
        info.set_finished_for_test(true);
        info.attempt.status = Some("completed".into());
        subagents.insert("cs-1".into(), info);
        pane.sync(&bg_tasks, &subagents, &HashMap::new(), &[]);
        assert_eq!(pane.items.len(), 2);
        assert!(
            matches!(pane_item(&pane, 0), TaskEntry::Agent { .. }),
            "agents should sort before bg tasks",
        );
        assert!(
            matches!(pane_item(&pane, 1), TaskEntry::BgTask { .. }),
            "bg tasks should sort after agents",
        );
    }
    #[test]
    fn sync_groups_monitors_as_their_own_block() {
        let mut pane = TasksPane::new();
        pane.show_done = true;
        let mut bg_tasks = std::collections::BTreeMap::new();
        bg_tasks.insert("t1".into(), make_bg_task("t1", "ls", BgTaskStatus::Running));
        let mut mon = make_bg_task("m1", "tail -f log", BgTaskStatus::Running);
        mon.is_monitor = true;
        bg_tasks.insert("m1".into(), mon);
        let mut subagents = HashMap::new();
        subagents.insert("cs-1".into(), make_info());
        pane.sync(&bg_tasks, &subagents, &HashMap::new(), &[]);
        assert_eq!(pane.items.len(), 3);
        assert!(
            matches!(pane_item(&pane, 0), TaskEntry::Agent { .. }),
            "subagent first",
        );
        assert!(
            matches!(
                pane_item(&pane, 1),
                TaskEntry::BgTask {
                    is_monitor: false,
                    ..
                }
            ),
            "one-shot task second",
        );
        assert!(
            matches!(
                pane_item(&pane, 2),
                TaskEntry::BgTask {
                    is_monitor: true,
                    ..
                }
            ),
            "monitor in its own group, after one-shot tasks",
        );
    }
    #[test]
    fn monitors_and_loops_share_one_watchers_section() {
        let mut pane = TasksPane::new();
        pane.show_done = true;
        let mut bg_tasks = std::collections::BTreeMap::new();
        let mut mon = make_bg_task("m1", "tail -f log", BgTaskStatus::Running);
        mon.is_monitor = true;
        bg_tasks.insert("m1".into(), mon);
        let mut scheduled = HashMap::new();
        scheduled.insert(
            "l1".into(),
            make_scheduled_info("l1", "every 1m", "do x", None),
        );
        pane.sync(&bg_tasks, &HashMap::new(), &scheduled, &[]);
        assert_eq!(pane.items.len(), 2);
        assert!(matches!(
            pane_item(&pane, 0),
            TaskEntry::BgTask {
                is_monitor: true,
                ..
            }
        ));
        assert!(matches!(pane_item(&pane, 1), TaskEntry::Scheduled { .. }));
        assert_eq!(pane.entries.len(), 3);
        let header_text: String = match pane_entry(&pane, 0) {
            TaskEntry::Header {
                group: GroupKind::Watchers,
                styled,
            } => styled.spans.iter().map(|s| s.content.as_ref()).collect(),
            _ => panic!("expected Watchers header first"),
        };
        assert!(header_text.contains("Watchers"), "got: {header_text}");
        assert!(header_text.contains('2'), "combined count: {header_text}");
        assert!(matches!(
            pane_entry(&pane, 1),
            TaskEntry::BgTask {
                is_monitor: true,
                ..
            }
        ));
        assert!(matches!(pane_entry(&pane, 2), TaskEntry::Scheduled { .. }));
    }
    #[test]
    fn sync_hides_done_by_default() {
        let mut pane = TasksPane::new();
        let mut bg_tasks = std::collections::BTreeMap::new();
        bg_tasks.insert(
            "done".into(),
            make_bg_task("done", "echo done", BgTaskStatus::Done),
        );
        bg_tasks.insert(
            "running".into(),
            make_bg_task("running", "sleep 99", BgTaskStatus::Running),
        );
        pane.sync(&bg_tasks, &HashMap::new(), &HashMap::new(), &[]);
        assert_eq!(pane.items.len(), 1, "only running tasks shown by default");
        assert!(pane_item(&pane, 0).is_running());
    }
    #[test]
    fn sync_inserts_group_headers_with_counts() {
        let mut pane = TasksPane::new();
        let mut bg_tasks = std::collections::BTreeMap::new();
        bg_tasks.insert("t1".into(), make_bg_task("t1", "ls", BgTaskStatus::Running));
        let mut subagents = HashMap::new();
        subagents.insert("cs-1".into(), make_info());
        pane.sync(&bg_tasks, &subagents, &HashMap::new(), &[]);
        assert_eq!(pane.entries.len(), 4);
        assert!(matches!(
            pane_entry(&pane, 0),
            TaskEntry::Header {
                group: GroupKind::Subagents,
                ..
            }
        ));
        assert!(matches!(pane_entry(&pane, 1), TaskEntry::Agent { .. }));
        assert!(matches!(
            pane_entry(&pane, 2),
            TaskEntry::Header {
                group: GroupKind::Tasks,
                ..
            }
        ));
        assert!(matches!(pane_entry(&pane, 3), TaskEntry::BgTask { .. }));
        let header_text: String = match pane_entry(&pane, 0) {
            TaskEntry::Header { styled, .. } => {
                styled.spans.iter().map(|s| s.content.as_ref()).collect()
            }
            _ => unreachable!(),
        };
        assert!(header_text.contains("Subagents"), "got: {header_text}");
        assert!(header_text.contains('1'), "count in header: {header_text}");
        assert!(
            header_text.starts_with(crate::glyphs::disclosure_open()),
            "expanded group uses the disclosure glyph: {header_text}"
        );
    }
    #[test]
    fn toggle_group_hides_and_shows_items() {
        let mut pane = TasksPane::new();
        let mut subagents = HashMap::new();
        subagents.insert("cs-1".into(), make_info());
        pane.sync(
            &std::collections::BTreeMap::new(),
            &subagents,
            &HashMap::new(),
            &[],
        );
        assert_eq!(pane.entries.len(), 2);
        assert!(matches!(pane_entry(&pane, 1), TaskEntry::Agent { .. }));
        pane.toggle_group(GroupKind::Subagents);
        assert_eq!(pane.entries.len(), 1);
        let collapsed_header: String = match pane_entry(&pane, 0) {
            TaskEntry::Header { styled, .. } => {
                styled.spans.iter().map(|s| s.content.as_ref()).collect()
            }
            _ => unreachable!(),
        };
        assert!(
            collapsed_header.starts_with(crate::glyphs::disclosure_closed()),
            "collapsed group uses the disclosure glyph: {collapsed_header}"
        );
        assert!(matches!(
            pane_entry(&pane, 0),
            TaskEntry::Header {
                group: GroupKind::Subagents,
                ..
            }
        ));
        pane.toggle_group(GroupKind::Subagents);
        assert_eq!(pane.entries.len(), 2);
        assert!(matches!(pane_entry(&pane, 1), TaskEntry::Agent { .. }));
    }
    #[test]
    fn arrow_keys_expand_and_collapse_group() {
        let mut pane = TasksPane::new();
        let mut subagents = HashMap::new();
        subagents.insert("cs-1".into(), make_info());
        pane.sync(
            &std::collections::BTreeMap::new(),
            &subagents,
            &HashMap::new(),
            &[],
        );
        assert_eq!(pane.entries.len(), 2);
        assert!(pane.set_group_collapsed(GroupKind::Subagents, true));
        assert_eq!(pane.entries.len(), 1);
        assert!(!pane.set_group_collapsed(GroupKind::Subagents, true));
        assert_eq!(pane.entries.len(), 1);
        assert!(pane.set_group_collapsed(GroupKind::Subagents, false));
        assert_eq!(pane.entries.len(), 2);
        assert!(matches!(pane_entry(&pane, 1), TaskEntry::Agent { .. }));
        assert!(!pane.set_group_collapsed(GroupKind::Subagents, false));
        assert_eq!(pane.entries.len(), 2);
    }
    #[test]
    fn emptied_group_forgets_collapse_state() {
        let mut pane = TasksPane::new();
        let mut subagents = HashMap::new();
        subagents.insert("cs-1".into(), make_info());
        pane.sync(
            &std::collections::BTreeMap::new(),
            &subagents,
            &HashMap::new(),
            &[],
        );
        pane.toggle_group(GroupKind::Subagents);
        assert!(pane.collapsed_groups.contains(&GroupKind::Subagents));
        pane.sync(
            &std::collections::BTreeMap::new(),
            &HashMap::new(),
            &HashMap::new(),
            &[],
        );
        assert!(!pane.collapsed_groups.contains(&GroupKind::Subagents));
        let mut next = make_info();
        next.child_session_id = "cs-2".into();
        next.subagent_id = "sa-2".into();
        let mut subagents2 = HashMap::new();
        subagents2.insert("cs-2".into(), next);
        pane.sync(
            &std::collections::BTreeMap::new(),
            &subagents2,
            &HashMap::new(),
            &[],
        );
        assert_eq!(pane.entries.len(), 2);
        assert!(matches!(pane_entry(&pane, 1), TaskEntry::Agent { .. }));
    }
    #[test]
    fn nameless_explore_and_plan_type_labels_are_subagent() {
        let mut pane = TasksPane::new();
        let mut subagents = HashMap::new();
        let mut plan = make_info();
        plan.child_session_id = "cs-plan".into();
        plan.subagent_type = "plan".into();
        let mut explore = make_info();
        explore.child_session_id = "cs-explore".into();
        explore.subagent_type = "explore".into();
        subagents.insert("cs-plan".into(), plan);
        subagents.insert("cs-explore".into(), explore);
        pane.sync(
            &std::collections::BTreeMap::new(),
            &subagents,
            &HashMap::new(),
            &[],
        );
        let types: Vec<&str> = pane
            .items
            .iter()
            .map(|e| match e {
                TaskEntry::Agent { type_label, .. } => type_label.as_str(),
                _ => panic!("expected Agent"),
            })
            .collect();
        assert_eq!(types, vec!["Subagent", "Subagent"]);
    }
    #[test]
    fn display_label_sort_orders_reviewer_before_subagent() {
        let mut pane = TasksPane::new();
        let mut subagents = HashMap::new();
        let mut reviewer = make_info();
        reviewer.child_session_id = "cs-reviewer".into();
        reviewer.subagent_id = "sa-reviewer".into();
        reviewer.attempt.persona = Some("reviewer".into());
        let mut nameless = make_info();
        nameless.child_session_id = "cs-nameless".into();
        nameless.subagent_id = "sa-nameless".into();
        nameless.attempt.started_at += std::time::Duration::from_secs(1);
        subagents.insert("cs-nameless".into(), nameless);
        subagents.insert("cs-reviewer".into(), reviewer);
        pane.sync(
            &std::collections::BTreeMap::new(),
            &subagents,
            &HashMap::new(),
            &[],
        );
        let types: Vec<&str> = pane
            .items
            .iter()
            .map(|e| match e {
                TaskEntry::Agent { type_label, .. } => type_label.as_str(),
                _ => panic!("expected Agent"),
            })
            .collect();
        assert_eq!(vec!["Reviewer", "Subagent"], types);
    }
    #[test]
    fn entry_label_includes_type_badge() {
        let info = make_info();
        let entry = TaskEntry::from_subagent(&info);
        let label = match &entry {
            TaskEntry::Agent { label, .. } => label.as_str(),
            _ => panic!("expected Agent variant"),
        };
        assert!(
            label.starts_with("Subagent "),
            "label should start with capitalized display label: {label}",
        );
    }
    #[test]
    fn entry_label_includes_meta() {
        let mut info = make_info();
        info.attempt.persona = Some("researcher".into());
        info.attempt.model = Some("grok-3".into());
        let entry = TaskEntry::from_subagent(&info);
        let label = match &entry {
            TaskEntry::Agent { label, .. } => label.as_str(),
            _ => panic!("expected Agent variant"),
        };
        assert!(
            label.contains("Researcher"),
            "label should contain capitalized persona: {label}",
        );
        assert!(
            label.contains("grok-3"),
            "label should contain model: {label}",
        );
    }
    #[test]
    fn entry_label_no_meta_when_empty() {
        let info = make_info();
        let entry = TaskEntry::from_subagent(&info);
        let label = match &entry {
            TaskEntry::Agent { label, .. } => label.as_str(),
            _ => panic!("expected Agent variant"),
        };
        assert_eq!(label, "Subagent Find API endpoints");
    }
    /// A second frame with a shorter activity must not keep the previous activity's letters.
    /// The pane is painted into the same buffer the terminal reuses between frames.
    #[test]
    fn changing_subagent_activity_does_not_leave_the_previous_text() {
        let mut pane = TasksPane::new();
        let mut info = make_info();
        info.attempt.activity_label =
            Some("Running: cargo build --release --all-targets".into());
        let mut subs = HashMap::new();
        subs.insert(info.child_session_id.to_string(), info);
        pane.sync(&BTreeMap::new(), &subs, &HashMap::new(), &[]);

        let area = Rect::new(0, 0, 80, 8);
        let mut buf = Buffer::empty(area);
        let layout = crate::appearance::LayoutConfig::default();
        let paint = |pane: &mut TasksPane, subs: &HashMap<String, SubagentInfo>, buf: &mut Buffer| {
            pane.render(
                area,
                buf,
                false,
                &layout,
                &BTreeMap::new(),
                subs,
                &HashMap::new(),
            );
        };
        paint(&mut pane, &subs, &mut buf);

        let child_id = subs.keys().next().unwrap().clone();
        subs.get_mut(&child_id).unwrap().attempt.activity_label = Some("Thinking".into());
        pane.sync(&BTreeMap::new(), &subs, &HashMap::new(), &[]);
        paint(&mut pane, &subs, &mut buf);

        let text: String = (0..area.height)
            .map(|y| {
                (0..area.width)
                    .filter_map(|x| buf.cell((x, y)).map(|cell| cell.symbol().to_string()))
                    .collect::<String>()
            })
            .collect::<Vec<_>>()
            .join("\n");
        assert!(
            text.contains("Thinking"),
            "the current activity must be on the row:\n{text}"
        );
        assert!(
            !text.contains("cargo"),
            "the previous activity is still on the row:\n{text}"
        );
    }
    #[test]
    fn subagent_activity_suffix_renders_while_running_only() {
        let mut info = make_info();
        info.attempt.activity_label = Some("Running: cargo build".into());
        let entry = TaskEntry::from_subagent(&info);
        let (label, styled) = match &entry {
            TaskEntry::Agent { label, styled, .. } => (label, styled),
            _ => panic!("expected Agent variant"),
        };
        let suffix = styled.spans.last().unwrap();
        assert_eq!(suffix.content.as_ref(), " \u{00b7} Running: cargo build");
        assert_eq!(suffix.style.fg, Some(Theme::current().gray));
        assert!(
            !label.contains("cargo build"),
            "activity must stay out of the searchable label: {label}"
        );
        info.set_finished_for_test(true);
        let entry = TaskEntry::from_subagent(&info);
        let styled = match &entry {
            TaskEntry::Agent { styled, .. } => styled,
            _ => panic!("expected Agent variant"),
        };
        assert!(
            styled
                .spans
                .iter()
                .all(|s| !s.content.contains("cargo build")),
            "no activity suffix on finished rows: {styled:?}"
        );
    }
    #[test]
    fn subagent_activity_suffix_caps_description() {
        let long_desc = "d".repeat(60);
        let mut info = make_info();
        info.description = Arc::from(long_desc.as_str());
        info.attempt.activity_label = Some("Thinking".into());
        let entry = TaskEntry::from_subagent(&info);
        let (label, styled) = match &entry {
            TaskEntry::Agent { label, styled, .. } => (label, styled),
            _ => panic!("expected Agent variant"),
        };
        let Some(desc) = styled.spans.get(1).map(|s| s.content.as_ref()) else {
            panic!("expected description span: {:?}", styled.spans);
        };
        assert!(
            desc.ends_with('\u{2026}') && desc.chars().count() <= 40,
            "description must be capped when an activity suffix renders: {desc}"
        );
        assert!(
            label.contains(&long_desc),
            "the searchable label keeps the full description: {label}"
        );
        info.attempt.activity_label = None;
        let entry = TaskEntry::from_subagent(&info);
        let styled = match &entry {
            TaskEntry::Agent { styled, .. } => styled,
            _ => panic!("expected Agent variant"),
        };
        assert_eq!(
            styled.spans.get(1).map(|s| s.content.as_ref()),
            Some(long_desc.as_str())
        );
    }
    fn make_scheduled_info(
        id: &str,
        schedule: &str,
        prompt: &str,
        next: Option<&str>,
    ) -> ScheduledTaskInfo {
        ScheduledTaskInfo {
            task_id: id.to_string(),
            prompt: prompt.to_string(),
            human_schedule: schedule.to_string(),
            created_at: std::time::Instant::now(),
            next_fire_at: next.map(|s| s.to_string()),
            tag: "loop".into(),
            last_subagent_id: None,
        }
    }
    #[test]
    fn scheduled_label_shows_next_in_countdown() {
        let mut pane = TasksPane::new();
        let mut scheduled = HashMap::new();
        let next = (chrono::Utc::now() + chrono::Duration::seconds(125)).to_rfc3339();
        scheduled.insert(
            "t1".into(),
            make_scheduled_info("t1", "every 1m", "do x", Some(&next)),
        );
        pane.sync(&BTreeMap::new(), &HashMap::new(), &scheduled, &[]);
        let label = match pane_item(&pane, 0) {
            TaskEntry::Scheduled { label, .. } => label,
            _ => panic!("expected Scheduled"),
        };
        assert!(
            label.contains("next in 2m"),
            "expected countdown in label: {label}"
        );
    }
    /// A fire runs in a detached subagent, so the row reads (running) while that
    /// subagent is alive — there is no in-session cron turn to match against.
    #[test]
    fn scheduled_label_shows_running_while_its_subagent_runs() {
        let mut pane = TasksPane::new();
        let mut scheduled = HashMap::new();
        let mut info = make_scheduled_info("cron1", "every 5m", "loop", None);
        info.last_subagent_id = Some("sa-1".to_string());
        scheduled.insert("cron1".into(), info);
        let mut subagents = HashMap::new();
        subagents.insert("sa-1".to_string(), make_info());
        pane.sync(
            &std::collections::BTreeMap::new(),
            &subagents,
            &scheduled,
            &[],
        );
        let label = pane
            .items
            .iter()
            .find_map(|item| match item {
                TaskEntry::Scheduled { label, .. } => Some(label),
                _ => None,
            })
            .expect("scheduled row");
        assert!(
            label.contains("(running)"),
            "expected (running) while the fire's subagent runs: {label}"
        );
    }
    #[test]
    fn scheduled_provisional_shows_starting() {
        let mut pane = TasksPane::new();
        let mut scheduled = HashMap::new();
        scheduled.insert(
            "provisional-abc".into(),
            make_scheduled_info("provisional-abc", "every 10s", "soon", None),
        );
        pane.sync(&BTreeMap::new(), &HashMap::new(), &scheduled, &[]);
        let label = match pane_item(&pane, 0) {
            TaskEntry::Scheduled { label, .. } => label,
            _ => panic!("expected Scheduled"),
        };
        assert!(
            label.contains("(starting)"),
            "expected (starting) for provisional: {label}"
        );
    }
    #[test]
    fn scheduled_past_shows_due_now() {
        let mut pane = TasksPane::new();
        let mut scheduled = HashMap::new();
        let past = (chrono::Utc::now() - chrono::Duration::seconds(10)).to_rfc3339();
        scheduled.insert(
            "due".into(),
            make_scheduled_info("due", "every 1h", "past", Some(&past)),
        );
        pane.sync(&BTreeMap::new(), &HashMap::new(), &scheduled, &[]);
        let label = match pane_item(&pane, 0) {
            TaskEntry::Scheduled { label, .. } => label,
            _ => panic!("expected Scheduled"),
        };
        assert!(
            label.contains("due now"),
            "expected due now for past: {label}"
        );
    }
    #[test]
    fn scheduled_unicode_prompt_safe_no_panic() {
        let mut pane = TasksPane::new();
        let mut scheduled = HashMap::new();
        let unicode_prompt = "测试emoji🚀".repeat(20);
        scheduled.insert(
            "uni".into(),
            make_scheduled_info("uni", "every 1s", &unicode_prompt, None),
        );
        pane.sync(&BTreeMap::new(), &HashMap::new(), &scheduled, &[]);
        let entry = pane_item(&pane, 0);
        let label = match entry {
            TaskEntry::Scheduled { label, .. } => label,
            _ => panic!("expected Scheduled"),
        };
        assert!(label.contains("Loop"), "tag rendered in label");
        let preview = scheduled_prompt_preview(&unicode_prompt);
        assert!(preview.ends_with('…'), "{preview}");
        assert!(crate::util::display_columns(&preview) <= SCHEDULED_PROMPT_PREVIEW_WIDTH);
        assert!(!label.contains(&unicode_prompt), "{label}");
        assert!(label.contains('…'), "{label}");
    }
    #[test]
    fn scheduled_bad_next_fire_at_falls_back_to_approx() {
        let mut pane = TasksPane::new();
        let mut scheduled = HashMap::new();
        scheduled.insert(
            "bad".into(),
            make_scheduled_info("bad", "every 30s", "fallback", Some("not-a-date")),
        );
        pane.sync(&BTreeMap::new(), &HashMap::new(), &scheduled, &[]);
        let label = match pane_item(&pane, 0) {
            TaskEntry::Scheduled { label, .. } => label,
            _ => panic!("expected Scheduled"),
        };
        assert!(
            label.contains("next in") || label.contains("due now"),
            "bad rfc should fallback to approx countdown: {label}"
        );
        assert!(
            !label.contains("~soon"),
            "should not ~soon on rfc parse fail fallback: {label}"
        );
    }
    #[test]
    fn scheduled_unknown_schedule_no_suffix() {
        let mut pane = TasksPane::new();
        let mut scheduled = HashMap::new();
        scheduled.insert(
            "unk".into(),
            make_scheduled_info("unk", "unknown schedule", "x", None),
        );
        pane.sync(&BTreeMap::new(), &HashMap::new(), &scheduled, &[]);
        let label = match pane_item(&pane, 0) {
            TaskEntry::Scheduled { label, .. } => label,
            _ => panic!("expected Scheduled"),
        };
        assert!(
            !label.contains("(next") && !label.contains("(running") && !label.contains("(queued"),
            "unknown schedule should have no status suffix: {label}"
        );
    }
    fn make_workflow_run(name: &str, status: &str) -> crate::views::workflows::WorkflowRunSnapshot {
        crate::views::workflows::WorkflowRunSnapshot {
            run_id: format!("wf_{name}"),
            name: name.to_string(),
            objective: "obj".to_string(),
            status: status.to_string(),
            management_available: true,
            builtin: false,
            phases: Vec::new(),
            current_phase: Some("Scan".to_string()),
            agents: Vec::new(),
            agent_budget: None,
            agents_used: 0,
            agents_reserved: 0,
            agents_remaining: None,
            agent_usage_incomplete: false,
            active_agents: 0,
            elapsed_ms: 5_000,
            received_at: Instant::now(),
            pause_message: None,
            result_summary: None,
        }
    }
    #[test]
    fn workflows_section_lists_runs() {
        let mut pane = TasksPane::new();
        let runs = vec![
            make_workflow_run("pii-purge", "active"),
            make_workflow_run("old-scan", "complete"),
        ];
        pane.sync(&BTreeMap::new(), &HashMap::new(), &HashMap::new(), &runs);
        let labels: Vec<&str> = pane.entries.iter().map(|e| e.search_text()).collect();
        assert!(
            labels.contains(&"Workflows"),
            "missing Workflows header: {labels:?}"
        );
        assert!(labels.iter().any(|l| l.contains("pii-purge")), "{labels:?}");
        assert!(
            !labels.iter().any(|l| l.contains("old-scan")),
            "settled run hidden while show_done is off: {labels:?}"
        );
        let row = labels
            .iter()
            .find(|l| l.contains("pii-purge"))
            .unwrap()
            .to_string();
        assert!(row.starts_with("Workflow "), "{row}");
        assert!(row.contains("Scan"), "live phase suffix missing: {row}");
    }
    #[test]
    fn workflow_children_are_excluded_and_run_counts_once() {
        let mut pane = TasksPane::new();
        let mut child = make_info();
        child.attempt.workflow_run_id = Some(Arc::from("wf_deep-research"));
        let mut subagents = HashMap::new();
        subagents.insert("cs-1".to_string(), child);
        let runs = vec![make_workflow_run("deep-research", "active")];
        pane.sync(&BTreeMap::new(), &subagents, &HashMap::new(), &runs);
        assert!(
            pane.items
                .iter()
                .all(|e| !matches!(e, TaskEntry::Agent { .. }))
        );
        assert_eq!(
            pane.status_counts(&BTreeMap::new(), &subagents, &HashMap::new(), &runs),
            TaskStatusCounts {
                running: 1,
                paused_workflows: 0,
            }
        );
    }
    #[test]
    fn workflow_suffix_counts_only_running_roster_rows() {
        let mut run = make_workflow_run("deep-research", "active");
        run.agents = vec![
            crate::views::workflows::WorkflowAgentRowView {
                agent_id: "a1".into(),
                label: "one".into(),
                phase: None,
                model: None,
                state: "running".into(),
                tokens_used: 0,
                duration_ms: 0,
            },
            crate::views::workflows::WorkflowAgentRowView {
                agent_id: "a2".into(),
                label: "two".into(),
                phase: None,
                model: None,
                state: "done".into(),
                tokens_used: 0,
                duration_ms: 0,
            },
        ];
        let entry = TaskEntry::from_workflow_run(&run);
        assert!(entry.search_text().contains("1 agent"));
        assert!(!entry.search_text().contains("2 agents"));
    }
    #[test]
    fn paused_workflow_row_renders_a_stop_button() {
        let _theme = crate::theme::cache::pin_theme();
        let mut pane = TasksPane::new();
        let run = make_workflow_run("review", "user_paused");
        assert!(run.can_stop());
        pane.sync(
            &BTreeMap::new(),
            &HashMap::new(),
            &HashMap::new(),
            std::slice::from_ref(&run),
        );
        let area = Rect::new(0, 0, 80, 8);
        let mut buf = Buffer::empty(area);
        pane.render(
            area,
            &mut buf,
            false,
            &crate::appearance::LayoutConfig::default(),
            &BTreeMap::new(),
            &HashMap::new(),
            &HashMap::new(),
        );
        assert!(
            pane.kill_button_rects.iter().any(|(id, _)| {
                matches!(id, TaskEntryId::Workflow(name) if name == "review")
            }),
            "a paused workflow that can be stopped must show the stop button"
        );
    }

    fn workflow_row_stoppable_tracks_can_stop_not_is_active() {
        fn stoppable_of(run: &crate::views::workflows::WorkflowRunSnapshot) -> bool {
            match TaskEntry::from_workflow_run(run) {
                TaskEntry::Workflow { stoppable, .. } => stoppable,
                _ => panic!("expected a workflow entry"),
            }
        }
        for status in ["active", "paused", "budget_limited"] {
            let run = make_workflow_run("wf", status);
            assert!(run.can_stop(), "{status} run should be stoppable");
            assert!(stoppable_of(&run), "{status} row must be marked stoppable");
        }
        for status in ["complete", "failed", "cancelled", "interrupted"] {
            let run = make_workflow_run("wf", status);
            assert!(!run.can_stop(), "{status} run should not be stoppable");
            assert!(!stoppable_of(&run), "{status} row must not be stoppable");
        }
        match TaskEntry::from_workflow_run(&make_workflow_run("wf", "paused")) {
            TaskEntry::Workflow {
                running, stoppable, ..
            } => {
                assert!(!running, "paused is not is_active()");
                assert!(stoppable, "but paused IS can_stop()");
            }
            _ => panic!("expected a workflow entry"),
        }
    }

    fn row_text(buf: &Buffer, y: u16) -> String {
        let mut row = String::new();
        for x in 0..buf.area.width {
            if let Some(cell) = buf.cell((x, y)) {
                row.push_str(cell.symbol());
            }
        }
        row
    }

    #[test]
    fn empty_tasks_pane_says_show_done() {
        let _theme = crate::theme::cache::pin_theme();
        let mut pane = TasksPane::new();
        let area = Rect::new(0, 0, 80, 3);
        let layout = crate::appearance::LayoutConfig::default();
        let mut buf = Buffer::empty(area);
        pane.render(
            area,
            &mut buf,
            false,
            &layout,
            &BTreeMap::new(),
            &HashMap::new(),
            &HashMap::new(),
        );
        let running = row_text(&buf, 0);
        assert!(
            running.contains("No running tasks. Press h to show done."),
            "{running:?}"
        );
        assert!(!running.contains("show all"), "{running:?}");
        let h_at = running.find('h').expect("the h key");
        let cell = buf.cell((h_at as u16, 0)).expect("h cell");
        assert!(cell.modifier.contains(Modifier::BOLD), "the h key stays bold");

        pane.show_done = true;
        let mut buf = Buffer::empty(area);
        pane.render(
            area,
            &mut buf,
            false,
            &layout,
            &BTreeMap::new(),
            &HashMap::new(),
            &HashMap::new(),
        );
        let done = row_text(&buf, 0);
        assert!(done.contains("No tasks or agents."), "{done:?}");
    }

    fn agent_with_parent(
        child: &str,
        parent: Option<&str>,
        persona: Option<&str>,
    ) -> SubagentInfo {
        let mut info = make_info();
        info.subagent_id = Arc::from(child);
        info.child_session_id = Arc::from(child);
        info.parent_session_id = parent.map(Arc::from);
        info.attempt.persona = persona.map(Arc::from);
        info
    }

    #[test]
    fn sync_indents_nested_subagents_under_their_parent() {
        let mut pane = TasksPane::new();
        let mut subagents = HashMap::new();
        // "Alpha" sorts ahead of "Reviewer" and "Subagent" while the list is flat.
        subagents.insert(
            "nested".into(),
            agent_with_parent("nested", Some("worker"), Some("alpha")),
        );
        subagents.insert("leaf".into(), agent_with_parent("leaf", Some("nested"), None));
        subagents.insert(
            "reviewer".into(),
            agent_with_parent("reviewer", Some("sess-root"), Some("reviewer")),
        );
        subagents.insert(
            "worker".into(),
            agent_with_parent("worker", Some("sess-root"), None),
        );
        pane.sync(&BTreeMap::new(), &subagents, &HashMap::new(), &[]);
        assert_eq!(
            pane.agent_indent_rows(),
            vec![
                ("reviewer".into(), "  ".into()),
                ("worker".into(), "  ".into()),
                ("nested".into(), "    ".into()),
                ("leaf".into(), "      ".into()),
            ]
        );
        let lines = render_pane_to_strings(&mut pane, &BTreeMap::new(), 80, 8);
        let reviewer = lines
            .iter()
            .find(|line| line.contains("Reviewer"))
            .expect("reviewer row");
        let alpha = lines
            .iter()
            .find(|line| line.contains("Alpha"))
            .expect("nested row");
        let subagent_cols: Vec<usize> = lines
            .iter()
            .filter_map(|line| line.find("Subagent "))
            .collect();
        assert_eq!(
            subagent_cols.len(),
            2,
            "worker and leaf both use the Subagent label: {lines:?}"
        );
        let worker_col = subagent_cols[0];
        let leaf_col = subagent_cols[1];
        let reviewer_col = reviewer.find("Reviewer").unwrap();
        let alpha_col = alpha.find("Alpha").unwrap();
        assert_eq!(worker_col, reviewer_col, "top-level rows share one indent");
        assert_eq!(alpha_col, worker_col + 2, "a child is two columns deeper");
        assert_eq!(leaf_col, worker_col + 4, "a grandchild is two more columns deeper");
    }

    #[test]
    fn sync_keeps_a_missing_parent_at_the_top_level() {
        let mut pane = TasksPane::new();
        let mut subagents = HashMap::new();
        subagents.insert(
            "orphan".into(),
            agent_with_parent("orphan", Some("gone"), Some("reviewer")),
        );
        subagents.insert("worker".into(), agent_with_parent("worker", None, None));
        pane.sync(&BTreeMap::new(), &subagents, &HashMap::new(), &[]);
        assert_eq!(
            pane.agent_indent_rows(),
            vec![
                ("orphan".into(), "  ".into()),
                ("worker".into(), "  ".into()),
            ]
        );
    }

    #[test]
    fn sync_lists_a_parent_cycle_once() {
        let mut pane = TasksPane::new();
        let mut subagents = HashMap::new();
        subagents.insert(
            "alpha".into(),
            agent_with_parent("alpha", Some("worker"), Some("alpha")),
        );
        subagents.insert(
            "worker".into(),
            agent_with_parent("worker", Some("alpha"), None),
        );
        pane.sync(&BTreeMap::new(), &subagents, &HashMap::new(), &[]);
        assert_eq!(
            pane.agent_indent_rows(),
            vec![
                ("alpha".into(), "  ".into()),
                ("worker".into(), "    ".into()),
            ]
        );
    }
}
