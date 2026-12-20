//! Shell-hook switches for a process that should run one prompt and return.
//!
//! `AGENT_CLI_HIDE_HEADER` and `AGENT_CLI_EXIT_ON_COMPLETION` turn on only when the
//! value is exactly `true`. Minimal mode then skips the welcome card. After a turn
//! ends (finished, failed, or stopped) the process exits 0 once that turn's frame
//! has been written, unless something the user still has to deal with is open.
//! Closing a session mid-turn (`/new`, cancel trigger `session_close`) is not a
//! turn end. Exit goes through [`Action::Quit`](crate::app::actions::Action::Quit),
//! so background work stops with the process and the `/quit` confirm is not shown.

use super::agent_view::{AgentView, ShellTurnEnd};
use super::app_view::{ActiveView, AppView, ShellExitPhase};
use super::queue_edit::PromptMode;

pub const HIDE_HEADER_ENV: &str = "AGENT_CLI_HIDE_HEADER";
pub const EXIT_ON_COMPLETION_ENV: &str = "AGENT_CLI_EXIT_ON_COMPLETION";

/// `Some("true")` only. `1`, `TRUE`, whitespace, and an empty value stay off.
pub fn flag_is_on(raw: Option<&str>) -> bool {
    raw == Some("true")
}

pub fn hide_welcome_card() -> bool {
    flag_is_on(std::env::var(HIDE_HEADER_ENV).ok().as_deref())
}

pub(crate) fn exit_on_completion_enabled() -> bool {
    flag_is_on(std::env::var(EXIT_ON_COMPLETION_ENV).ok().as_deref())
}

/// Clear a pending minimal welcome card when the shell hook asked for no header.
/// Returns whether the card was suppressed. The minimal draw calls this before printing.
pub fn suppress_welcome_card(app: &mut AppView) -> bool {
    if !crate::minimal_api::minimal_welcome_pending(app) {
        return false;
    }
    if !hide_welcome_card() {
        return false;
    }
    crate::minimal_api::set_minimal_welcome_pending(app, false);
    true
}

pub(crate) fn mark_turn_end(agent: &mut AgentView, session_close: bool) {
    agent.shell_turn_end = Some(if session_close {
        ShellTurnEnd::SessionClose
    } else {
        ShellTurnEnd::Ended
    });
}

pub(crate) fn clear_exit(app: &mut AppView) {
    app.shell_exit = ShellExitPhase::Idle;
}

/// Why a finished turn must stay open.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ExitHold {
    TurnBusy,
    QueuedPrompt,
    AwaitingAnswer,
    Overlay,
    Composer,
    StashedDraft,
}

pub(crate) fn exit_hold(app: &AppView) -> Option<ExitHold> {
    if app.tutorial.is_some() || app.welcome_doc_viewer.is_some() {
        return Some(ExitHold::Overlay);
    }
    let ActiveView::Agent(id) = app.active_view else {
        return Some(ExitHold::Overlay);
    };
    let Some(agent) = app.agents.get(&id) else {
        return Some(ExitHold::Overlay);
    };
    if agent.session.state.is_busy() || agent.running_wake_turn.is_some() {
        return Some(ExitHold::TurnBusy);
    }
    if !agent.session.pending_prompts.is_empty()
        || !agent.shared_queue.is_empty()
        || matches!(agent.prompt_mode, PromptMode::EditingQueued { .. })
    {
        return Some(ExitHold::QueuedPrompt);
    }
    if !agent.permission_queue.is_empty()
        || agent.question_view.is_some()
        || agent.plan_approval_view.is_some()
    {
        return Some(ExitHold::AwaitingAnswer);
    }
    if overlay_over_prompt(agent) {
        return Some(ExitHold::Overlay);
    }
    if !agent.prompt.text().is_empty() || !agent.prompt.images.is_empty() {
        return Some(ExitHold::Composer);
    }
    if agent.prompt_stash.is_some() || agent.stashed_prompt.is_some() {
        return Some(ExitHold::StashedDraft);
    }
    None
}

fn overlay_over_prompt(agent: &AgentView) -> bool {
    agent.extensions_modal.is_some()
        || agent.feedback_modal.is_some()
        || agent.active_modal.is_some()
        || agent.gboom.is_some()
        || agent.video_viewer.is_some()
        || agent.image_viewer.is_some()
        || agent.agents_modal.is_some()
        || agent.persona_detail.is_some()
        || agent.block_viewer.is_some()
}

