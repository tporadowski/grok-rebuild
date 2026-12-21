//! Conversation rewind dispatchers and prompt-entry lookup helpers.

use super::ctx::NO_SESSION_NOTICE;
use crate::app::actions::Effect;
use crate::app::agent::AgentId;
use crate::app::app_view::{ActiveView, AppView};
use crate::scrollback::block::RenderBlock;
use crate::scrollback::state::ScrollbackState;
use crate::views::prompt_widget::{PromptWidget, StashedPrompt};
use crate::views::rewind::{RewindPhase, RewindPointInfo, RewindState};

/// Positional counting skips every interjection, including an indexed steer.
/// That steer is a rewind target through its own `prompt_index` (`shell_prompt_index_at`), not through this count.
/// Known approximation: an interjection the shell converted into its own `interject-fallback-` turn IS shell-numbered.
/// The positional fallback thus under-counts around it until a resume replays it as an indexed prompt.
fn is_indexed_user_prompt(block: &RenderBlock) -> bool {
    matches!(block, RenderBlock::UserPrompt(b) if !b.is_interjection)
}

fn stash_prompt(prompt: &mut PromptWidget) -> Option<StashedPrompt> {
    if prompt.text().is_empty() {
        None
    } else {
        Some(prompt.stash())
    }
}

pub(in crate::app) fn shell_prompt_index_at(
    scrollback: &ScrollbackState,
    entry_idx: usize,
) -> Option<usize> {
    for idx in (0..=entry_idx).rev() {
        if let Some(e) = scrollback.get(idx)
            && let RenderBlock::UserPrompt(ref block) = e.block
        {
            // The selected indexed steer is its own rewind point.
            // Any other interjection still belongs to the enclosing turn.
            if block.is_interjection {
                if idx == entry_idx
                    && let Some(pi) = block.prompt_index
                {
                    return Some(pi);
                }
                continue;
            }
            if let Some(pi) = block.prompt_index {
                return Some(pi);
            }
            let count = (0..=idx)
                .filter(|&i| {
                    scrollback
                        .get(i)
                        .is_some_and(|e2| is_indexed_user_prompt(&e2.block))
                })
                .count();
            return if count > 0 { Some(count - 1) } else { None };
        }
    }
    None
}

pub(in crate::app) fn find_user_prompt_entry_for_shell_index(
    scrollback: &ScrollbackState,
    target_prompt_index: usize,
) -> Option<usize> {
    for idx in (0..scrollback.len()).rev() {
        if let Some(entry) = scrollback.get(idx)
            && let RenderBlock::UserPrompt(ref block) = entry.block
            && block.prompt_index == Some(target_prompt_index)
        {
            return Some(idx);
        }
    }
    let mut count = 0usize;
    for idx in 0..scrollback.len() {
        if let Some(e) = scrollback.get(idx)
            && is_indexed_user_prompt(&e.block)
        {
            if count == target_prompt_index {
                return Some(idx);
            }
            count += 1;
        }
    }
    None
}

pub(super) fn dispatch_rewind(app: &mut AppView) -> Vec<Effect> {
    let ActiveView::Agent(id) = app.active_view else {
        return vec![];
    };
    let Some(agent) = app.agents.get_mut(&id) else {
        return vec![];
    };
    let Some(session_id) = agent.session.session_id.clone() else {
        app.show_toast(NO_SESSION_NOTICE);
        return vec![];
    };

    // Rewind takes input priority over the `/jump` picker; close a lingering one first so it can't reappear (stale) after rewind finishes
    agent.dismiss_jump_picker();

    let selected_idx = agent.scrollback.selected();
    let selected_shell_idx =
        selected_idx.and_then(|idx| shell_prompt_index_at(&agent.scrollback, idx));

    if agent.session.state.is_busy() {
        let anchor = agent.scrollback.len().saturating_sub(1);
        let draft = stash_prompt(&mut agent.prompt);
        agent.rewind_state = Some(RewindState::new_cancel_offer(
            anchor,
            draft,
            selected_shell_idx,
        ));
        return vec![];
    }

    let draft = stash_prompt(&mut agent.prompt);
    agent.rewind_state = Some(RewindState {
        phase: RewindPhase::Loading,
        anchor_entry_idx: selected_idx.unwrap_or(0),
        stashed_draft: draft,
        selected_prompt_index: selected_shell_idx,
    });

    vec![Effect::FetchRewindPoints {
        agent_id: id,
        session_id,
    }]
}

