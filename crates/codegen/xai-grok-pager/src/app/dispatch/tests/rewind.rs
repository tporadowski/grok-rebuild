//! Tests for conversation rewind dispatchers and prompt-entry lookup.

use super::*;

fn agent_ref(app: &AppView, id: AgentId) -> &AgentView {
    let Some(agent) = app.agents.get(&id) else {
        panic!("expected agent {id:?}");
    };
    agent
}

#[test]
fn cancel_does_not_rewind_when_in_flight_block_committed() {
    // Minimal-mode regression: a user-prompt block commits to native scrollback immediately (it is never `is_running`)
    // A committed block can't be "un-printed", so cancelling must not rewind it
    // A rewind would `remove_entry` it from state while the printed copy stays on screen, then restore the text into the input, showing it twice
    let mut app = test_app_with_agent();
    let id = AgentId(0);

    dispatch(Action::SendPrompt("queued prompt".into()), &mut app);
    assert!(agent_ref(&app, id).session.in_flight_prompt.is_some());
    assert_eq!(agent_ref(&app, id).scrollback.len(), 1);

    // Simulate minimal's commit pass printing the user block into native scrollback (sets the entry's `committed` flag)
    let entry_id = agent_ref(&app, id)
        .session
        .in_flight_prompt
        .as_ref()
        .unwrap()
        .scrollback_entry;
    let idx = agent_ref(&app, id)
        .scrollback
        .index_of_id(entry_id)
        .unwrap();
    app.agents
        .get_mut(&id)
        .unwrap()
        .scrollback
        .mark_committed(idx);

    let effects = dispatch(Action::CancelTurn, &mut app);
    assert_eq!(effects.len(), 1);
    assert!(matches!(effects.first(), Some(Effect::CancelTurn { .. })));

    // Standard cancel, not the rewind: the prompt is not restored to the input and the committed block stays in scrollback (no duplicate)
    assert!(
        agent_ref(&app, id).prompt.text().is_empty(),
        "committed in-flight block must not be rewound into the input"
    );
    assert_eq!(
        agent_ref(&app, id).scrollback.len(),
        1,
        "committed block must stay in scrollback (it's already printed)"
    );
    assert!(agent_ref(&app, id).session.state.is_cancelling());
}

#[test]
fn rewind_then_resubmit_drains_immediately_and_discards_orphan() {
    // After a rewind, state is Idle so a follow-up prompt can drain without waiting for the cancelled turn's PromptResponse
    let mut app = test_app_with_agent();
    let id = AgentId(0);

    dispatch(Action::SendPrompt("first".into()), &mut app);
    let first_pid = agent_ref(&app, id).session.current_prompt_id.clone();
    assert!(first_pid.is_some());
    dispatch(Action::CancelTurn, &mut app);
    assert!(agent_ref(&app, id).session.state.is_idle());
    assert!(agent_ref(&app, id).session.current_prompt_id.is_none());

    // User edits and re-submits without waiting.
    let effects = dispatch(Action::SendPrompt("second".into()), &mut app);
    assert_eq!(effects.len(), 1);
    assert!(matches!(effects.first(), Some(Effect::SendPrompt { text, .. }) if text == "second"));
    assert!(agent_ref(&app, id).session.state.is_turn_running());
    let second_pid = agent_ref(&app, id).session.current_prompt_id.clone();
    assert!(second_pid.is_some());
    assert_ne!(first_pid, second_pid);

    // The cancelled "first" PromptResponse arrives mid-second-turn, carrying first_pid
    // It mismatches current_prompt_id (second_pid), so it is discarded; state for "second" is untouched
    dispatch(
        Action::TaskComplete(TaskResult::PromptResponse {
            agent_id: id,
            result: Ok(acp::PromptResponse::new(acp::StopReason::Cancelled).meta(
                serde_json::json!({ "promptId": first_pid })
                    .as_object()
                    .cloned(),
            )),
            http_status: None,
            prompt_id: None,
        }),
        &mut app,
    );
    assert!(agent_ref(&app, id).session.state.is_turn_running());
    assert_eq!(agent_ref(&app, id).session.current_prompt_id, second_pid);
}

/// Ctrl+C rewind cancel carries the rewound turn's prompt id.
#[test]
fn cancel_rewind_effect_carries_the_rewound_prompt_id() {
    let mut app = test_app_with_agent();
    let id = AgentId(0);

    dispatch(Action::SendPrompt("rewind me".into()), &mut app);
    let pid = agent_ref(&app, id)
        .session
        .current_prompt_id
        .clone()
        .expect("turn running");

    let effects = dispatch(Action::CancelTurn, &mut app);
    assert!(
        matches!(
            effects.as_slice(),
            [Effect::CancelTurn {
                rewind_prompt_id: Some(p),
                ..
            }] if *p == pid
        ),
        "rewind cancel must carry the captured prompt id, got {effects:?}"
    );
    let agent = agent_ref(&app, id);
    assert!(agent.session.state.is_idle());
    assert_eq!(agent.prompt.text(), "rewind me");
    assert!(agent.is_rewound_prompt(&pid));
}

/// No prompt id means no optimistic rewind; send a standard cancel.
#[test]
fn cancel_without_prompt_id_skips_rewind_and_sends_normal_cancel() {
    let mut app = test_app_with_agent();
    let id = AgentId(0);

    dispatch(Action::SendPrompt("cannot rewind".into()), &mut app);
    assert!(agent_ref(&app, id).session.in_flight_prompt.is_some());
    // Simulate the id being gone while the stash survives.
    app.agents.get_mut(&id).unwrap().session.current_prompt_id = None;

    let effects = dispatch(Action::CancelTurn, &mut app);
    assert!(
        matches!(
            effects.as_slice(),
            [Effect::CancelTurn {
                rewind_prompt_id: None,
                ..
            }]
        ),
        "id-less cancel must not request a rewind, got {effects:?}"
    );
    let agent = agent_ref(&app, id);
    assert!(
        agent.prompt.text().is_empty(),
        "no optimistic composer restore without an id"
    );
    assert_eq!(
        agent.scrollback.len(),
        1,
        "the prompt block stays in scrollback (standard cancel)"
    );
    assert!(agent.session.state.is_cancelling());
}

/// Rewind point for the fixture's single prompt.
fn rewind_point(prompt_index: usize) -> crate::views::rewind::RewindPointInfo {
    crate::views::rewind::RewindPointInfo {
        prompt_index,
        created_at: String::new(),
        num_file_snapshots: 0,
        prompt_preview: Some("fix the bug".into()),
        has_file_changes: false,
    }
}

/// Points-loaded task result carrying the fixture's single rewind point.
fn points_loaded(id: AgentId) -> Action {
    Action::TaskComplete(TaskResult::RewindPointsLoaded {
        agent_id: id,
        points: vec![rewind_point(0)],
    })
}

