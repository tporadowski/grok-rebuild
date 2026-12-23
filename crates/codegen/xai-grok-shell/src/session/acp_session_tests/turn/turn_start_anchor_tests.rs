use super::disk_full_tests::{block_on_session, current_thread_local};
use super::support::*;
use super::*;
use std::sync::Arc;
use tokio::sync::mpsc;

#[test]
fn host_turn_stamps_fresh_turn_start() {
    block_on_session(|| {
        current_thread_local(async {
            let (gateway_tx, _gateway_rx) =
                mpsc::unbounded_channel::<xai_acp_lib::AcpClientMessage>();
            let (persistence_tx, persistence_rx) = mpsc::unbounded_channel::<PersistenceMsg>();
            drain_persistence(persistence_rx);
            let actor =
                Arc::new(create_test_actor(0, 256_000, 85, gateway_tx, persistence_tx).await);

            // Stale anchor left by an inference turn 11 hours ago.
            let stale_ms = chrono::Utc::now().timestamp_millis() - 11 * 60 * 60 * 1000;
            actor.chat_state_handle.record_turn_start(stale_ms);

            let before_ms = chrono::Utc::now().timestamp_millis();
            Box::pin(actor.handle_prompt(
                "p-session-info",
                vec![acp::ContentBlock::Text(acp::TextContent::new(
                    "/session-info",
                ))],
                PromptMode::Agent,
                None,
                None,
                None,
                None,
                false,
                false,
                None,
                None,
                None,
            ))
            .await
            .expect("/session-info ends the turn host-side");

            let meta = actor
                .chat_state_handle
                .get_notification_meta()
                .await
                .expect("notification meta present after the turn");
            let anchor = meta.turn_start_ms.expect("turn_start_ms stamped");
            assert!(
                anchor >= before_ms,
                "kept stale anchor: {anchor} < {before_ms}"
            );
        });
    });
}

#[test]
fn chat_session_history_includes_typed_info_commands() {
    block_on_session(|| {
        current_thread_local(async {
            let (gateway_tx, _gateway_rx) =
                mpsc::unbounded_channel::<xai_acp_lib::AcpClientMessage>();
            let (persistence_tx, persistence_rx) = mpsc::unbounded_channel::<PersistenceMsg>();
            drain_persistence(persistence_rx);
            let mut actor =
                create_test_actor(0, 256_000, 85, gateway_tx, persistence_tx).await;
            actor.is_chat_kind = false;
            let actor = Arc::new(actor);
            actor.remember_chat_typed_command("/session-info").await;
            let before = actor.chat_state_handle.get_conversation().await;
            assert!(
                before
                    .iter()
                    .all(|item| !item.text_content().contains("/session-info")),
                "a Build session must leave the typed command out of history"
            );

            let (gateway_tx, _gateway_rx) =
                mpsc::unbounded_channel::<xai_acp_lib::AcpClientMessage>();
            let (persistence_tx, persistence_rx) = mpsc::unbounded_channel::<PersistenceMsg>();
            drain_persistence(persistence_rx);
            let mut actor =
                create_test_actor(0, 256_000, 85, gateway_tx, persistence_tx).await;
            actor.is_chat_kind = true;
            let actor = Arc::new(actor);
            Box::pin(actor.handle_prompt(
                "p-session-info",
                vec![acp::ContentBlock::Text(acp::TextContent::new(
                    "/session-info",
                ))],
                PromptMode::Agent,
                None,
                None,
                None,
                None,
                false,
                false,
                None,
                None,
                None,
            ))
            .await
            .expect("/session-info ends the turn host-side");
            Box::pin(actor.handle_prompt(
                "p-context",
                vec![acp::ContentBlock::Text(acp::TextContent::new("/context"))],
                PromptMode::Agent,
                None,
                None,
                None,
                None,
                false,
                false,
                None,
                None,
                None,
            ))
            .await
            .expect("/context ends the turn host-side");
            actor.remember_chat_typed_command("/compact").await;
            actor
                .remember_chat_typed_command("/context-window")
                .await;
            actor.remember_chat_typed_command("/status").await;

            let texts: Vec<String> = actor
                .chat_state_handle
                .get_conversation()
                .await
                .iter()
                .map(|item| item.text_content())
                .filter(|text| text.starts_with('/'))
                .collect();
            assert_eq!(
                texts,
                vec![
                    "/session-info".to_string(),
                    "/context".to_string(),
                    "/compact".to_string(),
                ]
            );
        });
    });
}