pub(super) fn dispatch_rewind_show_picker(app: &mut AppView) -> Vec<Effect> {
    let ActiveView::Agent(id) = app.active_view else {
        return vec![];
    };
    let Some(agent) = app.agents.get_mut(&id) else {
        return vec![];
    };
    let Some(session_id) = agent.session.session_id.clone() else {
        app.show_toast(NO_SESSION_NOTICE);
        return vec![];
    };

    // Rewind takes input priority over the `/jump` picker; close a lingering one first so it can't reappear (stale) after rewind finishes
    agent.dismiss_jump_picker();

    if agent.session.state.is_busy() {
        let anchor = agent.scrollback.len().saturating_sub(1);
        let draft = stash_prompt(&mut agent.prompt);
        agent.rewind_state = Some(RewindState::new_cancel_offer(anchor, draft, None));
        return vec![];
    }

    let draft = stash_prompt(&mut agent.prompt);
    agent.rewind_state = Some(RewindState {
        phase: RewindPhase::Loading,
        anchor_entry_idx: 0,
        stashed_draft: draft,
        selected_prompt_index: None,
    });

    vec![Effect::FetchRewindPoints {
        agent_id: id,
        session_id,
    }]
}

pub(super) fn dispatch_rewind_picker_select(app: &mut AppView, prompt_index: usize) -> Vec<Effect> {
    let ActiveView::Agent(id) = app.active_view else {
        return vec![];
    };
    let confirm = app.current_ui.confirm_before_rewind_enabled();
    let Some(agent) = app.agents.get_mut(&id) else {
        return vec![];
    };

    let point = agent.rewind_points.as_ref().and_then(
        |pts: &Vec<crate::views::rewind::RewindPointInfo>| {
            pts.iter().find(|p| p.prompt_index == prompt_index)
        },
    );
    let preview = point.and_then(|p| p.prompt_preview.clone());

    let anchor = find_user_prompt_entry_for_shell_index(&agent.scrollback, prompt_index);
    if let Some(entry_idx) = anchor {
        agent.scrollback.set_selected(Some(entry_idx));
    }

    let draft = agent.rewind_state.take().and_then(|s| s.stashed_draft);
    begin_rewind(
        agent,
        id,
        prompt_index,
        anchor.unwrap_or(0),
        draft,
        preview,
        confirm,
    )
}

pub(super) fn dispatch_rewind_cancel_offer(app: &mut AppView) -> Vec<Effect> {
    let ActiveView::Agent(id) = app.active_view else {
        return vec![];
    };
    let Some(agent) = app.agents.get_mut(&id) else {
        return vec![];
    };
    let Some(session_id) = agent.session.session_id.clone() else {
        return vec![];
    };

    let anchor = agent
        .rewind_state
        .as_ref()
        .map(|s| s.anchor_entry_idx)
        .unwrap_or(0);
    let selected = agent
        .rewind_state
        .as_ref()
        .and_then(|s| s.selected_prompt_index);
    let draft = agent.rewind_state.take().and_then(|s| s.stashed_draft);
    agent.rewind_state = Some(RewindState {
        phase: RewindPhase::Loading,
        anchor_entry_idx: anchor,
        stashed_draft: draft,
        selected_prompt_index: selected,
    });
    vec![Effect::CancelTurnThenFetchRewindPoints {
        agent_id: id,
        session_id,
    }]
}

pub(super) fn dispatch_rewind_confirm(app: &mut AppView, target: usize) -> Vec<Effect> {
    let ActiveView::Agent(id) = app.active_view else {
        return vec![];
    };
    let Some(agent) = app.agents.get_mut(&id) else {
        return vec![];
    };
    let anchor = agent
        .rewind_state
        .as_ref()
        .map(|s| s.anchor_entry_idx)
        .unwrap_or(0);
    let draft = agent.rewind_state.take().and_then(|s| s.stashed_draft);
    enter_executing(agent, id, target, anchor, draft)
}

