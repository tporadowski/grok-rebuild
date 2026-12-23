use pretty_assertions::assert_eq;

/// `--no-subagents` on `grok -p` disables subagents even when config turns them on.
/// Omitting the flag leaves that config in charge.
#[test]
fn no_subagents_disables_headless_even_when_config_enables_them() {
    let raw: toml::Value = toml::from_str("[subagents]\nenabled = true").unwrap();
    let mut off = super::AgentConfig::new_from_toml_cfg(&raw).unwrap();
    super::apply_headless_runtime(&mut off, &raw, true, None, false);
    assert!(!off.subagents_enabled);
    assert_eq!(Some(false), off.cli_subagents);

    let mut on = super::AgentConfig::new_from_toml_cfg(&raw).unwrap();
    super::apply_headless_runtime(&mut on, &raw, false, None, false);
    assert!(on.subagents_enabled);
    assert_eq!(None, on.cli_subagents);
}

#[tokio::test(start_paused = true)]
async fn signalled_exit_stops_waiting_on_a_log_flush_that_never_answers() {
    let prompt_unacknowledged = false;
    let started = tokio::time::Instant::now();
    let flush =
        super::flush_unified_log_at_exit(std::future::pending(), prompt_unacknowledged, Some(129));

    let waited = tokio::time::timeout(std::time::Duration::from_secs(60 * 60), flush)
        .await
        .ok()
        .map(|()| started.elapsed());

    assert_eq!(Some(super::prompt_ack::HEADLESS_ABORT_SEND_TIMEOUT), waited);
}

#[test]
fn refused_approval_line_names_the_tool() {
    let titled = acp::RequestPermissionRequest::new(
        acp::SessionId::new(std::sync::Arc::from("s1")),
        acp::ToolCallUpdate::new(
            acp::ToolCallId::new(std::sync::Arc::from("call-1")),
            acp::ToolCallUpdateFields::new().title(Some("Delete /tmp/x".into())),
        ),
        vec![],
    );
    assert_eq!(
        super::refused_approval_line(&titled),
        "Refused approval request: Delete /tmp/x"
    );
    let untitled = acp::RequestPermissionRequest::new(
        acp::SessionId::new(std::sync::Arc::from("s1")),
        acp::ToolCallUpdate::new(
            acp::ToolCallId::new(std::sync::Arc::from("call-2")),
            acp::ToolCallUpdateFields::default(),
        ),
        vec![],
    );
    assert_eq!(
        super::refused_approval_line(&untitled),
        "Refused approval request."
    );
}

#[test]
fn reap_request_for_task_kills_with_session_scope() {
    let session_id = acp::SessionId::new("sess-1");
    let work = super::BackgroundWork::Task("task-42".into());
    let request = super::reap_request_for_work(&work, &session_id).unwrap();
    assert_eq!(request.method.as_ref(), "x.ai/task/kill");
    let params: serde_json::Value = serde_json::from_str(request.params.get()).unwrap();
    assert_eq!(
        params.get("sessionId").and_then(|v| v.as_str()),
        Some("sess-1")
    );
    assert_eq!(
        params.get("taskId").and_then(|v| v.as_str()),
        Some("task-42")
    );
    assert_eq!(
        params.get("source").and_then(|v| v.as_str()),
        Some("teardown")
    );
}

/// A numeric `task_id` is coerced to its string form, tracked, and reaped on exit.
#[test]
fn numeric_task_id_is_decoded_tracked_and_reaped() {
    let payload = serde_json::json!({
        "sessionId": "sess-1",
        "update": { "sessionUpdate": "task_backgrounded", "task_id": 4242 },
    });
    let raw = serde_json::value::to_raw_value(&payload).unwrap();
    let (tx, _rx) = tokio::sync::oneshot::channel();
    let notif = xai_acp_lib::AcpArgs {
        request: acp::ExtNotification::new("x.ai/task_backgrounded", raw.into()),
        response_tx: tx,
    }
    .boxed();
    let event = super::handle_ext_notification(&notif);
    let mut pending = std::collections::HashSet::new();
    let mut completed = super::BackgroundLifecycleState::default();
    super::track_background_lifecycle(event, &mut pending, &mut completed);
    let work = super::BackgroundWork::Task("4242".into());
    assert!(
        pending.contains(&work),
        "numeric task_id tracked as the coerced string id"
    );
    let session_id = acp::SessionId::new("sess-1");
    let request = super::reap_request_for_work(&work, &session_id).unwrap();
    assert_eq!(request.method.as_ref(), "x.ai/task/kill");
    let params: serde_json::Value = serde_json::from_str(request.params.get()).unwrap();
    assert_eq!(params.get("taskId").and_then(|v| v.as_str()), Some("4242"));
    assert_eq!(
        params.get("sessionId").and_then(|v| v.as_str()),
        Some("sess-1")
    );
    assert_eq!(
        params.get("source").and_then(|v| v.as_str()),
        Some("teardown")
    );
}

#[test]
fn reap_request_for_subagent_cancels_with_typed_id() {
    let session_id = acp::SessionId::new("sess-1");
    let work = super::BackgroundWork::Subagent("sub-7".into());
    let request = super::reap_request_for_work(&work, &session_id).unwrap();
    assert_eq!(request.method.as_ref(), "x.ai/subagent/cancel");
    let params: serde_json::Value = serde_json::from_str(request.params.get()).unwrap();
    assert_eq!(
        params.get("subagentId").and_then(|v| v.as_str()),
        Some("sub-7")
    );
}

/// Ctrl-C / SIGTERM closes every JSON format with the outcome gathered so far.
#[test]
fn signal_close_keeps_the_outcome_for_every_json_format() {
    let partial = "partial answer";
    let mut json = super::HeadlessEmitter::new(super::OutputFormat::Json, false);
    json.on_text_chunk(partial);
    let lines = json.finish_turn("cancelled", "sess-1", "");
    let record = lines.first().expect("json object");
    assert_eq!(record["stopReason"], "cancelled");
    assert_eq!(record["text"], partial);
    assert_eq!(record["sessionId"], "sess-1");

    let mut streaming = super::HeadlessEmitter::new(super::OutputFormat::StreamingJson, false);
    let lines = streaming.finish_turn("cancelled", "sess-1", "");
    let end = lines
        .iter()
        .find(|line| line["type"] == "end")
        .expect("streaming-json end line");
    assert_eq!(end["stopReason"], "cancelled");
    assert_eq!(end["sessionId"], "sess-1");

    let mut messages =
        super::HeadlessEmitter::new(super::OutputFormat::StreamingMessagesJson, false);
    if let Some(reducer) = messages.reducer.as_mut() {
        let _ = reducer.reduce(super::reducer::StreamEvent::AgentMessage(partial.into()));
    }
    let lines = messages.finish_turn("cancelled", "sess-1", "");
    let result = lines
        .iter()
        .find(|line| line["type"] == "result")
        .expect("streaming-messages-json result line");
    assert_eq!(result["is_error"], true);
    assert_eq!(result["errors"][0], "cancelled");
    let assistant = lines
        .iter()
        .find(|line| line["type"] == "assistant")
        .expect("partial answer stays in the closing records");
    let blob = assistant.to_string();
    assert!(
        blob.contains(partial),
        "assistant frame must keep the partial answer: {blob}"
    );
}