#[test]
fn cancel_offer_cancels_and_lists_in_one_ordered_effect() {
    let mut app = test_app_with_agent();
    let id = AgentId(0);
    app.agents.get_mut(&id).unwrap().session.session_id =
        Some(acp::SessionId::new("sess".to_string()));

    let effects = dispatch(Action::RewindCancelOffer, &mut app);

    assert!(
        matches!(
            effects.as_slice(),
            [Effect::CancelTurnThenFetchRewindPoints { agent_id, session_id }]
                if *agent_id == id && session_id.0.as_ref() == "sess"
        ),
        "got {effects:?}"
    );
}

/// `/rewind` while the driver is still settling stays on the cancel offer.
/// A live turn-completed signal leaves the turn running until PromptResponse, so the point list stays closed.
#[test]
fn rewind_does_not_open_its_list_while_the_turn_is_settling() {
    use xai_acp_lib::AcpClientMessage;
    use xai_grok_shell::extensions::notification::{SessionNotification, SessionUpdate};

    let mut app = test_app_with_agent();
    let id = AgentId(0);
    dispatch(Action::SendPrompt("still settling".into()), &mut app);
    let prompt_id = agent_ref(&app, id)
        .session
        .current_prompt_id
        .clone()
        .expect("the sent prompt starts a turn");
    assert!(agent_ref(&app, id).session.state.is_turn_running());

    let payload = SessionNotification {
        session_id: acp::SessionId::new("test-session"),
        update: SessionUpdate::TurnCompleted {
            prompt_id: prompt_id.clone(),
            stop_reason: "end_turn".into(),
            agent_result: Some("done".into()),
            error_kind: None,
            usage: None,
            elapsed_ms: None,
        },
        meta: Some(serde_json::json!({ "isReplay": false })),
    };
    let (response_tx, _rx) = tokio::sync::oneshot::channel();
    crate::app::acp_handler::handle(
        AcpClientMessage::ExtNotification(xai_acp_lib::AcpArgs {
            request: acp::ExtNotification::new(
                "x.ai/session/update",
                std::sync::Arc::from(serde_json::value::to_raw_value(&payload).unwrap()),
            ),
            response_tx,
        }),
        &mut app,
    );

    let agent = agent_ref(&app, id);
    assert!(
        agent.session.state.is_turn_running(),
        "the driver stays in the turn until PromptResponse"
    );
    assert_eq!(
        agent
            .pending_turn_end_reconcile
            .as_ref()
            .map(|pending| pending.prompt_id.as_str()),
        Some(prompt_id.as_str()),
        "the terminal signal is the settle window"
    );

    let effects = dispatch(Action::SendPrompt("/rewind".into()), &mut app);
    assert!(
        effects.is_empty(),
        "a settling turn fetches no point list, got {effects:?}"
    );
    match agent_ref(&app, id).rewind_state.as_ref().unwrap().phase {
        crate::views::rewind::RewindPhase::CancelOffer { .. } => {}
        ref other => panic!("expected the cancel offer, got {other:?}"),
    }
}

/// Classic `/rewind` with a selected turn also lands on the confirm when confirm-before-rewind is on (default).
#[test]
fn classic_rewind_target_zero_opens_confirm() {
    let mut app = test_app_with_agent();
    let id = AgentId(0);
    {
        let agent = app.agents.get_mut(&id).unwrap();
        agent
            .scrollback
            .push_block(RenderBlock::user_prompt("fix the bug"));
        agent
            .scrollback
            .push_block(RenderBlock::agent_message("done"));
        agent.scrollback.prepare_layout(80, 40);
        agent.scrollback.set_selected(Some(0));
    }

    let effects = dispatch(Action::Rewind, &mut app);
    assert!(
        matches!(effects.first(), Some(Effect::FetchRewindPoints { .. })),
        "got {effects:?}"
    );
    let effects = dispatch(points_loaded(id), &mut app);
    assert!(
        effects.is_empty(),
        "confirm setting on waits for Yes/No, got {effects:?}"
    );

    assert!(matches!(
        agent_ref(&app, id).rewind_state.as_ref().unwrap().phase,
        crate::views::rewind::RewindPhase::Confirm {
            target_prompt_index: 0,
            ..
        }
    ));
}

/// Settings action updates the live confirm-before-rewind value.
#[test]
fn set_confirm_before_rewind_updates_live_value() {
    let mut app = test_app_with_agent();
    assert!(app.current_ui.confirm_before_rewind_enabled());

    let effects = dispatch(Action::SetConfirmBeforeRewind(false), &mut app);
    assert!(
        matches!(
            effects.first(),
            Some(Effect::PersistSetting {
                key: "confirm_before_rewind",
                value: crate::settings::SettingValue::Bool(false),
                ..
            })
        ),
        "got {effects:?}"
    );
    assert!(!app.current_ui.confirm_before_rewind_enabled());
    assert_eq!(app.current_ui.confirm_before_rewind, Some(false));

    let effects = dispatch(Action::SetConfirmBeforeRewind(false), &mut app);
    assert!(
        effects.is_empty(),
        "idempotent when already false, got {effects:?}"
    );
}

/// Multi-turn fixture with two user prompts for the picker and non-zero-target tests.
fn app_with_two_turns() -> AppView {
    let mut app = test_app_with_agent();
    let id = AgentId(0);
    {
        let agent = app.agents.get_mut(&id).unwrap();
        agent.session.session_id = Some(acp::SessionId::new("sess".to_string()));
        for i in 0..2 {
            let mut b = UserPromptBlock::new(format!("turn {i}"));
            b.prompt_index = Some(i);
            agent.scrollback.push_block(RenderBlock::UserPrompt(b));
            agent
                .scrollback
                .push_block(RenderBlock::agent_message("ok"));
        }
        agent.scrollback.prepare_layout(80, 40);
    }
    app
}

/// With confirm-before-rewind off, picking a non-zero turn executes immediately.
#[test]
fn picker_select_nonzero_target_executes_immediately_when_confirm_off() {
    let mut app = app_with_two_turns();
    app.current_ui.confirm_before_rewind = Some(false);
    let id = AgentId(0);

    dispatch(Action::RewindShowPicker, &mut app);
    dispatch(
        Action::TaskComplete(TaskResult::RewindPointsLoaded {
            agent_id: id,
            points: vec![rewind_point(1), rewind_point(0)],
        }),
        &mut app,
    );
    assert!(matches!(
        agent_ref(&app, id).rewind_state.as_ref().unwrap().phase,
        crate::views::rewind::RewindPhase::Picker { .. }
    ));

    let effects = dispatch(Action::RewindPickerSelect(1), &mut app);
    assert!(
        matches!(
            effects.first(),
            Some(Effect::RewindExecute {
                target_prompt_index: 1,
                ..
            })
        ),
        "got {effects:?}"
    );
    assert!(matches!(
        agent_ref(&app, id).rewind_state.as_ref().unwrap().phase,
        crate::views::rewind::RewindPhase::Executing {
            target_prompt_index: 1
        }
    ));
}

