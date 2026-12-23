//! Shared session picker helpers.
//!
//! Centralises data types, entry building, and index-mapping logic used by both the welcome-screen session picker
//! (`welcome/mod.rs` and `app_view.rs`) and the modal session picker (`ActiveModal::SessionPicker` in `agent_view.rs`).
use crate::app::app_view::SessionPickerEntry;
use crate::views::picker::{
    PICKER_EMPTY_LABEL, PickerEntry, PickerField, PickerRow, PickerState,
};
use indexmap::IndexMap;
use std::collections::HashSet;
/// Offset added to content-hit indices in the picker `expanded` set so they don't collide with fuzzy-entry indices.
pub const CONTENT_EXPAND_OFFSET: usize = 100_000;
/// Session id for free-text Enter (`SubmitQuery` with no selectable rows).
///
/// Only a trimmed UUID is loadable; pasted garbage must not call `LoadSession` (that left the TUI stuck mid-load).
pub fn session_id_for_direct_load(query: &str) -> Option<&str> {
    let q = query.trim();
    uuid::Uuid::try_parse(q).ok()?;
    Some(q)
}
/// Derive a short repo display name from a CWD path. For paths with only one normal component
/// (e.g., `/xai`), returns that component alone.
pub(crate) fn repo_name_from_cwd(cwd: &str) -> String {
    let path = std::path::Path::new(cwd);
    let components: Vec<&str> = path
        .components()
        .filter_map(|c| match c {
            std::path::Component::Normal(os) => os.to_str(),
            _ => None,
        })
        .collect();
    if components.is_empty() {
        return if cwd.is_empty() {
            "unknown".to_string()
        } else {
            cwd.to_string()
        };
    }
    let start = components.len().saturating_sub(2);
    let tail = components.get(start..).unwrap_or(&[]);
    tail.join("-")
}
/// Order repo groups alphabetically, then pin the current working directory's repo group (if present) to the front.
/// Shared by [`build_entry_map`] and [`build_grouped_picker_entries`] so the index-mapping and rendering paths stay in lock-step.
fn order_repo_groups(groups: &mut IndexMap<&str, Vec<usize>>, current_repo: Option<&str>) {
    groups.sort_keys();
    if let Some(cur) = current_repo
        && let Some(pos) = groups.keys().position(|k| *k == cur)
    {
        groups.move_index(pos, 0);
    }
}
/// Which underlying data a picker position maps to.
#[derive(Debug, Clone)]
pub enum PickerItem {
    Fuzzy { original_index: usize },
    Content { hit_index: usize },
}
/// A session armed for deletion, captured on `d` so the `y` confirm keeps a valid `(source, session_id, cwd)` even if the lists shift.
/// Shared by the welcome and modal `/resume` pickers so they can't drift apart.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingDelete {
    pub source: String,
    pub session_id: String,
    pub cwd: String,
}
/// Outcome of routing a key through an armed [`PendingDelete`] confirm.
pub(crate) enum PendingDeleteKey {
    /// `y`: caller should delete this session.
    Confirm(PendingDelete),
    /// `n`: arm cleared; caller should redraw.
    Cancel,
    /// Other key: arm cleared, but the key should still be processed.
    Disarmed,
    /// Nothing armed, or not an unmodified key press.
    NotArmed,
}
/// Arm a [`PendingDelete`] from the selected row, or `None` if it can't be deleted (foreign source or non-selectable position).
pub(crate) fn pending_delete_from_selection(
    selected: usize,
    entry_map: &[Option<PickerItem>],
    entries: Option<&[SessionPickerEntry]>,
    content_results: Option<&[xai_grok_shell::extensions::session_search::SearchSessionHit]>,
) -> Option<PendingDelete> {
    match entry_map.get(selected).and_then(|e| e.as_ref())? {
        PickerItem::Fuzzy { original_index } => entries
            .and_then(|e| e.get(*original_index))
            .filter(|entry| !crate::app::is_foreign_picker_source(&entry.source))
            .map(|e| PendingDelete {
                source: e.source.clone(),
                session_id: e.id.clone(),
                cwd: e.cwd.clone(),
            }),
        PickerItem::Content { hit_index } => {
            content_results
                .and_then(|h| h.get(*hit_index))
                .map(|h| PendingDelete {
                    source: "local".into(),
                    session_id: h.session_id.clone(),
                    cwd: h.cwd.clone(),
                })
        }
    }
}
/// Route a key through an armed [`PendingDelete`]: `y` confirms, `n` cancels, any other unmodified key disarms and falls through.
pub(crate) fn handle_pending_delete_key(
    pending: &mut Option<PendingDelete>,
    ev: &crossterm::event::Event,
) -> PendingDeleteKey {
    use crossterm::event::{Event, KeyCode, KeyEventKind};
    if pending.is_none() {
        return PendingDeleteKey::NotArmed;
    }
    let Event::Key(k) = ev else {
        return PendingDeleteKey::NotArmed;
    };
    if k.kind != KeyEventKind::Press || !k.modifiers.is_empty() {
        return PendingDeleteKey::NotArmed;
    }
    match k.code {
        KeyCode::Char('y') => pending
            .take()
            .map(PendingDeleteKey::Confirm)
            .unwrap_or(PendingDeleteKey::Cancel),
        KeyCode::Char('n') => {
            *pending = None;
            PendingDeleteKey::Cancel
        }
        _ => {
            *pending = None;
            PendingDeleteKey::Disarmed
        }
    }
}
/// Owned data for a single session picker row. Built once per frame and then borrowed by `PickerEntry` / `PickerField` slices.
/// Shared between the welcome-screen `render_session_picker` and the `ActiveModal::SessionPicker` rendering in `agent_view.rs`.
pub struct SessionEntryData {
    pub summary: String,
    pub right_text: String,
    pub is_selected: bool,
    pub is_expanded: bool,
    pub field_data: Vec<(String, String)>,
    /// Short snippet preview for content search hits (always visible).
    pub snippet_preview: Option<String>,
    /// Source badge (`chat`, `codex`, …). Empty when the row has none.
    pub badge: &'static str,
    /// `open` when Enter would switch to this session's tab. Empty otherwise.
    pub open_badge: &'static str,
    /// Source and open badges joined for painting. Content rows use `match` as the source half.
    pub badge_label: String,
    pub collapsible: bool,
}
/// Painted word for a session Enter would switch to.
pub(crate) const OPEN_SESSION_BADGE: &str = "open";
/// One in-memory tab Enter can switch to.
/// A loading placeholder that is not replaying is omitted: Enter reloads that session.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpenPickerTab {
    pub session_id: String,
    pub conversation_entry: bool,
}
/// How this picker turns a row into the conversation-entry bit Enter passes to focus.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PickerFocusHost {
    /// `/resume` on an agent. `history_as_build` is the current welcome-history bypass.
    AgentResume {
        sticky_chat: bool,
        history_as_build: bool,
    },
    /// Welcome list. A non-conversation pick while sticky chat is on forces a Build load.
    Welcome {
        sticky_chat: bool,
        history_as_build: bool,
    },
    /// Dashboard resume always loads a Build tab when local-workspace is on.
    Dashboard { sticky_chat: bool },
}
impl Default for PickerFocusHost {
    fn default() -> Self {
        Self::AgentResume {
            sticky_chat: false,
            history_as_build: false,
        }
    }
}
/// Open tabs plus the host rule for one picker paint.
#[derive(Debug, Clone, Copy)]
pub struct OpenSessionRows<'a> {
    pub tabs: &'a [OpenPickerTab],
    pub host: PickerFocusHost,
}
impl<'a> Default for OpenSessionRows<'a> {
    fn default() -> Self {
        Self::none()
    }
}
impl<'a> OpenSessionRows<'a> {
    pub(crate) const fn none() -> Self {
        Self {
            tabs: &[],
            host: PickerFocusHost::AgentResume {
                sticky_chat: false,
                history_as_build: false,
            },
        }
    }
    /// `open` when Enter on this row would switch to a tab. Foreign rows start a new session.
    pub(crate) fn row_badge(&self, source: &str, session_id: &str, chat_kind: bool) -> &'static str {
        if crate::app::is_foreign_picker_source(source) {
            return "";
        }
        let chat_kind = match self.host {
            // Dashboard picks ignore the row source and load Build.
            PickerFocusHost::Dashboard { .. } => false,
            PickerFocusHost::AgentResume { .. } | PickerFocusHost::Welcome { .. } => chat_kind,
        };
        let expected = enter_expected_conversation_entry(self.host, chat_kind);
        if self.tabs.iter().any(|tab| {
            tab.session_id == session_id && tab.conversation_entry == expected
        }) {
            OPEN_SESSION_BADGE
        } else {
            ""
        }
    }
}
/// Join the source badge and the open badge the way the row paints them.
pub(crate) fn compose_picker_badges(source: &str, open: &str) -> String {
    match (source.is_empty(), open.is_empty()) {
        (true, true) => String::new(),
        (false, true) => source.to_string(),
        (true, false) => open.to_string(),
        (false, false) => format!("{source} {open}"),
    }
}
/// Same agent scan as `focus_if_session_already_open` before it switches tabs.
pub(crate) fn agent_tab_enter_would_focus(
    session_id: Option<&str>,
    conversation_entry: bool,
    loading_placeholder: bool,
    loading_replay: bool,
    target_session_id: &str,
    expected_conversation_entry: bool,
) -> bool {
    if session_id != Some(target_session_id) || conversation_entry != expected_conversation_entry {
        return false;
    }
    if loading_placeholder && !loading_replay {
        return false;
    }
    true
}
/// Conversation-entry bit focus will see for this host.
/// Welcome and the dashboard apply their pre-focus bypass here. Agent `/resume` uses the
/// flag as it stands. `session_opens_as_chat` calls this with `AgentResume`.
pub(crate) fn enter_expected_conversation_entry(host: PickerFocusHost, chat_kind: bool) -> bool {
    if chat_kind {
        return true;
    }
    let (sticky_chat, history_as_build) = match host {
        PickerFocusHost::AgentResume {
            sticky_chat,
            history_as_build,
        } => (sticky_chat, history_as_build),
        PickerFocusHost::Welcome {
            sticky_chat,
            history_as_build,
        } => {
            // Welcome sets the bypass before focus when sticky chat picks a non-conversation row.
            #[cfg(feature = "local-workspace")]
            {
                (sticky_chat, history_as_build || sticky_chat)
            }
            #[cfg(not(feature = "local-workspace"))]
            {
                let _ = history_as_build;
                (sticky_chat, false)
            }
        }
        PickerFocusHost::Dashboard { sticky_chat } => {
            // Dashboard sets the bypass, then focuses with chat_kind false.
            #[cfg(feature = "local-workspace")]
            {
                let _ = sticky_chat;
                (false, true)
            }
            #[cfg(not(feature = "local-workspace"))]
            {
                (sticky_chat, false)
            }
        }
    };
    #[cfg(feature = "local-workspace")]
    if history_as_build {
        return false;
    }
    #[cfg(not(feature = "local-workspace"))]
    let _ = history_as_build;
    sticky_chat
}
#[derive(Debug, Clone)]
pub(crate) enum SessionPickerPendingNotice {
    Empty(String),
    Error(String),
}
/// Native/foreign completion state shared by the welcome and modal session pickers.
#[derive(Debug, Clone, Default)]
pub struct SessionPickerLanes {
    pub(crate) foreign_loading: bool,
    pub(crate) pending_notice: Option<SessionPickerPendingNotice>,
}
impl SessionPickerLanes {
    pub(crate) fn take_ready_notice(&mut self, has_entries: bool) -> Option<String> {
        match self.pending_notice.take() {
            Some(SessionPickerPendingNotice::Empty(message)) if !has_entries => Some(message),
            Some(SessionPickerPendingNotice::Error(message)) => Some(message),
            _ => None,
        }
    }
}
/// Loading gate for a session picker's spinner. The empty state must wait until both lanes settle.
/// Shared by rendering, redraw forcing, and tick demand so the three cannot drift. A spinner that
/// renders without demanding ticks parks on its first frame.
pub(crate) fn loading_spinner_active(
    entries: Option<&[SessionPickerEntry]>,
    source_filter: SourceFilter,
    loading: bool,
    lanes: &SessionPickerLanes,
) -> bool {
    let nothing_visible = entries.is_none_or(|entries| {
        !entries
            .iter()
            .any(|entry| source_filter.matches(&entry.source, entry.session_kind.as_deref()))
    });
    if nothing_visible && (loading || lanes.foreign_loading) {
        return true;
    }
    if source_filter.is_content_search_disabled() {
        return false;
    }
    loading
        && entries.is_none_or(|entries| {
            !entries.iter().any(|entry| {
                !crate::app::is_foreign_picker_source(&entry.source)
                    && source_filter.matches(&entry.source, entry.session_kind.as_deref())
            })
        })
}