/// "Yes, and don't ask again": quiet-persist confirm-before-rewind off, then execute.
/// No settings checkmark toast; success/toast comes from the rewind itself.
pub(super) fn dispatch_rewind_confirm_never_ask(app: &mut AppView, target: usize) -> Vec<Effect> {
    let mut effects = Vec::new();
    let prev = app.current_ui.confirm_before_rewind_enabled();
    if prev {
        super::settings::setters::set_confirm_before_rewind_inner(app, false);
        super::settings::ui::refresh_open_settings_modals(app);
        effects.push(Effect::PersistSetting {
            key: "confirm_before_rewind",
            value: crate::settings::SettingValue::Bool(false),
            rollback_value: crate::settings::SettingValue::Bool(true),
        });
    }
    effects.extend(dispatch_rewind_confirm(app, target));
    effects
}

pub(super) fn dispatch_rewind_dismiss(app: &mut AppView) -> Vec<Effect> {
    let ActiveView::Agent(id) = app.active_view else {
        return vec![];
    };
    let Some(agent) = app.agents.get_mut(&id) else {
        return vec![];
    };
    let draft = agent.rewind_state.take().and_then(|s| s.stashed_draft);
    if let Some(d) = draft {
        agent.prompt.restore(d);
    }
    agent.rewind_points = None;
    vec![]
}

pub(super) fn dispatch_rewind_dismiss_error(app: &mut AppView) -> Vec<Effect> {
    dispatch_rewind_dismiss(app)
}

/// Enter `Executing` and emit `RewindExecute` (shared by confirm Yes and immediate execute when confirm-before-rewind is off).
fn enter_executing(
    agent: &mut crate::app::agent_view::AgentView,
    agent_id: AgentId,
    target: usize,
    anchor: usize,
    draft: Option<StashedPrompt>,
) -> Vec<Effect> {
    let Some(session_id) = agent.session.session_id.clone() else {
        if let Some(d) = draft {
            agent.prompt.restore(d);
        }
        agent.rewind_state = None;
        agent.rewind_points = None;
        return vec![];
    };
    agent.rewind_state = Some(RewindState {
        phase: RewindPhase::Executing {
            target_prompt_index: target,
        },
        anchor_entry_idx: anchor,
        stashed_draft: draft,
        selected_prompt_index: None,
    });
    vec![Effect::RewindExecute {
        agent_id,
        session_id,
        target_prompt_index: target,
    }]
}

/// When `confirm` is true, open the confirm dialog for any target; otherwise execute immediately.
fn begin_rewind(
    agent: &mut crate::app::agent_view::AgentView,
    agent_id: AgentId,
    target: usize,
    anchor: usize,
    draft: Option<StashedPrompt>,
    prompt_preview: Option<String>,
    confirm: bool,
) -> Vec<Effect> {
    if confirm {
        agent.rewind_state = Some(RewindState {
            phase: RewindPhase::Confirm {
                target_prompt_index: target,
                active_idx: 0,
                prompt_preview,
            },
            anchor_entry_idx: anchor,
            stashed_draft: draft,
            selected_prompt_index: Some(target),
        });
        return vec![];
    }
    enter_executing(agent, agent_id, target, anchor, draft)
}