/// With confirm-before-rewind on (default), picking a non-zero target opens confirm.
#[test]
fn picker_select_nonzero_target_opens_confirm_when_setting_on() {
    let mut app = app_with_two_turns();
    assert!(app.current_ui.confirm_before_rewind_enabled());
    let id = AgentId(0);

    dispatch(Action::RewindShowPicker, &mut app);
    dispatch(
        Action::TaskComplete(TaskResult::RewindPointsLoaded {
            agent_id: id,
            points: vec![rewind_point(1), rewind_point(0)],
        }),
        &mut app,
    );

    let effects = dispatch(Action::RewindPickerSelect(1), &mut app);
    assert!(
        effects.is_empty(),
        "confirm setting on waits, got {effects:?}"
    );
    assert!(matches!(
        agent_ref(&app, id).rewind_state.as_ref().unwrap().phase,
        crate::views::rewind::RewindPhase::Confirm {
            target_prompt_index: 1,
            active_idx: 0,
            ..
        }
    ));
}

/// Picking any target (including 0) opens confirm when the setting is on.
#[test]
fn picker_select_target_zero_opens_confirm() {
    let mut app = app_with_two_turns();
    let id = AgentId(0);

    dispatch(Action::RewindShowPicker, &mut app);
    dispatch(
        Action::TaskComplete(TaskResult::RewindPointsLoaded {
            agent_id: id,
            points: vec![rewind_point(1), rewind_point(0)],
        }),
        &mut app,
    );

    let effects = dispatch(Action::RewindPickerSelect(0), &mut app);
    assert!(
        effects.is_empty(),
        "confirm setting on waits for Yes/No, got {effects:?}"
    );
    assert!(matches!(
        agent_ref(&app, id).rewind_state.as_ref().unwrap().phase,
        crate::views::rewind::RewindPhase::Confirm {
            target_prompt_index: 0,
            active_idx: 0,
            ..
        }
    ));
}

/// Confirm Yes executes conversation-only rewind.
#[test]
fn confirm_yes_executes_rewind() {
    let mut app = app_with_two_turns();
    let id = AgentId(0);

    dispatch(Action::RewindShowPicker, &mut app);
    dispatch(
        Action::TaskComplete(TaskResult::RewindPointsLoaded {
            agent_id: id,
            points: vec![rewind_point(1), rewind_point(0)],
        }),
        &mut app,
    );
    dispatch(Action::RewindPickerSelect(1), &mut app);
    assert!(matches!(
        agent_ref(&app, id).rewind_state.as_ref().unwrap().phase,
        crate::views::rewind::RewindPhase::Confirm {
            target_prompt_index: 1,
            ..
        }
    ));

    let effects = dispatch(Action::RewindConfirm(1), &mut app);
    assert!(
        matches!(
            effects.first(),
            Some(Effect::RewindExecute {
                target_prompt_index: 1,
                ..
            })
        ),
        "got {effects:?}"
    );
    assert!(matches!(
        agent_ref(&app, id).rewind_state.as_ref().unwrap().phase,
        crate::views::rewind::RewindPhase::Executing {
            target_prompt_index: 1
        }
    ));
}

/// "Yes, and don't ask again" turns the setting off and executes this rewind.
#[test]
fn confirm_never_ask_persists_setting_off_and_executes() {
    let mut app = app_with_two_turns();
    assert!(app.current_ui.confirm_before_rewind_enabled());
    let id = AgentId(0);

    dispatch(Action::RewindShowPicker, &mut app);
    dispatch(
        Action::TaskComplete(TaskResult::RewindPointsLoaded {
            agent_id: id,
            points: vec![rewind_point(1), rewind_point(0)],
        }),
        &mut app,
    );
    dispatch(Action::RewindPickerSelect(1), &mut app);

    let effects = dispatch(Action::RewindConfirmNeverAsk(1), &mut app);
    assert!(
        effects.iter().any(|e| matches!(
            e,
            Effect::PersistSetting {
                key: "confirm_before_rewind",
                value: crate::settings::SettingValue::Bool(false),
                ..
            }
        )),
        "must persist setting off, got {effects:?}"
    );
    assert!(
        effects.iter().any(|e| matches!(
            e,
            Effect::RewindExecute {
                target_prompt_index: 1,
                ..
            }
        )),
        "must execute rewind, got {effects:?}"
    );
    assert!(!app.current_ui.confirm_before_rewind_enabled());
    assert_eq!(app.current_ui.confirm_before_rewind, Some(false));
    assert!(
        agent_ref(&app, id).toast.is_none(),
        "never-ask must not toast settings checkmark, got {:?}",
        agent_ref(&app, id).toast
    );
    assert!(matches!(
        agent_ref(&app, id).rewind_state.as_ref().unwrap().phase,
        crate::views::rewind::RewindPhase::Executing {
            target_prompt_index: 1
        }
    ));
}

/// With confirm off, target 0 executes immediately (same as non-zero targets).
#[test]
fn picker_select_target_zero_executes_immediately_when_confirm_off() {
    let mut app = app_with_two_turns();
    app.current_ui.confirm_before_rewind = Some(false);
    let id = AgentId(0);

    dispatch(Action::RewindShowPicker, &mut app);
    dispatch(
        Action::TaskComplete(TaskResult::RewindPointsLoaded {
            agent_id: id,
            points: vec![rewind_point(1), rewind_point(0)],
        }),
        &mut app,
    );

    let effects = dispatch(Action::RewindPickerSelect(0), &mut app);
    assert!(
        matches!(
            effects.first(),
            Some(Effect::RewindExecute {
                target_prompt_index: 0,
                ..
            })
        ),
        "got {effects:?}"
    );
    assert!(matches!(
        agent_ref(&app, id).rewind_state.as_ref().unwrap().phase,
        crate::views::rewind::RewindPhase::Executing {
            target_prompt_index: 0
        }
    ));
}

