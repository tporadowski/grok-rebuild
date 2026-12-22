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

/// Index a title change now.
/// Content edits stay on [`notify_session_updated`], which waits out the search debounce.
pub fn notify_session_title_changed(
    index: Option<&SearchIndexManager>,
    session_id: &str,
    cwd: &str,
) {
    let Some(index) = index else {
        return;
    };
    let root = crate::util::grok_home::grok_home();
    index.enqueue_now(root, session_id.to_string(), cwd.to_string());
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

    /// Missing, blank, and null timestamps stay off disk. A corrupt timestamp still fails.
    #[test]
    fn missing_blank_and_null_dates_stay_absent() {
        let summary = test_summary("s1", "/workspace", "title");
        let bytes = serde_json::to_vec(&summary).unwrap();
        let parsed = crate::session::persistence::parse_stored_summary(&bytes).unwrap();
        assert_eq!(parsed.created_at, summary.created_at);
        assert_eq!(parsed.updated_at, summary.updated_at);

        let mut value = serde_json::to_value(&summary).unwrap();
        let object = value.as_object_mut().unwrap();
        object.remove("created_at");
        object.remove("updated_at");
        let dateless =
            crate::session::persistence::parse_stored_summary(&serde_json::to_vec(&value).unwrap())
                .unwrap();
        let epoch = chrono::DateTime::<chrono::Utc>::UNIX_EPOCH;
        assert_eq!(dateless.created_at, epoch);
        assert_eq!(dateless.updated_at, epoch);
        let rewritten = serde_json::to_value(&dateless).unwrap();
        assert!(rewritten.get("created_at").is_none());
        assert!(rewritten.get("updated_at").is_none());

        for blank in [
            serde_json::Value::Null,
            serde_json::json!(""),
            serde_json::json!("  "),
        ] {
            let mut with_blank = serde_json::to_value(&summary).unwrap();
            with_blank["updated_at"] = blank;
            let parsed = crate::session::persistence::parse_stored_summary(
                &serde_json::to_vec(&with_blank).unwrap(),
            )
            .unwrap();
            assert_eq!(parsed.created_at, summary.created_at);
            assert_eq!(parsed.updated_at, epoch);
            assert!(
                serde_json::to_value(&parsed)
                    .unwrap()
                    .get("updated_at")
                    .is_none()
            );
        }

        let mut corrupt = serde_json::to_value(&summary).unwrap();
        corrupt["updated_at"] = serde_json::json!("not-a-date");
        assert!(
            crate::session::persistence::parse_stored_summary(
                &serde_json::to_vec(&corrupt).unwrap()
            )
            .is_err()
        );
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

    /// An imported `summary.json` can omit `updated_at`. Opening that session
    /// must not invent a timestamp, and content search must still return it.
    /// The index is built only after the date is removed: an unchanged transcript
    /// keeps a timestamp already stored.
    #[tokio::test]
    async fn search_still_finds_a_session_opened_without_a_date() {
        let _search_on = xai_grok_test_support::EnvGuard::unset("GROK_SESSION_SEARCH");
        let root = tempfile::TempDir::new().unwrap();
        let cwd = "/repo/imported-without-a-date";
        let needle = "zzimportednodateneedle";
        let session_id = "imported-without-a-date";

        let storage = JsonlStorageAdapter::with_root(root.path().to_path_buf());
        let info = Info {
            id: acp::SessionId::new(session_id),
            cwd: cwd.to_string(),
        };
        storage
            .init_session(&info, acp::ModelId::new("test-model"))
            .await
            .unwrap();
        storage
            .update_session_title(&info, "Imported title words".to_string())
            .await
            .unwrap();
        let notification = acp::SessionNotification::new(
            info.id.clone(),
            acp::SessionUpdate::UserMessageChunk(acp::ContentChunk::new(acp::ContentBlock::Text(
                acp::TextContent::new(needle.to_string()),
            ))),
        );
        storage
            .append_update(
                &info,
                &super::super::SessionUpdate::Acp(Box::new(notification)),
            )
            .await
            .unwrap();

        let dated = storage.load_summary(&info).await.unwrap();
        let created_at = dated.created_at;
        assert_ne!(
            dated.updated_at,
            chrono::DateTime::<chrono::Utc>::UNIX_EPOCH
        );

        let summary_path = storage
            .updates_file_path(&info)
            .expect("updates path")
            .parent()
            .expect("session dir")
            .join(super::super::SUMMARY_FILE);
        let mut summary_json: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&summary_path).unwrap()).unwrap();
        let removed = summary_json
            .as_object_mut()
            .expect("summary object")
            .remove("updated_at");
        assert!(
            removed.is_some(),
            "the stored summary had no updated_at to remove"
        );
        std::fs::write(
            &summary_path,
            serde_json::to_vec_pretty(&summary_json).unwrap(),
        )
        .unwrap();

        let opened = storage.load_summary(&info).await.unwrap();
        assert_eq!(opened.created_at, created_at);
        assert_eq!(
            opened.updated_at,
            chrono::DateTime::<chrono::Utc>::UNIX_EPOCH
        );
        let on_disk = std::fs::read_to_string(&summary_path).unwrap();
        assert!(
            !on_disk.contains("\"updated_at\""),
            "opening must not write a date back, got {on_disk}"
        );

        let restarted = start_if_enabled(&crate::agent::config::Config::default());
        let found = search_rows(&restarted, root.path(), needle, cwd).await;
        let row = found.iter().find(|row| row.session_id == session_id);
        let Some(row) = row else {
            panic!("content search after open missed the dateless import, got {found:?}");
        };
        assert_eq!(row.updated_at_unix, 0, "a missing date must not become now");
        assert!(
            row.matched_fields.iter().any(|field| field == "content"),
            "the import must match on its transcript, got {found:?}"
        );

        let kinds = crate::session::persistence::SessionKindIndex::load_in_root(
            &root.path().join("sessions"),
        )
        .unwrap();
        let kind = kinds.kind(session_id);
        assert_eq!(
            kind,
            crate::session::visibility::ClassifiedSessionKind::Interactive
        );
        assert!(crate::session::visibility::policy_admits(
            crate::session::visibility::HeadlessPolicy::Exclude,
            kind,
        ));

        let index = restarted.index().expect("session search is on");
        index.enqueue(
            root.path().to_path_buf(),
            session_id.to_string(),
            cwd.to_string(),
        );
        let mut saw = false;
        for _ in 0..15 {
            tokio::time::sleep(std::time::Duration::from_millis(200)).await;
            let after_open = search_rows(&restarted, root.path(), needle, cwd).await;
            match after_open.iter().find(|row| row.session_id == session_id) {
                Some(row) => {
                    assert_eq!(row.updated_at_unix, 0, "upsert must not invent a date");
                    saw = true;
                }
                None if saw => panic!("upsert dropped the dateless session, got {after_open:?}"),
                None => {}
            }
        }
        assert!(saw, "search missed the session after the open upsert");
        let still_on_disk = std::fs::read_to_string(&summary_path).unwrap();
        assert!(
            !still_on_disk.contains("\"updated_at\""),
            "indexing must not write a date back, got {still_on_disk}"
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