/// Empty-list line for a session picker (`v81-x25`).
///
/// A browse that loaded nothing says the directory is empty. A server search that came back
/// empty, or a local filter over rows that do exist, keeps the generic miss line.
pub(crate) fn session_picker_empty_label(
    sessions: Option<&[SessionPickerEntry]>,
    entries_query: Option<&str>,
) -> &'static str {
    let list_empty = sessions.is_none_or(|sessions| sessions.is_empty());
    let server_search = entries_query.is_some_and(|query| !query.trim().is_empty());
    if list_empty && !server_search {
        "No sessions in this directory"
    } else {
        PICKER_EMPTY_LABEL
    }
}
/// Filter session entries by native, headless, remote, or external source. Default is
/// [`Self::Grok`]: native Grok sessions only (local / remote / conversation).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SourceFilter {
    /// Native Grok sessions only; excludes Claude/Codex/Cursor foreign rows.
    #[default]
    Grok,
    /// `grok -p` one-shots only (`session_kind == "headless"`).
    Headless,
    Local,
    Remote,
    External,
    /// Every source, including foreign agent sessions, but not headless rows.
    All,
}
impl SourceFilter {
    pub fn label(self) -> &'static str {
        match self {
            Self::Grok => "Grok",
            Self::Headless => "Headless",
            Self::Local => "Local",
            Self::Remote => "Remote",
            Self::External => "External",
            Self::All => "All",
        }
    }
    pub fn next(self) -> Self {
        match self {
            Self::Grok => Self::Headless,
            Self::Headless => Self::External,
            Self::External => Self::All,
            Self::All => Self::Local,
            Self::Local => Self::Remote,
            Self::Remote => Self::Grok,
        }
    }
    /// Returns `true` when a non-default filter is selected.
    pub fn is_active(self) -> bool {
        self != Self::Grok
    }
    /// Whether the deep content search is unavailable on this page: foreign stores are not FTS-indexed.
    /// The Headless page searches like every native page; the server filters hits by the page's headless policy.
    pub fn is_content_search_disabled(self) -> bool {
        self == Self::External
    }
    /// The server-side headless policy a fetch or content search for this page must carry.
    /// `Only` on the Headless page, `Exclude` everywhere else (foreign rows are never headless, so External keeps the default).
    pub fn headless_policy(self) -> xai_grok_shell::session::unified_list::HeadlessPolicy {
        use xai_grok_shell::session::unified_list::HeadlessPolicy;
        if self == Self::Headless {
            HeadlessPolicy::Only
        } else {
            HeadlessPolicy::Exclude
        }
    }
    /// Returns `true` if a session with the given `source` string and `session_kind` passes the filter.
    /// Foreign sources (`claude` / `codex` / `cursor`) only pass `External` and `All`. Headless rows
    /// pass only `Headless`; every other page excludes them, mirroring the server-side fetch policy.
    pub fn matches(self, source: &str, session_kind: Option<&str>) -> bool {
        let is_headless = session_kind == Some("headless");
        match self {
            Self::Grok => !crate::app::is_foreign_picker_source(source) && !is_headless,
            Self::Headless => is_headless && !crate::app::is_foreign_picker_source(source),
            Self::Local => {
                (source == "local" || source == "both" || crate::app::is_daemon_session_row(source))
                    && !is_headless
            }
            Self::Remote => {
                (source == "remote" || source == "both" || source == "conversation") && !is_headless
            }
            Self::External => crate::app::is_foreign_picker_source(source),
            Self::All => !is_headless,
        }
    }
}
#[derive(Debug, Clone)]
pub(crate) struct PickerSelectionAnchor {
    key: Option<PickerSelectionKey>,
    fallback_index: usize,
    scroll_delta: Option<isize>,
}
#[derive(Debug, Clone)]
enum PickerSelectionKey {
    Fuzzy { source: String, id: String },
    Content { id: String },
}
#[allow(clippy::too_many_arguments)]
pub(crate) fn capture_picker_selection(
    entries: Option<&[SessionPickerEntry]>,
    content_results: Option<&[xai_grok_shell::extensions::session_search::SearchSessionHit]>,
    state: &PickerState,
    query: &str,
    grouped: bool,
    content_loading: bool,
    source_filter: SourceFilter,
    current_repo: Option<&str>,
) -> PickerSelectionAnchor {
    let map = build_entry_map(
        entries,
        content_results,
        query,
        grouped,
        content_loading,
        source_filter,
        current_repo,
    );
    let key = map
        .get(state.selected)
        .and_then(|item| item.as_ref())
        .and_then(|item| match item {
            PickerItem::Fuzzy { original_index } => entries
                .and_then(|entries| entries.get(*original_index))
                .map(|entry| PickerSelectionKey::Fuzzy {
                    source: entry.source.clone(),
                    id: entry.id.clone(),
                }),
            PickerItem::Content { hit_index } => content_results
                .and_then(|results| results.get(*hit_index))
                .map(|hit| PickerSelectionKey::Content {
                    id: hit.session_id.clone(),
                }),
        });
    PickerSelectionAnchor {
        key,
        fallback_index: state.selected,
        scroll_delta: state
            .scroll_offset
            .map(|offset| state.selected as isize - offset as isize),
    }
}
#[allow(clippy::too_many_arguments)]
pub(crate) fn restore_picker_selection(
    anchor: PickerSelectionAnchor,
    entries: Option<&[SessionPickerEntry]>,
    content_results: Option<&[xai_grok_shell::extensions::session_search::SearchSessionHit]>,
    state: &mut PickerState,
    query: &str,
    grouped: bool,
    content_loading: bool,
    source_filter: SourceFilter,
    current_repo: Option<&str>,
) {
    let map = build_entry_map(
        entries,
        content_results,
        query,
        grouped,
        content_loading,
        source_filter,
        current_repo,
    );
    let selected = anchor
        .key
        .as_ref()
        .and_then(|key| {
            map.iter().position(|item| match (key, item.as_ref()) {
                (
                    PickerSelectionKey::Fuzzy { source, id },
                    Some(PickerItem::Fuzzy { original_index }),
                ) => entries
                    .and_then(|entries| entries.get(*original_index))
                    .is_some_and(|entry| &entry.source == source && &entry.id == id),
                (PickerSelectionKey::Content { id }, Some(PickerItem::Content { hit_index })) => {
                    content_results
                        .and_then(|results| results.get(*hit_index))
                        .is_some_and(|hit| &hit.session_id == id)
                }
                _ => false,
            })
        })
        .or_else(|| selectable_fallback(&map, anchor.fallback_index))
        .unwrap_or(0);
    state.selected = selected;
    state.scroll_offset = anchor.scroll_delta.map(|delta| {
        (selected as isize - delta)
            .max(0)
            .min(map.len().saturating_sub(1) as isize) as usize
    });
}
fn selectable_fallback<T>(map: &[Option<T>], preferred: usize) -> Option<usize> {
    if map.is_empty() {
        return None;
    }
    let preferred = preferred.min(map.len() - 1);
    (preferred..map.len())
        .find(|&index| map.get(index).is_some_and(Option::is_some))
        .or_else(|| {
            (0..preferred)
                .rev()
                .find(|&index| map.get(index).is_some_and(Option::is_some))
        })
}
/// Resume text match: separator-insensitive title, then fuzzy words.
/// A word matches the start of a word. "rc" does not hit "rust-check", and "log" does not hit "Blog".
pub(crate) fn fuzzy_matches_session(name: &str, query: &str) -> bool {
    xai_grok_shell::session::resume_match::query_matches("", &[name], query)
}
/// The query the picker's local fuzzy filter should apply on top of the current entries. The server
/// matches message content as well as title, so the local fuzzy match is skipped: re-applying it
/// would hide content-only hits.
pub(crate) fn effective_filter_query<'a>(
    live_query: &'a str,
    entries_query: Option<&str>,
) -> &'a str {
    if entries_query.is_some_and(|q| q.trim() == live_query.trim()) {
        ""
    } else {
        live_query
    }
}
/// Filter session entries by query and source filter, returning indices of matching entries. When
/// the query is empty, all entries match the text filter. The `source_filter` is always applied
/// (entries whose `source` field does not pass [`SourceFilter::matches`] are excluded).
pub(crate) fn filter_session_entries(
    entries: Option<&[SessionPickerEntry]>,
    query: &str,
    source_filter: SourceFilter,
) -> Vec<usize> {
    let Some(entries) = entries else {
        return vec![];
    };
    entries
        .iter()
        .enumerate()
        .filter(|(_, e)| {
            source_filter.matches(&e.source, e.session_kind.as_deref())
                && xai_grok_shell::session::resume_match::query_matches(
                    &e.id,
                    &[&e.summary],
                    query,
                )
        })
        .map(|(i, _)| i)
        .collect()
}
/// Build a flat list of picker items from fuzzy and content results, deduplicating content hits that already appear in the fuzzy list.
pub(crate) fn build_virtual_list(
    entries: Option<&[SessionPickerEntry]>,
    content_results: Option<&[xai_grok_shell::extensions::session_search::SearchSessionHit]>,
    query: &str,
    source_filter: SourceFilter,
) -> Vec<PickerItem> {
    let fuzzy_indices = filter_session_entries(entries, query, source_filter);
    let fuzzy_ids: HashSet<&str> = entries
        .map(|ents| {
            fuzzy_indices
                .iter()
                .filter_map(|&i| {
                    ents.get(i)
                        .filter(|entry| !crate::app::is_foreign_picker_source(&entry.source))
                        .map(|entry| entry.id.as_str())
                })
                .collect()
        })
        .unwrap_or_default();
    let mut items: Vec<PickerItem> = fuzzy_indices
        .into_iter()
        .map(|i| PickerItem::Fuzzy { original_index: i })
        .collect();
    if !source_filter.is_content_search_disabled()
        && let Some(hits) = content_results
    {
        for (hit_idx, hit) in hits.iter().enumerate() {
            if !fuzzy_ids.contains(hit.session_id.as_str()) {
                items.push(PickerItem::Content { hit_index: hit_idx });
            }
        }
    }
    items
}
/// Rebuild expansion keys in the backing-data index space used by session rendering.
pub(crate) fn expand_all_mapped_session_items(
    state: &mut PickerState,
    entry_map: &[Option<PickerItem>],
) {
    state.expanded.clear();
    if state.query().is_empty() {
        return;
    }
    for item in entry_map.iter().flatten() {
        let key = match item {
            PickerItem::Fuzzy { original_index } => *original_index,
            PickerItem::Content { hit_index } => CONTENT_EXPAND_OFFSET + hit_index,
        };
        state.expanded.insert(key);
    }
}
/// Build the position-indexed session map, including non-selectable headers.
pub(crate) fn build_entry_map(
    entries: Option<&[SessionPickerEntry]>,
    content_results: Option<&[xai_grok_shell::extensions::session_search::SearchSessionHit]>,
    query: &str,
    grouped: bool,
    content_loading: bool,
    source_filter: SourceFilter,
    current_repo: Option<&str>,
) -> Vec<Option<PickerItem>> {
    if grouped {
        let entries_data = entries.unwrap_or(&[]);
        let filtered = filter_session_entries(entries, query, source_filter);
        let mut map: Vec<Option<PickerItem>> = Vec::new();
        {
            let mut groups: IndexMap<&str, Vec<usize>> = IndexMap::new();
            for &orig_idx in &filtered {
                groups
                    .entry(
                        entries_data
                            .get(orig_idx)
                            .map(|e| e.repo_name.as_str())
                            .unwrap_or(""),
                    )
                    .or_default()
                    .push(orig_idx);
            }
            order_repo_groups(&mut groups, current_repo);
            for (_repo, members) in &groups {
                map.push(None);
                for &orig_idx in members {
                    map.push(Some(PickerItem::Fuzzy {
                        original_index: orig_idx,
                    }));
                }
            }
        }
        let fuzzy_ids: HashSet<&str> = filtered
            .iter()
            .filter_map(|&i| {
                entries_data
                    .get(i)
                    .filter(|entry| !crate::app::is_foreign_picker_source(&entry.source))
                    .map(|entry| entry.id.as_str())
            })
            .collect();
        let content_items: Vec<usize> = if !source_filter.is_content_search_disabled()
            && let Some(hits) = content_results
            && !query.is_empty()
        {
            hits.iter()
                .enumerate()
                .filter(|(_, h)| !fuzzy_ids.contains(h.session_id.as_str()))
                .map(|(idx, _)| idx)
                .collect()
        } else {
            Vec::new()
        };
        let show_content_header = !content_items.is_empty()
            || (!source_filter.is_content_search_disabled()
                && content_loading
                && !query.trim().is_empty());
        if show_content_header {
            map.push(None);
        }
        for hit_idx in content_items {
            map.push(Some(PickerItem::Content { hit_index: hit_idx }));
        }
        map
    } else {
        let content_for_flat = if query.is_empty() || source_filter.is_content_search_disabled() {
            None
        } else {
            content_results
        };
        let virtual_list = build_virtual_list(entries, content_for_flat, query, source_filter);
        let fuzzy_count = virtual_list
            .iter()
            .filter(|i| matches!(i, PickerItem::Fuzzy { .. }))
            .count();
        let content_count = virtual_list.len() - fuzzy_count;
        let has_header = content_count > 0
            || (!source_filter.is_content_search_disabled()
                && content_loading
                && !query.trim().is_empty());
        let mut map = Vec::with_capacity(virtual_list.len() + usize::from(has_header));
        for (i, item) in virtual_list.into_iter().enumerate() {
            if has_header && i == fuzzy_count {
                map.push(None);
            }
            map.push(Some(item));
        }
        if has_header && content_count == 0 {
            map.push(None);
        }
        map
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum SessionPickerWorktreeSelection {
    Fuzzy(usize),
    Content { session_id: String, cwd: String },
    Unavailable,
}
/// Resolve Ctrl+W before generic editing because the line editor binds it to delete-word.
pub(crate) fn session_picker_worktree_selection(
    key: &crossterm::event::KeyEvent,
    state: &mut PickerState,
    entry_map: &[Option<PickerItem>],
    non_selectable: &[bool],
    entries: Option<&[SessionPickerEntry]>,
    content_results: Option<&[xai_grok_shell::extensions::session_search::SearchSessionHit]>,
) -> Option<SessionPickerWorktreeSelection> {
    if key.kind != crossterm::event::KeyEventKind::Press || !crate::key!('w', CONTROL).matches(key)
    {
        return None;
    }
    if entry_map.is_empty() {
        return Some(SessionPickerWorktreeSelection::Unavailable);
    }
    crate::views::picker::clamp_picker_selection(state, entry_map.len(), non_selectable);
    Some(
        match entry_map
            .get(state.selected)
            .and_then(|entry| entry.as_ref())
        {
            Some(PickerItem::Fuzzy { original_index }) => entries
                .and_then(|entries| entries.get(*original_index))
                .filter(|entry| !crate::app::is_foreign_picker_source(&entry.source))
                .map_or(SessionPickerWorktreeSelection::Unavailable, |_| {
                    SessionPickerWorktreeSelection::Fuzzy(*original_index)
                }),
            Some(PickerItem::Content { hit_index }) => content_results
                .and_then(|results| results.get(*hit_index))
                .map_or(SessionPickerWorktreeSelection::Unavailable, |hit| {
                    SessionPickerWorktreeSelection::Content {
                        session_id: hit.session_id.clone(),
                        cwd: hit.cwd.clone(),
                    }
                }),
            None => SessionPickerWorktreeSelection::Unavailable,
        },
    )
}
/// Rebuild backing-index expansion after a session query changes.
#[allow(clippy::too_many_arguments)]
pub(crate) fn sync_session_picker_query_expansion(
    entries: Option<&[SessionPickerEntry]>,
    content_results: Option<&[xai_grok_shell::extensions::session_search::SearchSessionHit]>,
    entries_query: Option<&str>,
    state: &mut PickerState,
    grouped: bool,
    content_loading: bool,
    source_filter: SourceFilter,
    current_repo: Option<&str>,
) {
    let entry_map = build_entry_map(
        entries,
        content_results,
        effective_filter_query(state.query(), entries_query),
        grouped,
        content_loading,
        source_filter,
        current_repo,
    );
    expand_all_mapped_session_items(state, &entry_map);
}
/// Build owned rendering data for each session entry in the filtered list.
///
/// The caller zips the result with `PickerField` slices and builds `PickerEntry` items that borrow from the returned data.
pub(crate) fn build_session_entry_data(
    entries_data: &[SessionPickerEntry],
    filtered_indices: &[usize],
    state: &PickerState,
    content_width: u16,
    open: OpenSessionRows<'_>,
) -> Vec<SessionEntryData> {
    use crate::render::line_utils::truncate_str;
    filtered_indices
        .iter()
        .enumerate()
        .map(|(fi, &orig_idx)| {
            let Some(entry) = entries_data.get(orig_idx) else {
                return SessionEntryData {
                    summary: String::new(),
                    right_text: String::new(),
                    is_selected: false,
                    is_expanded: false,
                    field_data: Vec::new(),
                    snippet_preview: None,
                    badge: "",
                    open_badge: "",
                    badge_label: String::new(),
                    collapsible: false,
                };
            };
            let mut summary = if entry.summary.is_empty() {
                "(no prompt)".to_string()
            } else {
                entry.summary.clone()
            };
            if entry.num_messages == 0
                && let Some(branch) = entry
                    .branch
                    .as_deref()
                    .map(str::trim)
                    .filter(|branch| !branch.is_empty())
                && !summary.contains(branch)
            {
                summary = format!("{summary} ({branch})");
            }
            let right_text = format_time_ago(entry.last_active_at.unwrap_or(entry.updated_at));
            let is_selected = !state.selection_hidden && fi == state.selected;
            let collapsible = !crate::app::is_foreign_picker_source(&entry.source);
            let is_expanded = collapsible && state.expanded.contains(&orig_idx);
            let mut field_data: Vec<(String, String)> = Vec::new();
            if is_expanded {
                field_data.push(("ID".into(), entry.id.clone()));
                field_data.push(("CWD".into(), entry.cwd.clone()));
                if let Some(ref model) = entry.model_id {
                    field_data.push(("Model".into(), model.clone()));
                }
                let fmt_time = |dt: chrono::DateTime<chrono::Utc>| {
                    dt.with_timezone(&chrono::Local)
                        .format("%b %d, %l:%M%P")
                        .to_string()
                };
                field_data.push(("Created".into(), fmt_time(entry.created_at)));
                field_data.push(("Updated".into(), fmt_time(entry.updated_at)));
                field_data.push(("Source".into(), entry.source.clone()));
                if let Some(ref host) = entry.hostname {
                    field_data.push(("Host".into(), host.clone()));
                }
                if entry.num_messages > 0 {
                    field_data.push(("Messages".into(), entry.num_messages.to_string()));
                }
                let max_w = content_width.saturating_sub(4 + 12) as usize;
                if let Some(recap) = entry.last_recap.as_deref().map(str::trim)
                    && !recap.is_empty()
                {
                    field_data.push(("Recap".into(), truncate_str(recap, max_w)));
                }
                if let Some(last_turn) = entry.last_turn_summary.as_deref().map(str::trim)
                    && !last_turn.is_empty()
                {
                    field_data.push(("Last turn".into(), truncate_str(last_turn, max_w)));
                }
                if let Some(ref detail) = entry.card_detail {
                    field_data.push((
                        "Turns".into(),
                        format!("{}    Tools  {}", detail.turn_count, detail.tool_call_count),
                    ));
                    if !detail.first_prompt_preview.is_empty() {
                        let preview = truncate_str(&detail.first_prompt_preview, max_w);
                        field_data.push(("Prompt".into(), preview));
                    }
                }
            }
            let badge = crate::app::badge_for_picker_source(&entry.source);
            let open_badge = open.row_badge(&entry.source, &entry.id, entry.source == "conversation");
            SessionEntryData {
                summary,
                right_text,
                is_selected,
                is_expanded,
                field_data,
                snippet_preview: None,
                badge,
                open_badge,
                badge_label: compose_picker_badges(badge, open_badge),
                collapsible,
            }
        })
        .collect()
}
/// Grouped rows when `grouped` is set; otherwise a flat list in the caller's order.
/// The dashboard resume list stays flat so the current folder and its checkouts stay ahead of other folders.
pub(crate) fn build_visible_picker_entries<'a>(
    grouped: bool,
    entries_data: &'a [SessionPickerEntry],
    filtered_indices: &[usize],
    built: &'a [SessionEntryData],
    fields_vecs: &'a [Vec<PickerField<'a>>],
    state: &PickerState,
    current_repo: Option<&str>,
) -> (Vec<PickerEntry<'a>>, Vec<bool>) {
    if grouped {
        return build_grouped_picker_entries(
            entries_data,
            filtered_indices,
            built,
            fields_vecs,
            state,
            current_repo,
        );
    }
    let mut entries = Vec::with_capacity(built.len());
    let mut non_selectable = Vec::with_capacity(built.len());
    for (row, fields) in built.iter().zip(fields_vecs.iter()) {
        non_selectable.push(false);
        entries.push(PickerEntry::Row(PickerRow {
            label: &row.summary,
            right_label: &row.right_text,
            selected: row.is_selected,
            expanded: row.is_expanded,
            fields,
            description_lines: &[],
            summary_lines: &[],
            dimmed: false,
            indent: 0,
            badge: row.badge_label.as_str(),
            badge_color: None,
            collapsible: row.collapsible,
            underline_last_desc: false,
        }));
    }
    (entries, non_selectable)
}
/// Build grouped picker entries: sessions grouped by `repo_name`, with non-selectable `Header` rows separating each group.
/// The current working directory's repo group is pinned first, the rest are alphabetical.
/// Returns the entry list and a boolean mask where `true` marks non-selectable header rows.
pub(crate) fn build_grouped_picker_entries<'a>(
    entries_data: &'a [SessionPickerEntry],
    filtered_indices: &[usize],
    built: &'a [SessionEntryData],
    fields_vecs: &'a [Vec<PickerField<'a>>],
    state: &PickerState,
    current_repo: Option<&str>,
) -> (Vec<PickerEntry<'a>>, Vec<bool>) {
    let mut groups: IndexMap<&str, Vec<usize>> = IndexMap::new();
    for (fi, &orig_idx) in filtered_indices.iter().enumerate() {
        let Some(repo) = entries_data.get(orig_idx).map(|e| e.repo_name.as_str()) else {
            continue;
        };
        groups.entry(repo).or_default().push(fi);
    }
    order_repo_groups(&mut groups, current_repo);
    let mut result: Vec<PickerEntry<'a>> = Vec::new();
    let mut non_selectable: Vec<bool> = Vec::new();
    let mut grouped_pos: usize = 0;
    for (repo_name, member_indices) in &groups {
        non_selectable.push(true);
        result.push(PickerEntry::Header { label: repo_name });
        grouped_pos += 1;
        for &fi in member_indices {
            let Some(b) = built.get(fi) else {
                continue;
            };
            let Some(fields) = fields_vecs.get(fi) else {
                continue;
            };
            non_selectable.push(false);
            let selected = !state.selection_hidden && grouped_pos == state.selected;
            result.push(PickerEntry::Row(PickerRow {
                label: &b.summary,
                right_label: &b.right_text,
                selected,
                expanded: b.is_expanded,
                fields,
                description_lines: &[],
                summary_lines: &[],
                dimmed: false,
                indent: 1,
                badge: b.badge_label.as_str(),
                badge_color: None,
                collapsible: b.collapsible,
                underline_last_desc: false,
            }));
            grouped_pos += 1;
        }
    }
    (result, non_selectable)
}
/// Columns of `s` from the start that fit in `cols`.
fn head_display_cols(s: &str, cols: usize) -> &str {
    use unicode_width::UnicodeWidthChar;
    if cols == 0 {
        return "";
    }
    let mut used = 0usize;
    for (idx, ch) in s.char_indices() {
        let cw = UnicodeWidthChar::width(ch).unwrap_or(0);
        if used + cw > cols {
            return &s[..idx];
        }
        used += cw;
    }
    s
}