/// Non-zero success keeps earlier turns, truncates from the target, and toasts.
#[test]
fn rewind_success_nonzero_target_keeps_prefix_and_toasts() {
    let mut app = app_with_two_turns();
    let id = AgentId(0);
    let len_before = agent_ref(&app, id).scrollback.len();

    dispatch(
        Action::TaskComplete(TaskResult::RewindExecuteComplete {
            agent_id: id,
            response: crate::views::rewind::RewindResponse {
                success: true,
                target_prompt_index: 1,
                reverted_files: vec![],
                clean_files: vec![],
                conflicts: vec![],
                error: None,
                mode: Some("conversation_only".into()),
                prompt_text: Some("turn 1".into()),
                context_tokens: None,
            },
        }),
        &mut app,
    );

    let agent = agent_ref(&app, id);
    assert!(
        agent.scrollback.len() < len_before,
        "tail from target 1 must drop"
    );
    assert!(matches!(
        &agent.scrollback.entry(0).unwrap().block,
        RenderBlock::UserPrompt(b) if b.text == "turn 0"
    ));
    assert!(matches!(
        &agent.scrollback.entry(1).unwrap().block,
        RenderBlock::AgentMessage(_)
    ));
    assert_eq!(
        agent.scrollback.len(),
        2,
        "only turn 0 (prompt + reply) remains"
    );
    assert_eq!(
        agent.toast.as_ref().map(|(m, _)| m.as_str()),
        Some("Reverted conversation")
    );
    assert_eq!(
        agent.prompt.cursor(),
        "turn 1".len(),
        "rewind places the cursor at the end of the restored prompt"
    );
}

/// Classic points-loaded path with confirm off executes immediately.
#[test]
fn classic_points_loaded_target_zero_executes_when_confirm_off() {
    let mut app = test_app_with_agent();
    app.current_ui.confirm_before_rewind = Some(false);
    let id = AgentId(0);
    {
        let agent = app.agents.get_mut(&id).unwrap();
        agent
            .scrollback
            .push_block(RenderBlock::user_prompt("fix the bug"));
        agent
            .scrollback
            .push_block(RenderBlock::agent_message("done"));
        agent.scrollback.prepare_layout(80, 40);
        agent.scrollback.set_selected(Some(0));
    }

    dispatch(Action::Rewind, &mut app);
    let effects = dispatch(points_loaded(id), &mut app);
    assert!(
        matches!(
            effects.first(),
            Some(Effect::RewindExecute {
                target_prompt_index: 0,
                ..
            })
        ),
        "got {effects:?}"
    );
    assert!(matches!(
        agent_ref(&app, id).rewind_state.as_ref().unwrap().phase,
        crate::views::rewind::RewindPhase::Executing {
            target_prompt_index: 0
        }
    ));
}

#[test]
fn stacked_rewinds_each_get_their_own_pid_and_orphans_drop_independently() {
    // Two rewinds leave two cancelled PromptResponses to drain
    // Each carries its own promptId; both fail to match current_prompt_id (None) and are silently discarded with no banner
    let mut app = test_app_with_agent();
    let id = AgentId(0);

    dispatch(Action::SendPrompt("a".into()), &mut app);
    let pid_a = agent_ref(&app, id).session.current_prompt_id.clone();
    dispatch(Action::CancelTurn, &mut app);
    dispatch(Action::SendPrompt("b".into()), &mut app);
    let pid_b = agent_ref(&app, id).session.current_prompt_id.clone();
    dispatch(Action::CancelTurn, &mut app);
    assert_ne!(pid_a, pid_b);
    assert!(agent_ref(&app, id).session.current_prompt_id.is_none());

    let pr = |pid: &Option<String>| {
        Action::TaskComplete(TaskResult::PromptResponse {
            agent_id: id,
            result: Ok(acp::PromptResponse::new(acp::StopReason::Cancelled)
                .meta(serde_json::json!({ "promptId": pid }).as_object().cloned())),
            http_status: None,
            prompt_id: None,
        })
    };
    dispatch(pr(&pid_a), &mut app);
    dispatch(pr(&pid_b), &mut app);
    assert_eq!(agent_ref(&app, id).scrollback.len(), 0);
    assert!(agent_ref(&app, id).session.state.is_idle());
}

fn user_block(text: &str, pi: Option<usize>) -> RenderBlock {
    let mut b = UserPromptBlock::new(text);
    b.prompt_index = pi;
    RenderBlock::UserPrompt(b)
}

/// A successful conversation rewind truncates the transcript tail (`remove_from`); the purge must fire exactly once.
#[test]
fn rewind_success_truncation_releases_retained_memory() {
    use crate::memory_release::test_support;
    test_support::install_counting_hook();

    let response = crate::views::rewind::RewindResponse {
        success: true,
        target_prompt_index: 0,
        reverted_files: Vec::new(),
        clean_files: Vec::new(),
        conflicts: Vec::new(),
        error: None,
        mode: Some("conversation_only".into()),
        prompt_text: Some("alpha".into()),
        context_tokens: None,
    };

    let mut app = test_app_with_agent();
    let id = AgentId(0);
    if let Some(agent) = app.agents.get_mut(&id) {
        agent.scrollback.push_block(user_block("alpha", Some(0)));
        agent.scrollback.push_block(RenderBlock::agent_message("a"));
    }
    let len_before = agent_ref(&app, id).scrollback.len();
    let before = test_support::calls();
    dispatch(
        Action::TaskComplete(TaskResult::RewindExecuteComplete {
            agent_id: id,
            response,
        }),
        &mut app,
    );
    assert!(
        agent_ref(&app, id).scrollback.len() < len_before,
        "fixture sanity: the conversation rewind must truncate entries"
    );
    assert_eq!(
        test_support::calls(),
        before + 1,
        "the rewound tail dropped — exactly one purge"
    );
}

/// A successful rewind confirms via a toast in the full TUI; minimal mode keeps the scrollback system block (it never renders toasts).
#[test]
fn rewind_success_toasts_in_full_tui_and_commits_system_block_in_minimal() {
    let response = crate::views::rewind::RewindResponse {
        success: true,
        target_prompt_index: 0,
        reverted_files: Vec::new(),
        clean_files: Vec::new(),
        conflicts: Vec::new(),
        error: None,
        mode: Some("conversation_only".into()),
        prompt_text: None,
        context_tokens: None,
    };

    let mut app = test_app_with_agent();
    let id = AgentId(0);
    if let Some(agent) = app.agents.get_mut(&id) {
        agent.scrollback.push_block(user_block("alpha", Some(0)));
        agent.scrollback.push_block(RenderBlock::agent_message("a"));
    }
    dispatch(
        Action::TaskComplete(TaskResult::RewindExecuteComplete {
            agent_id: id,
            response: response.clone(),
        }),
        &mut app,
    );
    assert_eq!(
        agent_ref(&app, id).toast.as_ref().map(|(m, _)| m.as_str()),
        Some("Reverted conversation")
    );
    assert_eq!(
        agent_ref(&app, id).scrollback.len(),
        0,
        "the confirmation must not land in scrollback in the full TUI"
    );

    let mut app = test_app_with_agent();
    app.screen_mode = crate::app::ScreenMode::Minimal;
    if let Some(agent) = app.agents.get_mut(&id) {
        agent.scrollback.push_block(user_block("alpha", Some(0)));
        agent.scrollback.push_block(RenderBlock::agent_message("a"));
    }
    dispatch(
        Action::TaskComplete(TaskResult::RewindExecuteComplete {
            agent_id: id,
            response,
        }),
        &mut app,
    );
    assert!(agent_ref(&app, id).toast.is_none());
    assert_eq!(last_system_text(&app, id), "Reverted conversation");
}

