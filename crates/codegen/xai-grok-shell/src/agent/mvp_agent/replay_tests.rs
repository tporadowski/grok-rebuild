//! Replays records earlier builds wrote and asserts on what reaches the client.

use agent_client_protocol as acp;
use serde_json::Value;

use super::MvpAgent;
use crate::tools::task_completed_frame::FRAME_MAX_BYTES;
use xai_acp_lib::{AcpAgentGatewaySender as GatewaySender, AcpClientMessage};

/// The record is built from the real notification type.
/// Renaming a field the refit looks up by name then fails this test rather than silently putting oversized lines back on the wire.
#[tokio::test]
async fn replay_shrinks_an_oversized_completion() {
    let (agent, mut rx) = build_agent_with_gateway();
    let line = replay_line(&recorded_completion("Z".repeat(2 * 1024 * 1024)));

    agent.forward_raw_replay_line(
        &line,
        /*persist_data*/ None,
        /*target_client_id*/ None,
        /*mark_replay*/ false,
        &mut crate::session::storage::ReplayToolCollapser::new(),
    );

    let params = next_ext_notification_params(&mut rx).expect("the record must still be sent");
    assert!(
        params.len() <= FRAME_MAX_BYTES,
        "replayed {} bytes",
        params.len()
    );
    assert!(
        params.contains("/tmp/bg-old.log"),
        "the log pointer is kept"
    );
    assert!(
        params.contains("keep me"),
        "a field this build does not model must survive the refit"
    );
}

fn recorded_completion(output: String) -> Value {
    use crate::extensions::notification::{SessionNotification, SessionUpdate};

    let notification = SessionNotification {
        session_id: acp::SessionId::new("s"),
        update: SessionUpdate::TaskCompleted {
            task_snapshot: xai_grok_tools::types::TaskSnapshot {
                task_id: "bg-old".to_string(),
                command: "grep -r pattern .".to_string(),
                display_command: None,
                cwd: "/workspace".to_string(),
                start_time: std::time::SystemTime::now(),
                end_time: Some(std::time::SystemTime::now()),
                output,
                output_file: std::path::PathBuf::from("/tmp/bg-old.log"),
                truncated: false,
                output_total_bytes: 0,
                exit_code: Some(0),
                signal: None,
                completed: true,
                block_waited: false,
                explicitly_killed: false,
                kill_result_delivered: false,
                kind: Default::default(),
                owner_session_id: None,
                description: None,
                is_backgrounded: true,
            },
            will_wake: false,
        },
        meta: None,
    };
    let mut record = serde_json::to_value(&notification).expect("serialize");
    if let Some(snap) = record
        .get_mut("update")
        .and_then(|u| u.get_mut("task_snapshot"))
        .and_then(|s| s.as_object_mut())
    {
        snap.insert(
            "a_field_from_another_build".into(),
            Value::String("keep me".to_string()),
        );
    }
    record
}

fn replay_line(record: &Value) -> String {
    serde_json::json!({ "method": "_x.ai/session/update", "params": record }).to_string()
}

/// The branch a plain resume takes: `_meta` is added to the record, so the fit has to happen after that and not before.
#[tokio::test]
async fn a_marked_replay_is_fitted_after_its_metadata_is_added() {
    let (agent, mut rx) = build_agent_with_gateway();
    let line = replay_line(&recorded_completion("Z".repeat(2 * 1024 * 1024)));
    let persist = serde_json::json!({ "padding": "p".repeat(8 * 1024) });

    agent.forward_raw_replay_line(
        &line,
        Some(&persist),
        /*target_client_id*/ None,
        /*mark_replay*/ true,
        &mut crate::session::storage::ReplayToolCollapser::new(),
    );

    let params = next_ext_notification_params(&mut rx).expect("the record must still be sent");
    assert!(
        params.len() <= FRAME_MAX_BYTES,
        "replayed {} bytes once the metadata was added",
        params.len()
    );
    assert!(params.contains("isReplay"));
}

/// A completion nothing can shrink is dropped, because sending it is what closes the connection.
#[tokio::test]
async fn replay_drops_a_completion_nothing_can_shrink() {
    let (agent, mut rx) = build_agent_with_gateway();
    let mut record = recorded_completion(String::new());
    if let Some(snap) = record
        .get_mut("update")
        .and_then(|u| u.get_mut("task_snapshot"))
        .and_then(|s| s.as_object_mut())
    {
        snap.insert(
            "task_id".into(),
            Value::String("t".repeat(2 * FRAME_MAX_BYTES)),
        );
    }
    let line = replay_line(&record);

    agent.forward_raw_replay_line(
        &line,
        /*persist_data*/ None,
        /*target_client_id*/ None,
        /*mark_replay*/ false,
        &mut crate::session::storage::ReplayToolCollapser::new(),
    );

    assert!(next_ext_notification_params(&mut rx).is_none());
}