/// Columns of `s` from the end that fit in `cols`.
fn tail_display_cols(s: &str, cols: usize) -> &str {
    use unicode_width::UnicodeWidthChar;
    use unicode_width::UnicodeWidthStr;
    if cols == 0 || s.is_empty() || s.width() <= cols {
        return if cols == 0 { "" } else { s };
    }
    let mut used = 0usize;
    let mut start = s.len();
    for (idx, ch) in s.char_indices().rev() {
        let cw = UnicodeWidthChar::width(ch).unwrap_or(0);
        if used + cw > cols {
            break;
        }
        used += cw;
        start = idx;
    }
    &s[start..]
}

/// Fit one resume-search snippet into `width` painted columns.
/// `[match]` markers are the hit. They are not painted, and the hit stays inside the list.
fn fit_resume_search_snippet(line: &str, width: usize) -> String {
    use unicode_width::UnicodeWidthStr;
    if width == 0 || line.is_empty() {
        return String::new();
    }
    let Some(open) = line.find('[') else {
        return crate::render::line_utils::truncate_str(line, width);
    };
    let after_open = &line[open + 1..];
    let Some(close_rel) = after_open.find(']') else {
        return crate::render::line_utils::truncate_str(line, width);
    };
    let prefix = &line[..open];
    let inner = &after_open[..close_rel];
    let suffix = &after_open[close_rel + 1..];
    let prefix_w = prefix.width();
    let inner_w = inner.width();
    let suffix_w = suffix.width();
    if prefix_w.saturating_add(inner_w).saturating_add(suffix_w) <= width {
        return line.to_string();
    }
    if inner_w >= width {
        return format!(
            "[{}]",
            crate::render::line_utils::truncate_str(inner, width)
        );
    }
    let leftover = width - inner_w;
    let mut left = leftover / 2;
    let mut right = leftover - left;
    if prefix_w <= left {
        right += left - prefix_w;
        left = prefix_w;
    }
    if suffix_w <= right {
        let spare = right - suffix_w;
        right = suffix_w;
        left = (left + spare).min(prefix_w);
    }
    let prefix_out = if left == 0 {
        String::new()
    } else if prefix_w <= left {
        prefix.to_string()
    } else {
        format!("\u{2026}{}", tail_display_cols(prefix, left - 1))
    };
    let suffix_out = if right == 0 {
        String::new()
    } else if suffix_w <= right {
        suffix.to_string()
    } else {
        format!("{}\u{2026}", head_display_cols(suffix, right - 1))
    };
    format!("{prefix_out}[{inner}]{suffix_out}")
}

