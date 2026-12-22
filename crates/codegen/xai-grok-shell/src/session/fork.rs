//! Forks a saved session to a new working directory with a new session ID.
//! This creates new session files but does not start the session.

use crate::remote::BackendClient;
const FORK_LOG: &str = "xai_fork";
use crate::session::export::ExportedMetadata;
use crate::session::info::Info;
use crate::session::storage::{CopySessionOptions, JsonlStorageAdapter, StorageAdapter};
use crate::util::grok_home::grok_home;
use agent_client_protocol as acp;
use std::io;

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ForkSessionRequest {
    pub source_session_id: String,
    pub source_cwd: String,
    pub new_cwd: String,
    /// If None, a new ID will be auto-generated.
    #[serde(default)]
    pub new_session_id: Option<String>,
    /// If None, the source session's model will be used.
    #[serde(default)]
    pub new_model_id: Option<String>,
    #[serde(default)]
    pub target_prompt_index: Option<usize>,
    /// Override `session_kind` in the forked summary. Defaults to `"fork"`.
    /// Worktree forks set this to `"worktree"`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub session_kind: Option<String>,
    /// The original workspace directory this worktree session was spawned from.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_workspace_dir: Option<String>,
    /// Title of the source session before worktree creation. A rename during that create is ignored.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pinned_title: Option<crate::session::storage::PinnedSessionTitle>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ForkSessionResponse {
    pub new_session_id: String,
    pub chat_messages_copied: usize,
    pub updates_copied: usize,
    pub plan_state_copied: bool,
    pub new_cwd: String,
    pub parent_session_id: String,
    /// The model ID of the forked session (may differ from source if overridden)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub new_model_id: Option<String>,
}

/// Uses a plain UUIDv7 with no prefix or source embedding, so IDs stay a constant 36 chars no matter how many fork rounds occur.
fn generate_fork_session_id(_source_id: &str) -> String {
    uuid::Uuid::now_v7().to_string()
}

pub async fn fork_session(
    request: ForkSessionRequest,
    agent_id: &str,
    auth_manager: Option<std::sync::Arc<xai_grok_login::AuthManager>>,
) -> io::Result<ForkSessionResponse> {
    fork_session_in(request, agent_id, auth_manager, &grok_home()).await
}

