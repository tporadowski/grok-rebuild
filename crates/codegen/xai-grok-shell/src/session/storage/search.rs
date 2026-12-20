//! Binds the `xai-grok-session-search` index to this crate's JSONL session store.
//! A process that keeps no index holds no manager, so these entry points take the handle rather than reach for a global.

use std::io;
use std::path::Path;
use std::sync::{Arc, OnceLock};

use agent_client_protocol as acp;

use super::StorageAdapter;
use super::jsonl::JsonlStorageAdapter;
use crate::session::info::Info;
use crate::session::persistence::Summary;
use xai_grok_session_search::{IndexableSession, SessionSource};

pub use xai_grok_session_search::{
    SearchIndexManager, SearchIndexStatus, SessionSearchRequest, SessionSearchResponse,
};

/// Private on purpose: [`start_if_enabled`] is the only way to a manager, so the feature cannot be bypassed.
/// One live manager per grok home, at most.
fn start_search_index() -> SearchIndexManager {
    SearchIndexManager::start(
        |root| -> Box<dyn SessionSource> {
            Box::new(JsonlSessionSource(JsonlStorageAdapter::with_root(root)))
        },
        super::search_content::collect_all_indexable_content_single_pass,
    )
}

/// The index this process keeps, or the sentence naming what turned it off.
pub enum SearchIndex {
    Started(SearchIndexManager),
    Off { reason: String },
}

impl SearchIndex {
    pub fn index(&self) -> Option<&SearchIndexManager> {
        match self {
            Self::Started(index) => Some(index),
            Self::Off { .. } => None,
        }
    }

    pub fn started(self) -> Option<SearchIndexManager> {
        match self {
            Self::Started(index) => Some(index),
            Self::Off { .. } => None,
        }
    }

    pub fn off_reason(&self) -> Option<&str> {
        match self {
            Self::Started(_) => None,
            Self::Off { reason } => Some(reason),
        }
    }
}

/// The process's one index decision, shared rather than copied.
/// Sharing means a session created while the remote settings are in flight reads the answer that lands later.
/// `OnceLock` not `OnceCell`: the persistence actor's clone is `Send`.
#[derive(Clone, Default)]
pub struct SharedSearchIndex(Arc<OnceLock<Option<Arc<SearchIndexManager>>>>);

/// Three states, because collapsing the first two is a bug a reader cannot see: an empty answer from `Pending` is not final, and one from `Off` is.
#[derive(Clone, Copy)]
pub enum IndexDecision<'a> {
    Pending,
    Off,
    On(&'a SearchIndexManager),
}

impl std::fmt::Debug for IndexDecision<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Pending => f.write_str("Pending"),
            Self::Off => f.write_str("Off"),
            Self::On(_) => f.debug_tuple("On").finish_non_exhaustive(),
        }
    }
}

impl<'a> IndexDecision<'a> {
    /// The manager to write through.
    /// Treats `Pending` and `Off` alike on purpose: it skips, and the bootstrap after the decision backfills what was missed.
    /// A read must not, which is why this is not `decision`.
    pub fn writer(self) -> Option<&'a SearchIndexManager> {
        match self {
            Self::On(index) => Some(index),
            Self::Pending | Self::Off => None,
        }
    }

    /// For a caller with no pending window, as a CLI has.
    /// Takes the resolution, not its contents, which would let a pending `writer()` read back as `Off`.
    pub fn settled(index: &'a SearchIndex) -> Self {
        match index {
            SearchIndex::Started(index) => Self::On(index),
            SearchIndex::Off { .. } => Self::Off,
        }
    }
}

impl SharedSearchIndex {
    /// Call at use time, never store: the snapshot is what this type avoids.
    pub fn decision(&self) -> IndexDecision<'_> {
        match self.0.get() {
            None => IndexDecision::Pending,
            Some(None) => IndexDecision::Off,
            Some(Some(index)) => IndexDecision::On(index),
        }
    }

    pub(crate) fn decide(&self, index: impl FnOnce() -> Option<Arc<SearchIndexManager>>) {
        self.0.get_or_init(index);
    }

    /// For a session that must never reach an index, whatever the process decides.
    pub(crate) fn never_indexed() -> Self {
        let cell = OnceLock::new();
        let _ = cell.set(None);
        Self(Arc::new(cell))
    }
}