/// A `task_backgrounded` delivered right at prompt completion is still recorded by the drain.
#[test]
fn drain_records_task_backgrounded_delivered_at_exit() {
    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel::<xai_acp_lib::AcpClientMessage>();
    let payload = serde_json::json!({
        "sessionId": "sess-1",
        "update": { "sessionUpdate": "task_backgrounded", "task_id": "late-1" },
    });
    let raw = serde_json::value::to_raw_value(&payload).unwrap();
    let (resp_tx, _resp_rx) = tokio::sync::oneshot::channel();
    tx.send(xai_acp_lib::AcpClientMessage::ExtNotification(
        xai_acp_lib::AcpArgs {
            request: acp::ExtNotification::new("x.ai/task_backgrounded", raw.into()),
            response_tx: resp_tx,
        },
    ))
    .unwrap();

    let mut emitter = HeadlessEmitter::new(OutputFormat::Json, false);
    let mut pending = std::collections::HashSet::new();
    let mut completed = super::BackgroundLifecycleState::default();
    let mut ttf_logged = false;
    super::drain_pending_acp_messages(
        &mut rx,
        &mut emitter,
        std::time::Instant::now(),
        &mut ttf_logged,
        false,
        &mut pending,
        &mut completed,
    );
    assert!(
        pending.contains(&super::BackgroundWork::Task("late-1".into())),
        "drain-to-empty records a task_backgrounded buffered at exit"
    );
}

/// `begin_session` runs before the model and effort are applied, so a post-open error carries the real context.
#[test]
fn post_open_error_carries_real_session_context() {
    let mut pre = reducer_for(OutputFormat::StreamingMessagesJson).unwrap();
    let pre_lines = pre.error("boom", None, 0, None);
    let pre_result = pre_lines
        .iter()
        .find(|l| l.get("type").and_then(|t| t.as_str()) == Some("result"))
        .expect("result line");
    assert_eq!(
        pre_result.get("session_id").and_then(|v| v.as_str()),
        Some(""),
        "pre-session error keeps the startup-error fallback"
    );

    let mut post = reducer_for(OutputFormat::StreamingMessagesJson).unwrap();
    post.begin(SessionContext {
        session_id: "sess-real".into(),
        model: Some("grok-4".into()),
        cwd: "/work/dir".into(),
        permission_mode: None,
        mcp_servers: Vec::new(),
        include_partial_messages: false,
        api_key_auth: true,
        context_window: None,
        user_texts: Vec::new(),
        cli_permission_mode: None,
    });
    let post_lines = post.error("boom", None, 0, None);
    let post_result = post_lines
        .iter()
        .find(|l| l.get("type").and_then(|t| t.as_str()) == Some("result"))
        .expect("result line");
    assert_eq!(
        post_result.get("session_id").and_then(|v| v.as_str()),
        Some("sess-real"),
        "post-open error carries the real session id"
    );
    let init = post_lines
        .iter()
        .find(|l| {
            l.get("type").and_then(|t| t.as_str()) == Some("system")
                && l.get("subtype").and_then(|s| s.as_str()) == Some("init")
        })
        .expect("system/init line");
    assert_eq!(
        init.get("session_id").and_then(|v| v.as_str()),
        Some("sess-real")
    );
    assert_eq!(init.get("cwd").and_then(|v| v.as_str()), Some("/work/dir"));
}

use super::*;
use xai_grok_workspace::permission::types::{RuleAction, ToolFilter};

fn s(v: &str) -> String {
    v.to_owned()
}

#[test]
fn headless_materialize_ctx_stays_non_chat() {
    use crate::app::session_startup::TitleResolution;
    for pinned in [false, true] {
        for restore_code in [false, true] {
            for has_worktree in [false, true] {
                let ctx = headless_materialize_ctx(pinned, restore_code, has_worktree);
                assert!(!ctx.chat_mode);
                assert_eq!(ctx.has_worktree, has_worktree);
                assert_eq!(ctx.restore_code, restore_code);
                assert_eq!(
                    ctx.title_resolution,
                    if pinned {
                        TitleResolution::PinnedPreSandbox
                    } else {
                        TitleResolution::Allowed
                    }
                );
            }
        }
    }
}

#[test]
fn headless_remote_miss_restores_conversation_instead_of_deferring_worktree() {
    use crate::app::session_startup::{RemoteMissPlan, plan_remote_miss};
    for restore_code in [false, true] {
        let ctx = headless_materialize_ctx(false, restore_code, false);
        assert!(!matches!(
            plan_remote_miss(ctx, true),
            RemoteMissPlan::DeferToWorktree { .. }
        ));
    }
    let mut conv = headless_materialize_ctx(false, false, false);
    conv.allow_remote_restore = true;
    assert_eq!(
        plan_remote_miss(conv, true),
        RemoteMissPlan::RestoreConversation
    );
    let mut code = headless_materialize_ctx(false, true, false);
    code.allow_remote_restore = true;
    assert_eq!(
        plan_remote_miss(code, true),
        RemoteMissPlan::RejectInPlaceCodeRestore {
            title_miss_hint: false,
        }
    );
}

#[test]
fn headless_remote_miss_defers_to_worktree_when_requested() {
    use crate::app::session_startup::{RemoteMissPlan, plan_remote_miss};
    for restore_code in [false, true] {
        let mut ctx = headless_materialize_ctx(false, restore_code, true);
        ctx.allow_remote_restore = true;
        assert_eq!(
            plan_remote_miss(ctx, true),
            RemoteMissPlan::DeferToWorktree {
                deferred_local_miss: false,
            }
        );
        // A build without remote restore has nothing to defer.
        ctx.allow_remote_restore = false;
        assert_eq!(
            plan_remote_miss(ctx, true),
            RemoteMissPlan::NotFound {
                title_miss_hint: false,
            }
        );
    }
}

/// Fake agent for the worktree paths: answers the extension method with `ext_reply`, then
/// `session/new` and `session/load` as directed. Records every request for assertions.
#[derive(Default)]
struct FakeAgentLog {
    ext: Vec<(String, serde_json::Value)>,
    new_sessions: Vec<(std::path::PathBuf, Option<acp::Meta>)>,
    loads: Vec<(String, std::path::PathBuf, Option<acp::Meta>)>,
}

fn spawn_fake_agent(
    ext_reply: serde_json::Value,
    session_open: Result<&'static str, &'static str>,
) -> (
    xai_acp_lib::AcpAgentTx,
    std::sync::Arc<std::sync::Mutex<FakeAgentLog>>,
) {
    use std::sync::{Arc, Mutex};
    use xai_acp_lib::AcpAgentMessage;
    let log = Arc::new(Mutex::new(FakeAgentLog::default()));
    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel::<AcpAgentMessage>();
    let log_for_task = log.clone();
    tokio::spawn(async move {
        while let Some(msg) = rx.recv().await {
            match msg {
                AcpAgentMessage::ExtMethod(args) => {
                    let params: serde_json::Value =
                        serde_json::from_str(args.request.params.get()).unwrap();
                    log_for_task
                        .lock()
                        .unwrap()
                        .ext
                        .push((args.request.method.to_string(), params));
                    let raw = serde_json::value::to_raw_value(&ext_reply).unwrap();
                    let _ = args
                        .response_tx
                        .send(Ok(acp::ExtResponse::new(Arc::from(raw))));
                }
                AcpAgentMessage::NewSession(args) => {
                    log_for_task
                        .lock()
                        .unwrap()
                        .new_sessions
                        .push((args.request.cwd.clone(), args.request.meta.clone()));
                    // Like the agent, a `meta.sessionId` names the new session; otherwise mint one.
                    let forced = args
                        .request
                        .meta
                        .as_ref()
                        .and_then(|m| m.get("sessionId"))
                        .and_then(|v| v.as_str())
                        .map(str::to_owned);
                    let _ = args.response_tx.send(match session_open {
                        Ok(sid) => Ok(acp::NewSessionResponse::new(
                            forced.unwrap_or_else(|| sid.to_owned()),
                        )),
                        Err(msg) => Err(acp::Error::internal_error().data(msg)),
                    });
                }
                AcpAgentMessage::LoadSession(args) => {
                    log_for_task.lock().unwrap().loads.push((
                        args.request.session_id.0.to_string(),
                        args.request.cwd.clone(),
                        args.request.meta.clone(),
                    ));
                    let _ = args.response_tx.send(match session_open {
                        Ok(_) => Ok(acp::LoadSessionResponse::new()),
                        Err(msg) => Err(acp::Error::internal_error().data(msg)),
                    });
                }
                _ => {}
            }
        }
    });
    (tx, log)
}