pub(crate) async fn fork_session_in(
    request: ForkSessionRequest,
    agent_id: &str,
    auth_manager: Option<std::sync::Arc<xai_grok_login::AuthManager>>,
    root_dir: &std::path::Path,
) -> io::Result<ForkSessionResponse> {
    let t0 = std::time::Instant::now();

    let storage = JsonlStorageAdapter::with_root(root_dir.to_path_buf());

    // Build source and target Info
    let source_info = Info {
        id: acp::SessionId::new(request.source_session_id.clone()),
        cwd: request.source_cwd.clone(),
    };

    let new_session_id = request
        .new_session_id
        .clone()
        .unwrap_or_else(|| generate_fork_session_id(&request.source_session_id));

    let target_info = Info {
        id: acp::SessionId::new(new_session_id.clone()),
        cwd: request.new_cwd.clone(),
    };

    // Copy session data with parent tracking.
    // Runs on the blocking thread pool so concurrent fork copies can execute truly in parallel
    // On a LocalSet, async copy_session_data serializes because the sync disk I/O blocks the single-threaded runtime
    let options = CopySessionOptions {
        mint_session_identity: true,
        parent_session_id: Some(request.source_session_id.clone()),
        new_model_id: request.new_model_id.clone(),
        target_prompt_index: request.target_prompt_index,
        session_kind: request.session_kind.clone(),
        source_workspace_dir: request.source_workspace_dir.clone(),
        // A worktree fork runs in and shows the worktree. Keeping the source
        // checkout as the prompt path made a shell command edit that checkout.
        prompt_display_cwd: if request.session_kind.as_deref() == Some("worktree") {
            None
        } else {
            request
                .source_workspace_dir
                .clone()
                .filter(|display| display != &request.new_cwd)
        },
        skip_cwd_transform: false,
        // Carry the parent's compaction segment archive into the fork so the child retains pre-compaction history
        // The live summary is already copied via chat_history.jsonl
        copy_compaction_segments: true,
        pinned_title: request.pinned_title.clone(),
        ..Default::default()
    };

    let result = tokio::task::spawn_blocking(move || {
        storage.copy_session_data_sync(&source_info, &target_info, options)
    })
    .await
    .map_err(|e| io::Error::other(format!("spawn_blocking panicked: {e}")))??;

    let copy_ms = t0.elapsed().as_millis() as u64;

    // Register the fork with the backend from a spawned task
    // The local fork works without it: all fork state is in session files on disk, and the backend learns of the session when the task completes
    // Spawning keeps the network round-trip (~200-400ms) off the critical path
    if let Some(am) = auth_manager {
        let sid = new_session_id.clone();
        let cwd = request.new_cwd.clone();
        let parent = request.source_session_id.clone();
        let model = request.new_model_id.clone();
        let aid = agent_id.to_string();
        let session_agent_id = result.agent_id.clone();
        tokio::spawn(async move {
            if let Err(e) = sync_forked_session_to_backend(
                &sid,
                &cwd,
                parent,
                model,
                &aid,
                session_agent_id.as_deref(),
                am,
            )
            .await
            {
                tracing::warn!(
                    session_id = %sid,
                    error = %e,
                    "Failed to register forked session with backend (background)"
                );
            }
        });
    }

    // The copy already carries `head_commit`. Check that commit out now, before
    // the fork returns, so the new session is not left on the branch tip.
    restore_forked_session_commit(root_dir, &new_session_id, &request.new_cwd).await;

    let total_ms = t0.elapsed().as_millis() as u64;
    tracing::info!(
        target: FORK_LOG,
        session_id = %new_session_id,
        source_session = %request.source_session_id,
        copy_ms,
        total_ms,
        chat_copied = result.chat_messages_copied,
        updates_copied = result.updates_copied,
        "FORK_COPY: session data copied (backend sync spawned in background)"
    );

    Ok(ForkSessionResponse {
        new_session_id,
        chat_messages_copied: result.chat_messages_copied,
        updates_copied: result.updates_copied,
        plan_state_copied: result.plan_state_copied,
        new_cwd: request.new_cwd,
        parent_session_id: request.source_session_id,
        new_model_id: request.new_model_id,
    })
}

/// Check out the source session's saved commit in the fork's directory.
/// A saved commit wins over the branch tip. A missing directory, or a checkout
/// that cannot run, leaves the fork's files in place.
async fn restore_forked_session_commit(root_dir: &std::path::Path, session_id: &str, cwd: &str) {
    let new_cwd = std::path::Path::new(cwd);
    if !new_cwd.is_dir() {
        return;
    }
    if !xai_grok_workspace::session::git::restore_code_checkout_allowed(new_cwd, Some(cwd)) {
        return;
    }
    let storage = JsonlStorageAdapter::with_root(root_dir.to_path_buf());
    let info = Info {
        id: acp::SessionId::new(session_id.to_string()),
        cwd: cwd.to_string(),
    };
    let Ok(summary) = storage.load_summary(&info).await else {
        return;
    };
    let commit = summary
        .head_commit
        .as_deref()
        .map(str::trim)
        .filter(|sha| !sha.is_empty());
    let branch = summary
        .head_branch
        .as_deref()
        .map(str::trim)
        .filter(|name| !name.is_empty());
    if commit.is_none() && branch.is_none() {
        return;
    }
    // The saved oid is the commit the source session recorded. Checking out the
    // branch name would follow a tip that has moved since that save.
    let (commit, branch) = if commit.is_some() {
        (commit, None)
    } else {
        (None, branch)
    };
    let outcome = xai_grok_workspace::session::git::checkout_saved_session_head(
        new_cwd, commit, branch, true, session_id,
    )
    .await;
    if !outcome.checked_out {
        tracing::warn!(
            target: FORK_LOG,
            session_id,
            cwd,
            reason = outcome.stash_skipped_reason.as_deref().unwrap_or(""),
            "fork: source commit was not checked out"
        );
    }
}