#[test]
fn primary_path_returns_correct_idx_for_each_prompt() {
    let mut sb = ScrollbackState::new();
    let alpha = sb.push_block(user_block("alpha", Some(0)));
    sb.push_block(RenderBlock::agent_message("a"));
    let bravo = sb.push_block(user_block("bravo", Some(1)));
    sb.push_block(RenderBlock::agent_message("b"));
    let charlie = sb.push_block(user_block("charlie", Some(2)));
    sb.push_block(RenderBlock::agent_message("c"));

    let alpha_idx = sb.index_of_id(alpha).unwrap();
    let bravo_idx = sb.index_of_id(bravo).unwrap();
    let charlie_idx = sb.index_of_id(charlie).unwrap();

    assert_eq!(
        find_user_prompt_entry_for_shell_index(&sb, 0),
        Some(alpha_idx)
    );
    assert_eq!(
        find_user_prompt_entry_for_shell_index(&sb, 1),
        Some(bravo_idx)
    );
    assert_eq!(
        find_user_prompt_entry_for_shell_index(&sb, 2),
        Some(charlie_idx)
    );
}

/// Interjections render as standard user prompts but the shell never numbers them.
/// The positional fallback must skip them or every mapping after an interjection is off by one.
#[test]
fn fallback_path_skips_interjections() {
    let mut sb = ScrollbackState::new();
    let alpha = sb.push_block(user_block("alpha", None));
    sb.push_block(RenderBlock::agent_message("a"));
    sb.push_block(RenderBlock::interjection_prompt("mid-turn steer"));
    sb.push_block(RenderBlock::agent_message("a2"));
    let bravo = sb.push_block(user_block("bravo", None));

    let alpha_idx = sb.index_of_id(alpha).unwrap();
    let bravo_idx = sb.index_of_id(bravo).unwrap();

    assert_eq!(
        find_user_prompt_entry_for_shell_index(&sb, 0),
        Some(alpha_idx)
    );
    assert_eq!(
        find_user_prompt_entry_for_shell_index(&sb, 1),
        Some(bravo_idx),
        "index 1 must map to the next real prompt, not the interjection"
    );
}

/// Selecting an interjection (or an entry after it within the same turn) anchors rewind on the enclosing turn's prompt, not the next turn's.
#[test]
fn shell_prompt_index_at_resolves_interjection_to_enclosing_turn() {
    use super::super::rewind::shell_prompt_index_at;

    let mut sb = ScrollbackState::new();
    sb.push_block(user_block("alpha", Some(0)));
    sb.push_block(RenderBlock::agent_message("a"));
    let ij = sb.push_block(RenderBlock::interjection_prompt("mid-turn steer"));
    sb.push_block(RenderBlock::agent_message("a2"));
    sb.push_block(user_block("bravo", Some(1)));

    let ij_idx = sb.index_of_id(ij).unwrap();
    assert_eq!(shell_prompt_index_at(&sb, ij_idx), Some(0));
    // A block after the interjection but before the next prompt still belongs to turn 0
    assert_eq!(shell_prompt_index_at(&sb, ij_idx + 1), Some(0));
}

/// A steer the shell has numbered is its own rewind point. The agent text after it still belongs to the turn.
#[test]
fn shell_prompt_index_at_returns_an_indexed_steer() {
    use super::super::rewind::shell_prompt_index_at;

    let mut sb = ScrollbackState::new();
    sb.push_block(user_block("alpha", Some(0)));
    sb.push_block(RenderBlock::agent_message("a"));
    let ij = sb.push_block(interjection_block("please also add tests", Some(1)));
    sb.push_block(RenderBlock::agent_message("a2"));
    sb.push_block(user_block("bravo", Some(2)));

    let ij_idx = sb.index_of_id(ij).unwrap();
    assert_eq!(shell_prompt_index_at(&sb, ij_idx), Some(1));
    assert_eq!(shell_prompt_index_at(&sb, ij_idx + 1), Some(0));
}

fn interjection_block(text: &str, pi: Option<usize>) -> RenderBlock {
    let mut block = UserPromptBlock::interjection(text);
    block.prompt_index = pi;
    RenderBlock::UserPrompt(block)
}

fn rewind_point_preview(
    prompt_index: usize,
    preview: &str,
) -> crate::views::rewind::RewindPointInfo {
    crate::views::rewind::RewindPointInfo {
        prompt_index,
        created_at: String::new(),
        num_file_snapshots: 0,
        prompt_preview: Some(preview.into()),
        has_file_changes: false,
    }
}

/// Selecting a numbered steer and rewinding confirms that steer's point, and the selection stays on the steer.
#[test]
fn rewind_from_selected_steer_opens_confirm_on_that_steer() {
    let mut app = test_app_with_agent();
    let id = AgentId(0);
    let steer_idx = {
        let agent = app.agents.get_mut(&id).unwrap();
        agent.scrollback.push_block(user_block("alpha", Some(0)));
        agent
            .scrollback
            .push_block(RenderBlock::agent_message("working"));
        agent
            .scrollback
            .push_block(interjection_block("please also add tests", Some(1)));
        agent
            .scrollback
            .push_block(RenderBlock::agent_message("still working"));
        agent.scrollback.push_block(user_block("bravo", Some(2)));
        agent.scrollback.prepare_layout(80, 40);
        agent.scrollback.set_selected(Some(2));
        agent.scrollback.selected()
    };
    assert_eq!(steer_idx, Some(2));

    let effects = dispatch(Action::Rewind, &mut app);
    assert!(
        matches!(effects.first(), Some(Effect::FetchRewindPoints { .. })),
        "got {effects:?}"
    );
    let effects = dispatch(
        Action::TaskComplete(TaskResult::RewindPointsLoaded {
            agent_id: id,
            points: vec![
                rewind_point_preview(0, "alpha"),
                rewind_point_preview(1, "please also add tests"),
                rewind_point_preview(2, "bravo"),
            ],
        }),
        &mut app,
    );
    assert!(
        effects.is_empty(),
        "confirm waits for Yes/No, got {effects:?}"
    );

    match agent_ref(&app, id).rewind_state.as_ref().unwrap().phase {
        crate::views::rewind::RewindPhase::Confirm {
            target_prompt_index,
            ref prompt_preview,
            ..
        } => {
            assert_eq!(target_prompt_index, 1);
            assert_eq!(prompt_preview.as_deref(), Some("please also add tests"));
        }
        ref other => panic!("expected confirm on the steer, got {other:?}"),
    }
    assert_eq!(
        agent_ref(&app, id).scrollback.selected(),
        steer_idx,
        "selection stays on the steer, not the turn-start prompt"
    );
}