#[tokio::test]
async fn worktree_create_opens_session_at_worktree_subdirectory() {
    let source = tempfile::tempdir().unwrap();
    let launch_cwd = source.path().join("crates").join("pager");
    std::fs::create_dir_all(&launch_cwd).unwrap();
    let wt_root = tempfile::tempdir().unwrap();
    let (tx, log) = spawn_fake_agent(
        serde_json::json!({"result": {
            "worktreePath": wt_root.path(),
            "sourceGitRoot": source.path(),
        }}),
        Ok("sess-new"),
    );
    let spec = WorktreeSpec::from_cli(Some("fix"), Some("origin/main")).unwrap();

    let opened = open_session_in_new_worktree(&tx, &launch_cwd, &spec, None)
        .await
        .unwrap();

    assert_eq!(opened.session_id.0.as_ref(), "sess-new");
    assert_eq!(opened.cwd, wt_root.path().join("crates").join("pager"));
    let log = log.lock().unwrap();
    let Some((method, params)) = log.ext.first() else {
        panic!("expected an ext call: {:?}", log.ext);
    };
    assert_eq!(method, "x.ai/git/worktree/create_from_worktree_sync");
    assert_eq!(
        params.get("sourceWorktreePath").and_then(|v| v.as_str()),
        Some(launch_cwd.to_string_lossy().as_ref())
    );
    assert_eq!(
        params.get("copyMode").and_then(|v| v.as_str()),
        Some("clean")
    );
    assert_eq!(params.get("label").and_then(|v| v.as_str()), Some("fix"));
    assert_eq!(
        params.get("gitRef").and_then(|v| v.as_str()),
        Some("origin/main")
    );
    assert!(
        params
            .get("newSessionId")
            .and_then(|v| v.as_str())
            .is_some_and(|s| s.starts_with("pager-"))
    );
    assert_eq!(log.new_sessions.len(), 1);
    assert_eq!(log.new_sessions.first().map(|s| &s.0), Some(&opened.cwd));
    assert!(log.loads.is_empty());
}

#[tokio::test]
async fn worktree_create_with_session_id_names_worktree_and_session() {
    let source = tempfile::tempdir().unwrap();
    let wt_root = tempfile::tempdir().unwrap();
    let (tx, log) = spawn_fake_agent(
        serde_json::json!({"worktreePath": wt_root.path()}),
        Ok("minted-if-not-forced"),
    );
    let sid = "2d3c6b3e-3d43-4f0a-9d2e-2b6d1b6a9c11";

    let opened =
        open_session_in_new_worktree(&tx, source.path(), &WorktreeSpec::default(), Some(sid))
            .await
            .unwrap();

    assert_eq!(opened.session_id.0.as_ref(), sid);
    assert_eq!(opened.cwd, wt_root.path());
    let log = log.lock().unwrap();
    let Some((_, params)) = log.ext.first() else {
        panic!("expected an ext call: {:?}", log.ext);
    };
    assert_eq!(
        params.get("newSessionId").and_then(|v| v.as_str()),
        Some(sid)
    );
    assert_eq!(
        params.get("copyMode").and_then(|v| v.as_str()),
        Some("dirty")
    );
    let meta = log
        .new_sessions
        .first()
        .and_then(|s| s.1.as_ref())
        .expect("session id forced via meta");
    assert_eq!(meta.get("sessionId").and_then(|v| v.as_str()), Some(sid));
}

#[tokio::test]
async fn worktree_create_failure_is_reported_before_any_session_opens() {
    let source = tempfile::tempdir().unwrap();
    for (reply, expect) in [
        (
            serde_json::json!({"error": "no space left for worktree"}),
            "no space left for worktree",
        ),
        (
            serde_json::json!({"result": {}}),
            "response missing worktreePath",
        ),
    ] {
        let (tx, log) = spawn_fake_agent(reply, Ok("never"));
        let err = open_session_in_new_worktree(&tx, source.path(), &WorktreeSpec::default(), None)
            .await
            .unwrap_err()
            .to_string();
        assert!(err.contains("couldn't create worktree"), "{err}");
        assert!(err.contains(expect), "{err}");
        assert!(log.lock().unwrap().new_sessions.is_empty());
    }
}

#[tokio::test]
async fn worktree_create_then_session_failure_names_the_orphaned_worktree() {
    let source = tempfile::tempdir().unwrap();
    let wt_root = tempfile::tempdir().unwrap();
    let (tx, _log) = spawn_fake_agent(
        serde_json::json!({"worktreePath": wt_root.path()}),
        Err("agent refused"),
    );

    let err = open_session_in_new_worktree(&tx, source.path(), &WorktreeSpec::default(), None)
        .await
        .unwrap_err()
        .to_string();

    assert!(err.contains("agent refused"), "{err}");
    assert!(err.contains(&wt_root.path().display().to_string()), "{err}");
    assert!(err.contains("grok worktree rm"), "{err}");
}

#[tokio::test]
async fn worktree_resume_loads_reported_session_without_re_restoring_code() {
    let source = tempfile::tempdir().unwrap();
    let wt_root = tempfile::tempdir().unwrap();
    let eff_cwd = wt_root.path().join("sub");
    let (tx, log) = spawn_fake_agent(
        serde_json::json!({"result": {
            "sessionId": "forked-in-worktree",
            "worktreePath": wt_root.path(),
            "effectiveCwd": eff_cwd,
            "codeRestored": true,
        }}),
        Ok("unused"),
    );
    let spec = WorktreeSpec::from_cli(Some(""), Some("v1.2")).unwrap();

    let opened =
        resume_session_in_new_worktree(&tx, source.path(), &spec, "orig", Some(true), false)
            .await
            .unwrap();

    assert_eq!(opened.session_id.0.as_ref(), "forked-in-worktree");
    assert_eq!(opened.cwd, eff_cwd);
    let log = log.lock().unwrap();
    let Some((method, params)) = log.ext.first() else {
        panic!("expected an ext call: {:?}", log.ext);
    };
    assert_eq!(method, "x.ai/git/worktree/resume_session");
    assert_eq!(
        params.get("sessionId").and_then(|v| v.as_str()),
        Some("orig")
    );
    assert_eq!(
        params.get("sourceCwd").and_then(|v| v.as_str()),
        Some(source.path().to_string_lossy().as_ref())
    );
    assert_eq!(
        params.get("copyMode").and_then(|v| v.as_str()),
        Some("clean")
    );
    assert_eq!(params.get("gitRef").and_then(|v| v.as_str()), Some("v1.2"));
    assert_eq!(
        params.get("restoreCode").and_then(|v| v.as_bool()),
        Some(true)
    );
    assert!(params.get("worktreeType").is_some());
    let Some((loaded_sid, loaded_cwd, meta)) = log.loads.first() else {
        panic!("expected a load: {:?}", log.loads);
    };
    assert_eq!(loaded_sid, "forked-in-worktree");
    assert_eq!(loaded_cwd, &eff_cwd);
    let meta = meta.as_ref().unwrap();
    assert_eq!(meta.get("noReplay").and_then(|v| v.as_bool()), Some(true));
    assert!(
        meta.get("x.ai/restore_code").is_none(),
        "load must not request code restore a second time"
    );
    assert!(log.new_sessions.is_empty());
}

#[tokio::test]
async fn worktree_resume_failure_carries_local_miss_hint_like_the_tui() {
    let source = tempfile::tempdir().unwrap();
    let (tx, _log) = spawn_fake_agent(serde_json::json!({"error": "archive unavailable"}), Ok("x"));
    let spec = WorktreeSpec::default();

    let hinted = resume_session_in_new_worktree(&tx, source.path(), &spec, "my title", None, true)
        .await
        .unwrap_err()
        .to_string();
    let plain = resume_session_in_new_worktree(&tx, source.path(), &spec, "my title", None, false)
        .await
        .unwrap_err()
        .to_string();

    assert_eq!(
        plain,
        crate::app::session_title_resolve::worktree_resume_failure_message(
            None,
            "archive unavailable"
        )
    );
    assert_eq!(
        hinted,
        crate::app::session_title_resolve::worktree_resume_failure_message(
            Some("my title"),
            "archive unavailable"
        )
    );
    assert_ne!(hinted, plain);
}

