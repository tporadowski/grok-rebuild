//! A slash submitted after a finished `!` command must reload after that command.
//!
//! The pager queues the slash until the bash turn is idle. The prompt RPC returns
//! only after `handle_direct_bash_command` has flushed, and that flush waits until
//! the session loop has forwarded the execute card. The slash is persisted after that.

use super::support::create_test_actor_with_terminal;
use super::*;
use crate::agent::update_chunk_merge::ReplayBuffer;
use crate::extensions::prompt_meta::PromptBlockMeta;
use crate::session::replay_events::SessionEvent;
use std::sync::Arc;

const COMMAND: &str = "printf v106-x10";

struct FinishedTerminal;

#[async_trait::async_trait]
impl crate::terminal::AsyncTerminalRunner for FinishedTerminal {
    async fn run(
        &self,
        _request: crate::terminal::runner::TerminalRunRequest,
    ) -> Result<crate::terminal::runner::TerminalRunResult, crate::terminal::runner::TerminalError>
    {
        Ok(crate::terminal::runner::TerminalRunResult {
            combined_output: "v106-x10\n".to_string(),
            exit_code: Some(0),
            truncated: false,
            signal: None,
            timed_out: false,
        })
    }
}

fn bash_block(command: &str) -> acp::ContentBlock {
    let meta = PromptBlockMeta::bash(command);
    acp::ContentBlock::Text(
        acp::TextContent::new(command.to_string()).meta(
            serde_json::to_value(&meta)
                .expect("PromptBlockMeta serializes")
                .as_object()
                .cloned(),
        ),
    )
}

fn sampling_client() -> crate::sampling::Client {
    crate::sampling::Client::new(xai_grok_sampler::SamplerConfig {
        api_key: Some("test-key".to_owned()),
        base_url: "http://localhost".to_owned(),
        model: "test-model".to_owned(),
        context_window: 256_000,
        ..Default::default()
    })
    .expect("sampling client")
}

fn replay_label(update: &acp::SessionUpdate) -> Option<String> {
    match update {
        acp::SessionUpdate::UserMessageChunk(chunk) => {
            let acp::ContentBlock::Text(text) = &chunk.content else {
                return None;
            };
            Some(format!("user:{}", text.text))
        }
        acp::SessionUpdate::ToolCall(tool_call) => Some(format!("tool:{}", tool_call.title)),
        other => Some(format!("other:{other:?}")),
    }
}

/// Parent reload order: `prepare_replay_lines`, then `ReplayToolCollapser`, matching
/// `replay_session_updates` / `forward_raw_replay_line`.
fn collapsed_replay_labels(contents: &str) -> Vec<String> {
    let prepared = crate::session::storage::prepare_replay_lines(contents, None);
    let mut collapser = crate::session::storage::ReplayToolCollapser::new();
    let mut labels = Vec::new();
    for line in prepared.lines {
        let Ok(update) = crate::session::storage::SessionUpdateEnvelope::from_str(line) else {
            continue;
        };
        let crate::session::storage::SessionUpdate::Acp(notification) = update else {
            continue;
        };
        let Some(update) = collapser.push(notification.update) else {
            continue;
        };
        if let Some(label) = replay_label(&update) {
            labels.push(label);
        }
    }
    labels
}

fn position_of(labels: &[String], needle: &str) -> usize {
    labels
        .iter()
        .position(|label| label.contains(needle))
        .unwrap_or_else(|| panic!("missing {needle} in {labels:?}"))
}