pub(super) fn dispatch_rewind_success(
    app: &mut AppView,
    agent_id: crate::app::agent::AgentId,
    response: crate::views::rewind::RewindResponse,
) -> Vec<Effect> {
    let Some(agent) = app.agents.get_mut(&agent_id) else {
        return vec![];
    };

    if !response.success {
        let err = response.error.unwrap_or_else(|| "unknown error".into());
        let anchor = agent
            .rewind_state
            .as_ref()
            .map(|s| s.anchor_entry_idx)
            .unwrap_or(0);
        let draft = agent.rewind_state.take().and_then(|s| s.stashed_draft);
        agent.rewind_state = Some(RewindState {
            phase: RewindPhase::Error { message: err },
            anchor_entry_idx: anchor,
            stashed_draft: draft,
            selected_prompt_index: None,
        });
        return vec![];
    }

    if let Some(used) = response.context_tokens {
        // The reported window stays. A rewind changes how full that window is, not its size.
        crate::app::acp_handler::refresh_context_used(agent, used);
    }

    let target = response.target_prompt_index;
    let stashed_draft = agent.rewind_state.take().and_then(|s| s.stashed_draft);
    let target_idx = find_user_prompt_entry_for_shell_index(&agent.scrollback, target);
    let restored_images = target_idx
        .and_then(|idx| agent.scrollback.entry(idx))
        .and_then(|entry| match &entry.block {
            RenderBlock::UserPrompt(block) => Some(block.sent_images.clone()),
            _ => None,
        })
        .unwrap_or_default();

    // The summary describes turns the rewind just removed (the shell clears its persisted copy on the same branch)
    // Bump gen so a late SessionMetaFromDisk hydrate cannot restore the pre-rewind summary.json value into the cleared field
    agent.set_last_turn_summary(None);
    if let Some(anchor_idx) = target_idx {
        let removed = agent.scrollback.remove_from(anchor_idx);
        // Explicit drop BEFORE the purge: the rewound tail must be freed for the release below to return its pages
        // (Entries and their render caches are potentially most of a long transcript.)
        drop(removed);
        crate::memory_release::release_retained_memory("rewind-truncate");
    }

    const MSG: &str = "Reverted conversation";
    if app.screen_mode.is_minimal() {
        // Minimal has no toast area and can't erase committed lines, so the confirmation stays in scrollback there
        agent
            .scrollback
            .push_block(RenderBlock::system(MSG.to_string()));
    } else {
        agent.show_toast(MSG);
    }

    if let Some(ref prompt_text) = response.prompt_text {
        agent.prompt.set_text_discarding_images(prompt_text);
        // set_text keeps the previous cursor. A rewind restores a prompt the user will edit, so the caret belongs at the end.
        let end = agent.prompt.textarea.text().len();
        agent.prompt.set_cursor(end);
        if !restored_images.is_empty() {
            agent.prompt.set_images(restored_images);
        }
    } else if let Some(draft) = stashed_draft {
        agent.prompt.restore(draft);
    }

    agent.set_active_pane(crate::app::agent_view::ActivePane::Prompt, false);

    agent.rewind_points = None;
    agent.scrollback.goto_bottom();

    vec![]
}

// TaskResult handlers.

/// Exact match wins. A vanished index resolves to the greatest point still before it.
/// A later prompt is not a stand-in for the missing row.
fn point_for_desired(points: &[RewindPointInfo], desired: usize) -> Option<&RewindPointInfo> {
    if let Some(exact) = points.iter().find(|point| point.prompt_index == desired) {
        return Some(exact);
    }
    points
        .iter()
        .filter(|point| point.prompt_index < desired)
        .max_by_key(|point| point.prompt_index)
}

/// Index of the nearest point still after `desired` in a newest-first list.
fn closest_later_row(sorted: &[RewindPointInfo], desired: usize) -> Option<usize> {
    sorted
        .iter()
        .enumerate()
        .filter(|(_, point)| point.prompt_index > desired)
        .min_by_key(|(_, point)| point.prompt_index)
        .map(|(index, _)| index)
}

fn scrollback_has_prompt_index(scrollback: &ScrollbackState, prompt_index: usize) -> bool {
    (0..scrollback.len()).any(|idx| {
        scrollback.get(idx).is_some_and(|entry| {
            matches!(
                &entry.block,
                RenderBlock::UserPrompt(block) if block.prompt_index == Some(prompt_index)
            )
        })
    })
}

fn scrollback_prompt_is_steer(scrollback: &ScrollbackState, prompt_index: usize) -> bool {
    (0..scrollback.len()).any(|idx| {
        scrollback.get(idx).is_some_and(|entry| {
            matches!(
                &entry.block,
                RenderBlock::UserPrompt(block)
                    if block.is_interjection && block.prompt_index == Some(prompt_index)
            )
        })
    })
}

/// A steer still on screen, under at least two newer listed points that have no row.
/// Those newer steers disappeared together, so the highlight does not start here.
fn steer_under_vanished_run(
    sorted: &[RewindPointInfo],
    scrollback: &ScrollbackState,
    index: usize,
) -> bool {
    let Some(point) = sorted.get(index) else {
        return false;
    };
    if index < 2 || !scrollback_prompt_is_steer(scrollback, point.prompt_index) {
        return false;
    }
    (0..index).all(|newer| {
        sorted.get(newer).is_some_and(|candidate| {
            !scrollback_has_prompt_index(scrollback, candidate.prompt_index)
        })
    })
}