#[test]
fn worktree_with_fork_is_rejected_at_intent() {
    use crate::app::session_startup::{
        SessionStartupFlags, StartupFlagError, session_startup_intent_from_flags,
    };
    let err = session_startup_intent_from_flags(SessionStartupFlags {
        session_id: None,
        resume_session_id: Some("01a06380-62b5-7881-b173-c69cd2c213fd"),
        resume_most_recent: false,
        continue_last_session: false,
        fork_session: true,
        fork: false,
        has_worktree: true,
    })
    .unwrap_err();
    assert!(matches!(err, StartupFlagError::ForkWithWorktree));
}

#[test]
fn headless_continue_suggests_fork_session_when_another_grok_holds_it() {
    use crate::app::session_startup::MaterializedStartup;
    use xai_grok_active_sessions::{ActiveSession, register_in};

    fn resume(id: &str) -> MaterializedStartup {
        MaterializedStartup::Resume {
            session_id: id.to_string(),
            original_cwd: None,
            title: None,
            deferred_local_miss: false,
            suppress_code_restore: false,
        }
    }
    fn fork(id: &str) -> MaterializedStartup {
        MaterializedStartup::Fork {
            parent_session_id: id.to_string(),
            parent_cwd: None,
            parent_title: None,
            new_session_id: None,
            suppress_code_restore: false,
        }
    }
    fn row(id: &str, pid: u32) -> ActiveSession {
        ActiveSession {
            session_id: acp::SessionId::new(id),
            pid,
            cwd: "/ws".into(),
            opened_at: chrono::Utc::now(),
        }
    }

    let live = std::process::id();
    let other = live.wrapping_add(1);
    let held = tempfile::tempdir().unwrap();
    register_in(held.path(), row("held", live)).unwrap();
    let suggest =
        |startup: &MaterializedStartup, root: &std::path::Path, pid: u32, worktree: bool| {
            super::headless_resume_fork_suggestion(startup, root, pid, worktree)
        };

    let message = suggest(&resume("held"), held.path(), other, false).unwrap();
    assert_eq!(message, super::HEADLESS_FORK_SESSION_SUGGESTION);
    assert!(message.contains("--fork-session"));
    assert_eq!(suggest(&resume("held"), held.path(), live, false), None);
    assert_eq!(suggest(&fork("held"), held.path(), other, false), None);
    assert_eq!(suggest(&resume("held"), held.path(), other, true), None);
    assert_eq!(suggest(&resume("other"), held.path(), other, false), None);
    assert_eq!(
        suggest(&MaterializedStartup::NewAuto, held.path(), other, false),
        None
    );

    let dead = tempfile::tempdir().unwrap();
    register_in(dead.path(), row("held", u32::MAX)).unwrap();
    assert_eq!(suggest(&resume("held"), dead.path(), other, false), None);

    let empty = tempfile::tempdir().unwrap();
    assert_eq!(suggest(&resume("held"), empty.path(), other, false), None);
}

#[test]
fn strict_valid_rules_parse_deny_before_allow() {
    let allow = vec![s("Bash(npm*)")];
    let deny = vec![s("Bash(rm*)"), s("Edit(/etc/**)")];
    let rules = parse_permission_rules_strict(&allow, &deny).unwrap();
    assert_eq!(rules.len(), 3);
    let [r0, r1, r2] = rules.as_slice() else {
        panic!("expected three rules: {rules:?}");
    };
    assert_eq!(r0.action, RuleAction::Deny);
    assert!(matches!(r0.tool, ToolFilter::Bash));
    assert_eq!(r1.action, RuleAction::Deny);
    assert!(matches!(r1.tool, ToolFilter::Edit));
    assert_eq!(r2.action, RuleAction::Allow);
    assert!(matches!(r2.tool, ToolFilter::Bash));
}

#[test]
fn invalid_rules_are_named_for_the_session() {
    let notices = invalid_permission_rule_notices(
        &[s("BadTool(x)")],
        &[s("EnterWorktree(foo)"), s("Bash(rm*)")],
    );
    assert_eq!(notices.len(), 2, "{notices:?}");
    assert!(
        notices[0].starts_with("Invalid --deny rule \"EnterWorktree(foo)\":"),
        "{}",
        notices[0]
    );
    assert!(
        notices[1].starts_with("Invalid --allow rule \"BadTool(x)\":"),
        "{}",
        notices[1]
    );
    assert!(
        !notices.iter().any(|line| line.contains("Bash")),
        "a valid rule is not a session warning: {notices:?}"
    );
}

fn strict_invalid_rule_errors() {
    let result = parse_permission_rules_strict(&[], &[s("EnterWorktree(foo)")]);
    assert!(result.is_err());
    let msg = result.unwrap_err().to_string();
    assert!(msg.contains("--deny"));
    assert!(msg.contains("EnterWorktree"));
}

#[test]
fn strict_reports_all_invalid_rules() {
    let result = parse_permission_rules_strict(
        &[s("BadTool(x)")],
        &[s("EnterWorktree(foo)"), s("Bash(rm*)")],
    );
    assert!(result.is_err());
    let msg = result.unwrap_err().to_string();
    assert!(
        msg.contains("EnterWorktree"),
        "should mention first bad deny"
    );
    assert!(msg.contains("BadTool"), "should mention bad allow");
}

#[test]
fn lenient_skips_invalid_keeps_valid() {
    let allow = vec![s("Bash(npm*)")];
    let deny = vec![s("EnterWorktree(foo)"), s("Bash(rm*)")];
    let rules = parse_permission_rules_lenient(&allow, &deny);
    assert_eq!(rules.len(), 2);
    let [r0, r1] = rules.as_slice() else {
        panic!("expected two rules: {rules:?}");
    };
    assert_eq!(r0.action, RuleAction::Deny);
    assert_eq!(r0.pattern.as_deref(), Some("rm*"));
    assert_eq!(r1.action, RuleAction::Allow);
    assert_eq!(r1.pattern.as_deref(), Some("npm*"));
}

#[test]
fn empty_inputs_produce_empty_rules() {
    let rules = parse_permission_rules_strict(&[], &[]).unwrap();
    assert!(rules.is_empty());
    let rules = parse_permission_rules_lenient(&[], &[]);
    assert!(rules.is_empty());
}

#[test]
fn domain_mode_web_fetch() {
    let rules = parse_permission_rules_strict(&[], &[s("WebFetch(domain:evil.com)")]).unwrap();
    assert_eq!(rules.len(), 1);
    let Some(rule) = rules.first() else {
        panic!("expected a WebFetch rule: {rules:?}");
    };
    assert!(matches!(rule.tool, ToolFilter::WebFetch));
    assert_eq!(
        rule.pattern_mode,
        xai_grok_workspace::permission::types::PatternMode::Domain
    );
    assert_eq!(rule.pattern.as_deref(), Some("evil.com"));
}

#[test]
fn bash_colon_wildcard_deny_translates_to_prefix() {
    let rules = parse_permission_rules_strict(&[], &[s("Bash(sed:*)")]).unwrap();
    assert_eq!(rules.len(), 1);
    let Some(rule) = rules.first() else {
        panic!("expected a Bash rule: {rules:?}");
    };
    assert!(matches!(rule.tool, ToolFilter::Bash));
    assert_eq!(rule.pattern.as_deref(), Some("sed"));
}

#[test]
fn structured_output_without_meta_errors_never_parses_text() {
    let mut emitter = HeadlessEmitter::new(OutputFormat::Json, true);
    emitter.text_buffer = r#"{"name":"alice","age":30}"#.into();
    emitter.set_structured_output_from_meta(serde_json::json!({}).as_object());
    let result = emitter.build_json_result("EndTurn", "sess-1", "req-1");
    assert!(result.get("structuredOutput").is_none_or(|v| v.is_null()));
    assert_eq!(
        result.get("structuredOutputError").and_then(|v| v.as_str()),
        Some("model did not produce structured output")
    );
}