/// The session loop forwards tool events while the command runs. The slash is written
/// only after that flush returns, which is when the pager becomes idle and drains it.
#[tokio::test(flavor = "current_thread")]
async fn slash_after_a_finished_bash_command_reloads_after_that_command() {
    let local = tokio::task::LocalSet::new();
    local
        .run_until(async {
            let session_dir = tempfile::TempDir::new().expect("session dir");
            let info = crate::session::info::Info {
                id: acp::SessionId::new("test-actor"),
                cwd: session_dir.path().to_string_lossy().into_owned(),
            };
            let persistence = crate::session::persistence::new_with_explicit_dir(
                &info,
                session_dir.path().to_path_buf(),
                acp::ModelId::new("test-model"),
                sampling_client(),
                "test-model".to_owned(),
                crate::session::persistence::ExplicitSessionOpen::New {
                    identity: None,
                    next_trace_turn: None,
                },
            )
            .await
            .expect("persistence actor");
            let (gateway_tx, _gateway_rx) = tokio::sync::mpsc::unbounded_channel();
            let (mut actor, mut event_rx) = create_test_actor_with_terminal(
                0,
                256_000,
                85,
                gateway_tx,
                persistence.tx.clone(),
                Arc::new(FinishedTerminal),
            )
            .await;
            actor.session_info = info.clone();
            let actor = Arc::new(actor);
            let pump_actor = Arc::clone(&actor);
            tokio::task::spawn_local(async move {
                let mut replay_buffer = ReplayBuffer::new(pump_actor.buffering_settings.clone());
                while let Some(event) = event_rx.recv().await {
                    match event {
                        SessionEvent::Notification(notification) => {
                            let out = replay_buffer.consume_chunk(notification);
                            if let Some((first, second)) = out {
                                pump_actor.emit_buffered(first).await;
                                if let Some(second) = second {
                                    pump_actor.emit_buffered(second).await;
                                }
                            }
                        }
                        SessionEvent::FlushReplay { respond_to } => {
                            if let Some(notification) = replay_buffer.flush() {
                                pump_actor.emit_buffered(notification).await;
                            }
                            if let Some(tx) = respond_to {
                                let _ = tx.send(());
                            }
                        }
                    }
                }
            });
            tokio::task::yield_now().await;

            let block = bash_block(COMMAND);
            assert_eq!(
                SessionActor::extract_bash_command(&[block.clone()]).as_deref(),
                Some(COMMAND),
                "the pager's bash block is the direct-bash prompt shape"
            );
            let turn = actor
                .handle_turn_input(TurnInputRequest {
                    prompt_id: "bash-1".to_string(),
                    input_origin: InputOrigin::new(crate::session::PromptOrigin::User),
                    prompt_blocks: vec![block],
                    prompt_mode: PromptMode::Agent,
                    trace_gcs_config: None,
                    artifact_tracker: None,
                    client_identifier: None,
                    screen_mode: None,
                    verbatim: true,
                    send_now: false,
                    json_schema: None,
                    persist_ack: None,
                    parsed_prompt_tx: None,
                    traceparent: None,
                    start_gate: None,
                })
                .await;
            assert!(turn.is_ok(), "bash turn failed: {turn:?}");

            // The pager drains a queued slash only after this turn's prompt RPC returns.
            actor.persist_typed_compact_prompt();
            actor.persist_host_turn_user_echo("/help", "help");
            let (respond_to, response_rx) = tokio::sync::oneshot::channel();
            persistence
                .tx
                .send(crate::session::persistence::PersistenceMsg::FlushAndAck { respond_to })
                .expect("flush dispatch");
            response_rx.await.expect("flush reply").expect("flush");

            let updates = std::fs::read_to_string(session_dir.path().join("updates.jsonl"))
                .expect("updates jsonl");
            assert!(
                updates.contains("bash_command"),
                "the bash user chunk must keep its command meta\n{updates}"
            );
            let labels = collapsed_replay_labels(&updates);
            let command_row = position_of(&labels, &format!("user:{COMMAND}"));
            let execute_card = position_of(&labels, &format!("tool:Execute `{COMMAND}`"));
            let compact = position_of(&labels, "user:/compact");
            let help = position_of(&labels, "user:/help");
            assert!(
                command_row < compact && execute_card < compact,
                "slash reloaded before the shell command\n{labels:?}\n{updates}"
            );
            assert!(
                command_row < help && execute_card < help,
                "host-turn slash reloaded before the shell command\n{labels:?}\n{updates}"
            );
        })
        .await;
}