/// Build owned rendering data for content search (deep search) result rows. Deduplicates hits that
/// already appear in the fuzzy results. The returned entries should be appended after the fuzzy
/// section (and its header row).
/// `snippet_width` is the description column: the list width minus the description indent.
pub(crate) fn build_content_entry_data(
    hits: &[xai_grok_shell::extensions::session_search::SearchSessionHit],
    entries_data: &[SessionPickerEntry],
    filtered_indices: &[usize],
    state: &PickerState,
    content_start: usize,
    snippet_width: usize,
    open: OpenSessionRows<'_>,
) -> Vec<SessionEntryData> {
    let fuzzy_ids: HashSet<&str> = entries_data
        .iter()
        .enumerate()
        .filter(|(i, entry)| {
            filtered_indices.contains(i) && !crate::app::is_foreign_picker_source(&entry.source)
        })
        .map(|(_, e)| e.id.as_str())
        .collect();
    let mut row_offset = 0usize;
    hits.iter()
        .enumerate()
        .filter(|(_, h)| !fuzzy_ids.contains(h.session_id.as_str()))
        .map(|(hit_idx, h)| {
            let summary = if h.summary.is_empty() {
                h.snippet
                    .as_deref()
                    .unwrap_or("(no summary)")
                    .lines()
                    .next()
                    .unwrap_or_default()
                    .to_string()
            } else {
                h.summary.clone()
            };
            let right_text = if let Ok(dt) = h.updated_at.parse::<chrono::DateTime<chrono::Utc>>() {
                format_time_ago(dt)
            } else {
                String::new()
            };
            let is_selected =
                !state.selection_hidden && state.selected == content_start + row_offset;
            let is_expanded = state.expanded.contains(&(CONTENT_EXPAND_OFFSET + hit_idx));
            row_offset += 1;
            let mut field_data = Vec::new();
            if is_expanded {
                field_data.push(("ID".into(), h.session_id.clone()));
                field_data.push(("CWD".into(), h.cwd.clone()));
            }
            let snippet_preview = h.snippet.as_deref().and_then(|s| {
                let line = s.lines().find(|l| !l.trim().is_empty())?;
                let fitted = fit_resume_search_snippet(line, snippet_width);
                (!fitted.is_empty()).then_some(fitted)
            });
            let chat_kind = entries_data
                .iter()
                .any(|entry| entry.id == h.session_id && entry.source == "conversation");
            let badge = if snippet_preview.is_some() {
                "match"
            } else {
                ""
            };
            let open_badge = open.row_badge("", &h.session_id, chat_kind);
            SessionEntryData {
                summary,
                right_text,
                is_selected,
                is_expanded,
                field_data,
                snippet_preview,
                badge,
                open_badge,
                badge_label: compose_picker_badges(badge, open_badge),
                collapsible: true,
            }
        })
        .collect()
}
/// Build the content header label (spinner or "Extended search results").
///
/// Returns an empty string when there are no content rows and no loading spinner; the caller should skip rendering the header in that case.
pub(crate) fn build_content_header_label(
    content_loading: bool,
    has_content_rows: bool,
    tick: u64,
) -> String {
    if content_loading {
        let spinner_frames = crate::glyphs::dot_spinner_frames();
        let frame_idx = (tick / 4) as usize % spinner_frames.len();
        format!(
            "{} Searching session content\u{2026}",
            spinner_frames.get(frame_idx).copied().unwrap_or("")
        )
    } else if has_content_rows {
        "Extended search results".to_string()
    } else {
        String::new()
    }
}
/// Hint for external sessions hidden on the Headless page.
/// How many `/resume` rows are loaded. Shown above the list.
pub(crate) fn loaded_sessions_label(count: usize) -> String {
    if count == 1 {
        "1 session loaded".to_owned()
    } else {
        format!("{count} sessions loaded")
    }
}

/// The list or its next page is in flight, so row indices must not open, copy, or delete a session.
pub(crate) fn session_rows_frozen(loading: bool, paging: bool) -> bool {
    loading || paging
}

/// Row keys and row clicks wait until a frame has drawn the list.
/// [`crate::views::picker::render_picker_content_inner`] sets `visible_rows` from the painted height; it stays 0 until then.
pub(crate) fn session_row_input_waits_for_paint(
    state: &crate::views::picker::PickerState,
    ev: &crossterm::event::Event,
) -> bool {
    if state.visible_rows > 0 {
        return false;
    }
    match ev {
        crossterm::event::Event::Key(key) => {
            if key.kind == crossterm::event::KeyEventKind::Release {
                return false;
            }
            if state.search_active {
                return matches!(
                    key.code,
                    crossterm::event::KeyCode::Up
                        | crossterm::event::KeyCode::Down
                        | crossterm::event::KeyCode::Enter
                        | crossterm::event::KeyCode::PageUp
                        | crossterm::event::KeyCode::PageDown
                ) || (key.code == crossterm::event::KeyCode::Char('w')
                    && key
                        .modifiers
                        .contains(crossterm::event::KeyModifiers::CONTROL));
            }
            matches!(
                key.code,
                crossterm::event::KeyCode::Up
                    | crossterm::event::KeyCode::Down
                    | crossterm::event::KeyCode::PageUp
                    | crossterm::event::KeyCode::PageDown
                    | crossterm::event::KeyCode::Home
                    | crossterm::event::KeyCode::End
                    | crossterm::event::KeyCode::Enter
                    | crossterm::event::KeyCode::Left
                    | crossterm::event::KeyCode::Right
            ) || (key.modifiers.is_empty()
                && matches!(
                    key.code,
                    crossterm::event::KeyCode::Char('j' | 'k' | 'h' | 'l' | 'e' | 'E' | 'y' | 'd' | ' ')
                ))
                || (key.code == crossterm::event::KeyCode::Char('w')
                    && key
                        .modifiers
                        .contains(crossterm::event::KeyModifiers::CONTROL))
        }
        crossterm::event::Event::Mouse(mouse) => {
            if !matches!(mouse.kind, crossterm::event::MouseEventKind::Down(_)) {
                return false;
            }
            let Some(hit) = state.hit_areas.as_ref() else {
                return false;
            };
            let pos = ratatui::layout::Position::new(mouse.column, mouse.row);
            hit.item_rects.iter().any(|rect| rect.contains(pos))
        }
        _ => false,
    }
}

/// `selected` is the last real row (group headers are `None` in the entry map).
pub(crate) fn selection_is_last_loaded_row(
    selected: usize,
    entry_map: &[Option<PickerItem>],
) -> bool {
    entry_map
        .iter()
        .rposition(Option::is_some)
        .is_some_and(|last| last == selected)
}

pub(crate) fn hidden_external_hint(
    entries: Option<&[SessionPickerEntry]>,
    source_filter: SourceFilter,
) -> Option<String> {
    match source_filter {
        SourceFilter::Headless => {
            let hidden = entries?
                .iter()
                .filter(|entry| crate::app::is_foreign_picker_source(&entry.source))
                .count();
            (hidden > 0).then(|| {
                let plural = if hidden == 1 { "" } else { "s" };
                format!("{hidden} external session{plural} hidden \u{b7} f to show")
            })
        }
        _ => None,
    }
}
/// Format a timestamp as a human-readable relative time.
pub(crate) fn format_time_ago(dt: chrono::DateTime<chrono::Utc>) -> String {
    let now = chrono::Utc::now();
    let duration = now.signed_duration_since(dt);
    let raw = if duration.num_minutes() < 1 {
        "just now".to_string()
    } else if duration.num_minutes() < 60 {
        format!("{}m ago", duration.num_minutes())
    } else if duration.num_hours() < 24 {
        format!("{}h ago", duration.num_hours())
    } else if duration.num_days() < 30 {
        format!("{}d ago", duration.num_days())
    } else {
        format!("{}mo ago", duration.num_days() / 30)
    };
    format!("{:>8}", raw)
}

/// How a `/resume` row should fold. Matches an in-session transcript row:
/// Left / `h` collapse, Right / `l` expand, `e` toggles one row, `E` toggles every row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ResumeFold {
    Expand,
    Collapse,
    Toggle,
    ToggleAll,
}

#[derive(Debug)]
pub(crate) enum ResumeFoldResult {
    Unchanged,
    /// Every collapsible row was expanded or collapsed in `state.expanded`.
    Changed,
    /// One row. [`crate::app::dispatch`] toggles that card, and loads detail on the expand side.
    Card {
        source: String,
        session_id: String,
    },
}

/// Apply one resume-list fold. Foreign rows are not collapsible.
pub(crate) fn apply_resume_list_fold(
    fold: ResumeFold,
    visual_index: Option<usize>,
    state: &mut PickerState,
    entry_map: &[Option<PickerItem>],
    entries: Option<&[SessionPickerEntry]>,
    hits: Option<&[xai_grok_shell::extensions::session_search::SearchSessionHit]>,
) -> ResumeFoldResult {
    let collapsible_key = |item: &PickerItem| -> Option<usize> {
        match item {
            PickerItem::Fuzzy { original_index } => {
                let entry = entries?.get(*original_index)?;
                if crate::app::is_foreign_picker_source(&entry.source) {
                    return None;
                }
                Some(*original_index)
            }
            PickerItem::Content { hit_index } => Some(CONTENT_EXPAND_OFFSET + *hit_index),
        }
    };
    if fold == ResumeFold::ToggleAll {
        let keys: Vec<usize> = entry_map
            .iter()
            .flatten()
            .filter_map(collapsible_key)
            .collect();
        if keys.is_empty() {
            return ResumeFoldResult::Unchanged;
        }
        let any_collapsed = keys.iter().any(|key| !state.expanded.contains(key));
        if any_collapsed {
            for key in keys {
                state.expanded.insert(key);
            }
        } else {
            for key in &keys {
                state.expanded.remove(key);
            }
        }
        return ResumeFoldResult::Changed;
    }
    let Some(visual) = visual_index else {
        return ResumeFoldResult::Unchanged;
    };
    let Some(item) = entry_map.get(visual).and_then(|item| item.as_ref()) else {
        return ResumeFoldResult::Unchanged;
    };
    let Some(key) = collapsible_key(item) else {
        return ResumeFoldResult::Unchanged;
    };
    let open = state.expanded.contains(&key);
    let act = match fold {
        ResumeFold::Expand => !open,
        ResumeFold::Collapse => open,
        ResumeFold::Toggle => true,
        ResumeFold::ToggleAll => false,
    };
    if !act {
        return ResumeFoldResult::Unchanged;
    }
    let Some(card) = (match item {
        PickerItem::Fuzzy { original_index } => entries
            .and_then(|rows| rows.get(*original_index))
            .map(|entry| (entry.source.clone(), entry.id.clone())),
        PickerItem::Content { hit_index } => hits
            .and_then(|rows| rows.get(*hit_index))
            .map(|hit| ("local".to_string(), hit.session_id.clone())),
    }) else {
        return ResumeFoldResult::Unchanged;
    };
    ResumeFoldResult::Card {
        source: card.0,
        session_id: card.1,
    }
}