#[test]
fn structured_output_from_meta_wins_over_text_buffer() {
    let mut emitter = HeadlessEmitter::new(OutputFormat::Json, true);
    emitter.text_buffer = "thinking out loud...".into();
    emitter.set_structured_output_from_meta(
        serde_json::json!({"structuredOutput": {"name": "carol"}}).as_object(),
    );
    let result = emitter.build_json_result("EndTurn", "sess-1", "req-1");
    assert_eq!(
        result
            .get("structuredOutput")
            .and_then(|o| o.get("name"))
            .and_then(|n| n.as_str()),
        Some("carol")
    );
    assert!(result.get("structuredOutputError").is_none());

    let mut emitter = HeadlessEmitter::new(OutputFormat::Json, true);
    emitter.set_structured_output_from_meta(
        serde_json::json!({
            "structuredOutputError": "output does not match the required schema"
        })
        .as_object(),
    );
    let result = emitter.build_json_result("EndTurn", "sess-1", "req-1");
    assert!(result.get("structuredOutput").is_none_or(|v| v.is_null()));
    assert_eq!(
        result.get("structuredOutputError").and_then(|v| v.as_str()),
        Some("output does not match the required schema")
    );
}

#[test]
fn json_result_reports_the_opened_worktree_folder() {
    let collided = std::path::Path::new("/home/me/.grok/worktrees/repo/feature-2");
    let mut emitter = HeadlessEmitter::new(OutputFormat::Json, false);
    let before = emitter.build_json_result("end_turn", "sess-1", "req-1");
    assert!(before.get("worktreePath").is_none());

    emitter.note_opened_worktree(collided);
    let result = emitter.build_json_result("end_turn", "sess-1", "req-1");
    assert_eq!(
        result.get("worktreePath").and_then(|v| v.as_str()),
        Some("/home/me/.grok/worktrees/repo/feature-2")
    );
}

fn load_error(message: &str, detail: Option<&str>) -> acp::Error {
    let mut err = acp::Error::new(acp::ErrorCode::InternalError.into(), message.to_string());
    if let Some(detail) = detail {
        err = err.data(serde_json::json!({ "detail": detail }));
    }
    err
}

/// `--session-id` or `--fork-session` with `grok -p --resume` is one sentence.
/// JSON mode, before the session opens, puts that sentence in one error object.
#[test]
fn p_resume_flag_conflict_is_one_json_error() {
    use crate::app::session_startup::StartupFlagError;

    let message = StartupFlagError::SessionIdRequiresFork.to_string();
    assert_eq!(
        message,
        "--session-id with --resume or --continue needs --fork or --fork-session. It names the new session"
    );
    let emitter = HeadlessEmitter::new(OutputFormat::Json, false);
    assert!(emitter.reports_single_json_error());
    let reported = emitter.json_error(&message);
    let object = reported.as_object().expect("one JSON object");
    assert_eq!(object.len(), 2, "one error object, got {reported}");
    assert_eq!(reported["type"], "error");
    assert_eq!(reported["message"], message);
    assert!(reported.get("worktreePath").is_none());

    let plain = HeadlessEmitter::new(OutputFormat::Plain, false);
    assert!(!plain.reports_single_json_error());
}

/// A resumed load reports the ACP reason. An empty error stays "Session does not exist".
/// JSON mode, before the session opens, is one error object and has no worktree folder.
#[test]
fn resume_load_failure_reports_the_reason_as_one_json_error() {
    use crate::app::session_startup::SessionStartupIntent;

    let denied = load_error(
        "Permission denied.",
        Some("open history.jsonl: Permission denied (os error 13)"),
    );
    let why = super::session_load_failure_message(&denied);
    assert_eq!(
        why,
        "Permission denied.: open history.jsonl: Permission denied (os error 13)"
    );
    assert_ne!(why, "Session does not exist");

    let missing = load_error("", None);
    assert_eq!(
        super::session_load_failure_message(&missing),
        "Session does not exist"
    );

    let emitter = HeadlessEmitter::new(OutputFormat::Json, false);
    let reported = emitter.json_error(&why);
    let object = reported.as_object().expect("one JSON object");
    assert_eq!(object.len(), 2, "one error object, got {reported}");
    assert_eq!(reported["type"], "error");
    assert_eq!(reported["message"], why);
    assert!(reported.get("worktreePath").is_none());

    assert!(super::intent_resumes_or_forks(
        &SessionStartupIntent::Resume {
            session_id: Some("sess".into()),
            most_recent_for_cwd: false,
        }
    ));
    assert!(super::intent_resumes_or_forks(
        &SessionStartupIntent::Resume {
            session_id: None,
            most_recent_for_cwd: true,
        }
    ));
    assert!(super::intent_resumes_or_forks(
        &SessionStartupIntent::ForkFrom {
            source_session_id: None,
            most_recent_for_cwd: true,
            new_session_id: None,
        }
    ));
    assert!(!super::intent_resumes_or_forks(
        &SessionStartupIntent::NewAuto
    ));

    let already = anyhow::Error::new(super::HeadlessFailureAlreadyReported);
    assert!(super::failure_already_reported(&already));
    assert!(!super::failure_already_reported(&anyhow::anyhow!(
        "Session does not exist"
    )));
}

#[test]
fn json_error_keeps_reply_text_printed_before_the_failure() {
    let mut emitter = HeadlessEmitter::new(OutputFormat::Json, false);
    emitter.on_text_chunk("partial reply");
    let reported = emitter.json_error("connection reset");
    assert_eq!(reported["type"], "error");
    assert_eq!(reported["message"], "connection reset");
    assert_eq!(reported["text"], "partial reply");

    let empty = HeadlessEmitter::new(OutputFormat::Json, false);
    assert!(empty.json_error("boom").get("text").is_none());
}

#[test]
fn json_error_includes_the_worktree_folder_after_the_session_starts() {
    let root = std::path::Path::new("/home/me/.grok/worktrees/repo/feature-2");
    let emitter = HeadlessEmitter::new(OutputFormat::Json, false);
    let early = emitter.json_error("Couldn't start session: boom");
    assert!(early.get("worktreePath").is_none());
    assert_eq!(
        early.get("message").and_then(|v| v.as_str()),
        Some("Couldn't start session: boom")
    );

    let mut emitter = HeadlessEmitter::new(OutputFormat::Json, false);
    emitter.note_opened_worktree(root);
    let late = emitter.json_error("Couldn't set model 'nope': missing");
    assert_eq!(
        late.get("worktreePath").and_then(|v| v.as_str()),
        Some("/home/me/.grok/worktrees/repo/feature-2")
    );
}