/// Sync a forked session to the backend (for writeback mode).
async fn sync_forked_session_to_backend(
    session_id: &str,
    cwd: &str,
    parent_session_id: String,
    model_id: Option<String>,
    agent_id: &str,
    session_agent_id: Option<&str>,
    auth_manager: std::sync::Arc<xai_grok_login::AuthManager>,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let client = BackendClient::new().with_auth_manager(auth_manager);
    let metadata = ExportedMetadata {
        title: None, // The title is generated later when the session runs
        cwd: cwd.to_string(),
        model_id,
        created_at: Some(chrono::Utc::now().to_rfc3339()),
        updated_at: Some(chrono::Utc::now().to_rfc3339()),
        total_messages: Some(0),
        parent_session_id: Some(parent_session_id),
        agent_id: session_agent_id.map(str::to_owned),
        session_kind: None,
        subagent_type: None,
        subagent_persona: None,
        subagent_role: None,
        fork_context_source: None,
        subagent_depth: None,
        title_is_manual: None,
    };

    client
        .upsert_session(session_id, &metadata, agent_id)
        .await?;
    tracing::info!(
        session_id = %session_id,
        "Forked session registered with backend"
    );

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_fork_session_id_format() {
        let fork_id = generate_fork_session_id("abc123");

        assert_eq!(
            fork_id.len(),
            36,
            "Fork ID should be a standard UUID length"
        );
        assert!(
            uuid::Uuid::parse_str(&fork_id).is_ok(),
            "Fork ID should be a valid UUID"
        );
    }

    #[test]
    fn test_generate_fork_session_id_uniqueness() {
        let mut ids = std::collections::HashSet::new();
        for _ in 0..100 {
            let fork_id = generate_fork_session_id("any-source");
            assert_eq!(fork_id.len(), 36);
            ids.insert(fork_id);
        }

        assert_eq!(ids.len(), 100, "All generated IDs should be unique");
    }

    #[test]
    fn test_generate_fork_session_id_constant_length() {
        let id1 = generate_fork_session_id("019c43b5-c4ae-7190-b058-693e24669ba9");
        let id2 = generate_fork_session_id(&id1);
        let id3 = generate_fork_session_id(&id2);

        assert_eq!(id1.len(), 36);
        assert_eq!(id2.len(), 36);
        assert_eq!(id3.len(), 36);
    }

    #[test]
    fn test_fork_session_request_serialization() {
        let request = ForkSessionRequest {
            source_session_id: "abc123".to_string(),
            source_cwd: "/old/project".to_string(),
            new_cwd: "/new/project".to_string(),
            new_session_id: Some("custom-session-id".to_string()),
            new_model_id: Some("grok-3".to_string()),
            target_prompt_index: None,
            ..Default::default()
        };

        let json = serde_json::to_string(&request).unwrap();
        let deserialized: ForkSessionRequest = serde_json::from_str(&json).unwrap();

        assert_eq!(deserialized.source_session_id, "abc123");
        assert_eq!(deserialized.source_cwd, "/old/project");
        assert_eq!(deserialized.new_cwd, "/new/project");
        assert_eq!(
            deserialized.new_session_id,
            Some("custom-session-id".to_string())
        );
        assert_eq!(deserialized.new_model_id, Some("grok-3".to_string()));
    }

    #[test]
    fn test_fork_session_request_without_optional_fields() {
        let json = r#"{"sourceSessionId":"abc123","sourceCwd":"/old","newCwd":"/new"}"#;
        let deserialized: ForkSessionRequest = serde_json::from_str(json).unwrap();

        assert_eq!(deserialized.source_session_id, "abc123");
        assert_eq!(deserialized.new_session_id, None);
        assert_eq!(deserialized.new_model_id, None);
    }

    #[test]
    fn test_fork_session_response_serialization() {
        let response = ForkSessionResponse {
            new_session_id: "fork-abc123-12345678".to_string(),
            chat_messages_copied: 42,
            updates_copied: 156,
            plan_state_copied: true,
            new_cwd: "/new/project".to_string(),
            parent_session_id: "abc123".to_string(),
            new_model_id: Some("grok-3".to_string()),
        };

        let json = serde_json::to_string(&response).unwrap();
        let deserialized: ForkSessionResponse = serde_json::from_str(&json).unwrap();

        assert_eq!(deserialized.new_session_id, "fork-abc123-12345678");
        assert_eq!(deserialized.chat_messages_copied, 42);
        assert_eq!(deserialized.updates_copied, 156);
        assert!(deserialized.plan_state_copied);
        assert_eq!(deserialized.new_cwd, "/new/project");
        assert_eq!(deserialized.parent_session_id, "abc123");
        assert_eq!(deserialized.new_model_id, Some("grok-3".to_string()));
    }

    #[test]
    fn test_fork_session_response_without_model_override() {
        let response = ForkSessionResponse {
            new_session_id: "fork-abc123-12345678".to_string(),
            chat_messages_copied: 42,
            updates_copied: 156,
            plan_state_copied: true,
            new_cwd: "/new/project".to_string(),
            parent_session_id: "abc123".to_string(),
            new_model_id: None,
        };

        let json = serde_json::to_string(&response).unwrap();
        assert!(!json.contains("new_model_id"));
    }

    #[tokio::test]
    async fn worktree_fork_runs_in_and_shows_the_worktree_path() {
        use crate::sampling::ConversationItem;
        use crate::session::persistence::default_model_id;
        use crate::session::storage::StorageAdapter;

        let root = tempfile::TempDir::new().unwrap();
        let adapter = JsonlStorageAdapter::with_root(root.path().to_path_buf());
        let source_cwd = "/repo/checkout".to_string();
        let worktree = "/tmp/grok-worktrees/repo/fork-1".to_string();
        let source = Info {
            id: acp::SessionId::new("source-worktree-fork"),
            cwd: source_cwd.clone(),
        };
        adapter
            .init_session(&source, default_model_id())
            .await
            .unwrap();
        adapter
            .append_chat_message(
                &source,
                &ConversationItem::user(format!("edit {source_cwd}/src/main.rs")),
            )
            .await
            .unwrap();

        let response = fork_session_in(
            ForkSessionRequest {
                source_session_id: source.id.to_string(),
                source_cwd: source_cwd.clone(),
                new_cwd: worktree.clone(),
                new_session_id: Some("forked-worktree".to_string()),
                session_kind: Some("worktree".to_string()),
                source_workspace_dir: Some(source_cwd.clone()),
                ..Default::default()
            },
            "agent",
            None,
            root.path(),
        )
        .await
        .unwrap();

        assert_eq!(response.new_cwd, worktree);
        let target = Info {
            id: acp::SessionId::new("forked-worktree"),
            cwd: worktree.clone(),
        };
        let loaded = adapter.load_session(&target).await.unwrap();
        assert_eq!(loaded.summary.info.cwd, worktree);
        assert!(
            loaded.summary.prompt_display_cwd.is_none(),
            "the prompt must show the worktree path, not the source checkout"
        );
        let history = serde_json::to_string(&loaded.chat_history).unwrap();
        assert!(
            history.contains(&format!("{worktree}/src/main.rs")),
            "copied history must point at the worktree, got {history}"
        );
        assert!(
            !history.contains(&format!("{source_cwd}/src/main.rs")),
            "copied history must not keep the original checkout"
        );

        let status_path = find_named(root.path(), "fork_status.json")
            .expect("fork status is written for a worktree fork");
        let status: crate::session::fork_status::ForkStatus =
            serde_json::from_slice(&std::fs::read(status_path).unwrap()).unwrap();
        let reminder = crate::session::fork_status::format_reminder(&status);
        assert!(
            reminder.contains(&format!("Working directory: {worktree}.")),
            "{reminder}"
        );
        assert!(
            !reminder.contains("Tools run in"),
            "the reminder must not split the shown path from the shell path: {reminder}"
        );
        assert!(reminder.contains(&format!("The source checkout is {source_cwd}.")));
    }

    /// A full `--fork-session` copy keeps the host-turn `/compact` echo, and replay still drops one that sat in the rewound branch.
    #[tokio::test]
    async fn fork_session_keeps_a_typed_compact_prompt_for_replay() {
        use crate::session::persistence::default_model_id;
        use crate::session::storage::{
            SessionUpdate, StorageAdapter, is_host_turn_chunk, prepare_replay_lines,
        };

        let root = tempfile::TempDir::new().unwrap();
        let adapter = JsonlStorageAdapter::with_root(root.path().to_path_buf());
        let source = Info {
            id: acp::SessionId::new("source-compact-copy"),
            cwd: "/src".to_string(),
        };
        adapter
            .init_session(&source, default_model_id())
            .await
            .unwrap();

        let user = |text: &str, prompt_index: usize| {
            let chunk = acp::ContentChunk::new(acp::ContentBlock::Text(acp::TextContent::new(
                text.to_string(),
            )))
            .meta(
                serde_json::json!({ "promptIndex": prompt_index })
                    .as_object()
                    .cloned(),
            );
            SessionUpdate::Acp(Box::new(acp::SessionNotification::new(
                source.id.clone(),
                acp::SessionUpdate::UserMessageChunk(chunk),
            )))
        };
        let host = |text: &str| {
            let chunk = acp::ContentChunk::new(acp::ContentBlock::Text(acp::TextContent::new(
                text.to_string(),
            )))
            .meta(serde_json::json!({ "hostTurn": true }).as_object().cloned());
            SessionUpdate::Acp(Box::new(acp::SessionNotification::new(
                source.id.clone(),
                acp::SessionUpdate::UserMessageChunk(chunk),
            )))
        };
        let agent = |text: &str| {
            SessionUpdate::Acp(Box::new(acp::SessionNotification::new(
                source.id.clone(),
                acp::SessionUpdate::AgentMessageChunk(acp::ContentChunk::new(
                    acp::ContentBlock::Text(acp::TextContent::new(text.to_string())),
                )),
            )))
        };
        let marker = SessionUpdate::Xai(Box::new(
            crate::extensions::notification::SessionNotification {
                session_id: source.id.clone(),
                update: crate::extensions::notification::SessionUpdate::RewindMarker {
                    target_prompt_index: 1,
                    created_at: "2026-01-01T00:00:00Z".to_string(),
                },
                meta: None,
            },
        ));
        for update in [
            user("keep", 0),
            agent("a0"),
            user("drop", 1),
            host("/compact-before"),
            marker,
            host("/compact"),
        ] {
            adapter.append_update(&source, &update).await.unwrap();
        }

        let response = fork_session_in(
            ForkSessionRequest {
                source_session_id: source.id.to_string(),
                source_cwd: source.cwd.clone(),
                new_cwd: source.cwd.clone(),
                new_session_id: Some("forked-compact".to_string()),
                ..Default::default()
            },
            "agent",
            None,
            root.path(),
        )
        .await
        .unwrap();
        assert_eq!(response.new_session_id, "forked-compact");

        let target = Info {
            id: acp::SessionId::new(response.new_session_id),
            cwd: source.cwd.clone(),
        };
        let loaded = adapter.load_session(&target).await.unwrap();
        let copied = loaded.updates.iter().find(|update| {
            let SessionUpdate::Acp(notification) = update else {
                return false;
            };
            let acp::SessionUpdate::UserMessageChunk(chunk) = &notification.update else {
                return false;
            };
            let acp::ContentBlock::Text(text) = &chunk.content else {
                return false;
            };
            text.text == "/compact" && is_host_turn_chunk(chunk)
        });
        let Some(SessionUpdate::Acp(notification)) = copied else {
            panic!("fork must keep the typed /compact host-turn echo");
        };
        assert_eq!(notification.session_id.to_string(), "forked-compact");

        let path = adapter
            .updates_file_path(&target)
            .expect("fork writes updates.jsonl");
        let contents = std::fs::read_to_string(path).unwrap();
        assert!(
            contents.contains("/compact-before"),
            "a full copy keeps the rewound branch on disk"
        );
        let replay = prepare_replay_lines(&contents, None);
        assert!(
            replay
                .lines
                .iter()
                .any(|line| line.contains("/compact\"") && line.contains("hostTurn")),
            "reload of the fork must keep the compact typed after rewind"
        );
        assert!(
            replay
                .lines
                .iter()
                .all(|line| !line.contains("/compact-before")),
            "a compact inside the rewound branch stays rewound"
        );
    }

    /// `x.ai/session/import` stores the transcript in `updates.jsonl` and drops `chat_history.jsonl`.
    /// A full fork of that session still keeps a host-turn `/compact`.
    #[tokio::test]
    async fn fork_of_an_imported_chat_keeps_a_typed_compact() {
        use crate::session::persistence::default_model_id;
        use crate::session::storage::{
            SessionUpdate, StorageAdapter, is_host_turn_chunk, prepare_replay_lines,
        };

        let root = tempfile::TempDir::new().unwrap();
        let adapter = JsonlStorageAdapter::with_root(root.path().to_path_buf());
        let source_id = "11111111-1111-4111-8111-111111111106";
        let source = Info {
            id: acp::SessionId::new(source_id),
            cwd: "/imported".to_string(),
        };
        adapter
            .init_session(&source, default_model_id())
            .await
            .unwrap();

        let host = SessionUpdate::Acp(Box::new(acp::SessionNotification::new(
            source.id.clone(),
            acp::SessionUpdate::UserMessageChunk(
                acp::ContentChunk::new(acp::ContentBlock::Text(acp::TextContent::new(
                    "/compact".to_string(),
                )))
                .meta(serde_json::json!({ "hostTurn": true }).as_object().cloned()),
            ),
        )));
        adapter.append_update(&source, &host).await.unwrap();

        let updates_path = adapter
            .updates_file_path(&source)
            .expect("the imported transcript is updates.jsonl");
        let session_dir = updates_path
            .parent()
            .expect("updates live in the session dir");
        let chat_path = session_dir.join(crate::session::storage::CHAT_HISTORY_FILE);
        // Import deletes the chat cache. The typed compact lives only in the transcript.
        let _ = std::fs::remove_file(&chat_path);
        assert!(
            !chat_path.exists(),
            "an imported chat has no chat_history.jsonl"
        );

        let forked_id = "22222222-2222-4222-8222-222222222106";
        let response = fork_session_in(
            ForkSessionRequest {
                source_session_id: source.id.to_string(),
                source_cwd: source.cwd.clone(),
                new_cwd: source.cwd.clone(),
                new_session_id: Some(forked_id.to_string()),
                ..Default::default()
            },
            "agent",
            None,
            root.path(),
        )
        .await
        .unwrap();
        assert_eq!(response.new_session_id, forked_id);
        assert_eq!(
            response.chat_messages_copied, 0,
            "the dropped chat cache copies as empty"
        );
        assert!(
            response.updates_copied >= 1,
            "the transcript copy includes the typed compact, got {}",
            response.updates_copied
        );

        let target = Info {
            id: acp::SessionId::new(response.new_session_id),
            cwd: source.cwd.clone(),
        };
        let loaded = adapter.load_session(&target).await.unwrap();
        let copied = loaded.updates.iter().find(|update| {
            let SessionUpdate::Acp(notification) = update else {
                return false;
            };
            let acp::SessionUpdate::UserMessageChunk(chunk) = &notification.update else {
                return false;
            };
            let acp::ContentBlock::Text(text) = &chunk.content else {
                return false;
            };
            text.text == "/compact" && is_host_turn_chunk(chunk)
        });
        let Some(SessionUpdate::Acp(notification)) = copied else {
            panic!("fork of an imported chat must keep the typed /compact host-turn echo");
        };
        assert_eq!(notification.session_id.to_string(), forked_id);

        let path = adapter
            .updates_file_path(&target)
            .expect("fork writes updates.jsonl");
        let contents = std::fs::read_to_string(path).unwrap();
        let replay = prepare_replay_lines(&contents, None);
        assert!(
            replay
                .lines
                .iter()
                .any(|line| line.contains("/compact\"") && line.contains("hostTurn")),
            "reload of the fork must keep the compact typed on the imported chat"
        );
    }

    #[tokio::test]
    async fn worktree_fork_keeps_the_title_captured_before_the_source_is_renamed() {
        use crate::session::persistence::default_model_id;
        use crate::session::storage::StorageAdapter;
        use crate::sampling::ConversationItem;

        let root = tempfile::TempDir::new().unwrap();
        let adapter = JsonlStorageAdapter::with_root(root.path().to_path_buf());
        let source_cwd = "/repo/checkout".to_string();
        let worktree = "/tmp/grok-worktrees/repo/fork-title".to_string();
        let source = Info {
            id: acp::SessionId::new("source-title-pin"),
            cwd: source_cwd.clone(),
        };
        adapter
            .init_session(&source, default_model_id())
            .await
            .unwrap();
        adapter
            .append_chat_message(&source, &ConversationItem::user("keep this title".to_string()))
            .await
            .unwrap();
        let mut summary = adapter.load_session(&source).await.unwrap().summary;
        summary.generated_title = Some("Original title".to_string());
        summary.session_summary = "Original title".to_string();
        summary.title_is_manual = true;
        adapter.write_summary_sync(&source, &summary).unwrap();

        let pinned = crate::session::worktree::source_title_before_worktree_create(
            root.path(),
            &source.id.to_string(),
            &source_cwd,
        )
        .expect("the source title is readable before the worktree is created");
        assert_eq!(pinned.generated_title.as_deref(), Some("Original title"));

        summary.generated_title = Some("Renamed during creation".to_string());
        summary.session_summary = "Renamed during creation".to_string();
        adapter.write_summary_sync(&source, &summary).unwrap();

        let response = fork_session_in(
            ForkSessionRequest {
                source_session_id: source.id.to_string(),
                source_cwd: source_cwd.clone(),
                new_cwd: worktree.clone(),
                new_session_id: Some("forked-title".to_string()),
                session_kind: Some("worktree".to_string()),
                source_workspace_dir: Some(source_cwd),
                pinned_title: Some(pinned),
                ..Default::default()
            },
            "agent",
            None,
            root.path(),
        )
        .await
        .unwrap();

        let child = adapter
            .load_session(&Info {
                id: acp::SessionId::new(response.new_session_id),
                cwd: worktree,
            })
            .await
            .unwrap()
            .summary;
        assert_eq!(child.display_title(), "Original title");
        assert_eq!(child.generated_title.as_deref(), Some("Original title"));
        assert!(child.title_is_manual);
        let source_after = adapter.load_session(&source).await.unwrap().summary;
        assert_eq!(source_after.display_title(), "Renamed during creation");
    }

    fn find_named(dir: &std::path::Path, name: &str) -> Option<std::path::PathBuf> {
        let mut pending = vec![dir.to_path_buf()];
        while let Some(dir) = pending.pop() {
            let Ok(entries) = std::fs::read_dir(&dir) else {
                continue;
            };
            for entry in entries.flatten() {
                let path = entry.path();
                if entry.file_name() == name && path.is_file() {
                    return Some(path);
                }
                if path.is_dir() {
                    pending.push(path);
                }
            }
        }
        None
    }

    #[tokio::test]
    async fn fork_request_kind_materializes_on_child() {
        use crate::session::persistence::default_model_id;
        use crate::session::storage::StorageAdapter;
        use tempfile::TempDir;

        let tmp = TempDir::new().unwrap();
        let adapter = JsonlStorageAdapter::with_root(tmp.path().to_path_buf());
        let source = Info {
            id: acp::SessionId::new("parent-kind"),
            cwd: "/src".to_string(),
        };
        adapter
            .init_session(&source, default_model_id())
            .await
            .unwrap();

        for (wire, expected) in [
            (Some("headless"), "headless"),
            (Some("fork"), "fork"),
            (None, "fork"),
        ] {
            let mut body = serde_json::json!({
                "sourceSessionId": source.id.to_string(),
                "sourceCwd": source.cwd,
                "newCwd": "/dst",
                "newSessionId": format!("child-{expected}-{}", wire.unwrap_or("omit")),
            });
            if let Some(kind) = wire
                && let Some(obj) = body.as_object_mut()
            {
                obj.insert("sessionKind".into(), serde_json::Value::String(kind.into()));
            }
            let request: ForkSessionRequest = serde_json::from_value(body).unwrap();
            let target = Info {
                id: acp::SessionId::new(request.new_session_id.clone().unwrap()),
                cwd: request.new_cwd.clone(),
            };
            adapter
                .copy_session_data(
                    &source,
                    &target,
                    CopySessionOptions {
                        parent_session_id: Some(request.source_session_id),
                        session_kind: request.session_kind,
                        ..Default::default()
                    },
                )
                .await
                .unwrap();
            let loaded = adapter.load_session(&target).await.unwrap();
            assert_eq!(
                loaded.summary.session_kind.as_deref(),
                Some(expected),
                "wire sessionKind={wire:?}"
            );
        }
    }

    #[tokio::test]
    async fn fork_checks_out_the_source_saved_commit() {
        if std::env::var("BAZEL_TEST").is_ok() {
            return;
        }
        let repo = tempfile::TempDir::new().unwrap();
        let dir = repo.path();
        let git = |args: &[&str]| {
            let out = std::process::Command::new("git")
                .arg("-C")
                .arg(dir)
                .args(args)
                .output()
                .expect("git");
            assert!(
                out.status.success(),
                "{args:?} {}",
                String::from_utf8_lossy(&out.stderr)
            );
            String::from_utf8_lossy(&out.stdout).trim().to_string()
        };
        git(&["init", "-q", "-b", "main"]);
        git(&["config", "user.email", "t@t.com"]);
        git(&["config", "user.name", "t"]);
        git(&["config", "commit.gpgsign", "false"]);
        std::fs::write(dir.join("README.md"), "one\n").unwrap();
        git(&["add", "."]);
        git(&["commit", "-q", "-m", "one"]);
        let saved = git(&["rev-parse", "HEAD"]);
        std::fs::write(dir.join("README.md"), "two\n").unwrap();
        git(&["add", "."]);
        git(&["commit", "-q", "-m", "two"]);
        let tip = git(&["rev-parse", "HEAD"]);
        assert_ne!(saved, tip);

        let root = tempfile::TempDir::new().unwrap();
        let adapter = JsonlStorageAdapter::with_root(root.path().to_path_buf());
        let cwd = dir.to_string_lossy().to_string();
        let source = Info {
            id: acp::SessionId::new("source-saved-commit"),
            cwd: cwd.clone(),
        };
        adapter
            .init_session(&source, crate::session::persistence::default_model_id())
            .await
            .unwrap();
        adapter
            .update_git_head(&source, Some(saved.clone()), Some("main".into()))
            .await
            .unwrap();

        let response = fork_session_in(
            ForkSessionRequest {
                source_session_id: source.id.to_string(),
                source_cwd: cwd.clone(),
                new_cwd: cwd,
                new_session_id: Some("forked-saved-commit".to_string()),
                ..Default::default()
            },
            "agent",
            None,
            root.path(),
        )
        .await
        .unwrap();
        assert_eq!(response.new_session_id, "forked-saved-commit");
        assert_eq!(
            git(&["rev-parse", "HEAD"]),
            saved,
            "fork must check out the saved commit, not the branch tip {tip}"
        );
    }
}