/// A vanished steer index confirms the greatest remaining point before it, not a later prompt.
#[test]
fn vanished_steer_confirms_the_point_before_it() {
    let mut app = test_app_with_agent();
    let id = AgentId(0);
    {
        let agent = app.agents.get_mut(&id).unwrap();
        agent.scrollback.push_block(user_block("alpha", Some(0)));
        agent.scrollback.push_block(user_block("mid", Some(1)));
        agent
            .scrollback
            .push_block(interjection_block("please also add tests", Some(2)));
        agent.scrollback.push_block(user_block("later", Some(4)));
        agent.scrollback.prepare_layout(80, 40);
        agent.scrollback.set_selected(Some(2));
    }

    let effects = dispatch(Action::Rewind, &mut app);
    assert!(matches!(
        effects.first(),
        Some(Effect::FetchRewindPoints { .. })
    ));
    let effects = dispatch(
        Action::TaskComplete(TaskResult::RewindPointsLoaded {
            agent_id: id,
            points: vec![
                rewind_point_preview(0, "alpha"),
                rewind_point_preview(1, "mid"),
                rewind_point_preview(4, "later"),
            ],
        }),
        &mut app,
    );
    assert!(
        effects.is_empty(),
        "confirm waits for Yes/No, got {effects:?}"
    );

    match agent_ref(&app, id).rewind_state.as_ref().unwrap().phase {
        crate::views::rewind::RewindPhase::Confirm {
            target_prompt_index,
            ref prompt_preview,
            ..
        } => {
            assert_eq!(target_prompt_index, 1);
            assert_eq!(prompt_preview.as_deref(), Some("mid"));
        }
        ref other => panic!("expected confirm on the earlier point, got {other:?}"),
    }
}

/// `/rewind` lists a steer index after that row is gone. The highlight starts on the
/// nearest older point that is still on screen, not on the vanished steer.
#[test]
fn rewind_picker_skips_a_point_whose_steer_row_is_gone() {
    let mut app = test_app_with_agent();
    let id = AgentId(0);
    let alpha_idx = {
        let agent = app.agents.get_mut(&id).unwrap();
        let alpha = agent.scrollback.push_block(user_block("alpha", Some(0)));
        let steer = agent
            .scrollback
            .push_block(interjection_block("please also add tests", Some(1)));
        agent.scrollback.prepare_layout(80, 40);
        assert!(agent.scrollback.remove_entry(steer));
        agent.scrollback.index_of_id(alpha).unwrap()
    };

    let effects = dispatch(Action::RewindShowPicker, &mut app);
    assert!(matches!(
        effects.first(),
        Some(Effect::FetchRewindPoints { .. })
    ));
    dispatch(
        Action::TaskComplete(TaskResult::RewindPointsLoaded {
            agent_id: id,
            points: vec![
                rewind_point_preview(0, "alpha"),
                rewind_point_preview(1, "please also add tests"),
            ],
        }),
        &mut app,
    );

    let state = agent_ref(&app, id).rewind_state.as_ref().unwrap();
    match &state.phase {
        crate::views::rewind::RewindPhase::Picker { points, selected } => {
            assert_eq!(points.len(), 2, "the vanished point stays in the list");
            assert_eq!(
                points.get(*selected).map(|point| point.prompt_index),
                Some(0),
                "the highlight is the point still on screen"
            );
        }
        other => panic!("expected the picker off the vanished steer, got {other:?}"),
    }
    assert_eq!(state.anchor_entry_idx, alpha_idx);
}

/// A steer that is still on screen stays the newest highlight.
#[test]
fn rewind_picker_keeps_a_steer_that_is_still_on_screen() {
    let mut app = test_app_with_agent();
    let id = AgentId(0);
    let steer_idx = {
        let agent = app.agents.get_mut(&id).unwrap();
        agent.scrollback.push_block(user_block("alpha", Some(0)));
        let steer = agent
            .scrollback
            .push_block(interjection_block("please also add tests", Some(1)));
        agent.scrollback.prepare_layout(80, 40);
        agent.scrollback.index_of_id(steer).unwrap()
    };

    dispatch(Action::RewindShowPicker, &mut app);
    dispatch(
        Action::TaskComplete(TaskResult::RewindPointsLoaded {
            agent_id: id,
            points: vec![
                rewind_point_preview(0, "alpha"),
                rewind_point_preview(1, "please also add tests"),
            ],
        }),
        &mut app,
    );

    let state = agent_ref(&app, id).rewind_state.as_ref().unwrap();
    match &state.phase {
        crate::views::rewind::RewindPhase::Picker { points, selected } => {
            assert_eq!(*selected, 0);
            assert_eq!(
                points.get(*selected).map(|point| point.prompt_index),
                Some(1)
            );
        }
        other => panic!("expected the picker on the steer that is still there, got {other:?}"),
    }
    assert_eq!(state.anchor_entry_idx, steer_idx);
}

/// Two newer steers are gone and a steer under them is still listed. The highlight
/// moves past that steer to the prompt that still has a row.
#[test]
fn rewind_picker_skips_a_later_steer_when_the_steers_above_it_vanish() {
    let mut app = test_app_with_agent();
    let id = AgentId(0);
    let alpha_idx = {
        let agent = app.agents.get_mut(&id).unwrap();
        let alpha = agent.scrollback.push_block(user_block("alpha", Some(0)));
        agent
            .scrollback
            .push_block(interjection_block("still here", Some(1)));
        let above_a = agent
            .scrollback
            .push_block(interjection_block("gone first", Some(2)));
        let above_b = agent
            .scrollback
            .push_block(interjection_block("gone second", Some(3)));
        agent.scrollback.prepare_layout(80, 40);
        assert!(agent.scrollback.remove_entry(above_a));
        assert!(agent.scrollback.remove_entry(above_b));
        agent.scrollback.index_of_id(alpha).unwrap()
    };

    dispatch(Action::RewindShowPicker, &mut app);
    dispatch(
        Action::TaskComplete(TaskResult::RewindPointsLoaded {
            agent_id: id,
            points: vec![
                rewind_point_preview(0, "alpha"),
                rewind_point_preview(1, "still here"),
                rewind_point_preview(2, "gone first"),
                rewind_point_preview(3, "gone second"),
            ],
        }),
        &mut app,
    );

    let state = agent_ref(&app, id).rewind_state.as_ref().unwrap();
    match &state.phase {
        crate::views::rewind::RewindPhase::Picker { points, selected } => {
            assert_eq!(points.len(), 4, "the vanished steers stay in the list");
            assert_eq!(
                points.get(*selected).map(|point| point.prompt_index),
                Some(0),
                "the highlight moves past the later steer"
            );
        }
        other => panic!("expected the picker off the later steer, got {other:?}"),
    }
    assert_eq!(state.anchor_entry_idx, alpha_idx);
}