#[test]
fn chat_resume_keeps_bare_feedback_and_goal_status() {
    block_on_session(|| {
        current_thread_local(async {
            let (gateway_tx, _gateway_rx) =
                mpsc::unbounded_channel::<xai_acp_lib::AcpClientMessage>();
            let (persistence_tx, mut persistence_rx) = mpsc::unbounded_channel::<PersistenceMsg>();
            let mut actor =
                create_test_actor(0, 256_000, 85, gateway_tx, persistence_tx).await;
            actor.is_chat_kind = true;
            let actor = Arc::new(actor);
            Box::pin(actor.handle_prompt(
                "p-goal-status",
                vec![acp::ContentBlock::Text(acp::TextContent::new(
                    "/goal status",
                ))],
                PromptMode::Agent,
                None,
                None,
                None,
                None,
                false,
                false,
                None,
                None,
                None,
            ))
            .await
            .expect("/goal status ends the turn host-side");
            actor.record_resume_visible_command("/feedback").await;
            actor.record_resume_visible_command("/feedback the form").await;
            actor.record_resume_visible_command("/goal pause").await;
            actor
                .remember_chat_typed_command("/goal")
                .await;

            let texts: Vec<String> = actor
                .chat_state_handle
                .get_conversation()
                .await
                .iter()
                .filter(|item| matches!(item, crate::sampling::ConversationItem::User(_)))
                .map(|item| item.text_content())
                .filter(|text| text.starts_with('/'))
                .collect();
            assert_eq!(
                texts,
                vec!["/goal status".to_string(), "/feedback".to_string()]
            );
            let mut echoed = Vec::new();
            while let Ok(message) = persistence_rx.try_recv() {
                let PersistenceMsg::Update(crate::session::storage::SessionUpdate::Acp(
                    notification,
                )) = message
                else {
                    continue;
                };
                let acp::SessionUpdate::UserMessageChunk(chunk) = &notification.update else {
                    continue;
                };
                if !crate::session::storage::is_host_turn_chunk(chunk) {
                    continue;
                }
                let acp::ContentBlock::Text(text) = &chunk.content else {
                    continue;
                };
                echoed.push(text.text.clone());
            }
            assert!(
                echoed.iter().any(|text| text == "/goal status"),
                "resume replays the typed /goal status, got {echoed:?}"
            );
            assert!(
                echoed.iter().any(|text| text == "/feedback"),
                "resume replays bare /feedback, got {echoed:?}"
            );
        });
    });
}

#[test]
fn chat_context_during_a_running_goal_lands_in_the_session_log() {
    block_on_session(|| {
        current_thread_local(async {
            let (gateway_tx, _gateway_rx) =
                mpsc::unbounded_channel::<xai_acp_lib::AcpClientMessage>();
            let (persistence_tx, mut persistence_rx) = mpsc::unbounded_channel::<PersistenceMsg>();
            let mut actor =
                create_test_actor(0, 256_000, 85, gateway_tx, persistence_tx).await;
            actor.is_chat_kind = true;
            let actor = Arc::new(actor);
            actor
                .chat_state_handle
                .push_user_message(crate::sampling::ConversationItem::user(
                    "goal round".to_string(),
                ));
            actor.state.lock().await.running_task = Some(running_task_stub("goal-round"));
            while persistence_rx.try_recv().is_ok() {}

            actor
                .remember_chat_typed_command_when_idle("/context")
                .await;

            let texts: Vec<String> = actor
                .chat_state_handle
                .get_conversation()
                .await
                .iter()
                .map(|item| item.text_content())
                .filter(|text| text.starts_with('/') || text == "goal round")
                .collect();
            assert_eq!(
                texts,
                vec!["goal round".to_string()],
                "the running goal must not take /context into its conversation"
            );
            let message = persistence_rx
                .try_recv()
                .expect("typed /context persisted while the goal runs");
            let PersistenceMsg::Update(crate::session::storage::SessionUpdate::Acp(
                notification,
            )) = message
            else {
                panic!("expected an ACP update, got {message:?}");
            };
            let acp::SessionUpdate::UserMessageChunk(chunk) = &notification.update else {
                panic!("expected a user chunk, got {:?}", notification.update);
            };
            assert!(
                crate::session::storage::is_host_turn_chunk(chunk),
                "typed /context during a goal stays a host turn"
            );
            let acp::ContentBlock::Text(text) = &chunk.content else {
                panic!("expected text, got {:?}", chunk.content);
            };
            assert_eq!(text.text, "/context");
            assert!(
                persistence_rx.try_recv().is_err(),
                "one log line, at the moment the command was typed"
            );
        });
    });
}