pub fn start_if_enabled(cfg: &crate::agent::config::Config) -> SearchIndex {
    if let Some(reason) = cfg.feature_off_reason(crate::agent::config::Feature::SessionSearch) {
        tracing::info!(
            reason = %reason,
            "session search index turned off for this process"
        );
        return SearchIndex::Off { reason };
    }
    SearchIndex::Started(start_search_index())
}

/// Projects the JSONL store's `Summary` down to the handful of fields the index reads, so the index never sees the full session record.
struct JsonlSessionSource(JsonlStorageAdapter);

impl JsonlSessionSource {
    fn to_indexable(&self, summary: &Summary) -> IndexableSession {
        IndexableSession {
            session_id: summary.info.id.to_string(),
            cwd: summary.info.cwd.clone(),
            updated_at_unix: summary.updated_at.timestamp(),
            title: summary.display_title().to_owned(),
            updates_path: self.0.updates_file_path(&summary.info),
        }
    }
}

#[async_trait::async_trait]
impl SessionSource for JsonlSessionSource {
    async fn list_sessions(&self) -> io::Result<Vec<IndexableSession>> {
        let summaries = self.0.list_sessions(None).await?;
        Ok(summaries.iter().map(|s| self.to_indexable(s)).collect())
    }

    async fn load_session(
        &self,
        session_id: &str,
        cwd: &str,
    ) -> io::Result<Option<IndexableSession>> {
        let info = Info {
            id: acp::SessionId::new(session_id.to_string()),
            cwd: cwd.to_string(),
        };
        match self.0.load_summary(&info).await {
            Ok(summary) => Ok(Some(self.to_indexable(&summary))),
            // A missing session is a delete, not a failure: the index drops its row
            // Every other error leaves the row alone
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(e),
        }
    }
}

pub fn notify_session_updated(index: Option<&SearchIndexManager>, session_id: &str, cwd: &str) {
    let Some(index) = index else {
        return;
    };
    let root = crate::util::grok_home::grok_home();
    index.enqueue(root, session_id.to_string(), cwd.to_string());
}

/// Remove one session from an index built earlier, whether or not this process still indexes.
pub(crate) async fn evict_session(root_dir: &Path, session_id: &str) {
    xai_grok_session_search::evict_session(root_dir, session_id).await;
}