/// One vanished steer above a steer that is still there leaves the highlight on that steer.
#[test]
fn rewind_picker_keeps_the_steer_under_a_single_vanished_steer() {
    let mut app = test_app_with_agent();
    let id = AgentId(0);
    let steer_idx = {
        let agent = app.agents.get_mut(&id).unwrap();
        agent.scrollback.push_block(user_block("alpha", Some(0)));
        let steer = agent
            .scrollback
            .push_block(interjection_block("still here", Some(1)));
        let gone = agent
            .scrollback
            .push_block(interjection_block("gone", Some(2)));
        agent.scrollback.prepare_layout(80, 40);
        assert!(agent.scrollback.remove_entry(gone));
        agent.scrollback.index_of_id(steer).unwrap()
    };

    dispatch(Action::RewindShowPicker, &mut app);
    dispatch(
        Action::TaskComplete(TaskResult::RewindPointsLoaded {
            agent_id: id,
            points: vec![
                rewind_point_preview(0, "alpha"),
                rewind_point_preview(1, "still here"),
                rewind_point_preview(2, "gone"),
            ],
        }),
        &mut app,
    );

    let state = agent_ref(&app, id).rewind_state.as_ref().unwrap();
    match &state.phase {
        crate::views::rewind::RewindPhase::Picker { points, selected } => {
            assert_eq!(
                points.get(*selected).map(|point| point.prompt_index),
                Some(1)
            );
        }
        other => panic!("expected the picker on the steer under one vanished steer, got {other:?}"),
    }
    assert_eq!(state.anchor_entry_idx, steer_idx);
}

/// The only row left under the vanished run is that later steer, so the highlight
/// stays on the newest listed point instead of the steer.
#[test]
fn rewind_picker_leaves_the_newest_point_when_only_the_later_steer_remains() {
    let mut app = test_app_with_agent();
    let id = AgentId(0);
    {
        let agent = app.agents.get_mut(&id).unwrap();
        agent
            .scrollback
            .push_block(interjection_block("still here", Some(0)));
        let above_a = agent
            .scrollback
            .push_block(interjection_block("gone first", Some(1)));
        let above_b = agent
            .scrollback
            .push_block(interjection_block("gone second", Some(2)));
        agent.scrollback.prepare_layout(80, 40);
        assert!(agent.scrollback.remove_entry(above_a));
        assert!(agent.scrollback.remove_entry(above_b));
    }

    dispatch(Action::RewindShowPicker, &mut app);
    dispatch(
        Action::TaskComplete(TaskResult::RewindPointsLoaded {
            agent_id: id,
            points: vec![
                rewind_point_preview(0, "still here"),
                rewind_point_preview(1, "gone first"),
                rewind_point_preview(2, "gone second"),
            ],
        }),
        &mut app,
    );

    let state = agent_ref(&app, id).rewind_state.as_ref().unwrap();
    match &state.phase {
        crate::views::rewind::RewindPhase::Picker { points, selected } => {
            assert_eq!(points.len(), 3, "the vanished steers stay in the list");
            assert_eq!(
                points.get(*selected).map(|point| point.prompt_index),
                Some(2),
                "the highlight is not the later steer"
            );
        }
        other => panic!("expected the picker off the later steer, got {other:?}"),
    }
}

/// Every remaining point is later than the vanished steer, so the picker opens on the closest one.
#[test]
fn vanished_steer_with_only_later_points_opens_the_closest() {
    let mut app = test_app_with_agent();
    let id = AgentId(0);
    let closest_idx = {
        let agent = app.agents.get_mut(&id).unwrap();
        agent
            .scrollback
            .push_block(interjection_block("please also add tests", Some(1)));
        let closest = agent.scrollback.push_block(user_block("next", Some(3)));
        agent.scrollback.push_block(user_block("after", Some(5)));
        agent.scrollback.prepare_layout(80, 40);
        agent.scrollback.set_selected(Some(0));
        agent.scrollback.index_of_id(closest).unwrap()
    };

    let effects = dispatch(Action::Rewind, &mut app);
    assert!(matches!(
        effects.first(),
        Some(Effect::FetchRewindPoints { .. })
    ));
    dispatch(
        Action::TaskComplete(TaskResult::RewindPointsLoaded {
            agent_id: id,
            points: vec![
                rewind_point_preview(5, "after"),
                rewind_point_preview(3, "next"),
            ],
        }),
        &mut app,
    );

    let state = agent_ref(&app, id).rewind_state.as_ref().unwrap();
    match &state.phase {
        crate::views::rewind::RewindPhase::Picker { points, selected } => {
            assert_eq!(*selected, 1);
            assert_eq!(
                points.get(*selected).map(|point| point.prompt_index),
                Some(3)
            );
        }
        other => panic!("expected the picker on the closest later point, got {other:?}"),
    }
    assert_eq!(state.anchor_entry_idx, closest_idx);
}

/// Removing the selected steer leaves the highlight on the enclosing prompt.
/// The next prompt must not become the `/rewind` target.
#[test]
fn removing_the_selected_steer_rewinds_the_enclosing_prompt() {
    let mut app = test_app_with_agent();
    let id = AgentId(0);
    let (steer_id, alpha_idx) = {
        let agent = app.agents.get_mut(&id).unwrap();
        let alpha = agent.scrollback.push_block(user_block("alpha", Some(0)));
        agent
            .scrollback
            .push_block(interjection_block("earlier steer", Some(1)));
        let steer = agent
            .scrollback
            .push_block(interjection_block("please also add tests", Some(2)));
        agent.scrollback.push_block(user_block("bravo", Some(3)));
        agent.scrollback.prepare_layout(80, 40);
        let alpha_idx = agent.scrollback.index_of_id(alpha).unwrap();
        let steer_idx = agent.scrollback.index_of_id(steer).unwrap();
        agent.scrollback.set_selected(Some(steer_idx));
        (steer, alpha_idx)
    };

    assert!(
        app.agents
            .get_mut(&id)
            .unwrap()
            .scrollback
            .remove_entry(steer_id)
    );
    assert_eq!(
        agent_ref(&app, id).scrollback.selected(),
        Some(alpha_idx),
        "the highlight stays on the enclosing prompt"
    );

    let effects = dispatch(Action::Rewind, &mut app);
    assert!(matches!(
        effects.first(),
        Some(Effect::FetchRewindPoints { .. })
    ));
    let effects = dispatch(
        Action::TaskComplete(TaskResult::RewindPointsLoaded {
            agent_id: id,
            points: vec![
                rewind_point_preview(0, "alpha"),
                rewind_point_preview(3, "bravo"),
            ],
        }),
        &mut app,
    );
    assert!(
        effects.is_empty(),
        "confirm waits for Yes/No, got {effects:?}"
    );
    match agent_ref(&app, id).rewind_state.as_ref().unwrap().phase {
        crate::views::rewind::RewindPhase::Confirm {
            target_prompt_index,
            ..
        } => assert_eq!(target_prompt_index, 0),
        ref other => panic!("expected confirm on the enclosing prompt, got {other:?}"),
    }
}