#[test]
fn stopped_compact_records_a_host_turn_when_the_session_is_idle() {
    block_on_session(|| {
        current_thread_local(async {
            let (gateway_tx, _gateway_rx) =
                mpsc::unbounded_channel::<xai_acp_lib::AcpClientMessage>();
            let (persistence_tx, mut persistence_rx) = mpsc::unbounded_channel::<PersistenceMsg>();
            let mut actor =
                create_test_actor(0, 256_000, 85, gateway_tx, persistence_tx).await;
            actor.is_chat_kind = true;
            let actor = Arc::new(actor);
            while persistence_rx.try_recv().is_ok() {}
            actor.record_resume_visible_command("/compact").await;
            let message = persistence_rx
                .try_recv()
                .expect("stopped /compact persisted");
            let PersistenceMsg::Update(crate::session::storage::SessionUpdate::Acp(
                notification,
            )) = message
            else {
                panic!("expected an ACP update, got {message:?}");
            };
            let acp::SessionUpdate::UserMessageChunk(chunk) = &notification.update else {
                panic!("expected a user chunk, got {:?}", notification.update);
            };
            assert!(crate::session::storage::is_host_turn_chunk(chunk));
            let acp::ContentBlock::Text(text) = &chunk.content else {
                panic!("expected text, got {:?}", chunk.content);
            };
            assert_eq!(text.text, "/compact");
            let texts: Vec<String> = actor
                .chat_state_handle
                .get_conversation()
                .await
                .iter()
                .map(|item| item.text_content())
                .filter(|text| text == "/compact")
                .collect();
            assert_eq!(texts, vec!["/compact".to_string()]);
        });
    });
}

#[test]
fn typed_compact_persists_a_host_turn_prompt() {
    block_on_session(|| {
        current_thread_local(async {
            let (gateway_tx, _gateway_rx) =
                mpsc::unbounded_channel::<xai_acp_lib::AcpClientMessage>();
            let (persistence_tx, mut persistence_rx) = mpsc::unbounded_channel::<PersistenceMsg>();
            let actor =
                Arc::new(create_test_actor(0, 256_000, 85, gateway_tx, persistence_tx).await);
            while persistence_rx.try_recv().is_ok() {}
            actor.persist_typed_compact_prompt();
            let message = persistence_rx.try_recv().expect("compact prompt persisted");
            let PersistenceMsg::Update(crate::session::storage::SessionUpdate::Acp(
                notification,
            )) = message
            else {
                panic!("expected an ACP update, got {message:?}");
            };
            let acp::SessionUpdate::UserMessageChunk(chunk) = &notification.update else {
                panic!("expected a user chunk, got {:?}", notification.update);
            };
            assert!(
                crate::session::storage::is_host_turn_chunk(chunk),
                "typed /compact must stay a host turn"
            );
            let acp::ContentBlock::Text(text) = &chunk.content else {
                panic!("expected text, got {:?}", chunk.content);
            };
            assert_eq!(text.text, "/compact");
        });
    });
}