pub(crate) fn resume_fold_outcome(
    fold: ResumeFold,
    visual_index: Option<usize>,
    state: &mut PickerState,
    entry_map: &[Option<PickerItem>],
    entries: Option<&[SessionPickerEntry]>,
    hits: Option<&[xai_grok_shell::extensions::session_search::SearchSessionHit]>,
) -> crate::app::app_view::InputOutcome {
    use crate::app::actions::Action;
    use crate::app::app_view::InputOutcome;
    match apply_resume_list_fold(fold, visual_index, state, entry_map, entries, hits) {
        ResumeFoldResult::Card { source, session_id } => {
            InputOutcome::Action(Action::ExpandSessionCard { source, session_id })
        }
        ResumeFoldResult::Changed | ResumeFoldResult::Unchanged => InputOutcome::Changed,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn at<'a, T>(xs: &'a [T], i: usize) -> &'a T {
        match xs.get(i) {
            Some(v) => v,
            None => panic!("index {i} out of {}", xs.len()),
        }
    }
    #[test]
    fn repo_name_from_cwd_two_components() {
        assert_eq!(repo_name_from_cwd("/home/user/fw/1"), "fw-1");
    }
    #[test]
    fn repo_name_from_cwd_standard_path() {
        assert_eq!(repo_name_from_cwd("/home/user/xai"), "user-xai");
    }
    #[test]
    fn repo_name_from_cwd_empty() {
        assert_eq!(repo_name_from_cwd(""), "unknown");
    }
    #[test]
    fn repo_name_from_cwd_deep_path() {
        assert_eq!(
            repo_name_from_cwd("/home/user/projects/rust/myapp"),
            "rust-myapp"
        );
    }
    #[test]
    fn repo_name_from_cwd_root() {
        assert_eq!(repo_name_from_cwd("/"), "/");
    }
    #[test]
    fn repo_name_from_cwd_single_dir() {
        assert_eq!(repo_name_from_cwd("/xai"), "xai");
    }
    /// Word-prefix resume match: separators are ignored, words match in any order, and a fragment inside a word does not.
    #[test]
    fn fuzzy_matches_session_uses_final_resume_rule() {
        assert!(fuzzy_matches_session("Rust-Check pipeline", "rust-check"));
        assert!(fuzzy_matches_session("Fix session picker", "picker"));
        assert!(fuzzy_matches_session("Fix login bug", "fix-login-bug"));
        assert!(fuzzy_matches_session("Fix login bug", "bug fix"));
        assert!(fuzzy_matches_session("anything", ""));
        assert!(
            !fuzzy_matches_session("rust-check", "rc"),
            "ordered-chars subsequence must no longer match"
        );
        assert!(
            !fuzzy_matches_session("Blog prefix cleanup", "log fix"),
            "log is not at the start of Blog"
        );
    }
    #[test]
    fn flat_resume_list_keeps_caller_order_without_repo_headers() {
        let entries = vec![make_entry("s0", "repo-b"), make_entry("s1", "repo-a")];
        let indices = vec![0, 1];
        let state = PickerState::default();
        let built = build_session_entry_data(&entries, &indices, &state, 80, OpenSessionRows::none());
        let fields: Vec<Vec<PickerField>> = built.iter().map(|_| Vec::new()).collect();
        let (rows, non_sel) = build_visible_picker_entries(
            false,
            &entries,
            &indices,
            &built,
            &fields,
            &state,
            Some("repo-a"),
        );
        assert!(
            rows.iter().all(|row| matches!(row, PickerEntry::Row(_))),
            "ungrouped resume list has no repo headers"
        );
        assert_eq!(non_sel, vec![false, false]);
        let (grouped, _) = build_visible_picker_entries(
            true,
            &entries,
            &indices,
            &built,
            &fields,
            &state,
            Some("repo-a"),
        );
        assert!(
            grouped
                .iter()
                .any(|row| matches!(row, PickerEntry::Header { .. }))
        );
    }
    /// Entries stamped as server search results for the live query skip the local title/id fuzzy match.
    /// The backend also matches message content, so a hit titled nothing like the query must survive filtering.
    #[test]
    fn effective_filter_query_skips_fuzzy_for_server_search_results() {
        let mut hit = make_entry("conv-content-1", "r");
        hit.summary = "Quarterly roadmap notes".into();
        let entries = vec![hit];
        assert!(
            filter_session_entries(
                Some(&entries),
                effective_filter_query("hit", None),
                SourceFilter::All,
            )
            .is_empty(),
            "unstamped entries keep the local fuzzy filter"
        );
        assert!(
            filter_session_entries(
                Some(&entries),
                effective_filter_query("hit", Some("older query")),
                SourceFilter::All,
            )
            .is_empty(),
            "a stale stamp (newer fetch in flight) keeps the local filter"
        );
        assert_eq!(
            filter_session_entries(
                Some(&entries),
                effective_filter_query("hit", Some("hit")),
                SourceFilter::All,
            ),
            vec![0],
            "server search results must render even with an unrelated title"
        );
        assert_eq!(effective_filter_query(" hit ", Some("hit")), "");
        assert_eq!(effective_filter_query("", None), "");
    }
    /// The `/resume` modal paints how many sessions are loaded above the list.
    #[test]
    fn resume_older_sessions_label_is_painted() {
        use ratatui::buffer::Buffer;
        use ratatui::layout::Rect;
        let area = Rect::new(0, 0, 100, 30);
        let mut buf = Buffer::empty(area);
        let theme = crate::theme::Theme::default();
        let mut state = PickerState::default();
        let mut window = crate::views::modal_window::ModalWindowState::new();
        let sessions = vec![make_entry("newer", "repo"), make_entry("older", "repo")];
        let mut ctx = crate::views::session_picker_surface::SessionPickerRenderCtx {
            state: &mut state,
            sessions: Some(&sessions),
            cwd: std::path::Path::new("/repo"),
            loading: false,
            pending_hint: None,
            shortcuts_area: None,
            content_results: None,
            content_loading: false,
            entries_query: None,
            tick: 0,
            grouped: false,
            source_filter: SourceFilter::Grok,
            pending_delete: false,
            chat_mode: false,
            open_sessions: OpenSessionRows::none(),
        };
        let _ = crate::views::session_picker_surface::render_session_picker(
            area,
            &mut buf,
            &theme,
            crate::views::session_picker_surface::SessionPickerRenderMode::Modal {
                window: &mut window,
                title: "Resume session",
            },
            &mut ctx,
        );
        let painted: String = (area.top()..area.bottom())
            .map(|y| {
                (area.left()..area.right())
                    .filter_map(|x| buf.cell((x, y)))
                    .map(|cell| cell.symbol())
                    .collect::<String>()
            })
            .collect::<Vec<_>>()
            .join("\n");
        assert!(
            painted.contains("2 sessions loaded"),
            "the resume modal must show how many sessions are loaded, got {painted}"
        );
    }

    fn paint_resume(
        area: ratatui::layout::Rect,
        sessions: Option<&[SessionPickerEntry]>,
        query: &str,
        entries_query: Option<&str>,
    ) -> (ratatui::buffer::Buffer, String) {
        use ratatui::buffer::Buffer;
        let mut buf = Buffer::empty(area);
        let theme = crate::theme::Theme::default();
        let mut state = PickerState::default();
        if !query.is_empty() {
            state.set_query(query);
        }
        let mut window = crate::views::modal_window::ModalWindowState::new();
        let mut ctx = crate::views::session_picker_surface::SessionPickerRenderCtx {
            state: &mut state,
            sessions,
            cwd: std::path::Path::new("/repo"),
            loading: false,
            pending_hint: None,
            shortcuts_area: None,
            content_results: None,
            content_loading: false,
            entries_query,
            tick: 0,
            grouped: false,
            source_filter: SourceFilter::Grok,
            pending_delete: false,
            chat_mode: false,
            open_sessions: OpenSessionRows::none(),
        };
        let _ = crate::views::session_picker_surface::render_session_picker(
            area,
            &mut buf,
            &theme,
            crate::views::session_picker_surface::SessionPickerRenderMode::Modal {
                window: &mut window,
                title: "Resume session",
            },
            &mut ctx,
        );
        let painted: String = (area.top()..area.bottom())
            .map(|y| {
                (area.left()..area.right())
                    .filter_map(|x| buf.cell((x, y)))
                    .map(|cell| cell.symbol())
                    .collect::<String>()
            })
            .collect::<Vec<_>>()
            .join("\n");
        (buf, painted)
    }

    /// An empty resume list names the directory. A search miss does not. A narrow box keeps the border (`v81-x25`).
    #[test]
    fn empty_resume_picker_names_the_directory_and_stays_inside_the_border() {
        use ratatui::layout::Rect;
        let wide = Rect::new(0, 0, 100, 30);
        let (_, empty) = paint_resume(wide, None, "", None);
        assert!(
            empty.contains("No sessions in this directory"),
            "empty browse must name the directory, got {empty}"
        );
        assert!(
            !empty.contains("No matches"),
            "an empty directory is not a search miss, got {empty}"
        );

        let sessions = vec![make_entry("alpha", "repo")];
        let (_, missed) = paint_resume(wide, Some(&sessions), "zzzz-absent", None);
        assert!(
            missed.contains("No matches"),
            "a query over real rows stays a miss, got {missed}"
        );
        assert!(
            !missed.contains("No sessions in this directory"),
            "a filtered list must not claim the directory is empty, got {missed}"
        );

        let none: &[SessionPickerEntry] = &[];
        let (_, searched) = paint_resume(wide, Some(none), "", Some("roadmap"));
        assert!(
            searched.contains("No matches"),
            "a server search that returned nothing stays a miss, got {searched}"
        );
        assert!(!searched.contains("No sessions in this directory"), "{searched}");

        let narrow = Rect::new(0, 0, 30, 20);
        let (buf, text) = paint_resume(narrow, None, "", None);
        assert!(
            text.contains("No sessions"),
            "the narrow line still says sessions, got {text}"
        );
        assert!(
            !text.contains("No sessions in this directory"),
            "the full sentence does not fit this box, got {text}"
        );
        assert!(
            text.contains('\u{2026}'),
            "the clipped line keeps an ellipsis, got {text}"
        );
        let right = narrow.width.saturating_sub(1);
        let msg_y = (narrow.top()..narrow.bottom()).find(|&y| {
            let row: String = (narrow.left()..narrow.right())
                .filter_map(|x| buf.cell((x, y)).map(|cell| cell.symbol().to_string()))
                .collect();
            row.contains("No sess")
        });
        let msg_y = msg_y.unwrap_or_else(|| panic!("message row missing:\n{text}"));
        let border = buf
            .cell((right, msg_y))
            .map(|cell| cell.symbol())
            .unwrap_or("");
        assert_eq!(
            border, "│",
            "row {msg_y} painted over the right border ({border:?}):\n{text}"
        );
    }

    #[test]
    fn titled_session_before_the_first_turn_shows_its_branch() {
        let mut entry = make_entry("titled", "repo");
        entry.summary = "Ship the list".into();
        entry.num_messages = 0;
        entry.branch = Some("feature/list".into());
        let state = PickerState::default();
        let built = build_session_entry_data(
            std::slice::from_ref(&entry),
            &[0],
            &state,
            80,
            OpenSessionRows::none(),
        );
        let shown = &built[0].summary;
        assert!(shown.contains("Ship the list"), "{shown}");
        assert!(shown.contains("feature/list"), "{shown}");
    }

    fn make_entry(id: &str, repo: &str) -> SessionPickerEntry {
        SessionPickerEntry {
            id: id.into(),
            summary: id.into(),
            updated_at: chrono::Utc::now(),
            created_at: chrono::Utc::now(),
            cwd: format!("/{repo}"),
            hostname: None,
            source: String::new(),
            model_id: None,
            num_messages: 0,
            last_active_at: None,
            branch: None,
            repo_name: repo.into(),
            worktree_label: None,
            last_turn_summary: None,
            last_recap: None,
            session_kind: None,
            card_detail: None,
        }
    }
    fn make_content_hit(
        session_id: &str,
    ) -> xai_grok_shell::extensions::session_search::SearchSessionHit {
        xai_grok_shell::extensions::session_search::SearchSessionHit {
            session_id: session_id.into(),
            summary: session_id.into(),
            cwd: "/r".into(),
            updated_at: chrono::Utc::now().to_rfc3339(),
            snippet: None,
            score: 1.0,
            matched_fields: vec![],
        }
    }
    /// Grouped entry map places repo headers and resolves mouse-click indices to the correct original session index.
    #[test]
    fn grouped_entry_map_resolves_correct_session() {
        let entries = vec![
            make_entry("s0", "repo-b"),
            make_entry("s1", "repo-a"),
            make_entry("s2", "repo-a"),
        ];
        let map = build_entry_map(
            Some(&entries),
            None,
            "",
            true,
            false,
            SourceFilter::All,
            None,
        );
        assert_eq!(map.len(), 5);
        assert!(map.first().is_some_and(Option::is_none), "repo-a header");
        assert!(
            matches!(
                map.get(1),
                Some(Some(PickerItem::Fuzzy { original_index: 1 }))
            ),
            "first session under repo-a"
        );
        assert!(
            matches!(
                map.get(2),
                Some(Some(PickerItem::Fuzzy { original_index: 2 }))
            ),
            "second session under repo-a"
        );
        assert!(map.get(3).is_some_and(Option::is_none), "repo-b header");
        assert!(
            matches!(
                map.get(4),
                Some(Some(PickerItem::Fuzzy { original_index: 0 }))
            ),
            "session under repo-b"
        );
        match map.get(1) {
            Some(Some(PickerItem::Fuzzy { original_index })) => {
                assert_eq!(*original_index, 1);
                assert_eq!(
                    entries.get(*original_index).map(|e| e.id.as_str()),
                    Some("s1")
                );
            }
            other => panic!("expected Fuzzy, got {other:?}"),
        }
        match map.get(4) {
            Some(Some(PickerItem::Fuzzy { original_index })) => {
                assert_eq!(*original_index, 0);
                assert_eq!(
                    entries.get(*original_index).map(|e| e.id.as_str()),
                    Some("s0")
                );
            }
            other => panic!("expected Fuzzy, got {other:?}"),
        }
    }
    /// Grouped entry map with content search results: deduplicates content hits that overlap fuzzy results.
    /// Places the content header after all repo groups and resolves content indices correctly.
    #[test]
    fn grouped_entry_map_with_content_results() {
        let entries = vec![make_entry("s0", "repo-a"), make_entry("s1", "repo-b")];
        let content_hits = vec![make_content_hit("s0"), make_content_hit("s_new")];
        let map = build_entry_map(
            Some(&entries),
            Some(&content_hits),
            "s",
            true,
            false,
            SourceFilter::All,
            None,
        );
        assert_eq!(map.len(), 6);
        assert!(at(&map, 0).is_none(), "repo-a header");
        assert!(matches!(
            at(&map, 1),
            Some(PickerItem::Fuzzy { original_index: 0 })
        ));
        assert!(at(&map, 2).is_none(), "repo-b header");
        assert!(matches!(
            at(&map, 3),
            Some(PickerItem::Fuzzy { original_index: 1 })
        ));
        assert!(at(&map, 4).is_none(), "content header");
        assert!(
            matches!(at(&map, 5), Some(PickerItem::Content { hit_index: 1 })),
            "s_new at content hit index 1 (s0 deduped)"
        );
    }
    /// An in-flight search with an EMPTY effective query (stamp matches live) appends no "Searching…" header row.
    /// A header that only one of the input map and the render has would shift row indices.
    #[test]
    fn grouped_entry_map_empty_query_with_loading_has_no_header() {
        let entries = vec![make_entry("s0", "r")];
        let map = build_entry_map(
            Some(&entries),
            None,
            "",
            true,
            true,
            SourceFilter::All,
            None,
        );
        assert_eq!(map.len(), 2, "repo header + row only, no content header");
        assert!(at(&map, 0).is_none(), "repo header");
        assert!(matches!(
            at(&map, 1),
            Some(PickerItem::Fuzzy { original_index: 0 })
        ));
    }
    /// Empty query in grouped mode must not include content results, matching the renderer's guard.
    #[test]
    fn grouped_entry_map_empty_query_excludes_content() {
        let entries = vec![make_entry("s0", "r")];
        let content_hits = vec![make_content_hit("s_new")];
        let map = build_entry_map(
            Some(&entries),
            Some(&content_hits),
            "",
            true,
            false,
            SourceFilter::All,
            None,
        );
        assert_eq!(map.len(), 2);
        assert!(at(&map, 0).is_none());
        assert!(matches!(
            at(&map, 1),
            Some(PickerItem::Fuzzy { original_index: 0 })
        ));
    }
    /// Flat entry map inserts the content header at the correct position and resolves rows like the old `to_virtual` mapping did.
    #[test]
    fn flat_entry_map_matches_to_virtual_semantics() {
        let entries = vec![make_entry("s0", "r"), make_entry("s1", "r")];
        let content_hits = vec![make_content_hit("s_content")];
        let map = build_entry_map(
            Some(&entries),
            Some(&content_hits),
            "",
            false,
            false,
            SourceFilter::All,
            None,
        );
        assert_eq!(map.len(), 2);
        assert!(matches!(
            at(&map, 0),
            Some(PickerItem::Fuzzy { original_index: 0 })
        ));
        assert!(matches!(
            at(&map, 1),
            Some(PickerItem::Fuzzy { original_index: 1 })
        ));
        let map = build_entry_map(
            Some(&entries),
            Some(&content_hits),
            "s",
            false,
            false,
            SourceFilter::All,
            None,
        );
        assert_eq!(map.len(), 4);
        assert!(matches!(
            at(&map, 0),
            Some(PickerItem::Fuzzy { original_index: 0 })
        ));
        assert!(matches!(
            at(&map, 1),
            Some(PickerItem::Fuzzy { original_index: 1 })
        ));
        assert!(at(&map, 2).is_none(), "content header");
        assert!(matches!(
            at(&map, 3),
            Some(PickerItem::Content { hit_index: 0 })
        ));
    }
    #[test]
    fn resume_list_folds_like_a_session_row() {
        let mut first = make_entry("one", "repo");
        first.source = "local".into();
        let mut second = make_entry("two", "repo");
        second.source = "local".into();
        let entries = vec![first, second];
        let map = vec![
            Some(PickerItem::Fuzzy { original_index: 0 }),
            Some(PickerItem::Fuzzy { original_index: 1 }),
        ];
        let mut state = PickerState::default();
        let card = |result: ResumeFoldResult| match result {
            ResumeFoldResult::Card { source, session_id } => (source, session_id),
            other => panic!("expected a card toggle, got {other:?}"),
        };
        assert!(matches!(
            apply_resume_list_fold(
                ResumeFold::Expand,
                Some(0),
                &mut state,
                &map,
                Some(&entries),
                None,
            ),
            ResumeFoldResult::Card { .. }
        ));
        state.expanded.insert(0);
        assert!(matches!(
            apply_resume_list_fold(
                ResumeFold::Expand,
                Some(0),
                &mut state,
                &map,
                Some(&entries),
                None,
            ),
            ResumeFoldResult::Unchanged
        ));
        assert_eq!(
            card(apply_resume_list_fold(
                ResumeFold::Collapse,
                Some(0),
                &mut state,
                &map,
                Some(&entries),
                None,
            )),
            ("local".into(), "one".into())
        );
        assert_eq!(
            card(apply_resume_list_fold(
                ResumeFold::Toggle,
                Some(1),
                &mut state,
                &map,
                Some(&entries),
                None,
            )),
            ("local".into(), "two".into())
        );
        apply_resume_list_fold(
            ResumeFold::ToggleAll,
            None,
            &mut state,
            &map,
            Some(&entries),
            None,
        );
        assert_eq!(state.expanded, HashSet::from([0, 1]));
        apply_resume_list_fold(
            ResumeFold::ToggleAll,
            None,
            &mut state,
            &map,
            Some(&entries),
            None,
        );
        assert!(state.expanded.is_empty(), "E collapses every row once all are open");
    }
    #[test]
    fn expand_all_mapped_session_items_uses_backing_indices() {
        let entries = vec![make_entry("zero", "repo-a"), make_entry("needle", "repo-b")];
        let hits = vec![make_content_hit("content")];
        let map = build_entry_map(
            Some(&entries),
            Some(&hits),
            "needle",
            true,
            false,
            SourceFilter::All,
            None,
        );
        let mut state = PickerState::default();
        state.set_query("needle");
        expand_all_mapped_session_items(&mut state, &map);
        assert_eq!(state.expanded, HashSet::from([1, CONTENT_EXPAND_OFFSET]),);
        assert!(!state.expanded.contains(&0), "group header is not an item");
    }
    #[test]
    fn foreign_id_does_not_suppress_native_content_result() {
        let mut foreign = make_entry("shared", "repo");
        foreign.source = "codex".into();
        let entries = vec![foreign];
        let hits = vec![make_content_hit("shared")];
        let flat = build_entry_map(
            Some(&entries),
            Some(&hits),
            "shared",
            false,
            false,
            SourceFilter::All,
            None,
        );
        assert!(matches!(
            flat.as_slice(),
            [
                Some(PickerItem::Fuzzy { original_index: 0 }),
                None,
                Some(PickerItem::Content { hit_index: 0 }),
            ]
        ));
        let grouped = build_entry_map(
            Some(&entries),
            Some(&hits),
            "shared",
            true,
            false,
            SourceFilter::All,
            None,
        );
        assert!(matches!(
            grouped.as_slice(),
            [
                None,
                Some(PickerItem::Fuzzy { original_index: 0 }),
                None,
                Some(PickerItem::Content { hit_index: 0 }),
            ]
        ));
        let state = PickerState::default();
        let content = build_content_entry_data(&hits, &entries, &[0], &state, 2, 80, OpenSessionRows::none());
        assert_eq!(content.len(), 1);
        assert_eq!(at(&content, 0).summary, "shared");
    }

    /// A content hit whose match sits past the old 80-column cut must still show that match,
    /// and the painted snippet must stay inside the list's description width.
    #[test]
    fn resume_search_snippet_keeps_the_match_inside_the_list() {
        use crate::views::picker::{PickerRow, render_picker_row};
        use ratatui::buffer::Buffer;
        use ratatui::layout::Rect;

        let preamble = "word ".repeat(30);
        let mut late = make_content_hit("late");
        late.summary = "Late".into();
        late.snippet = Some(format!("{preamble}[cargo] tail"));
        let cjk = "\u{8bed}".repeat(40);
        let mut wide = make_content_hit("wide");
        wide.summary = "Wide".into();
        wide.snippet = Some(format!("{cjk}[cargo]"));
        let state = PickerState::default();
        let hits = [late, wide];
        let content = build_content_entry_data(&hits, &[], &[], &state, 0, 24, OpenSessionRows::none());
        for (entry, label) in content.iter().zip(["late", "wide"]) {
            let preview = entry
                .snippet_preview
                .as_deref()
                .unwrap_or_else(|| panic!("{label} snippet missing"));
            assert!(
                preview.contains("cargo"),
                "{label} match was cut off: {preview}"
            );
            assert!(
                painted_snippet_width(preview) <= 24,
                "{label} snippet is wider than the list: {preview}"
            );
            let row = PickerRow {
                label: entry.summary.as_str(),
                right_label: "",
                selected: false,
                expanded: true,
                fields: &[],
                description_lines: std::slice::from_ref(&preview),
                summary_lines: &[],
                dimmed: false,
                indent: 1,
                badge: "match",
                badge_color: None,
                collapsible: true,
                underline_last_desc: false,
            };
            let list_width = 28u16;
            let area = Rect::new(0, 0, list_width, 4);
            let mut buf = Buffer::empty(area);
            render_picker_row(
                &mut buf,
                0,
                0,
                list_width,
                &crate::theme::Theme::default(),
                &row,
                false,
                None,
                4,
            );
            let painted: String = (0..area.height)
                .map(|y| {
                    (0..area.width)
                        .filter_map(|x| buf.cell((x, y)).map(|cell| cell.symbol().to_string()))
                        .collect::<String>()
                })
                .collect::<Vec<_>>()
                .join("\n");
            assert!(
                painted.contains("cargo"),
                "{label} match is not on the resume row:\n{painted}"
            );
        }
    }

    fn painted_snippet_width(snippet: &str) -> usize {
        use unicode_width::UnicodeWidthStr;
        let mut visible = String::new();
        let mut rest = snippet;
        while let Some(open) = rest.find('[') {
            let (head, after_open) = rest.split_at(open);
            visible.push_str(head);
            let Some(after_bracket) = after_open.strip_prefix('[') else {
                break;
            };
            if let Some(close) = after_bracket.find(']') {
                visible.push_str(&after_bracket[..close]);
                rest = &after_bracket[close + 1..];
            } else {
                visible.push('[');
                rest = after_bracket;
                break;
            }
        }
        visible.push_str(rest);
        UnicodeWidthStr::width(visible.as_str())
    }
    #[test]
    fn content_header_label_loading() {
        let label = build_content_header_label(true, false, 0);
        assert!(label.contains("Searching"));
    }
    #[test]
    fn content_header_label_has_rows() {
        let label = build_content_header_label(false, true, 0);
        assert_eq!(label, "Extended search results");
        assert!(
            label.len() < "Extended search results (remote and local sessions)".len(),
            "content hits sit under the shorter heading"
        );
    }
    #[test]
    fn content_header_label_empty() {
        let label = build_content_header_label(false, false, 0);
        assert!(label.is_empty());
    }

    /// A multi-line first prompt is clipped with the ellipsis on the Prompt row.
    #[test]
    fn multiline_prompt_keeps_its_ellipsis_on_the_prompt_row() {
        use crate::app::app_view::CardDetail;
        use crate::views::picker::{PickerField, PickerRow, render_picker_row};

        let mut entry = make_entry("s", "repo");
        entry.card_detail = Some(CardDetail {
            turn_count: 2,
            tool_call_count: 1,
            first_prompt_preview: "alpha beta\ngamma delta epsilon zeta eta theta iota kappa lambda mu nu xi omicron"
                .into(),
        });
        let mut state = PickerState::default();
        state.expanded.insert(0);
        let built = build_session_entry_data(
            std::slice::from_ref(&entry),
            &[0],
            &state,
            48,
            OpenSessionRows::none(),
        );
        let prompt = built[0]
            .field_data
            .iter()
            .find(|(label, _)| label == "Prompt")
            .expect("prompt field");
        assert!(
            prompt.1.contains('\u{2026}'),
            "a long multi-line prompt is clipped, got {:?}",
            prompt.1
        );
        let field = PickerField {
            label: "Prompt",
            value: &prompt.1,
        };
        let row = PickerRow {
            label: "Session",
            right_label: "3m",
            selected: false,
            expanded: true,
            fields: std::slice::from_ref(&field),
            description_lines: &[],
            summary_lines: &[],
            dimmed: false,
            indent: 0,
            badge: "",
            badge_color: None,
            collapsible: true,
            underline_last_desc: false,
        };
        let width = 40u16;
        let mut buf = ratatui::buffer::Buffer::empty(ratatui::layout::Rect::new(0, 0, width, 6));
        let theme = crate::theme::Theme::default();
        let rendered = render_picker_row(&mut buf, 0, 0, width, &theme, &row, false, None, 6);
        let rows: Vec<String> = (0..rendered.rows.max(3))
            .map(|y| {
                (0..width)
                    .filter_map(|x| buf.cell((x, y)).map(|cell| cell.symbol()))
                    .collect()
            })
            .collect();
        let prompt_row = rows
            .iter()
            .find(|row| row.contains("Prompt"))
            .unwrap_or_else(|| panic!("prompt row missing: {rows:?}"));
        assert!(
            prompt_row.contains('\u{2026}'),
            "ellipsis left the prompt row: {rows:?}"
        );
        assert_eq!(
            rows.iter().filter(|row| row.contains('\u{2026}')).count(),
            1,
            "ellipsis on more than the prompt row: {rows:?}"
        );
    }
    /// Empty entries list produces empty map.
    #[test]
    fn empty_entries_produces_empty_map() {
        let map = build_entry_map(None, None, "", true, false, SourceFilter::All, None);
        assert!(map.is_empty());
        let map = build_entry_map(Some(&[]), None, "", false, false, SourceFilter::All, None);
        assert!(map.is_empty());
    }
    #[test]
    fn source_filter_matches() {
        assert!(SourceFilter::Grok.matches("local", None));
        assert!(SourceFilter::Grok.matches("remote", None));
        assert!(SourceFilter::Grok.matches("both", None));
        assert!(SourceFilter::Grok.matches("conversation", None));
        assert!(!SourceFilter::Grok.matches("claude", None));
        assert!(!SourceFilter::Grok.matches("codex", None));
        assert!(!SourceFilter::Grok.matches("cursor", None));
        assert!(SourceFilter::All.matches("local", None));
        assert!(SourceFilter::All.matches("remote", None));
        assert!(SourceFilter::All.matches("both", None));
        assert!(SourceFilter::All.matches("claude", None));
        assert!(SourceFilter::All.matches("codex", None));
        assert!(SourceFilter::All.matches("cursor", None));
        assert!(SourceFilter::Local.matches("local", None));
        assert!(SourceFilter::Local.matches("both", None));
        assert!(!SourceFilter::Local.matches("remote", None));
        assert!(!SourceFilter::Local.matches("claude", None));
        assert!(SourceFilter::Remote.matches("remote", None));
        assert!(SourceFilter::Remote.matches("both", None));
        assert!(!SourceFilter::Remote.matches("local", None));
        assert!(!SourceFilter::Remote.matches("cursor", None));
        assert!(SourceFilter::All.matches("conversation", None));
        assert!(SourceFilter::Remote.matches("conversation", None));
        assert!(!SourceFilter::Local.matches("conversation", None));
        assert!(SourceFilter::External.matches("claude", None));
        assert!(SourceFilter::External.matches("codex", None));
        assert!(SourceFilter::External.matches("cursor", None));
        assert!(!SourceFilter::External.matches("local", None));
        assert!(!SourceFilter::External.matches("remote", None));
        assert!(!SourceFilter::External.matches("both", None));
        assert!(!SourceFilter::External.matches("conversation", None));
    }
    #[test]
    fn source_filter_cycles() {
        assert_eq!(SourceFilter::Grok.next(), SourceFilter::Headless);
        assert_eq!(SourceFilter::Headless.next(), SourceFilter::External);
        assert_eq!(SourceFilter::External.next(), SourceFilter::All);
        assert_eq!(SourceFilter::All.next(), SourceFilter::Local);
        assert_eq!(SourceFilter::Local.next(), SourceFilter::Remote);
        assert_eq!(SourceFilter::Remote.next(), SourceFilter::Grok);
        assert_eq!(SourceFilter::default(), SourceFilter::Grok);
    }
    #[test]
    fn source_filter_filters_entries() {
        fn entry_with_source(id: &str, source: &str) -> SessionPickerEntry {
            let mut e = make_entry(id, "r");
            e.source = source.into();
            e
        }
        let mut entries = vec![
            entry_with_source("s0", "local"),
            entry_with_source("s1", "remote"),
            entry_with_source("s2", "both"),
            entry_with_source("s3", "claude"),
            entry_with_source("s4", "codex"),
            entry_with_source("s5", "cursor"),
            entry_with_source("s6", "local"),
        ];
        if let Some(slot) = entries.get_mut(6) {
            slot.session_kind = Some("headless".into());
        }
        let grok = filter_session_entries(Some(&entries), "", SourceFilter::Grok);
        assert_eq!(grok, vec![0, 1, 2]);
        let headless = filter_session_entries(Some(&entries), "", SourceFilter::Headless);
        assert_eq!(headless, vec![6]);
        let all = filter_session_entries(Some(&entries), "", SourceFilter::All);
        assert_eq!(all, vec![0, 1, 2, 3, 4, 5]);
        let local = filter_session_entries(Some(&entries), "", SourceFilter::Local);
        assert_eq!(local, vec![0, 2]);
        let remote = filter_session_entries(Some(&entries), "", SourceFilter::Remote);
        assert_eq!(remote, vec![1, 2]);
        let external = filter_session_entries(Some(&entries), "", SourceFilter::External);
        assert_eq!(external, vec![3, 4, 5]);
    }
    #[test]
    fn source_filter_empty_and_unknown_source() {
        assert!(SourceFilter::Grok.matches("", None));
        assert!(SourceFilter::All.matches("", None));
        assert!(!SourceFilter::Local.matches("", None));
        assert!(!SourceFilter::Remote.matches("", None));
        assert!(!SourceFilter::External.matches("", None));
        assert!(SourceFilter::Grok.matches("unknown", None));
        assert!(SourceFilter::All.matches("unknown", None));
        assert!(!SourceFilter::Local.matches("unknown", None));
        assert!(!SourceFilter::Remote.matches("unknown", None));
        assert!(!SourceFilter::External.matches("unknown", None));
    }
    #[test]
    fn source_filter_is_active() {
        assert!(!SourceFilter::Grok.is_active());
        assert!(SourceFilter::Headless.is_active());
        assert!(SourceFilter::Local.is_active());
        assert!(SourceFilter::Remote.is_active());
        assert!(SourceFilter::External.is_active());
        assert!(SourceFilter::All.is_active());
    }
    #[test]
    fn hidden_external_hint_visibility() {
        fn entry_with_source(id: &str, source: &str) -> SessionPickerEntry {
            let mut e = make_entry(id, "r");
            e.source = source.into();
            e
        }
        let entries = vec![
            entry_with_source("s0", "local"),
            entry_with_source("s1", "claude"),
            entry_with_source("s2", "codex"),
        ];
        assert!(hidden_external_hint(Some(&entries), SourceFilter::Grok).is_none());
        assert!(hidden_external_hint(Some(&entries), SourceFilter::Local).is_none());
        assert!(hidden_external_hint(Some(&entries), SourceFilter::Remote).is_none());
        assert!(hidden_external_hint(Some(&entries), SourceFilter::Headless).is_some());
        assert!(hidden_external_hint(Some(&entries), SourceFilter::External).is_none());
        assert!(hidden_external_hint(Some(&entries), SourceFilter::All).is_none());
        let native = vec![entry_with_source("s0", "local")];
        assert!(hidden_external_hint(Some(&native), SourceFilter::Headless).is_none());
        assert!(hidden_external_hint(None, SourceFilter::Headless).is_none());
    }
    /// The expanded resume card shows the recap and last-turn summary when present, and omits those rows when absent.
    #[test]
    fn expanded_card_shows_recap_and_last_turn_when_present() {
        let mut entry = make_entry("s_recap", "repo");
        entry.source = "local".into();
        entry.last_recap = Some("Where we left off: auth refactor".into());
        entry.last_turn_summary = Some("Wired retries into billing".into());
        let mut state = PickerState::default();
        state.expanded.insert(0);
        let built = build_session_entry_data(&[entry], &[0], &state, 80, OpenSessionRows::none());
        let has = |label: &str, value: &str| {
            at(&built, 0)
                .field_data
                .iter()
                .any(|(l, v)| l == label && v.contains(value))
        };
        assert!(has("Recap", "auth refactor"), "recap row missing");
        assert!(has("Last turn", "billing"), "last-turn row missing");
        let bare = make_entry("s_bare", "repo");
        let mut state = PickerState::default();
        state.expanded.insert(0);
        let built = build_session_entry_data(&[bare], &[0], &state, 80, OpenSessionRows::none());
        assert!(
            !at(&built, 0)
                .field_data
                .iter()
                .any(|(l, _)| l == "Recap" || l == "Last turn"),
            "recap/last-turn rows must be omitted when absent"
        );
    }
    #[test]
    fn foreign_entry_uses_source_badge_and_has_no_detail_expansion() {
        let mut entry = make_entry("foreign", "repo");
        entry.source = "codex".into();
        let mut state = PickerState::default();
        state.expanded.insert(0);
        let built = build_session_entry_data(&[entry], &[0], &state, 80, OpenSessionRows::none());
        assert_eq!(at(&built, 0).badge, "codex");
        assert!(!at(&built, 0).collapsible);
        assert!(!at(&built, 0).is_expanded);
        assert!(at(&built, 0).field_data.is_empty());
    }
    /// `open` is painted only for a tab Enter would switch to. A loaded id in the other lane, a
    /// non-replaying placeholder, and a foreign row stay unmarked.
    #[test]
    fn open_session_badge_marks_only_tabs_enter_would_switch_to() {
        use crate::app::agent_view::test_agent_view;
        use crate::scrollback::EntryId;

        let build_id = "sess-build";
        let chat_id = "sess-chat";
        let closed_id = "sess-closed";
        let placeholder_id = "sess-placeholder";
        let replay_id = "sess-replay";
        let cwd = std::path::PathBuf::from("/repo");

        let mut build = test_agent_view(Some(build_id), cwd.clone());
        build.conversation_entry = false;
        let mut chat = test_agent_view(Some(chat_id), cwd.clone());
        chat.conversation_entry = true;
        let mut placeholder = test_agent_view(Some(placeholder_id), cwd.clone());
        placeholder.conversation_entry = false;
        placeholder.loading_placeholder_id = Some(EntryId::new(1));
        placeholder.session.loading_replay = false;
        let mut replay = test_agent_view(Some(replay_id), cwd.clone());
        replay.conversation_entry = false;
        replay.loading_placeholder_id = Some(EntryId::new(2));
        replay.session.loading_replay = true;
        let unnamed = test_agent_view(None, cwd);

        let tabs = crate::app::workspace_sync::open_picker_tabs([
            &build,
            &chat,
            &placeholder,
            &replay,
            &unnamed,
        ]);
        assert!(
            tabs.iter()
                .any(|tab| tab.session_id == build_id && !tab.conversation_entry),
            "build tab {tabs:?}"
        );
        assert!(
            tabs.iter()
                .any(|tab| tab.session_id == chat_id && tab.conversation_entry),
            "chat tab {tabs:?}"
        );
        assert!(
            tabs.iter()
                .any(|tab| tab.session_id == replay_id && !tab.conversation_entry),
            "a replaying placeholder stays focusable {tabs:?}"
        );
        assert!(
            !tabs.iter().any(|tab| tab.session_id == placeholder_id),
            "a non-replaying placeholder is not a switch target {tabs:?}"
        );
        assert_eq!(tabs.len(), 3, "{tabs:?}");

        fn local(id: &str) -> SessionPickerEntry {
            let mut entry = make_entry(id, "repo");
            entry.source = "local".into();
            entry
        }
        fn painted(
            entry: &SessionPickerEntry,
            tabs: &[OpenPickerTab],
            host: PickerFocusHost,
        ) -> SessionEntryData {
            let open = OpenSessionRows { tabs, host };
            build_session_entry_data(
                std::slice::from_ref(entry),
                &[0],
                &PickerState::default(),
                80,
                open,
            )
            .into_iter()
            .next()
            .expect("one row")
        }
        fn content_painted(
            hit: &xai_grok_shell::extensions::session_search::SearchSessionHit,
            entries: &[SessionPickerEntry],
            tabs: &[OpenPickerTab],
            host: PickerFocusHost,
        ) -> SessionEntryData {
            let open = OpenSessionRows { tabs, host };
            build_content_entry_data(
                std::slice::from_ref(hit),
                entries,
                &[],
                &PickerState::default(),
                0,
                40,
                open,
            )
            .into_iter()
            .next()
            .expect("content row")
        }

        let resume_build = PickerFocusHost::AgentResume {
            sticky_chat: false,
            history_as_build: false,
        };
        let resume_chat = PickerFocusHost::AgentResume {
            sticky_chat: true,
            history_as_build: false,
        };
        let resume_bypass = PickerFocusHost::AgentResume {
            sticky_chat: true,
            history_as_build: true,
        };
        let build_row = local(build_id);
        let chat_local = local(chat_id);
        let closed = painted(&local(closed_id), &tabs, resume_build);
        assert_eq!(closed.badge_label, "");
        assert_eq!(closed.open_badge, "");

        let open_build = painted(&build_row, &tabs, resume_build);
        assert_eq!(open_build.badge, "");
        assert_eq!(open_build.open_badge, OPEN_SESSION_BADGE);
        assert_eq!(open_build.badge_label, "open");
        assert_eq!(painted(&chat_local, &tabs, resume_build).badge_label, "");
        assert_eq!(painted(&local(placeholder_id), &tabs, resume_build).badge_label, "");
        assert_eq!(painted(&local(replay_id), &tabs, resume_build).badge_label, "open");

        assert_eq!(painted(&chat_local, &tabs, resume_chat).badge_label, "open");
        assert_eq!(painted(&build_row, &tabs, resume_chat).badge_label, "");

        #[cfg(feature = "local-workspace")]
        {
            assert_eq!(painted(&build_row, &tabs, resume_bypass).badge_label, "open");
            assert_eq!(painted(&chat_local, &tabs, resume_bypass).badge_label, "");
        }
        #[cfg(not(feature = "local-workspace"))]
        {
            assert_eq!(painted(&chat_local, &tabs, resume_bypass).badge_label, "open");
            assert_eq!(painted(&build_row, &tabs, resume_bypass).badge_label, "");
        }

        let mut foreign = local(build_id);
        foreign.source = "codex".into();
        let foreign_row = painted(&foreign, &tabs, resume_build);
        assert_eq!(foreign_row.badge, "codex");
        assert_eq!(foreign_row.open_badge, "");
        assert_eq!(foreign_row.badge_label, "codex");

        let mut conversation = local(chat_id);
        conversation.source = "conversation".into();
        let conversation_row = painted(&conversation, &tabs, resume_build);
        assert_eq!(conversation_row.badge, "chat");
        assert_eq!(conversation_row.open_badge, OPEN_SESSION_BADGE);
        assert_eq!(conversation_row.badge_label, "chat open");

        let mut conversation_on_build = local(build_id);
        conversation_on_build.source = "conversation".into();
        let mismatch = painted(&conversation_on_build, &tabs, resume_build);
        assert_eq!(mismatch.badge, "chat");
        assert_eq!(mismatch.badge_label, "chat");

        let dashboard = PickerFocusHost::Dashboard { sticky_chat: true };
        #[cfg(feature = "local-workspace")]
        {
            assert_eq!(painted(&build_row, &tabs, dashboard).badge_label, "open");
            assert_eq!(painted(&chat_local, &tabs, dashboard).badge_label, "");
            assert_eq!(painted(&conversation, &tabs, dashboard).badge_label, "chat");
        }
        #[cfg(not(feature = "local-workspace"))]
        {
            assert_eq!(painted(&chat_local, &tabs, dashboard).badge_label, "open");
            assert_eq!(painted(&build_row, &tabs, dashboard).badge_label, "");
            assert_eq!(
                painted(&conversation, &tabs, dashboard).badge_label,
                "chat open"
            );
        }

        let welcome = PickerFocusHost::Welcome {
            sticky_chat: true,
            history_as_build: false,
        };
        #[cfg(feature = "local-workspace")]
        {
            assert_eq!(painted(&build_row, &tabs, welcome).badge_label, "open");
            assert_eq!(painted(&chat_local, &tabs, welcome).badge_label, "");
            assert_eq!(
                painted(&conversation, &tabs, welcome).badge_label,
                "chat open"
            );
        }
        #[cfg(not(feature = "local-workspace"))]
        {
            assert_eq!(painted(&chat_local, &tabs, welcome).badge_label, "open");
            assert_eq!(painted(&build_row, &tabs, welcome).badge_label, "");
        }

        let fields: Vec<Vec<PickerField>> = vec![Vec::new()];
        let visible_entry = build_row.clone();
        let visible_built = painted(&visible_entry, &tabs, resume_build);
        let (rows, _) = build_visible_picker_entries(
            false,
            std::slice::from_ref(&visible_entry),
            &[0],
            std::slice::from_ref(&visible_built),
            &fields,
            &PickerState::default(),
            None,
        );
        assert!(
            matches!(rows.first(), Some(PickerEntry::Row(row)) if row.badge == "open"),
            "the visible picker row must carry the open badge"
        );

        let mut hit = make_content_hit(build_id);
        hit.snippet = Some("found the token".into());
        let catalog = vec![build_row.clone(), conversation.clone()];
        let content = content_painted(&hit, &catalog, &tabs, resume_build);
        assert_eq!(content.badge, "match");
        assert_eq!(content.badge_label, "match open");
        let mut closed_hit = make_content_hit(closed_id);
        closed_hit.snippet = Some("found the token".into());
        assert_eq!(
            content_painted(&closed_hit, &catalog, &tabs, resume_build).badge_label,
            "match"
        );
        let mut bare_hit = make_content_hit(build_id);
        bare_hit.snippet = None;
        assert_eq!(
            content_painted(&bare_hit, &catalog, &tabs, resume_build).badge_label,
            "open"
        );
        let mut chat_hit = make_content_hit(chat_id);
        chat_hit.snippet = Some("found the token".into());
        assert_eq!(
            content_painted(&chat_hit, &catalog, &tabs, resume_build).badge_label,
            "match open"
        );

        let mut already = local(build_id);
        already.summary = "zephyr-lane-already".into();
        let mut absent = local(closed_id);
        absent.summary = "zephyr-lane-closed".into();
        let sessions = vec![already, absent];
        let area = ratatui::layout::Rect::new(0, 0, 100, 30);
        let mut buf = ratatui::buffer::Buffer::empty(area);
        let theme = crate::theme::Theme::default();
        let mut state = PickerState::default();
        let mut window = crate::views::modal_window::ModalWindowState::new();
        let open = OpenSessionRows {
            tabs: &tabs,
            host: resume_build,
        };
        let mut ctx = crate::views::session_picker_surface::SessionPickerRenderCtx {
            state: &mut state,
            sessions: Some(&sessions),
            cwd: std::path::Path::new("/repo"),
            loading: false,
            pending_hint: None,
            shortcuts_area: None,
            content_results: None,
            content_loading: false,
            entries_query: None,
            tick: 0,
            grouped: false,
            source_filter: SourceFilter::Grok,
            pending_delete: false,
            chat_mode: false,
            open_sessions: open,
        };
        let _ = crate::views::session_picker_surface::render_session_picker(
            area,
            &mut buf,
            &theme,
            crate::views::session_picker_surface::SessionPickerRenderMode::Modal {
                window: &mut window,
                title: "Resume session",
            },
            &mut ctx,
        );
        let painted_rows: Vec<String> = (area.top()..area.bottom())
            .map(|y| {
                (area.left()..area.right())
                    .filter_map(|x| buf.cell((x, y)))
                    .map(|cell| cell.symbol())
                    .collect()
            })
            .collect();
        let already_line = painted_rows
            .iter()
            .find(|line| line.contains("zephyr-lane-already"))
            .unwrap_or_else(|| panic!("missing open row:\n{}", painted_rows.join("\n")));
        assert!(
            already_line.contains("open"),
            "the focusable row must paint open, got {already_line}"
        );
        let closed_line = painted_rows
            .iter()
            .find(|line| line.contains("zephyr-lane-closed"))
            .unwrap_or_else(|| panic!("missing closed row:\n{}", painted_rows.join("\n")));
        assert!(
            !closed_line.contains("open"),
            "a closed row must not paint open, got {closed_line}"
        );
    }
    #[test]
    fn source_filter_combined_with_text_query() {
        fn entry_with_source(id: &str, source: &str) -> SessionPickerEntry {
            let mut e = make_entry(id, "r");
            e.source = source.into();
            e
        }
        let entries = vec![
            entry_with_source("alpha", "local"),
            entry_with_source("beta", "remote"),
            entry_with_source("gamma", "both"),
        ];
        let result = filter_session_entries(Some(&entries), "alpha", SourceFilter::Local);
        assert_eq!(result, vec![0]);
        let result = filter_session_entries(Some(&entries), "alpha", SourceFilter::Remote);
        assert!(result.is_empty());
        let result = filter_session_entries(Some(&entries), "", SourceFilter::Local);
        assert_eq!(result, vec![0, 2]);
    }
    #[test]
    fn grouped_entry_map_with_source_filter() {
        fn entry_with_source(id: &str, repo: &str, source: &str) -> SessionPickerEntry {
            let mut e = make_entry(id, repo);
            e.source = source.into();
            e
        }
        let entries = vec![
            entry_with_source("s0", "repo-a", "local"),
            entry_with_source("s1", "repo-a", "remote"),
            entry_with_source("s2", "repo-b", "both"),
        ];
        let map = build_entry_map(
            Some(&entries),
            None,
            "",
            true,
            false,
            SourceFilter::Local,
            None,
        );
        assert_eq!(map.len(), 4);
        assert!(at(&map, 0).is_none());
        assert!(matches!(
            at(&map, 1),
            Some(PickerItem::Fuzzy { original_index: 0 })
        ));
        assert!(at(&map, 2).is_none());
        assert!(matches!(
            at(&map, 3),
            Some(PickerItem::Fuzzy { original_index: 2 })
        ));
        let map = build_entry_map(
            Some(&entries),
            None,
            "",
            true,
            false,
            SourceFilter::Remote,
            None,
        );
        assert_eq!(map.len(), 4);
        assert!(at(&map, 0).is_none());
        assert!(matches!(
            at(&map, 1),
            Some(PickerItem::Fuzzy { original_index: 1 })
        ));
        assert!(at(&map, 2).is_none());
        assert!(matches!(
            at(&map, 3),
            Some(PickerItem::Fuzzy { original_index: 2 })
        ));
    }
    /// `current_repo` pins the matching group to the top; remaining groups stay alphabetical.
    /// Without it, groups are purely alphabetical.
    #[test]
    fn grouped_entry_map_pins_current_repo_first() {
        let entries = vec![
            make_entry("s0", "repo-a"),
            make_entry("s1", "repo-b"),
            make_entry("s2", "repo-c"),
        ];
        let map = build_entry_map(
            Some(&entries),
            None,
            "",
            true,
            false,
            SourceFilter::All,
            Some("repo-c"),
        );
        assert_eq!(map.len(), 6);
        assert!(at(&map, 0).is_none(), "repo-c header pinned first");
        assert!(matches!(
            at(&map, 1),
            Some(PickerItem::Fuzzy { original_index: 2 })
        ));
        assert!(at(&map, 2).is_none(), "repo-a header");
        assert!(matches!(
            at(&map, 3),
            Some(PickerItem::Fuzzy { original_index: 0 })
        ));
        assert!(at(&map, 4).is_none(), "repo-b header");
        assert!(matches!(
            at(&map, 5),
            Some(PickerItem::Fuzzy { original_index: 1 })
        ));
        let map = build_entry_map(
            Some(&entries),
            None,
            "",
            true,
            false,
            SourceFilter::All,
            Some("repo-zzz"),
        );
        assert!(at(&map, 0).is_none(), "repo-a header");
        assert!(matches!(
            at(&map, 1),
            Some(PickerItem::Fuzzy { original_index: 0 })
        ));
    }
    #[test]
    fn session_id_for_direct_load_accepts_uuid_only() {
        let sid = "019fb61a-85a5-7ba0-a4ec-24647dca1893";
        assert_eq!(session_id_for_direct_load(sid), Some(sid));
        assert_eq!(session_id_for_direct_load(&format!("  {sid}  ")), Some(sid));
        assert_eq!(session_id_for_direct_load("not-a-uuid"), None);
        assert_eq!(session_id_for_direct_load(""), None);
        assert_eq!(session_id_for_direct_load("pasted garbage!!!"), None);
        assert_eq!(session_id_for_direct_load("hello\nworld"), None);
        assert_eq!(session_id_for_direct_load(&format!("{sid}\nextra")), None);
    }
}