/// A selected steer at the top has no enclosing prompt, so the highlight clears.
#[test]
fn removing_a_leading_selected_steer_clears_the_highlight() {
    let mut app = test_app_with_agent();
    let id = AgentId(0);
    let steer = {
        let agent = app.agents.get_mut(&id).unwrap();
        let steer = agent
            .scrollback
            .push_block(interjection_block("please also add tests", Some(0)));
        agent.scrollback.push_block(user_block("bravo", Some(1)));
        agent.scrollback.set_selected(Some(0));
        steer
    };

    assert!(
        app.agents
            .get_mut(&id)
            .unwrap()
            .scrollback
            .remove_entry(steer)
    );
    assert_eq!(agent_ref(&app, id).scrollback.selected(), None);
}

/// Removing a selected prompt still leaves the highlight on the row that slides into its place.
#[test]
fn removing_the_selected_prompt_keeps_the_row_that_slides_in() {
    let mut app = test_app_with_agent();
    let id = AgentId(0);
    let prompt = {
        let agent = app.agents.get_mut(&id).unwrap();
        let prompt = agent.scrollback.push_block(user_block("alpha", Some(0)));
        agent.scrollback.push_block(user_block("bravo", Some(1)));
        agent.scrollback.set_selected(Some(0));
        prompt
    };

    assert!(
        app.agents
            .get_mut(&id)
            .unwrap()
            .scrollback
            .remove_entry(prompt)
    );
    assert_eq!(agent_ref(&app, id).scrollback.selected(), Some(0));
}

/// Legacy meta-less scrollbacks: the positional count inside `shell_prompt_index_at` must also exclude interjections.
#[test]
fn shell_prompt_index_at_counting_fallback_skips_interjections() {
    use super::super::rewind::shell_prompt_index_at;

    let mut sb = ScrollbackState::new();
    sb.push_block(user_block("alpha", None));
    sb.push_block(RenderBlock::interjection_prompt("steer"));
    let bravo = sb.push_block(user_block("bravo", None));

    let bravo_idx = sb.index_of_id(bravo).unwrap();
    assert_eq!(shell_prompt_index_at(&sb, bravo_idx), Some(1));
}

#[test]
fn fallback_path_returns_correct_idx_when_prompt_index_is_none() {
    let mut sb = ScrollbackState::new();
    let alpha = sb.push_block(user_block("alpha", None));
    sb.push_block(RenderBlock::agent_message("a"));
    let bravo = sb.push_block(user_block("bravo", None));
    sb.push_block(RenderBlock::agent_message("b"));
    let charlie = sb.push_block(user_block("charlie", None));
    sb.push_block(RenderBlock::agent_message("c"));

    let alpha_idx = sb.index_of_id(alpha).unwrap();
    let bravo_idx = sb.index_of_id(bravo).unwrap();
    let charlie_idx = sb.index_of_id(charlie).unwrap();

    assert_eq!(
        find_user_prompt_entry_for_shell_index(&sb, 0),
        Some(alpha_idx)
    );
    assert_eq!(
        find_user_prompt_entry_for_shell_index(&sb, 1),
        Some(bravo_idx)
    );
    assert_eq!(
        find_user_prompt_entry_for_shell_index(&sb, 2),
        Some(charlie_idx)
    );
}

/// The status-bar context chip, built the same way the footer renders it.
fn footer_context_text(agent: &AgentView) -> String {
    let used = agent.context_state.as_ref().map(|state| state.used);
    let total = agent
        .context_state
        .as_ref()
        .and_then(|state| (state.total > 0).then_some(state.total))
        .or_else(|| agent.session.models.get_context_window());
    let line = crate::views::context_bar::context_bar_line_for_session(
        used,
        total,
        false,
        &crate::theme::Theme::default(),
        agent.chat_kind,
    )
    .expect("context footer");
    line.spans
        .iter()
        .map(|span| span.content.as_ref())
        .collect()
}

/// A successful conversation rewind replaces the footer numerator with the shell's post-rewind estimate and keeps the reported window.
#[test]
fn rewind_success_replaces_footer_context_with_post_rewind_usage() {
    let response: crate::views::rewind::RewindResponse = serde_json::from_value(serde_json::json!({
        "success": true,
        "target_prompt_index": 0,
        "mode": "conversation_only",
        "prompt_text": "alpha",
        "context_tokens": 25_000,
    }))
    .expect("shell rewind json");
    assert_eq!(response.context_tokens, Some(25_000));

    let mut app = test_app_with_agent();
    let id = AgentId(0);
    {
        let agent = app.agents.get_mut(&id).unwrap();
        agent.apply_context_used(80_000, 200_000);
        agent.scrollback.push_block(user_block("alpha", Some(0)));
        agent
            .scrollback
            .push_block(RenderBlock::agent_message("a"));
    }
    assert_eq!(footer_context_text(agent_ref(&app, id)), "80K / 200K");

    dispatch(
        Action::TaskComplete(TaskResult::RewindExecuteComplete {
            agent_id: id,
            response,
        }),
        &mut app,
    );

    let agent = agent_ref(&app, id);
    let state = agent.context_state.as_ref().expect("context bar");
    assert_eq!(state.used, 25_000);
    assert_eq!(state.total, 200_000);
    assert_eq!(footer_context_text(agent), "25K / 200K");
    assert_eq!(
        agent.toast.as_ref().map(|(message, _)| message.as_str()),
        Some("Reverted conversation")
    );
}

/// A rewind result with no estimate leaves the footer where it was, including a non-zero reading.
#[test]
fn rewind_success_without_context_tokens_keeps_footer_usage() {
    let response: crate::views::rewind::RewindResponse = serde_json::from_value(serde_json::json!({
        "success": true,
        "target_prompt_index": 0,
        "mode": "files_only",
        "reverted_files": ["src/main.rs"],
    }))
    .expect("files-only rewind json");
    assert!(response.context_tokens.is_none());

    let mut app = test_app_with_agent();
    let id = AgentId(0);
    {
        let agent = app.agents.get_mut(&id).unwrap();
        agent.apply_context_used(80_000, 200_000);
        agent.scrollback.push_block(user_block("alpha", Some(0)));
    }

    dispatch(
        Action::TaskComplete(TaskResult::RewindExecuteComplete {
            agent_id: id,
            response,
        }),
        &mut app,
    );

    let agent = agent_ref(&app, id);
    let state = agent.context_state.as_ref().expect("context bar");
    assert_eq!(state.used, 80_000);
    assert_eq!(state.total, 200_000);
    assert_eq!(footer_context_text(agent), "80K / 200K");
}