/// Highlight for a newest-first picker.
/// `/rewind` starts on the newest point. A listed point whose row is gone — its
/// index lived on a steer that was removed — yields to the nearest older point
/// that still has a row. A steer under two or more newer listed points that also
/// have no row is not that highlight: those steers disappeared together, so the
/// walk continues. A point that is still on screen stays put, including a newest
/// steer, and so does the newest point when the transcript has no prompt indices.
fn initial_picker_row(
    sorted: &[RewindPointInfo],
    desired: Option<usize>,
    scrollback: &ScrollbackState,
) -> usize {
    let start = desired
        .and_then(|desired| closest_later_row(sorted, desired))
        .unwrap_or(0);
    let Some(start_point) = sorted.get(start) else {
        return 0;
    };
    if scrollback_has_prompt_index(scrollback, start_point.prompt_index) {
        return start;
    }
    let any_on_screen = sorted
        .iter()
        .any(|point| scrollback_has_prompt_index(scrollback, point.prompt_index));
    if !any_on_screen {
        return start;
    }
    sorted
        .iter()
        .enumerate()
        .skip(start + 1)
        .find(|(index, point)| {
            scrollback_has_prompt_index(scrollback, point.prompt_index)
                && !steer_under_vanished_run(sorted, scrollback, *index)
        })
        .map(|(index, _)| index)
        .unwrap_or(start)
}

pub(super) fn handle_rewind_points_loaded(
    app: &mut AppView,
    agent_id: AgentId,
    points: Vec<crate::views::rewind::RewindPointInfo>,
) -> Vec<Effect> {
    let confirm = app.current_ui.confirm_before_rewind_enabled();
    let Some(agent) = app.agents.get_mut(&agent_id) else {
        return vec![];
    };
    agent.rewind_points = Some(points.clone());

    let desired_target = agent
        .rewind_state
        .as_ref()
        .and_then(|s| s.selected_prompt_index);
    let stashed = agent.rewind_state.take().and_then(|s| s.stashed_draft);

    if points.is_empty() {
        if let Some(stashed) = stashed {
            agent.prompt.restore(stashed);
        }
        app.show_toast("No undoable prompts");
        return vec![];
    }

    if let Some(dt) = desired_target
        && let Some(point) = point_for_desired(&points, dt).cloned()
    {
        let target = point.prompt_index;
        let preview = point.prompt_preview.clone();
        let anchor = find_user_prompt_entry_for_shell_index(&agent.scrollback, target);
        let draft = stashed.or_else(|| stash_prompt(&mut agent.prompt));
        if let Some(entry_idx) = anchor {
            agent.scrollback.set_selected(Some(entry_idx));
        }
        return begin_rewind(
            agent,
            agent_id,
            target,
            anchor.unwrap_or(0),
            draft,
            preview,
            confirm,
        );
    }

    let mut sorted = points;
    sorted.sort_by(|a, b| b.prompt_index.cmp(&a.prompt_index));
    // No earlier point remains, so this opens the picker instead of confirming one.
    // A listed point whose steer row is gone is not the highlight.
    let initial_selected = initial_picker_row(&sorted, desired_target, &agent.scrollback);
    let draft = stashed.or_else(|| stash_prompt(&mut agent.prompt));
    let initial_anchor = sorted
        .get(initial_selected)
        .map(|point| {
            find_user_prompt_entry_for_shell_index(&agent.scrollback, point.prompt_index)
                .unwrap_or(0)
        })
        .unwrap_or(0);
    agent.rewind_state = Some(RewindState {
        phase: RewindPhase::Picker {
            points: sorted,
            selected: initial_selected,
        },
        anchor_entry_idx: initial_anchor,
        stashed_draft: draft,
        selected_prompt_index: None,
    });
    agent.scrollback.scroll_to_entry_center(initial_anchor);
    vec![]
}

pub(super) fn handle_rewind_execute_failed(
    app: &mut AppView,
    agent_id: AgentId,
    error: String,
) -> Vec<Effect> {
    let Some(agent) = app.agents.get_mut(&agent_id) else {
        return vec![];
    };
    let anchor = agent
        .rewind_state
        .as_ref()
        .map(|s| s.anchor_entry_idx)
        .unwrap_or(0);
    let draft = agent.rewind_state.take().and_then(|s| s.stashed_draft);
    agent.rewind_state = Some(RewindState {
        phase: RewindPhase::Error { message: error },
        anchor_entry_idx: anchor,
        stashed_draft: draft,
        selected_prompt_index: None,
    });
    vec![]
}