pub async fn execute_search(
    decision: IndexDecision<'_>,
    root_dir: &Path,
    req: &SessionSearchRequest,
) -> io::Result<SessionSearchResponse> {
    let index = match decision {
        IndexDecision::Pending => return Ok(SessionSearchResponse::still_settling()),
        IndexDecision::Off => None,
        IndexDecision::On(index) => Some(index),
    };
    xai_grok_session_search::execute_search(index, root_dir, req).await
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;
    use crate::session::storage::search_content::test_summary;

    fn indexable_of(summary: &Summary) -> IndexableSession {
        JsonlSessionSource(JsonlStorageAdapter::with_root(PathBuf::from(
            "/nonexistent",
        )))
        .to_indexable(summary)
    }

    /// The index stores one title; the store decides which one, and a generated title outranks the session summary.
    #[test]
    fn indexable_prefers_generated_title() {
        let mut summary = test_summary("s1", "/workspace", "session summary");
        summary.generated_title = Some("Generated Title".to_string());
        assert_eq!(indexable_of(&summary).title, "Generated Title");

        summary.generated_title = Some(String::new());
        assert_eq!(indexable_of(&summary).title, "session summary");
    }

    #[test]
    fn indexable_carries_identity_and_recency() {
        let summary = test_summary("s1", "/workspace", "a title");
        let session = indexable_of(&summary);
        assert_eq!(session.session_id, "s1");
        assert_eq!(session.cwd, "/workspace");
        assert_eq!(session.updated_at_unix, summary.updated_at.timestamp());
    }

    /// A fork copied onto disk is not told to the live index. A later process
    /// rebuilds from the store, and content search has to return that fork.
    #[tokio::test]
    async fn restart_search_finds_an_unused_fork() {
        let _search_on = xai_grok_test_support::EnvGuard::unset("GROK_SESSION_SEARCH");
        let root = tempfile::TempDir::new().unwrap();
        let cwd = "/repo/unused-fork-search";
        let needle = "zzforkneedleunused";
        let parent_id = "parent-unused-fork";
        let child_id = "child-unused-fork";

        let storage = JsonlStorageAdapter::with_root(root.path().to_path_buf());
        let parent = Info {
            id: acp::SessionId::new(parent_id),
            cwd: cwd.to_string(),
        };
        storage
            .init_session(&parent, acp::ModelId::new("test-model"))
            .await
            .unwrap();
        storage
            .update_session_title(&parent, "Parent title words".to_string())
            .await
            .unwrap();
        let notification = acp::SessionNotification::new(
            parent.id.clone(),
            acp::SessionUpdate::UserMessageChunk(acp::ContentChunk::new(acp::ContentBlock::Text(
                acp::TextContent::new(needle.to_string()),
            ))),
        );
        storage
            .append_update(
                &parent,
                &super::super::SessionUpdate::Acp(Box::new(notification)),
            )
            .await
            .unwrap();

        let first = start_if_enabled(&crate::agent::config::Config::default());
        let indexed = search_ids(&first, root.path(), needle, cwd).await;
        assert!(
            indexed.iter().any(|id| id == parent_id),
            "precondition: the parent transcript is indexed, got {indexed:?}"
        );
        drop(first);

        let forked = crate::session::fork::fork_session_in(
            crate::session::ForkSessionRequest {
                source_session_id: parent_id.to_string(),
                source_cwd: cwd.to_string(),
                new_cwd: cwd.to_string(),
                new_session_id: Some(child_id.to_string()),
                ..Default::default()
            },
            "test-agent",
            None,
            root.path(),
        )
        .await
        .unwrap();
        assert_eq!(forked.updates_copied, 1);
        let child = Info {
            id: acp::SessionId::new(child_id),
            cwd: cwd.to_string(),
        };
        let summary = storage.load_summary(&child).await.unwrap();
        assert_eq!(summary.session_kind.as_deref(), Some("fork"));
        assert_eq!(summary.parent_session_id.as_deref(), Some(parent_id));
        assert!(summary.forked_at.is_some());
        assert!(!summary.is_unused_optimistic_husk());

        let restarted = start_if_enabled(&crate::agent::config::Config::default());
        let found = search_rows(&restarted, root.path(), needle, cwd).await;
        let child_row = found.iter().find(|row| row.session_id == child_id);
        let Some(child_row) = child_row else {
            panic!("content search after restart missed the unused fork, got {found:?}");
        };
        assert!(
            child_row
                .matched_fields
                .iter()
                .any(|field| field == "content"),
            "the fork must match on the copied transcript, got {found:?}"
        );
    }

    async fn search_ids(
        index: &SearchIndex,
        root: &std::path::Path,
        query: &str,
        cwd: &str,
    ) -> Vec<String> {
        search_rows(index, root, query, cwd)
            .await
            .into_iter()
            .map(|row| row.session_id)
            .collect()
    }

    async fn search_rows(
        index: &SearchIndex,
        root: &std::path::Path,
        query: &str,
        cwd: &str,
    ) -> Vec<super::super::search_fts::SessionSearchRow> {
        let req = SessionSearchRequest {
            query: query.to_string(),
            cwd: Some(cwd.to_string()),
            limit: 20,
            offset: 0,
            include_content: true,
        };
        let mut last = Vec::new();
        for _ in 0..20 {
            let resp = execute_search(IndexDecision::settled(index), root, &req)
                .await
                .unwrap();
            let bootstrapping = resp.bootstrapping;
            last = resp.results;
            if !bootstrapping {
                return last;
            }
            tokio::time::sleep(std::time::Duration::from_millis(100)).await;
        }
        last
    }
}