/// The shell reports a turn limit as `Cancelled`. JSON names it `max_turn_requests`.
/// A repeated `Error:` prefix is not copied into the error record, and that record
/// is the failure the process exits with.
#[test]
fn turn_limit_json_reports_max_turn_requests_without_a_repeated_error_prefix() {
    let reason = super::headless_result_stop_reason(acp::StopReason::Cancelled, true);
    assert_eq!(reason, "max_turn_requests");
    let emitter = HeadlessEmitter::new(OutputFormat::Json, false);
    let result = emitter.build_json_result(&reason, "sess-1", "req-1");
    assert_eq!(result["stopReason"], "max_turn_requests");
    assert_eq!(
        super::headless_result_stop_reason(acp::StopReason::Cancelled, false),
        "cancelled"
    );
    assert_eq!(
        super::headless_result_stop_reason(acp::StopReason::EndTurn, false),
        "end_turn"
    );

    let doubled = acp::Error::internal_error().data(serde_json::json!({
        "message": "Error: Error: file is missing",
        "http_status": 500
    }));
    let displayed = doubled.to_string();
    assert!(
        displayed.contains("Internal error"),
        "ACP display still prefixes the JSON-RPC label: {displayed}"
    );
    assert!(
        displayed.contains("http_status"),
        "ACP display still dumps data: {displayed}"
    );
    let message = super::headless_error_message(&doubled);
    assert_eq!(message, "Error: file is missing");
    assert!(!message.contains("Internal error"), "{message}");
    assert!(!message.contains("http_status"), "{message}");
    let reported = emitter.json_error(&message);
    assert_eq!(reported["type"], "error");
    assert_eq!(reported["message"], "Error: file is missing");

    let wrapped = acp::Error::internal_error().data("Internal error: \"Error: file is missing\"");
    assert_eq!(
        super::headless_error_message(&wrapped),
        "Error: file is missing"
    );
    assert_eq!(
        super::headless_error_message(&acp::Error::internal_error().data("disk full")),
        "disk full"
    );

    let json_failure = emitter.outcome_error(anyhow::anyhow!("max turns reached"));
    assert!(super::failure_already_reported(&json_failure));
    let plain = HeadlessEmitter::new(OutputFormat::Plain, false);
    let plain_failure = plain.outcome_error(anyhow::anyhow!("max turns reached"));
    assert!(!super::failure_already_reported(&plain_failure));
    assert_eq!(plain_failure.to_string(), "max turns reached");

    let stream_json = HeadlessEmitter::new(OutputFormat::StreamJson, false);
    let before_open = stream_json.outcome_error(anyhow::anyhow!("Not signed in"));
    assert!(
        !super::failure_already_reported(&before_open),
        "stream-json still prints Error: before the session opens"
    );
    assert_eq!(before_open.to_string(), "Not signed in");
    let mut stream_json = HeadlessEmitter::new(OutputFormat::StreamJson, false);
    stream_json.begin_session(super::reducer::SessionContext {
        session_id: "sess-1".into(),
        model: Some("grok-4.7".into()),
        cwd: "/repo".into(),
        permission_mode: None,
        mcp_servers: Vec::new(),
        include_partial_messages: false,
        api_key_auth: false,
        context_window: None,
        user_texts: vec!["pong".into()],
        cli_permission_mode: None,
    });
    let after_open = stream_json.outcome_error(anyhow::anyhow!("Couldn't set model"));
    assert!(
        super::failure_already_reported(&after_open),
        "an open stream-json session reports the failure on the stream"
    );

    let mut messages = super::reducer::reducer_for(OutputFormat::StreamingMessagesJson)
        .expect("messages reducer");
    let _ = messages.begin(super::reducer::SessionContext {
        session_id: "sess-1".into(),
        model: None,
        cwd: "/tmp".into(),
        permission_mode: None,
        mcp_servers: Vec::new(),
        include_partial_messages: false,
        api_key_auth: false,
        context_window: None,
        user_texts: Vec::new(),
        cli_permission_mode: None,
    });
    let _ = messages.reduce(super::reducer::StreamEvent::AgentMessage(
        "working".into(),
    ));
    assert!(messages.max_turns().is_empty());
    let lines = messages.finish(&super::reducer::TurnEnd {
        stop_reason: &reason,
        session_id: "sess-1",
        request_id: "req-1",
        usage: None,
        structured_output: None,
        result_text: "working",
        duration_ms: 4,
    });
    let assistant = lines
        .iter()
        .find(|line| line.get("type").and_then(|v| v.as_str()) == Some("assistant"))
        .expect("assistant frame");
    assert!(
        assistant
            .pointer("/message/stop_reason")
            .is_none_or(serde_json::Value::is_null),
        "assistant stop stays null at the turn limit: {assistant}"
    );
    let result_line = lines.last().expect("result line");
    assert_eq!(result_line["subtype"], "error_max_turns");
    assert_eq!(result_line["is_error"], true);
    assert_eq!(result_line["stop_reason"], "max_turn_requests");
    let error_lines = messages.error(&message, None, 4, None);
    let error_line = error_lines.last().expect("error line");
    assert_eq!(error_line["errors"][0], "Error: file is missing");

    let mut streaming = super::reducer::reducer_for(OutputFormat::StreamingJson).expect("acp");
    let max_turns = streaming.max_turns();
    assert_eq!(max_turns[0]["type"], "max_turns_reached");
    let end = streaming.finish(&super::reducer::TurnEnd {
        stop_reason: &reason,
        session_id: "sess-1",
        request_id: "req-1",
        usage: None,
        structured_output: None,
        result_text: "",
        duration_ms: 4,
    });
    assert_eq!(end[0]["type"], "end");
    assert_eq!(end[0]["stopReason"], "max_turn_requests");
    let acp_error = streaming.error(&message, None, 4, None);
    assert_eq!(acp_error[0]["type"], "error");
    assert_eq!(acp_error[0]["message"], "Error: file is missing");
}