#[tokio::test]
async fn replay_forwards_records_within_the_limit_untouched() {
    let (agent, mut rx) = build_agent_with_gateway();
    let record = recorded_completion("hi\n".to_string());
    let line = replay_line(&record);

    agent.forward_raw_replay_line(
        &line,
        /*persist_data*/ None,
        /*target_client_id*/ None,
        /*mark_replay*/ false,
        &mut crate::session::storage::ReplayToolCollapser::new(),
    );

    let params = next_ext_notification_params(&mut rx).expect("forwarded");
    assert_eq!(params, serde_json::to_string(&record).unwrap());
}

#[tokio::test]
async fn replay_leaves_other_oversized_records_alone() {
    let (agent, mut rx) = build_agent_with_gateway();

    let recorded = format!(
        r#"{{"sessionId":"s","update":{{"sessionUpdate":"subagent_spawned","subagent_id":"{}"}}}}"#,
        "x".repeat(64 * 1024)
    );
    let line = format!(r#"{{"method":"_x.ai/session/update","params":{recorded}}}"#);
    agent.forward_raw_replay_line(
        &line,
        /*persist_data*/ None,
        /*target_client_id*/ None,
        /*mark_replay*/ false,
        &mut crate::session::storage::ReplayToolCollapser::new(),
    );

    let params = next_ext_notification_params(&mut rx).expect("forwarded");
    assert_eq!(params, recorded);
}

#[tokio::test]
async fn parent_replay_does_not_emit_meta_less_unfinished_tool_call() {
    let (agent, mut rx) = build_agent_with_gateway();
    let mut collapser = crate::session::storage::ReplayToolCollapser::new();
    let tool = r#"{"method":"session/update","params":{"sessionId":"s","update":{"sessionUpdate":"tool_call","toolCallId":"t1","title":"bash","status":"pending"},"_meta":{"eventId":"s-1"}}}"#;
    let start = r#"{"method":"session/update","params":{"sessionId":"s","update":{"sessionUpdate":"tool_call_update","toolCallId":"t1","title":"ls"},"_meta":{"eventId":"s-2"}}}"#;
    agent.forward_raw_replay_line(tool, None, None, false, &mut collapser);
    agent.forward_raw_replay_line(start, None, None, false, &mut collapser);
    assert_eq!(collapser.pending_len(), 1);
    assert!(
        rx.try_recv().is_err(),
        "parent must not synthesize a meta-less ToolCall at EOF"
    );
}

/// Stale-task reconciliation on a cold load builds its completion from a recorded command of any size, so its line is measured like the rest.
#[tokio::test]
async fn a_stale_task_completion_is_frame_bounded() {
    let (agent, mut rx) = build_agent_with_gateway();
    let dir = tempfile::tempdir().unwrap();
    let line = format!(
        r#"{{"timestamp":1,"method":"_x.ai/session/update","params":{{"sessionId":"s","update":{{"sessionUpdate":"task_backgrounded","task_id":"stale-1","command":"{}","cwd":"/tmp"}}}}}}"#,
        "c".repeat(64 * 1024)
    );
    let path = dir.path().join("updates.jsonl");
    std::fs::write(&path, line).unwrap();

    agent.reconcile_stale_background_tasks(&acp::SessionId::new("s"), &Some(path));

    let params = next_ext_notification_params(&mut rx).expect("the stale task must be reported");
    assert!(
        params.len() <= FRAME_MAX_BYTES,
        "reconciliation emitted {} bytes",
        params.len()
    );
    assert!(params.contains("session_restart"));
}

#[tokio::test]
async fn stale_task_reconcile_keeps_incrementals_without_list() {
    let (agent, mut rx) = build_agent_with_gateway();
    let dir = tempfile::tempdir().unwrap();
    let line = r#"{"timestamp":1,"method":"_x.ai/session/update","params":{"sessionId":"s","update":{"sessionUpdate":"task_backgrounded","task_id":"stale-1","command":"sleep 1","cwd":"/tmp"}}}"#;
    let path = dir.path().join("updates.jsonl");
    std::fs::write(&path, line).unwrap();

    agent.reconcile_stale_background_tasks(&acp::SessionId::new("s"), &Some(path));

    let notifs = drain_ext_notifications(&mut rx);
    assert!(
        notifs.iter().any(|(method, params)| {
            method == "x.ai/task_completed" && params.contains("session_restart")
        }),
        "incremental completion must stay: {notifs:?}"
    );
    assert!(
        !notifs.iter().any(|(method, params)| {
            method == "x.ai/session_notification"
                && params.contains("\"sessionUpdate\":\"background_tasks\"")
        }),
        "reconcile is not the last-wins list writer: {notifs:?}"
    );
}

#[tokio::test]
async fn cold_load_with_no_orphans_emits_no_reconcile_notifications() {
    let (agent, mut rx) = build_agent_with_gateway();
    let dir = tempfile::tempdir().unwrap();
    let line = r#"{"timestamp":1,"method":"_x.ai/session/update","params":{"sessionId":"s","update":{"sessionUpdate":"task_backgrounded","task_id":"done-1","command":"sleep 1","cwd":"/tmp"}}}
{"timestamp":2,"method":"_x.ai/session/update","params":{"sessionId":"s","update":{"sessionUpdate":"task_completed","task_snapshot":{"task_id":"done-1"}}}}"#;
    let path = dir.path().join("updates.jsonl");
    std::fs::write(&path, line).unwrap();

    agent.reconcile_stale_background_tasks(&acp::SessionId::new("s"), &Some(path));

    let notifs = drain_ext_notifications(&mut rx);
    assert!(
        notifs.is_empty(),
        "paired tasks must not emit reconcile traffic: {notifs:?}"
    );
}

fn build_agent_with_gateway() -> (
    MvpAgent,
    tokio::sync::mpsc::UnboundedReceiver<AcpClientMessage>,
) {
    use crate::agent::config::Config as AgentConfig;
    use xai_grok_login::{AuthManager, GrokComConfig};

    let temp_dir = tempfile::tempdir().unwrap();
    let auth_manager =
        std::sync::Arc::new(AuthManager::new(temp_dir.path(), GrokComConfig::default()));
    let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
    let agent = MvpAgent::new(
        GatewaySender::new(tx),
        &AgentConfig::default(),
        auth_manager,
        None,
        None,
    )
    .expect("valid test config");
    (agent, rx)
}

fn next_ext_notification_params(
    rx: &mut tokio::sync::mpsc::UnboundedReceiver<AcpClientMessage>,
) -> Option<String> {
    drain_ext_notifications(rx)
        .into_iter()
        .next()
        .map(|(_, params)| params)
}

struct ImageWireSizes {
    disk: usize,
    frame: usize,
}

/// A pager image stops at 50_000_000 raw bytes. Replay frames that image through the same
/// `session/update` path a fork load uses, and the leader frame stays under its cap.
/// Base64 grows one byte on the updates line and one byte in the frame. The copy keeps a line
/// up to [`crate::session::storage::jsonl::MAX_UPDATE_LINE_BYTES`]; the extra frame bytes on
/// that full line are smaller than the slack under a max pager image.
#[tokio::test]
async fn replayed_pager_image_stays_inside_the_leader_frame() {
    let small = replayed_image_wire_sizes(100).await;
    let larger = replayed_image_wire_sizes(1_100).await;
    assert_eq!(
        larger.disk - small.disk,
        1_000,
        "disk line must grow one byte per base64 byte"
    );
    assert_eq!(
        larger.frame - small.frame,
        1_000,
        "leader frame must grow one byte per base64 byte"
    );
    let disk_fixed = small.disk - 100;
    let frame_fixed = small.frame - 100;
    // 4 * ceil(50_000_000 / 3). `prompt_images::MAX_SEND_BYTES` refuses a larger image.
    let pager_max_base64 = 4 * 50_000_000usize.div_ceil(3);
    let pager_max_frame = frame_fixed + pager_max_base64;
    let cap = crate::leader::protocol::MAX_MESSAGE_SIZE as usize;
    assert!(
        pager_max_frame <= cap,
        "a max pager image frames to {pager_max_frame} bytes (fixed overhead {frame_fixed})"
    );
    let growth = frame_fixed as isize - disk_fixed as isize;
    let kept_line_frame =
        (crate::session::storage::jsonl::MAX_UPDATE_LINE_BYTES as isize + growth) as usize;
    let pager_slack = cap - pager_max_frame;
    let kept_overflow = kept_line_frame.saturating_sub(cap);
    assert!(
        pager_slack > kept_overflow,
        "pager-max frame slack is {pager_slack} bytes; a full updates line frames {kept_overflow} bytes past the leader cap"
    );
}

async fn replayed_image_wire_sizes(data_len: usize) -> ImageWireSizes {
    use std::sync::Arc;

    use agent_client_protocol::{
        AgentNotification, AgentSide, ClientSide, JsonRpcMessage, Notification, OutgoingMessage,
    };

    let data = "A".repeat(data_len);
    let image = acp::ImageContent::new(data, "image/png")
        .uri("file:///tmp/shot.png")
        .meta(crate::session::placeholder_images::display_number_meta(1));
    let mut chunk_meta = serde_json::Map::new();
    chunk_meta.insert("modelId".into(), serde_json::json!("grok-4"));
    chunk_meta.insert("promptIndex".into(), serde_json::json!(3));
    let stored = acp::SessionNotification::new(
        acp::SessionId::new("01234567-89ab-cdef-0123-456789abcdef"),
        acp::SessionUpdate::UserMessageChunk(
            acp::ContentChunk::new(acp::ContentBlock::Image(image)).meta(Some(chunk_meta)),
        ),
    )
    .meta(
        serde_json::json!({
            "eventId": "01234567-89ab-cdef-0123-456789abcdef-1",
            "agentTimestampMs": 1_700_000_000_000i64,
        })
        .as_object()
        .cloned(),
    );
    let envelope = crate::session::storage::SessionUpdateEnvelope::from_update(
        &crate::session::storage::SessionUpdate::Acp(Box::new(stored)),
    )
    .expect("disk envelope");
    let disk = serde_json::to_vec(&envelope).expect("disk json");
    let line = std::str::from_utf8(&disk).expect("disk utf-8");

    let (agent, mut rx) = build_agent_with_gateway();
    let persist = serde_json::json!({ "cwd": "/tmp/work" });
    let target = serde_json::json!(7u64);
    agent.forward_raw_replay_line(
        line,
        Some(&persist),
        Some(&target),
        true,
        &mut crate::session::storage::ReplayToolCollapser::new(),
    );
    let replayed = match rx.try_recv() {
        Ok(AcpClientMessage::SessionNotification(args)) => args.request,
        other => panic!("replay must forward the image chunk, got {other:?}"),
    };
    assert!(
        replayed.meta.as_ref().is_some_and(|meta| {
            meta.get("isReplay").and_then(|v| v.as_bool()) == Some(true)
                && meta.get("x.ai/leaderClientId").and_then(|v| v.as_u64()) == Some(7)
        }),
        "load replay stamps isReplay and the leader client id"
    );

    let message = OutgoingMessage::<AgentSide, ClientSide>::Notification(Notification {
        method: Arc::<str>::from(acp::CLIENT_METHOD_NAMES.session_update),
        params: Some(AgentNotification::SessionNotification(replayed)),
    });
    let mut jsonrpc = Vec::new();
    serde_json::to_writer(&mut jsonrpc, &JsonRpcMessage::wrap(&message)).expect("json-rpc");
    let payload = String::from_utf8(jsonrpc).expect("json-rpc utf-8");
    let mut framed = Vec::new();
    crate::leader::protocol::write_message(
        &mut framed,
        &crate::leader::protocol::ServerMessage::Acp { payload },
    )
    .await
    .expect("a small image frame is within the leader cap");
    assert!(framed.len() >= 4, "leader frame has a length prefix");
    let (prefix_bytes, body) = framed.split_at(4);
    let prefix = u32::from_be_bytes(prefix_bytes.try_into().expect("length prefix is 4 bytes"));
    assert_eq!(prefix as usize, body.len());
    ImageWireSizes {
        disk: disk.len(),
        frame: prefix as usize,
    }
}

fn drain_ext_notifications(
    rx: &mut tokio::sync::mpsc::UnboundedReceiver<AcpClientMessage>,
) -> Vec<(String, String)> {
    let mut notifs = Vec::new();
    while let Ok(msg) = rx.try_recv() {
        if let AcpClientMessage::ExtNotification(args) = msg {
            notifs.push((
                args.request.method.as_ref().to_string(),
                args.request.params.get().to_string(),
            ));
            let _ = args.response_tx.send(Ok(()));
        }
    }
    notifs
}