/// Arm exit from a turn that just finished on the visible session.
/// A session-close note disarms instead. A newer turn's note waits for its own frame.
pub(crate) fn consume_turn_end(app: &mut AppView) {
    let active = match app.active_view {
        ActiveView::Agent(id) => Some(id),
        ActiveView::Welcome | ActiveView::AgentDashboard => None,
    };
    let mut ended = false;
    let mut session_close = false;
    for (id, agent) in app.agents.iter_mut() {
        let note = agent.shell_turn_end.take();
        if active.is_some_and(|active_id| active_id != *id) {
            continue;
        }
        match note {
            Some(ShellTurnEnd::Ended) => ended = true,
            Some(ShellTurnEnd::SessionClose) => session_close = true,
            None => {}
        }
    }
    if session_close && !ended {
        app.shell_exit = ShellExitPhase::Idle;
        return;
    }
    if ended && exit_on_completion_enabled() {
        app.shell_exit = ShellExitPhase::AwaitPaint;
    }
}

/// The turn-end frame is already on screen (the writer queued nothing new).
pub(crate) fn frame_visible(app: &mut AppView) -> bool {
    if app.shell_exit != ShellExitPhase::AwaitPaint {
        return false;
    }
    if exit_hold(app).is_some() {
        return false;
    }
    app.shell_exit = ShellExitPhase::Idle;
    true
}

/// Remember the writer sequence of the turn-end frame. A hold leaves the arm waiting.
pub(crate) fn frame_queued(app: &mut AppView, target: u64) {
    if app.shell_exit != ShellExitPhase::AwaitPaint {
        return;
    }
    if exit_hold(app).is_some() {
        return;
    }
    app.shell_exit = ShellExitPhase::AwaitAck(target);
}