#[test]
fn streaming_json_structured_output_emits_from_meta() {
    let mut emitter = HeadlessEmitter::new(OutputFormat::StreamingJson, true);
    emitter.on_text_chunk(r#"{"name":"#);
    emitter.on_text_chunk(r#""bob"}"#);
    assert!(emitter.text_buffer.is_empty());

    emitter.set_structured_output_from_meta(
        serde_json::json!({"structuredOutput": {"name": "bob"}}).as_object(),
    );
    let mut target = serde_json::json!({});
    emitter.attach_structured_output(&mut target);
    assert_eq!(
        target
            .get("structuredOutput")
            .and_then(|o| o.get("name"))
            .and_then(|n| n.as_str()),
        Some("bob")
    );
    assert!(target.get("structuredOutputError").is_none());
}

#[test]
fn broken_pipe_write_is_a_clean_latched_stop() {
    let mut emitter = HeadlessEmitter::new(OutputFormat::StreamingMessagesJson, false);
    let result = emitter.record_write_result(Err(std::io::Error::new(
        std::io::ErrorKind::BrokenPipe,
        "pipe",
    )));
    assert!(result.is_ok(), "broken pipe is a clean stop");
    assert!(emitter.output_closed);
    assert!(emitter.take_output_error().is_none());
}

#[test]
fn hard_write_error_is_latched_and_surfaced_once() {
    let mut emitter = HeadlessEmitter::new(OutputFormat::StreamingMessagesJson, false);
    let result = emitter.record_write_result(Err(std::io::Error::new(
        std::io::ErrorKind::PermissionDenied,
        "denied",
    )));
    assert!(result.is_err(), "hard error is surfaced to the caller");
    assert!(emitter.output_closed);
    let latched = emitter.take_output_error().expect("hard error latched");
    assert_eq!(latched.kind(), std::io::ErrorKind::PermissionDenied);
    assert!(
        emitter.take_output_error().is_none(),
        "taken once, then cleared"
    );
}

#[test]
fn first_hard_write_error_wins_the_latch() {
    let mut emitter = HeadlessEmitter::new(OutputFormat::Json, false);
    let _ = emitter.record_write_result(Err(std::io::Error::new(
        std::io::ErrorKind::PermissionDenied,
        "first",
    )));
    let _ = emitter.record_write_result(Err(std::io::Error::other("second")));
    assert_eq!(
        emitter.take_output_error().map(|e| e.kind()),
        Some(std::io::ErrorKind::PermissionDenied)
    );
}

#[test]
fn successful_write_leaves_no_latched_error() {
    let mut emitter = HeadlessEmitter::new(OutputFormat::Plain, false);
    assert!(emitter.record_write_result(Ok(())).is_ok());
    assert!(!emitter.output_closed);
    assert!(emitter.take_output_error().is_none());
}

fn push_headless_update(emitter: &mut super::HeadlessEmitter, update: acp::SessionUpdate) {
    push_headless_update_from(emitter, "sess-1", update);
}

fn push_headless_update_from(
    emitter: &mut super::HeadlessEmitter,
    session_id: &str,
    update: acp::SessionUpdate,
) {
    let (tx, _rx) = tokio::sync::oneshot::channel();
    let msg = xai_acp_lib::AcpClientMessageBox::SessionNotification(xai_acp_lib::AcpArgsBox {
        request: Box::new(acp::SessionNotification::new(
            acp::SessionId::new(session_id),
            update,
        )),
        response_tx: tx,
    });
    let mut pending = std::collections::HashSet::new();
    let mut completed = super::BackgroundLifecycleState::default();
    let mut ttf_logged = false;
    super::handle_headless_acp_message(
        msg,
        emitter,
        std::time::Instant::now(),
        &mut ttf_logged,
        false,
        &mut pending,
        &mut completed,
    );
}

fn assistant_text(text: &str) -> acp::SessionUpdate {
    acp::SessionUpdate::AgentMessageChunk(acp::ContentChunk::new(acp::ContentBlock::Text(
        acp::TextContent::new(text),
    )))
}

fn tool_call() -> acp::SessionUpdate {
    acp::SessionUpdate::ToolCall(acp::ToolCall::new(
        acp::ToolCallId::new("t1"),
        "Read file",
    ))
}

/// Plain and json keep streaming chunks joined, and start a new paragraph once a tool call sits between them.
#[test]
fn plain_and_json_start_a_paragraph_after_a_tool_call() {
    for format in [OutputFormat::Plain, OutputFormat::Json] {
        let mut joined = HeadlessEmitter::new(format, false);
        push_headless_update(&mut joined, assistant_text("Hello."));
        push_headless_update(&mut joined, assistant_text("World."));
        assert_eq!(joined.text_buffer, "Hello.World.", "{format:?}");

        let mut after_tool = HeadlessEmitter::new(format, false);
        push_headless_update(&mut after_tool, assistant_text("I'll look."));
        push_headless_update(&mut after_tool, tool_call());
        push_headless_update(&mut after_tool, assistant_text("Found it."));
        assert_eq!(
            after_tool.text_buffer, "I'll look.\n\nFound it.",
            "{format:?}"
        );

        let mut leading_tool = HeadlessEmitter::new(format, false);
        push_headless_update(&mut leading_tool, tool_call());
        push_headless_update(&mut leading_tool, assistant_text("Found it."));
        assert_eq!(leading_tool.text_buffer, "Found it.", "{format:?}");

        let mut already_broken = HeadlessEmitter::new(format, false);
        push_headless_update(&mut already_broken, assistant_text("I'll look.\n"));
        push_headless_update(
            &mut already_broken,
            acp::SessionUpdate::ToolCallUpdate(acp::ToolCallUpdate::new(
                acp::ToolCallId::new("t1"),
                acp::ToolCallUpdateFields::new()
                    .status(Some(acp::ToolCallStatus::Completed)),
            )),
        );
        push_headless_update(&mut already_broken, assistant_text("Found it."));
        assert_eq!(
            already_broken.text_buffer, "I'll look.\n\nFound it.",
            "{format:?}"
        );
    }
}

#[test]
fn parse_json_schema_rejects_non_objects_and_invalid_json() {
    assert!(super::parse_json_schema(r#"{"type":"object"}"#).is_ok());
    assert!(
        super::parse_json_schema(r#"[1,2,3]"#)
            .unwrap_err()
            .to_string()
            .contains("must be a JSON object")
    );
    assert!(
        super::parse_json_schema(r#"{not json"#)
            .unwrap_err()
            .to_string()
            .contains("invalid JSON")
    );
}

#[test]
fn handler_answers_ext_method_instead_of_dropping() {
    use agent_client_protocol as acp;
    use xai_grok_tools::implementations::grok_build::ask_user_question::AskUserQuestionExtResponse;
    let raw = serde_json::value::to_raw_value(&serde_json::json!({})).unwrap();
    let (tx, mut rx) = tokio::sync::oneshot::channel();
    let msg = xai_acp_lib::AcpClientMessage::ExtMethod(xai_acp_lib::AcpArgs {
        request: acp::ExtRequest::new("x.ai/ask_user_question", raw.into()),
        response_tx: tx,
    });
    let mut emitter = super::HeadlessEmitter::new(super::OutputFormat::Json, false);
    let mut pending = std::collections::HashSet::new();
    let mut completed = super::BackgroundLifecycleState::default();
    let mut ttf_logged = false;
    super::handle_headless_acp_message(
        msg.boxed(),
        &mut emitter,
        std::time::Instant::now(),
        &mut ttf_logged,
        false,
        &mut pending,
        &mut completed,
    );
    let resp = rx
        .try_recv()
        .expect("ExtMethod must be answered, never dropped")
        .expect("policy reply, not an error");
    let parsed: AskUserQuestionExtResponse =
        serde_json::from_str(resp.0.get()).expect("typed wire reply");
    assert!(matches!(parsed, AskUserQuestionExtResponse::Cancelled));
}

/// MCP image bytes on a tool update reach streaming-json, streaming-messages-json, and the json result.
#[test]
fn headless_mcp_image_results_reach_streaming_and_json() {
    let png = "iVBORw0KGgoMCPIMAGE";
    let jpeg = "jpeg-bytes-MCPIMAGE";
    let raw = serde_json::json!({"marker": "screenshot-ready"});
    let update = acp::SessionUpdate::ToolCallUpdate(acp::ToolCallUpdate::new(
        acp::ToolCallId::new("tc-mcp-img"),
        acp::ToolCallUpdateFields::new()
            .status(Some(acp::ToolCallStatus::Completed))
            .content(Some(vec![
                acp::ToolCallContent::from(acp::ContentBlock::Image(acp::ImageContent::new(
                    png, "image/png",
                ))),
                acp::ToolCallContent::from(acp::ContentBlock::Image(acp::ImageContent::new(
                    jpeg, "image/jpeg",
                ))),
            ]))
            .raw_output(Some(raw.clone())),
    ));

    let mut json = HeadlessEmitter::new(OutputFormat::Json, false);
    push_headless_update(&mut json, update.clone());
    let record = json
        .finish_turn("end_turn", "sess-1", "req-1")
        .into_iter()
        .next()
        .expect("json object");
    assert_eq!(record["stopReason"], "end_turn");
    assert!(record.get("images").is_some(), "json result includes images");
    assert_eq!(record["images"][0]["toolCallId"], "tc-mcp-img");
    assert_eq!(record["images"][0]["mimeType"], "image/png");
    assert_eq!(record["images"][0]["data"], png);
    assert_eq!(record["images"][1]["mimeType"], "image/jpeg");
    assert_eq!(record["images"][1]["data"], jpeg);
    assert_eq!(record["images"].as_array().map(Vec::len), Some(2));

    let mut plain_text = HeadlessEmitter::new(OutputFormat::Json, false);
    push_headless_update(
        &mut plain_text,
        acp::SessionUpdate::ToolCallUpdate(acp::ToolCallUpdate::new(
            acp::ToolCallId::new("t-text"),
            acp::ToolCallUpdateFields::new()
                .status(Some(acp::ToolCallStatus::Completed))
                .content(Some(vec![acp::ToolCallContent::from(
                    acp::ContentBlock::Text(acp::TextContent::new("done")),
                )]))
                .raw_output(Some(serde_json::json!("done"))),
        )),
    );
    let text_only = plain_text
        .finish_turn("end_turn", "sess-1", "req-1")
        .into_iter()
        .next()
        .expect("json object");
    assert!(
        text_only.get("images").is_none(),
        "a tool result with no image omits images: {text_only}"
    );

    let event = super::reducer::map_session_update(&update).expect("tool update maps");
    let super::reducer::StreamEvent::ToolCallUpdate(mapped) = event else {
        panic!("expected a tool-call update");
    };
    let mut streaming = super::reducer::reducer_for(OutputFormat::StreamingJson).expect("acp");
    let lines = streaming.reduce(super::reducer::StreamEvent::ToolCallUpdate(mapped));
    let line = lines.first().expect("streaming-json tool update");
    assert_eq!(line["type"], "tool_call_update");
    assert_eq!(line["content"][0]["content"]["data"], png);
    assert_eq!(line["content"][0]["content"]["mimeType"], "image/png");
    assert_eq!(line["content"][1]["content"]["data"], jpeg);
    let raw_output = line["rawOutput"].to_string();
    assert!(
        !raw_output.contains(png),
        "streaming-json rawOutput stays free of the image bytes: {raw_output}"
    );

    let event = super::reducer::map_session_update(&update).expect("tool update maps");
    let mut messages =
        super::reducer::reducer_for(OutputFormat::StreamingMessagesJson).expect("messages");
    let _ = messages.begin(super::reducer::SessionContext {
        session_id: "sess-1".into(),
        model: Some("grok-4".into()),
        cwd: "/repo".into(),
        permission_mode: None,
        mcp_servers: Vec::new(),
        include_partial_messages: false,
        api_key_auth: false,
        context_window: None,
        user_texts: Vec::new(),
        cli_permission_mode: None,
    });
    // The first content line carries `init`. The tool result stays buffered until finish.
    let _ = messages.reduce(event);
    let finished = messages.finish(&super::reducer::TurnEnd {
        stop_reason: "end_turn",
        session_id: "sess-1",
        request_id: "req-1",
        usage: None,
        structured_output: None,
        result_text: "",
        duration_ms: 0,
    });
    let user = finished
        .iter()
        .find(|line| line["type"] == "user")
        .expect("tool result user message");
    assert_eq!(user["message"]["content"][0]["tool_use_id"], "tc-mcp-img");
    let content = &user["message"]["content"][0]["content"];
    assert_eq!(content[0]["type"], "text");
    assert!(
        content[0]["text"]
            .as_str()
            .unwrap_or("")
            .contains("screenshot-ready"),
        "text block keeps the tool output: {content}"
    );
    assert!(
        !content[0]["text"].as_str().unwrap_or("").contains(png),
        "text block does not carry the image bytes: {content}"
    );
    assert_eq!(content[1]["type"], "image");
    assert_eq!(content[1]["source"]["type"], "base64");
    assert_eq!(content[1]["source"]["media_type"], "image/png");
    assert_eq!(content[1]["source"]["data"], png);
    assert_eq!(content[2]["source"]["media_type"], "image/jpeg");
    assert_eq!(content[2]["source"]["data"], jpeg);

    let text_update = acp::SessionUpdate::ToolCallUpdate(acp::ToolCallUpdate::new(
        acp::ToolCallId::new("t-text"),
        acp::ToolCallUpdateFields::new()
            .status(Some(acp::ToolCallStatus::Completed))
            .raw_output(Some(serde_json::json!("done"))),
    ));
    let text_event = super::reducer::map_session_update(&text_update).expect("text update maps");
    let mut messages =
        super::reducer::reducer_for(OutputFormat::StreamingMessagesJson).expect("messages");
    let _ = messages.begin(super::reducer::SessionContext {
        session_id: "sess-1".into(),
        model: None,
        cwd: "/repo".into(),
        permission_mode: None,
        mcp_servers: Vec::new(),
        include_partial_messages: false,
        api_key_auth: false,
        context_window: None,
        user_texts: Vec::new(),
        cli_permission_mode: None,
    });
    let _ = messages.reduce(text_event);
    let finished = messages.finish(&super::reducer::TurnEnd {
        stop_reason: "end_turn",
        session_id: "sess-1",
        request_id: "req-1",
        usage: None,
        structured_output: None,
        result_text: "",
        duration_ms: 0,
    });
    let user = finished
        .iter()
        .find(|line| line["type"] == "user")
        .expect("string tool result");
    assert_eq!(user["message"]["content"][0]["content"], "done");
}

fn model_with_effort_meta(meta: Option<serde_json::Value>) -> super::ModelState {
    let id = acp::ModelId::new(std::sync::Arc::from("m"));
    let mut state = super::ModelState::default();
    state.available.insert(
        id.clone(),
        acp::ModelInfo::new(id.clone(), "M".to_string())
            .meta(meta.and_then(|v| v.as_object().cloned())),
    );
    state.current = Some(id);
    state
}

/// `grok -p --effort` warns when the model ignores the flag and refuses a level it does not offer.
#[test]
fn headless_effort_warns_when_the_model_ignores_it_and_refuses_an_unknown_level() {
    use xai_grok_shell::sampling::types::ReasoningEffort;

    let plain = model_with_effort_meta(None);
    let plain_id = plain.current.clone().unwrap();
    let (effort, warning) =
        super::choose_headless_effort(&plain, &plain_id, Some("high")).unwrap();
    assert!(effort.is_none(), "an unsupported model does not take the flag");
    assert_eq!(
        warning,
        Some(
            "--effort/--reasoning-effort: model does not support reasoning effort; ignoring"
        )
    );

    let reasoning = model_with_effort_meta(Some(serde_json::json!({
        "supportsReasoningEffort": true,
        "reasoningEfforts": [
            { "id": "high", "value": "high", "label": "High" },
            { "id": "low", "value": "low", "label": "Low" },
        ],
    })));
    let reasoning_id = reasoning.current.clone().unwrap();
    let refused = super::choose_headless_effort(&reasoning, &reasoning_id, Some("turbo"))
        .expect_err("an unknown level is refused");
    assert!(
        refused.contains("unknown effort level 'turbo'"),
        "{refused}"
    );
    assert!(refused.contains("use one of: high, low"), "{refused}");

    let (effort, warning) =
        super::choose_headless_effort(&reasoning, &reasoning_id, Some("high")).unwrap();
    assert_eq!(effort, Some(ReasoningEffort::High));
    assert!(warning.is_none());

    let empty = super::ModelState::default();
    let missing = acp::ModelId::new(std::sync::Arc::from("missing"));
    let refused = super::choose_headless_effort(&empty, &missing, Some("turbo"))
        .expect_err("an unknown level is refused before the catalog loads");
    assert!(
        refused.contains("unknown effort level 'turbo'"),
        "{refused}"
    );
}

/// A workflow child shares the headless ACP connection. Its agent text is
/// concatenated into the same stream-json assistant and result strings.
#[test]
fn stream_json_keeps_agent_text_from_another_session() {
    let mut emitter = HeadlessEmitter::new(OutputFormat::StreamJson, false);
    emitter.begin_session(super::reducer::SessionContext {
        session_id: "sess-parent".into(),
        model: Some("grok-4.7".into()),
        cwd: "/repo".into(),
        permission_mode: None,
        mcp_servers: Vec::new(),
        include_partial_messages: false,
        api_key_auth: false,
        context_window: None,
        user_texts: vec!["run ping".into()],
        cli_permission_mode: None,
    });
    push_headless_update_from(
        &mut emitter,
        "sess-child",
        assistant_text("WFAGENT-PONG-97"),
    );
    push_headless_update_from(
        &mut emitter,
        "sess-parent",
        assistant_text("The ping workflow is running."),
    );
    assert!(
        emitter.text_buffer.is_empty(),
        "stream-json buffers assistant text in the reducer"
    );

    let lines = emitter.finish_turn("end_turn", "sess-parent", "req-1");
    let assistant = lines
        .iter()
        .find(|line| line.get("type").and_then(|v| v.as_str()) == Some("assistant"))
        .expect("one assistant line");
    assert!(assistant.get("timestamp_ms").is_none());
    assert_eq!(
        assistant
            .pointer("/message/content/0/text")
            .and_then(|v| v.as_str()),
        Some("WFAGENT-PONG-97The ping workflow is running.")
    );
    let result = lines
        .iter()
        .find(|line| line.get("type").and_then(|v| v.as_str()) == Some("result"))
        .expect("result line");
    assert_eq!(result.get("subtype").and_then(|v| v.as_str()), Some("success"));
    assert_eq!(
        result.get("result").and_then(|v| v.as_str()),
        Some("WFAGENT-PONG-97The ping workflow is running.")
    );
    assert!(
        lines
            .iter()
            .all(|line| line.get("type").and_then(|v| v.as_str()) != Some("workflow_agent")),
        "workflow agent text stays inside assistant and result"
    );
}