/// The writer finished the turn-end frame. Quit only while nothing is holding the session open.
pub(crate) fn ack_quits(app: &mut AppView, sequence: u64) -> bool {
    let ShellExitPhase::AwaitAck(target) = app.shell_exit else {
        return false;
    };
    if sequence < target {
        return false;
    }
    if exit_hold(app).is_some() {
        app.shell_exit = ShellExitPhase::AwaitPaint;
        return false;
    }
    app.shell_exit = ShellExitPhase::Idle;
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::agent::AgentId;
    use crate::app::agent::AgentState;
    use crate::app::agent_view::StashCause;
    use crate::app::agent_view::test_fixtures::{
        make_agent, make_followup_permission_state, make_plan_approval_view_state,
    };
    use crate::test_util::EnvVarGuard;
    use xai_grok_tools::implementations::grok_build::ask_user_question::Question;
    use xai_prompt_queue::QueueEntryWire;

    fn idle_app() -> (AppView, AgentId) {
        let (tx, _rx) = tokio::sync::mpsc::unbounded_channel();
        let mut app = AppView::new(
            tx,
            crate::acp::model_state::ModelState::default(),
            Vec::new(),
            crate::render::draw::EscapeWriter::disconnected(),
        );
        let id = AgentId(0);
        let mut agent = make_agent();
        agent.session.id = id;
        app.agents.insert(id, agent);
        app.active_view = ActiveView::Agent(id);
        (app, id)
    }

    #[test]
    fn exact_true_hides_the_minimal_welcome_card() {
        let (mut app, _) = idle_app();
        app.minimal_state.welcome_pending = true;
        {
            let _guard = EnvVarGuard::set(HIDE_HEADER_ENV, "1");
            assert!(!suppress_welcome_card(&mut app));
            assert!(crate::minimal_api::minimal_welcome_pending(&app));
        }
        {
            let _guard = EnvVarGuard::set(HIDE_HEADER_ENV, "TRUE");
            assert!(!suppress_welcome_card(&mut app));
            assert!(crate::minimal_api::minimal_welcome_pending(&app));
        }
        {
            let _guard = EnvVarGuard::unset(HIDE_HEADER_ENV);
            assert!(!suppress_welcome_card(&mut app));
            assert!(crate::minimal_api::minimal_welcome_pending(&app));
        }
        {
            let _guard = EnvVarGuard::set(HIDE_HEADER_ENV, "true");
            assert!(suppress_welcome_card(&mut app));
            assert!(!crate::minimal_api::minimal_welcome_pending(&app));
            assert!(!suppress_welcome_card(&mut app));
        }
    }

    #[test]
    fn exit_arms_only_for_exact_true_and_a_real_turn_end() {
        let (mut app, id) = idle_app();
        {
            let _guard = EnvVarGuard::set(EXIT_ON_COMPLETION_ENV, "1");
            app.agents.get_mut(&id).unwrap().shell_turn_end = Some(ShellTurnEnd::Ended);
            consume_turn_end(&mut app);
            assert_eq!(app.shell_exit, ShellExitPhase::Idle);
        }
        {
            let _guard = EnvVarGuard::set(EXIT_ON_COMPLETION_ENV, "true");
            app.agents.get_mut(&id).unwrap().shell_turn_end = Some(ShellTurnEnd::SessionClose);
            app.shell_exit = ShellExitPhase::AwaitPaint;
            consume_turn_end(&mut app);
            assert_eq!(app.shell_exit, ShellExitPhase::Idle);

            app.agents.get_mut(&id).unwrap().shell_turn_end = Some(ShellTurnEnd::Ended);
            consume_turn_end(&mut app);
            assert_eq!(app.shell_exit, ShellExitPhase::AwaitPaint);
        }
    }

    #[test]
    fn a_clear_turn_exits_once_its_frame_is_on_screen() {
        let (mut app, _) = idle_app();
        app.shell_exit = ShellExitPhase::AwaitPaint;
        assert_eq!(exit_hold(&app), None);
        assert!(frame_visible(&mut app));
        assert_eq!(app.shell_exit, ShellExitPhase::Idle);

        app.shell_exit = ShellExitPhase::AwaitPaint;
        frame_queued(&mut app, 10);
        assert_eq!(app.shell_exit, ShellExitPhase::AwaitAck(10));
        assert!(!ack_quits(&mut app, 9));
        assert_eq!(app.shell_exit, ShellExitPhase::AwaitAck(10));
        assert!(ack_quits(&mut app, 10));
        assert_eq!(app.shell_exit, ShellExitPhase::Idle);
    }

    #[test]
    fn holds_keep_the_session_open_until_they_clear() {
        let (mut app, id) = idle_app();
        app.shell_exit = ShellExitPhase::AwaitPaint;

        app.agents.get_mut(&id).unwrap().session.state = AgentState::TurnRunning;
        assert_eq!(exit_hold(&app), Some(ExitHold::TurnBusy));
        assert!(!frame_visible(&mut app));
        app.agents.get_mut(&id).unwrap().session.state = AgentState::Idle;

        app.agents
            .get_mut(&id)
            .unwrap()
            .session
            .enqueue_prompt("next".into());
        assert_eq!(exit_hold(&app), Some(ExitHold::QueuedPrompt));
        app.agents
            .get_mut(&id)
            .unwrap()
            .session
            .pending_prompts
            .clear();

        app.agents.get_mut(&id).unwrap().prompt_mode = PromptMode::EditingQueued {
            id: 1,
            original: "queued".into(),
            server_id: None,
            kind: crate::app::agent::QueueEntryKind::Prompt,
        };
        assert_eq!(exit_hold(&app), Some(ExitHold::QueuedPrompt));
        app.agents.get_mut(&id).unwrap().prompt_mode = PromptMode::Normal;

        app.agents
            .get_mut(&id)
            .unwrap()
            .shared_queue
            .push(QueueEntryWire {
                id: "srv-1".into(),
                version: 0,
                owner: None,
                last_editor: None,
                kind: "prompt".into(),
                text: "from the other client".into(),
                combined_texts: None,
                position: 0,
            });
        assert_eq!(exit_hold(&app), Some(ExitHold::QueuedPrompt));
        app.agents.get_mut(&id).unwrap().shared_queue.clear();

        app.agents
            .get_mut(&id)
            .unwrap()
            .permission_queue
            .push_back(make_followup_permission_state());
        assert_eq!(exit_hold(&app), Some(ExitHold::AwaitingAnswer));
        app.agents.get_mut(&id).unwrap().permission_queue.clear();

        app.agents.get_mut(&id).unwrap().question_view =
            Some(crate::views::question_view::QuestionViewState::new(
                "q1".into(),
                vec![Question {
                    question: "Continue?".into(),
                    id: None,
                    options: Vec::new(),
                    multi_select: Some(false),
                }],
                Default::default(),
            ));
        assert_eq!(exit_hold(&app), Some(ExitHold::AwaitingAnswer));
        app.agents.get_mut(&id).unwrap().question_view = None;

        app.agents.get_mut(&id).unwrap().plan_approval_view = Some(make_plan_approval_view_state());
        assert_eq!(exit_hold(&app), Some(ExitHold::AwaitingAnswer));
        app.agents.get_mut(&id).unwrap().plan_approval_view = None;

        app.active_view = ActiveView::AgentDashboard;
        assert_eq!(exit_hold(&app), Some(ExitHold::Overlay));
        assert!(!frame_visible(&mut app));
        assert_eq!(app.shell_exit, ShellExitPhase::AwaitPaint);
        app.active_view = ActiveView::Agent(id);

        app.agents
            .get_mut(&id)
            .unwrap()
            .prompt
            .set_text("still typing");
        assert_eq!(exit_hold(&app), Some(ExitHold::Composer));
        frame_queued(&mut app, 4);
        assert_eq!(app.shell_exit, ShellExitPhase::AwaitPaint);
        app.shell_exit = ShellExitPhase::AwaitAck(4);
        assert!(!ack_quits(&mut app, 4));
        assert_eq!(app.shell_exit, ShellExitPhase::AwaitPaint);
        app.agents.get_mut(&id).unwrap().prompt.set_text("");

        {
            let agent = app.agents.get_mut(&id).unwrap();
            agent.prompt.set_text("draft");
            agent.stash_prompt_draft(StashCause::Chord);
        }
        assert_eq!(exit_hold(&app), Some(ExitHold::StashedDraft));
        app.agents.get_mut(&id).unwrap().prompt_stash = None;

        assert_eq!(exit_hold(&app), None);
        assert!(frame_visible(&mut app));
        assert_eq!(app.shell_exit, ShellExitPhase::Idle);
    }

    #[test]
    fn a_background_tab_turn_does_not_arm_exit() {
        let (mut app, id) = idle_app();
        let other = AgentId(1);
        let mut background = make_agent();
        background.session.id = other;
        background.shell_turn_end = Some(ShellTurnEnd::Ended);
        app.agents.insert(other, background);
        let _guard = EnvVarGuard::set(EXIT_ON_COMPLETION_ENV, "true");
        consume_turn_end(&mut app);
        assert_eq!(app.shell_exit, ShellExitPhase::Idle);
        assert!(app.agents.get(&id).unwrap().shell_turn_end.is_none());
        assert!(app.agents.get(&other).unwrap().shell_turn_end.is_none());
    }

    #[test]
    fn a_finished_prompt_response_marks_the_turn_and_a_new_session_clears_exit() {
        let (mut app, id) = idle_app();
        {
            let agent = app.agents.get_mut(&id).unwrap();
            agent.session.start_turn(&mut agent.scrollback);
        }
        crate::app::dispatch::dispatch(
            crate::app::actions::Action::TaskComplete(
                crate::app::actions::TaskResult::PromptResponse {
                    agent_id: id,
                    result: Ok(agent_client_protocol::PromptResponse::new(
                        agent_client_protocol::StopReason::EndTurn,
                    )),
                    http_status: None,
                    prompt_id: None,
                },
            ),
            &mut app,
        );
        assert_eq!(
            app.agents.get(&id).unwrap().shell_turn_end,
            Some(ShellTurnEnd::Ended)
        );
        assert!(app.agents.get(&id).unwrap().session.state.is_idle());

        {
            let agent = app.agents.get_mut(&id).unwrap();
            agent.shell_turn_end = None;
            agent.session.start_turn(&mut agent.scrollback);
        }
        let mut closed = agent_client_protocol::PromptResponse::new(
            agent_client_protocol::StopReason::Cancelled,
        );
        let mut meta = serde_json::Map::new();
        meta.insert(
            "cancelTrigger".into(),
            serde_json::Value::String("session_close".into()),
        );
        closed.meta = Some(meta);
        crate::app::dispatch::dispatch(
            crate::app::actions::Action::TaskComplete(
                crate::app::actions::TaskResult::PromptResponse {
                    agent_id: id,
                    result: Ok(closed),
                    http_status: None,
                    prompt_id: None,
                },
            ),
            &mut app,
        );
        assert_eq!(
            app.agents.get(&id).unwrap().shell_turn_end,
            Some(ShellTurnEnd::SessionClose)
        );

        {
            let agent = app.agents.get_mut(&id).unwrap();
            agent.shell_turn_end = None;
            agent.session.start_turn(&mut agent.scrollback);
        }
        crate::app::dispatch::dispatch(
            crate::app::actions::Action::TaskComplete(
                crate::app::actions::TaskResult::PromptResponse {
                    agent_id: id,
                    result: Err("model backend unavailable".into()),
                    http_status: None,
                    prompt_id: None,
                },
            ),
            &mut app,
        );
        assert_eq!(
            app.agents.get(&id).unwrap().shell_turn_end,
            Some(ShellTurnEnd::Ended),
            "a failed turn is still a turn end"
        );

        app.shell_exit = ShellExitPhase::AwaitAck(9);
        crate::app::dispatch::dispatch(crate::app::actions::Action::NewSession, &mut app);
        assert_eq!(app.shell_exit, ShellExitPhase::Idle);

        app.shell_exit = ShellExitPhase::AwaitPaint;
        crate::app::dispatch::dispatch(crate::app::actions::Action::ExitSession, &mut app);
        assert_eq!(app.shell_exit, ShellExitPhase::Idle);
    }
}
