//! Merged session listing: combines local and remote session data.
//!
//! Used by both the ACP `x.ai/session/list` handler and the `grok sessions` CLI command.
//! Deduplicates by session ID (remote wins) and filters local results by query.
//! Sorts newest-first by the picker key (`last_active_at` falling back to `updated_at`).
//! An unopened `--fork-session` copy sorts at its source's recency, immediately after that source.

use std::cmp::Reverse;
use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::time::Duration;

use serde::Serialize;

use crate::agent::session_registry_client::{SessionRecord, SessionRegistryClient};
use crate::session::persistence::{Summary, list_summaries, list_summaries_for_cwds};
use xai_grok_workspace::session::git::normalize_repo_url;

pub const REMOTE_TIMEOUT: Duration = Duration::from_secs(5);

/// Over-fetch factor: extra headroom for the cross-lane merge before truncation.
pub(crate) fn over_fetch(limit: usize) -> usize {
    (limit * 3).max(100)
}

#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MergedSession {
    pub session_id: String,
    pub summary: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_prompt: Option<String>,
    pub updated_at: String,
    pub created_at: String,
    pub cwd: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hostname: Option<String>,
    /// Where this entry came from: "local", "remote", or "both".
    pub source: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model_id: Option<String>,
    #[serde(default)]
    pub num_messages: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_active_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub branch: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub repo_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub worktree_label: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub git_root_dir: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub git_remotes: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_workspace_dir: Option<String>,
    /// Per-turn dashboard summary from `summary.json` (local sessions only).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_turn_summary: Option<String>,
    /// Latest session recap from `summary.json` (local sessions only).
    /// Distinct from `last_turn_summary`; shown on `/resume` / `/session-info`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_recap: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub session_kind: Option<String>,
    /// Session this row was `/fork`ed from. The dashboard keeps that source after a restart.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent_session_id: Option<String>,
    /// When this row was copied. Absent on rows that are not a fork copy.
    /// The session list uses it to place an unopened copy after its source. It is not a displayed column.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub forked_at: Option<String>,
}

impl MergedSession {
    /// Kind `fork`, with `forked_at` set, and no turn in the copy yet.
    /// An unparseable `last_active_at` counts as absent. Worktree forks stay kind `worktree`.
    pub(crate) fn is_unopened_fork_copy(&self) -> bool {
        let Some(forked_at) = self
            .forked_at
            .as_deref()
            .and_then(|stamp| chrono::DateTime::parse_from_rfc3339(stamp).ok())
        else {
            return false;
        };
        if self.session_kind.as_deref() != Some("fork") {
            return false;
        }
        if self
            .parent_session_id
            .as_deref()
            .is_none_or(|id| id.is_empty())
        {
            return false;
        }
        match self
            .last_active_at
            .as_deref()
            .and_then(|stamp| chrono::DateTime::parse_from_rfc3339(stamp).ok())
        {
            Some(active) => active < forked_at,
            None => true,
        }
    }
}

/// Same words as a live untitled dashboard row (`New session #` plus the first 8 id characters).
pub(crate) fn fork_source_label(session_id: &str) -> String {
    let short: String = session_id.chars().take(8).collect();
    format!("New session #{short}")
}

use crate::session::visibility::HeadlessPolicy;

/// Inputs to [`merge`].
/// The registry page is cwd-independent, so a widen reuses it without a second RPC.
pub(crate) struct SessionLanes {
    pub local: Vec<Summary>,
    pub remote: Vec<SessionRecord>,
    pub repo_urls: Vec<String>,
    /// The visibility policy dropped a local row proven relevant to this cwd/repo, so an empty page must not widen past it.
    pub rows_dropped_by_policy: bool,
}

/// Which directories a cwd-scoped listing draws from.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum CwdScope {
    /// The requested directory only.
    Only,
    /// Sibling worktrees of the same repo, plus remote sessions sharing its git remote.
    #[default]
    WithSiblings,
    /// `WithSiblings`, widening past the cwd when it holds no messaged session.
    RelaxIfEmpty,
    /// Every local folder. The request cwd still sorts its own sessions and checkouts first.
    AllFolders,
}

/// Spellings a session may be stored under, since clients supply their own path: as given and canonicalized, each without a trailing separator.
pub(crate) fn cwd_match_keys(cwd: &str) -> Vec<String> {
    let trimmed = cwd.trim_end_matches('/');
    let mut keys = vec![trimmed.to_owned()];
    if let Ok(real) = dunce::canonicalize(trimmed) {
        let real = real.to_string_lossy().trim_end_matches('/').to_owned();
        if keys.first().is_none_or(|k| k != &real) {
            keys.push(real);
        }
    }
    keys
}

pub(crate) fn retain_matching_cwd(remote: &mut Vec<SessionRecord>, keys: &[String]) {
    remote.retain(|r| keys.iter().any(|k| r.cwd.trim_end_matches('/') == k));
}

/// Fetch sessions from both local storage and the remote registry, merge, dedup, and return a sorted list.
pub async fn fetch_merged(
    client: Option<&SessionRegistryClient>,
    cwd: Option<&str>,
    scope: CwdScope,
    query: Option<&str>,
    limit: usize,
    headless: HeadlessPolicy,
) -> Vec<MergedSession> {
    let SessionLanes {
        local,
        remote,
        repo_urls,
        ..
    } = fetch_lanes(client, cwd, scope, query, limit, headless).await;
    merge_with_preference(remote, local, query, &repo_urls, limit, cwd)
}

/// Retain summaries matching `repo_urls`; empty `repo_urls` leaves them unfiltered.
pub(crate) fn filter_summaries_by_repo(
    summaries: Vec<Summary>,
    repo_urls: &[String],
) -> Vec<Summary> {
    if repo_urls.is_empty() {
        return summaries;
    }
    summaries
        .into_iter()
        .filter(|s| {
            s.git_remotes
                .iter()
                .any(|u| normalize_repo_url(u).is_some_and(|n| repo_urls.contains(&n)))
        })
        .collect()
}

/// Fetch the three [`merge`] lanes concurrently for `cwd`.
pub(crate) async fn fetch_lanes(
    client: Option<&SessionRegistryClient>,
    cwd: Option<&str>,
    scope: CwdScope,
    query: Option<&str>,
    limit: usize,
    headless: HeadlessPolicy,
) -> SessionLanes {
    let cwd_owned = cwd.map(String::from);
    // `merge` truncates before any caller-side filter runs.
    let exact_keys = match (scope, cwd_owned.as_deref()) {
        (CwdScope::Only, Some(c)) => cwd_match_keys(c),
        _ => Vec::new(),
    };

    let local_fut = async {
        let resume_scope = match scope {
            CwdScope::Only => crate::session::resume_match::ResumeListScope::Only,
            CwdScope::AllFolders => crate::session::resume_match::ResumeListScope::All,
            CwdScope::WithSiblings | CwdScope::RelaxIfEmpty => {
                crate::session::resume_match::ResumeListScope::Siblings
            }
        };
        if crate::session::resume_match::lists_other_folders(resume_scope, query.is_some()) {
            return match list_summaries(None).await {
                Ok(rows) => rows,
                Err(error) => {
                    tracing::warn!(%error, "resume list failed to read every folder");
                    Vec::new()
                }
            };
        }
        // Aggregate sessions from worktree sibling CWDs when possible
        let cwds = if let Some(ref c) = cwd_owned {
            match scope {
                CwdScope::Only => exact_keys.clone(),
                CwdScope::WithSiblings | CwdScope::RelaxIfEmpty | CwdScope::AllFolders => {
                    crate::session::worktree::candidate_worktree_cwds_for_same_repo(
                        std::path::Path::new(c),
                    )
                    .unwrap_or_else(|_| vec![c.clone()])
                }
            }
        } else {
            vec![]
        };
        let mut all = Vec::new();
        if cwds.is_empty() {
            // No CWD or worktree lookup failed: list all
            if let Ok(v) = list_summaries(cwd_owned.as_deref()).await {
                all.extend(v);
            }
        } else {
            // One index walk covers every sibling cwd. Walking once per worktree re-reads the whole sessions tree.
            match list_summaries_for_cwds(&cwds).await {
                Ok(v) => all.extend(v),
                Err(error) => {
                    tracing::warn!(%error, "resume list failed to read worktree sessions");
                }
            }
        }
        all
    };

    let remote_fut = async {
        let Some(client) = client else {
            return Vec::new();
        };
        // Fetch more than the user-facing limit from the remote source to avoid premature truncation before merging with local results
        let remote_limit = over_fetch(limit) as i64;
        tokio::time::timeout(REMOTE_TIMEOUT, client.search(query, remote_limit))
            .await
            .unwrap_or_else(|_| {
                tracing::warn!("remote session search timed out");
                Ok(Vec::new())
            })
            .unwrap_or_else(|e| {
                tracing::warn!("remote session search failed: {e}");
                Vec::new()
            })
    };

    let repo_urls_fut = async {
        if matches!(scope, CwdScope::Only) {
            return Vec::new();
        }
        cwd.map(|c| {
            xai_grok_workspace::session::git::resolve_normalized_remote_urls(std::path::Path::new(
                c,
            ))
        })
        .unwrap_or_default()
    };

    let (mut local, mut remote, repo_urls) = tokio::join!(local_fut, remote_fut, repo_urls_fut);
    // Every narrowing happens before `merge`, which truncates, and before the caller paginates
    // A row dropped later would leave a hole in a sized page
    if matches!(scope, CwdScope::Only) {
        if exact_keys.is_empty() {
            remote.retain(|r| Path::new(&r.cwd).is_absolute());
        } else {
            retain_matching_cwd(&mut remote, &exact_keys);
        }
        local.retain(|s| Path::new(&s.info.cwd).is_absolute());
    }
    // `grok --resume <uuid>` resolves across every cwd
    // Promote an exact UUID hit from any local directory into the lane before merge filters
    if let Some(id) = query
        .map(str::trim)
        .filter(|q| uuid::Uuid::try_parse(q).is_ok())
        && !local.iter().any(|s| s.info.id.0.as_ref() == id)
    {
        let id = id.to_string();
        if let Ok(Some(summary)) = tokio::task::spawn_blocking(move || {
            crate::session::persistence::find_summary_by_session_id(&id)
        })
        .await
        {
            local.push(summary);
        }
    }
    // This runs after the uuid promotion so a pasted headless id still obeys the page's policy
    let rows_dropped_by_policy =
        crate::session::visibility::retain_session_lanes(&mut local, &mut remote, headless);
    // A `/fork` does not touch the source session. Pull that source in when the cwd lane missed it.
    let sessions_root = crate::util::grok_home::grok_home().join("sessions");
    local.extend(crate::session::persistence::fork_sources_missing_from(
        &sessions_root,
        &local,
    ));
    SessionLanes {
        local,
        remote,
        repo_urls,
        rows_dropped_by_policy,
    }
}

/// Local results are filtered by the final resume rule (exact id, separator-insensitive title, fuzzy words).
/// Remote results are filtered by normalized repo URL when `local_repo_urls` is non-empty.
/// Results are sorted by [`effective_sort_time`] descending and truncated to `limit`.
pub fn merge(
    remote: Vec<SessionRecord>,
    local: Vec<Summary>,
    query: Option<&str>,
    local_repo_urls: &[String],
    limit: usize,
) -> Vec<MergedSession> {
    merge_with_preference(remote, local, query, local_repo_urls, limit, None)
}

/// Same as [`merge`], but sessions in `prefer_cwd` and its checkouts sort ahead of other folders.
pub(crate) fn merge_with_preference(
    remote: Vec<SessionRecord>,
    local: Vec<Summary>,
    query: Option<&str>,
    local_repo_urls: &[String],
    limit: usize,
    prefer_cwd: Option<&str>,
) -> Vec<MergedSession> {
    let mut by_id: HashMap<String, MergedSession> =
        HashMap::with_capacity(remote.len() + local.len());

    for s in local {
        if let Some(q) = query
            && !crate::session::resume_match::query_matches(
                &s.info.id.to_string(),
                &[s.session_summary.as_str(), s.display_title()],
                q,
            )
        {
            continue;
        }
        let id = s.info.id.to_string();
        let display_summary = s.display_title().to_owned();
        let repo_name = s
            .git_root_dir
            .as_deref()
            .and_then(|p| std::path::Path::new(p).file_name())
            .and_then(|n| n.to_str())
            .map(String::from);
        by_id.insert(
            id.clone(),
            MergedSession {
                session_id: id,
                summary: display_summary,
                first_prompt: None,
                updated_at: s.updated_at.to_rfc3339(),
                created_at: s.created_at.to_rfc3339(),
                cwd: s.info.cwd,
                hostname: None,
                source: "local".to_string(),
                model_id: Some(s.current_model_id.to_string()),
                num_messages: s.num_messages,
                last_active_at: s.last_active_at.map(|t| t.to_rfc3339()),
                branch: s.head_branch,
                repo_name,
                worktree_label: s.worktree_label,
                git_root_dir: s.git_root_dir,
                git_remotes: s.git_remotes,
                source_workspace_dir: s.source_workspace_dir,
                last_turn_summary: s.last_turn_summary,
                last_recap: s.last_recap,
                session_kind: s.session_kind,
                parent_session_id: nonempty_parent(s.parent_session_id),
                forked_at: s.forked_at.map(|stamp| stamp.to_rfc3339()),
            },
        );
    }

    for r in remote {
        // Filter remote sessions by normalized repo URL (SSH and HTTPS for the same repo match)
        // CWD is irrelevant for remotes since paths differ across machines
        if !local_repo_urls.is_empty() {
            let matches = r.repo_remote_url.as_deref().is_some_and(|remote_url| {
                normalize_repo_url(remote_url).is_some_and(|n| local_repo_urls.contains(&n))
            });
            if !matches {
                continue;
            }
        }
        // A local row (if any) supplies the workspace-derived fields (branch, repo, worktree, git); `default()` covers the remote-only case
        let (source, local) = match by_id.remove(&r.session_id) {
            Some(ex) => ("both", ex),
            None => ("remote", MergedSession::default()),
        };
        // Prefer whichever last_active_at is more recent (local or remote).
        let merged_last_active = match (local.last_active_at, r.last_active_at.clone()) {
            (Some(l), Some(remote_ts)) => {
                let l_dt = chrono::DateTime::parse_from_rfc3339(&l).ok();
                let r_dt = chrono::DateTime::parse_from_rfc3339(&remote_ts).ok();
                match (l_dt, r_dt) {
                    (Some(ld), Some(rd)) => Some(if ld >= rd { l } else { remote_ts }),
                    (Some(_), None) => Some(l),
                    (None, Some(_)) => Some(remote_ts),
                    (None, None) => None,
                }
            }
            (Some(l), None) => Some(l),
            (None, remote_ts) => remote_ts,
        };
        by_id.insert(
            r.session_id.clone(),
            MergedSession {
                session_id: r.session_id,
                summary: r.summary,
                first_prompt: r.first_prompt,
                updated_at: r.updated_at,
                created_at: r.created_at,
                cwd: r.cwd,
                hostname: r.hostname,
                source: source.to_string(),
                model_id: r.model_id,
                num_messages: local.num_messages.max(r.last_turn_number.max(0) as usize),
                last_active_at: merged_last_active,
                branch: local.branch,
                repo_name: local.repo_name,
                worktree_label: local.worktree_label,
                git_root_dir: local.git_root_dir,
                git_remotes: local.git_remotes,
                source_workspace_dir: local.source_workspace_dir,
                last_turn_summary: local.last_turn_summary,
                last_recap: local.last_recap,
                session_kind: local.session_kind,
                parent_session_id: local.parent_session_id,
                forked_at: local.forked_at,
            },
        );
    }

    let mut merged: Vec<MergedSession> = by_id.into_values().collect();
    // Newest-first. An unopened `--fork-session` copy sorts at its source's recency, immediately after that source.
    // Its displayed time stays its own. Unparseable timestamps sort to the bottom; equal times tie-break on `session_id`.
    let times: HashMap<String, Option<chrono::DateTime<chrono::FixedOffset>>> = merged
        .iter()
        .map(|session| (session.session_id.clone(), effective_sort_time(session)))
        .collect();
    merged.sort_by_cached_key(|s| {
        let (time, after_source) = anchored_recency(s, &times);
        (
            crate::session::resume_match::folder_band(
                &s.cwd,
                s.git_root_dir.as_deref(),
                s.source_workspace_dir.as_deref(),
                s.worktree_label.as_deref(),
                prefer_cwd,
            ),
            Reverse(time),
            after_source,
            s.session_id.clone(),
        )
    });
    // Dedup empty sessions BEFORE truncating so the page has `limit` entries.
    // A `/fork` does not refresh its source, so that source is appended when the page would cut it.
    // An unopened copy that the anchor moved off the page is appended when its source stayed.
    dedup_empty_sessions(&mut merged);
    let mut page = Vec::with_capacity(limit.min(merged.len()));
    let mut rest = Vec::new();
    for session in merged {
        if page.len() < limit {
            page.push(session);
        } else {
            rest.push(session);
        }
    }
    let wanted = referenced_parent_ids(&page);
    if !wanted.is_empty() {
        let mut kept = Vec::new();
        let mut still_rest = Vec::new();
        for session in rest {
            if wanted.contains(&session.session_id) {
                kept.push(session);
            } else {
                still_rest.push(session);
            }
        }
        page.extend(kept);
        rest = still_rest;
    }
    let on_page: HashSet<String> = page
        .iter()
        .map(|session| session.session_id.clone())
        .collect();
    page.extend(rest.into_iter().filter(|session| {
        session.is_unopened_fork_copy()
            && session
                .parent_session_id
                .as_deref()
                .is_some_and(|id| on_page.contains(id))
    }));
    apply_fork_source_labels(&mut page);
    page
}

fn anchored_recency(
    session: &MergedSession,
    times: &HashMap<String, Option<chrono::DateTime<chrono::FixedOffset>>>,
) -> (Option<chrono::DateTime<chrono::FixedOffset>>, u8) {
    if session.is_unopened_fork_copy()
        && let Some(parent_id) = session.parent_session_id.as_deref()
        && let Some(parent_time) = times.get(parent_id)
    {
        return (*parent_time, 1);
    }
    (effective_sort_time(session), 0)
}

fn referenced_parent_ids(sessions: &[MergedSession]) -> HashSet<String> {
    sessions
        .iter()
        .filter_map(|session| {
            session
                .parent_session_id
                .as_deref()
                .filter(|id| !id.is_empty())
                .map(str::to_owned)
        })
        .collect()
}

fn nonempty_parent(id: Option<String>) -> Option<String> {
    id.filter(|id| !id.is_empty())
}

fn apply_fork_source_labels(sessions: &mut [MergedSession]) {
    let wanted = referenced_parent_ids(sessions);
    if wanted.is_empty() {
        return;
    }
    for session in sessions {
        if session.summary.trim().is_empty() && wanted.contains(&session.session_id) {
            session.summary = fork_source_label(&session.session_id);
        }
    }
}

/// Mirrors the key the session picker UI displays (`last_active_at`, falling back to `updated_at`) so the "time ago" column matches the sort order.
/// Like the UI (`session_picker.rs`), an unparseable `last_active_at` counts as absent.
/// `None` means neither timestamp parses; that entry sorts to the bottom.
fn effective_sort_time(s: &MergedSession) -> Option<chrono::DateTime<chrono::FixedOffset>> {
    s.last_active_at
        .as_deref()
        .and_then(|t| chrono::DateTime::parse_from_rfc3339(t).ok())
        .or_else(|| chrono::DateTime::parse_from_rfc3339(&s.updated_at).ok())
}

/// Drop unused optimistic-home husks (TUI open, never sent). Named empties
/// (`/rename` before send) and explicit worktree/fork sessions stay visible.
fn dedup_empty_sessions(sessions: &mut Vec<MergedSession>) {
    let wanted = referenced_parent_ids(sessions);
    sessions.retain(|session| {
        wanted.contains(&session.session_id) || !is_unnamed_empty_session(session)
    });
}

fn is_unnamed_empty_session(s: &MergedSession) -> bool {
    // Remote-only rows can have stale zero counts; only drop local husks.
    if s.source == "remote" || s.source == "both" {
        return false;
    }
    if matches!(s.session_kind.as_deref(), Some("worktree" | "fork"))
        || s.worktree_label
            .as_deref()
            .is_some_and(|label| !label.is_empty())
    {
        return false;
    }
    s.num_messages == 0 && s.summary.trim().is_empty()
}

/// Convert a `MergedSession` to a `SessionRecord` for CLI display compatibility.
impl From<MergedSession> for SessionRecord {
    fn from(m: MergedSession) -> Self {
        Self {
            session_id: m.session_id,
            summary: m.summary,
            first_prompt: m.first_prompt,
            model_id: m.model_id,
            created_at: m.created_at,
            updated_at: m.updated_at,
            last_turn_number: m.num_messages as i32,
            restorable_turn_number: None,
            cwd: m.cwd,
            repo_remote_url: None,
            hostname: m.hostname,
            status: m.source,
            gcs_trace_prefix: String::new(),
            gcs_bucket: String::new(),
            last_active_at: m.last_active_at,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::session::info::Info;
    use agent_client_protocol as acp;
    use chrono::{TimeZone, Utc};

    fn first<T: std::fmt::Debug>(xs: &[T]) -> &T {
        let Some(x) = xs.first() else {
            panic!("expected non-empty: {xs:?}");
        };
        x
    }

    fn at<T: std::fmt::Debug>(xs: &[T], i: usize) -> &T {
        let Some(x) = xs.get(i) else {
            panic!("expected index {i}: {xs:?}");
        };
        x
    }

    fn make_summary(id: &str, title: &str, updated: &str) -> Summary {
        Summary {
            info: Info {
                id: acp::SessionId::new(id),
                cwd: "/test".into(),
            },
            agent_id: None,
            attempt_id: None,
            cwd_generation: 0,
            previous_cwd: None,
            pending_cwd_switch_reminder: None,
            cwd_switch_bookkeeping_generation: 0,
            session_summary: title.into(),
            created_at: Utc.with_ymd_and_hms(2026, 1, 1, 0, 0, 0).unwrap(),
            updated_at: updated.parse().unwrap(),
            num_messages: 10,
            num_chat_messages: 5,
            current_model_id: acp::ModelId::new("test-model"),
            parent_session_id: None,
            forked_at: None,
            collection_id: None,
            next_trace_turn: 0,
            chat_format_version: 1,
            prompt_display_cwd: None,
            session_kind: None,
            fork_context_source: None,
            fork_parent_prompt_id: None,
            inherited_prefix_len: None,
            hidden: None,
            source_workspace_dir: None,
            git_root_dir: None,
            git_remotes: Vec::new(),
            head_commit: None,
            head_branch: None,
            request_id: None,
            grok_home: None,
            last_active_at: None,
            generated_title: None,
            title_is_manual: false,
            worktree_label: None,
            agent: Default::default(),
            sandbox_profile: None,
            reasoning_effort: None,
            context_window: None,
            last_turn_summary: None,
            last_turn_summary_prompt_id: None,
            last_recap: None,
        }
    }

    #[test]
    fn cwd_keys_ignore_a_trailing_separator() {
        assert_eq!(cwd_match_keys("/Users/me/xai/"), ["/Users/me/xai"]);
    }

    #[test]
    fn retain_matching_cwd_keeps_only_the_requested_directory() {
        let mut remote = vec![
            SessionRecord {
                cwd: "/Users/me/xai/".into(),
                ..make_remote("a", "a", "2026-03-01T00:00:00Z")
            },
            SessionRecord {
                cwd: "/Users/me/other".into(),
                ..make_remote("b", "b", "2026-03-01T00:00:00Z")
            },
            SessionRecord {
                cwd: String::new(),
                ..make_remote("c", "c", "2026-03-01T00:00:00Z")
            },
        ];
        retain_matching_cwd(&mut remote, &["/Users/me/xai".to_owned()]);
        let ids: Vec<&str> = remote.iter().map(|r| r.session_id.as_str()).collect();
        assert_eq!(ids, ["a"]);
    }

    fn make_remote(id: &str, summary: &str, updated: &str) -> SessionRecord {
        SessionRecord {
            session_id: id.into(),
            summary: summary.into(),
            first_prompt: None,
            model_id: None,
            created_at: "2026-01-01T00:00:00Z".into(),
            updated_at: updated.into(),
            last_turn_number: 3,
            restorable_turn_number: None,
            cwd: "/test".into(),
            repo_remote_url: None,
            hostname: Some("devbox-1".into()),
            status: "active".into(),
            gcs_trace_prefix: "traces/".into(),
            gcs_bucket: "bucket".into(),
            last_active_at: None,
        }
    }

    fn headless_lanes() -> (Vec<Summary>, Vec<SessionRecord>) {
        let mut headless = make_summary("h1", "one-shot", "2026-03-01T00:00:00Z");
        headless.session_kind = Some("headless".into());
        let local = vec![
            make_summary("s1", "interactive", "2026-03-01T00:00:00Z"),
            headless,
        ];
        let remote = vec![
            make_remote("h1", "one-shot", "2026-03-01T00:00:00Z"),
            make_remote("r1", "remote legacy", "2026-03-01T00:00:00Z"),
        ];
        (local, remote)
    }

    #[test]
    fn headless_exclude_drops_local_row_and_its_remote_twin() {
        let (mut local, mut remote) = headless_lanes();
        let dropped = crate::session::visibility::retain_session_lanes(
            &mut local,
            &mut remote,
            HeadlessPolicy::Exclude,
        );
        assert!(dropped, "a dropped local row must be reported");
        let local_ids: Vec<&str> = local.iter().map(|s| s.info.id.0.as_ref()).collect();
        let remote_ids: Vec<&str> = remote.iter().map(|r| r.session_id.as_str()).collect();
        assert_eq!(local_ids, ["s1"]);
        assert_eq!(
            remote_ids,
            ["r1"],
            "legacy remote-only rows preserve their pre-migration Exclude behavior"
        );
    }

    #[test]
    fn headless_only_keeps_only_headless_rows() {
        let (mut local, mut remote) = headless_lanes();
        crate::session::visibility::retain_session_lanes(
            &mut local,
            &mut remote,
            HeadlessPolicy::Only,
        );
        let local_ids: Vec<&str> = local.iter().map(|s| s.info.id.0.as_ref()).collect();
        let remote_ids: Vec<&str> = remote.iter().map(|r| r.session_id.as_str()).collect();
        assert_eq!(local_ids, ["h1"]);
        assert_eq!(remote_ids, ["h1"], "the local twin supplies its kind");
    }

    #[test]
    fn unrelated_remote_only_drop_does_not_block_relax() {
        let mut local = Vec::new();
        let mut remote = vec![make_remote(
            "legacy",
            "remote legacy",
            "2026-03-01T00:00:00Z",
        )];
        let dropped = crate::session::visibility::retain_session_lanes(
            &mut local,
            &mut remote,
            HeadlessPolicy::Only,
        );
        assert!(!dropped);
        assert!(remote.is_empty());
    }

    #[test]
    fn headless_include_keeps_everything() {
        let (mut local, mut remote) = headless_lanes();
        let dropped = crate::session::visibility::retain_session_lanes(
            &mut local,
            &mut remote,
            HeadlessPolicy::Include,
        );
        assert!(!dropped);
        assert_eq!(local.len(), 2);
        assert_eq!(remote.len(), 2);
    }

    #[test]
    fn remote_overwrites_local_on_same_id() {
        let local = vec![make_summary("s1", "local title", "2026-03-01T00:00:00Z")];
        let remote = vec![make_remote("s1", "remote title", "2026-03-01T00:00:00Z")];
        let merged = merge(remote, local, None, &[], 20);
        assert_eq!(merged.len(), 1);
        assert_eq!(first(&merged).summary, "remote title");
        assert_eq!(first(&merged).source, "both");
    }

    #[test]
    fn stale_remote_turn_counter_does_not_demote_local_sessions_to_empty() {
        // The registry's last_turn_number is updated fire-and-forget and can stay at 0 for sessions with real local turns
        // Otherwise dedup_empty_sessions collapses every such same-cwd session into a single "empty draft" row
        // That hides real sessions (and their unread indicators) from every list
        let local = vec![
            make_summary("s1", "first real session", "2026-03-01T00:00:00Z"),
            make_summary("s2", "second real session", "2026-03-01T01:00:00Z"),
        ];
        let remote = vec![
            SessionRecord {
                last_turn_number: 0,
                ..make_remote("s1", "first real session", "2026-03-01T00:00:00Z")
            },
            SessionRecord {
                last_turn_number: 0,
                ..make_remote("s2", "second real session", "2026-03-01T01:00:00Z")
            },
        ];
        let merged = merge(remote, local, None, &[], 20);
        assert_eq!(merged.len(), 2, "both real sessions must survive the merge");
        for row in &merged {
            assert_eq!(
                row.num_messages, 10,
                "local num_messages wins over a stale 0"
            );
        }
    }

    #[test]
    fn remote_overwrite_preserves_local_metadata() {
        let local = vec![Summary {
            git_remotes: vec!["git@github.com:example/repo.git".into()],
            source_workspace_dir: Some("/home/user/src".into()),
            session_kind: Some("worktree".into()),
            ..make_summary_with_metadata(
                "s1",
                "local",
                "2026-03-01T00:00:00Z",
                None,
                Some("feature/branch"),
                Some("/home/user/repo"),
                Some("my-label"),
            )
        }];
        let remote = vec![make_remote("s1", "remote title", "2026-03-01T00:00:00Z")];
        let merged = merge(remote, local, None, &[], 20);
        assert_eq!(merged.len(), 1);
        assert_eq!(first(&merged).source, "both");
        assert_eq!(first(&merged).summary, "remote title");
        assert_eq!(first(&merged).branch.as_deref(), Some("feature/branch"));
        assert_eq!(first(&merged).repo_name.as_deref(), Some("repo"));
        assert_eq!(first(&merged).worktree_label.as_deref(), Some("my-label"));
        // Local-only git enrichment is inherited onto the merged "both" row
        // This is the path SSH/remote agents rely on for repo grouping
        assert_eq!(
            first(&merged).git_root_dir.as_deref(),
            Some("/home/user/repo")
        );
        assert_eq!(
            first(&merged).git_remotes,
            vec!["git@github.com:example/repo.git"]
        );
        assert_eq!(
            first(&merged).source_workspace_dir.as_deref(),
            Some("/home/user/src")
        );
        assert_eq!(first(&merged).session_kind.as_deref(), Some("worktree"));
    }

    #[test]
    fn local_only_sessions_included() {
        let local = vec![make_summary("s1", "only on disk", "2026-03-01T00:00:00Z")];
        let merged = merge(Vec::new(), local, None, &[], 20);
        assert_eq!(merged.len(), 1);
        assert_eq!(first(&merged).source, "local");
    }

    /// `last_turn_summary` is carried into the session list from local `summary.json` (the registry has no copy of it).
    #[test]
    fn last_turn_summary_carried_from_local_summary() {
        let mut s = make_summary("s1", "title", "2026-03-01T00:00:00Z");
        s.last_turn_summary = Some("Fixed the parser".into());
        let merged = merge(Vec::new(), vec![s], None, &[], 20);
        assert_eq!(
            first(&merged).last_turn_summary.as_deref(),
            Some("Fixed the parser")
        );

        let mut s = make_summary("s1", "title", "2026-03-01T00:00:00Z");
        s.last_turn_summary = Some("Fixed the parser".into());
        let remote = vec![make_remote("s1", "remote title", "2026-03-01T00:00:00Z")];
        let merged = merge(remote, vec![s], None, &[], 20);
        assert_eq!(first(&merged).source, "both");
        assert_eq!(
            first(&merged).last_turn_summary.as_deref(),
            Some("Fixed the parser")
        );
    }

    #[test]
    fn last_recap_carried_from_local_summary() {
        let mut s = make_summary("s1", "title", "2026-03-01T00:00:00Z");
        s.last_recap = Some("Where we left off: auth refactor".into());
        let merged = merge(Vec::new(), vec![s], None, &[], 20);
        assert_eq!(
            first(&merged).last_recap.as_deref(),
            Some("Where we left off: auth refactor")
        );

        let mut s = make_summary("s1", "title", "2026-03-01T00:00:00Z");
        s.last_recap = Some("Where we left off: auth refactor".into());
        let remote = vec![make_remote("s1", "remote title", "2026-03-01T00:00:00Z")];
        let merged = merge(remote, vec![s], None, &[], 20);
        assert_eq!(first(&merged).source, "both");
        assert_eq!(
            first(&merged).last_recap.as_deref(),
            Some("Where we left off: auth refactor")
        );
    }

    #[test]
    fn sorted_by_updated_at_descending() {
        let local = vec![
            make_summary("old", "old", "2026-01-01T00:00:00Z"),
            make_summary("new", "new", "2026-04-01T00:00:00Z"),
            make_summary("mid", "mid", "2026-02-01T00:00:00Z"),
        ];
        let merged = merge(Vec::new(), local, None, &[], 20);
        assert_eq!(first(&merged).session_id, "new");
        assert_eq!(at(&merged, 1).session_id, "mid");
        assert_eq!(at(&merged, 2).session_id, "old");
    }

    #[test]
    fn sorted_by_last_active_at_over_updated_at() {
        // The picker displays `last_active_at` (falling back to `updated_at`), and the sort must match that key
        // This guards against the regression where `updated_at`-only sorting made the visible "time ago" column look unordered
        let local = vec![
            make_summary_with_last_active(
                "stale_activity",
                "stale",
                "2026-04-01T00:00:00Z", // newer updated_at (e.g. metadata bump)
                Some("2026-01-01T00:00:00Z"), // older real activity
            ),
            make_summary_with_last_active(
                "recent_activity",
                "recent",
                "2026-02-01T00:00:00Z",       // older updated_at
                Some("2026-05-01T00:00:00Z"), // newer real activity
            ),
        ];
        let merged = merge(Vec::new(), local, None, &[], 20);
        assert_eq!(first(&merged).session_id, "recent_activity");
        assert_eq!(at(&merged, 1).session_id, "stale_activity");
    }

    #[test]
    fn sort_falls_back_to_updated_at_when_last_active_absent() {
        // When `last_active_at` is None, ordering uses `updated_at`, matching the UI fallback
        let local = vec![
            make_summary_with_last_active("a", "a", "2026-01-01T00:00:00Z", None),
            make_summary_with_last_active(
                "b",
                "b",
                "2026-01-01T00:00:00Z",
                Some("2026-06-01T00:00:00Z"),
            ),
            make_summary_with_last_active("c", "c", "2026-03-01T00:00:00Z", None),
        ];
        let merged = merge(Vec::new(), local, None, &[], 20);
        // b: last_active 2026-06 (newest), c: updated 2026-03, a: updated 2026-01.
        assert_eq!(first(&merged).session_id, "b");
        assert_eq!(at(&merged, 1).session_id, "c");
        assert_eq!(at(&merged, 2).session_id, "a");
    }

    #[test]
    fn unparseable_last_active_falls_back_to_updated_at() {
        // The UI ignores a bad value and shows `updated_at`, so the sort must too
        // Remote records carry `last_active_at`/`updated_at` as raw strings, so this path is reachable
        let mut bad_active = make_remote("bad_active", "b", "2026-07-01T00:00:00Z");
        bad_active.last_active_at = Some("garbage".into());
        let good = make_remote("good", "g", "2026-06-01T00:00:00Z");
        let merged = merge(vec![bad_active, good], Vec::new(), None, &[], 20);
        // bad_active falls back to updated_at 2026-07 (newest), so it sorts first
        assert_eq!(first(&merged).session_id, "bad_active");
        assert_eq!(at(&merged, 1).session_id, "good");
    }

    #[test]
    fn unparseable_timestamps_sort_to_bottom() {
        let good = make_remote("good", "g", "2026-05-01T00:00:00Z");
        let bad = make_remote("bad", "b", "not-a-timestamp");
        let merged = merge(vec![bad, good], Vec::new(), None, &[], 20);
        assert_eq!(first(&merged).session_id, "good");
        assert_eq!(at(&merged, 1).session_id, "bad");
    }

    #[test]
    fn truncated_to_limit() {
        let local: Vec<Summary> = (0..10)
            .map(|i| make_summary(&format!("s{i}"), "title", "2026-01-01T00:00:00Z"))
            .collect();
        let merged = merge(Vec::new(), local, None, &[], 3);
        assert_eq!(merged.len(), 3);
    }

    #[test]
    fn search_matches_session_id_substring() {
        let id = "019f870d-6976-7d73-a12a-52e9d4aebcd4";
        let local = vec![
            make_summary(id, "unrelated title", "2026-03-01T00:00:00Z"),
            make_summary(
                "019f9999-0000-7000-8000-000000000001",
                "other",
                "2026-03-01T00:00:00Z",
            ),
        ];
        let merged = merge(Vec::new(), local, Some(id), &[], 20);
        assert_eq!(merged.len(), 1);
        assert_eq!(first(&merged).session_id, id);

        let prefix = merge(
            Vec::new(),
            vec![make_summary(id, "unrelated title", "2026-03-01T00:00:00Z")],
            Some("019f870d"),
            &[],
            20,
        );
        assert_eq!(prefix.len(), 1);
        assert_eq!(first(&prefix).session_id, id);
    }

    #[test]
    fn search_filters_local_case_insensitive() {
        let local = vec![
            make_summary("s1", "Fix Kubernetes deployment", "2026-03-01T00:00:00Z"),
            make_summary("s2", "Unrelated session", "2026-03-01T00:00:00Z"),
            make_summary("s3", "KUBERNETES cluster issue", "2026-03-01T00:00:00Z"),
        ];
        let merged = merge(Vec::new(), local, Some("kubernetes"), &[], 20);
        assert_eq!(merged.len(), 2);
        assert!(merged.iter().all(|r| r.session_id != "s2"));
    }

    #[test]
    fn resume_query_matches_separator_insensitive_title_and_word_prefixes() {
        let hit = make_summary("a", "Fix login bug", "2026-03-01T00:00:00Z");
        let blog = make_summary("b", "Blog prefix cleanup", "2026-03-01T00:00:00Z");
        let hyphen = merge(
            Vec::new(),
            vec![hit.clone(), blog.clone()],
            Some("fix-login-bug"),
            &[],
            20,
        );
        assert_eq!(hyphen.len(), 1);
        assert_eq!(first(&hyphen).session_id, "a");
        let words = merge(
            Vec::new(),
            vec![hit, blog.clone()],
            Some("bug fix"),
            &[],
            20,
        );
        assert_eq!(words.len(), 1);
        assert_eq!(first(&words).session_id, "a");
        let missed = merge(Vec::new(), vec![blog], Some("log fix"), &[], 20);
        assert!(
            missed.is_empty(),
            "log must not match the middle of Blog"
        );
    }

    /// A one-edit title query keeps a session from another folder and still sorts the current folder first.
    #[test]
    fn resume_search_keeps_a_typo_match_from_another_folder() {
        let mut here = make_summary("here", "Fix login bug", "2026-01-01T00:00:00Z");
        here.info.cwd = "/repo".into();
        let mut elsewhere = make_summary("else", "Fix login bug", "2026-08-01T00:00:00Z");
        elsewhere.info.cwd = "/elsewhere".into();
        let merged = merge_with_preference(
            Vec::new(),
            vec![elsewhere, here],
            Some("fixx"),
            &[],
            20,
            Some("/repo"),
        );
        assert_eq!(
            merged
                .iter()
                .map(|row| row.session_id.as_str())
                .collect::<Vec<_>>(),
            vec!["here", "else"]
        );
    }

    #[test]
    fn resume_order_puts_current_folder_and_checkouts_before_newer_other_folders() {
        let mut current = make_summary("cur", "Current work", "2026-01-01T00:00:00Z");
        current.info.cwd = "/repo".into();
        let mut checkout = make_summary("wt", "Checkout work", "2026-06-01T00:00:00Z");
        checkout.info.cwd = "/wt/feat".into();
        checkout.git_root_dir = Some("/repo".into());
        checkout.worktree_label = Some("feat".into());
        let mut other = make_summary("other", "Other folder", "2026-08-01T00:00:00Z");
        other.info.cwd = "/elsewhere".into();
        let merged = merge_with_preference(
            Vec::new(),
            vec![other, checkout, current],
            None,
            &[],
            20,
            Some("/repo"),
        );
        assert_eq!(
            merged
                .iter()
                .map(|row| row.session_id.as_str())
                .collect::<Vec<_>>(),
            vec!["cur", "wt", "other"]
        );
    }

    #[test]
    fn search_does_not_filter_remote() {
        let remote = vec![make_remote(
            "s1",
            "unrelated remote",
            "2026-03-01T00:00:00Z",
        )];
        let merged = merge(remote, Vec::new(), Some("kubernetes"), &[], 20);
        assert_eq!(merged.len(), 1);
    }

    #[test]
    fn dedup_across_local_and_remote_mixed() {
        let local = vec![
            make_summary("shared", "local ver", "2026-02-01T00:00:00Z"),
            make_summary("local-only", "only local", "2026-03-01T00:00:00Z"),
        ];
        let remote = vec![
            make_remote("shared", "remote ver", "2026-02-01T00:00:00Z"),
            make_remote("remote-only", "only remote", "2026-04-01T00:00:00Z"),
        ];
        let merged = merge(remote, local, None, &[], 20);
        assert_eq!(merged.len(), 3);
        let shared = merged.iter().find(|r| r.session_id == "shared").unwrap();
        assert_eq!(shared.summary, "remote ver");
    }

    fn make_remote_with_repo(
        id: &str,
        summary: &str,
        updated: &str,
        cwd: &str,
        repo_url: Option<&str>,
    ) -> SessionRecord {
        SessionRecord {
            cwd: cwd.into(),
            repo_remote_url: repo_url.map(Into::into),
            ..make_remote(id, summary, updated)
        }
    }

    #[test]
    fn remote_same_cwd_still_included() {
        let remote = vec![make_remote_with_repo(
            "s1",
            "same cwd",
            "2026-03-01T00:00:00Z",
            "/home/alice/repo",
            Some("git@github.com:org/repo.git"),
        )];
        let local_urls: Vec<String> = normalize_repo_url("git@github.com:org/repo.git")
            .into_iter()
            .collect();
        let merged = merge(remote, Vec::new(), None, &local_urls, 20);
        assert_eq!(merged.len(), 1);
    }

    #[test]
    fn remote_different_cwd_same_repo_url_included() {
        let remote = vec![make_remote_with_repo(
            "s1",
            "other machine",
            "2026-03-01T00:00:00Z",
            "/home/bob/work/repo",
            Some("git@github.com:org/repo.git"),
        )];
        let local_urls = vec!["github.com/org/repo".to_string()];
        let merged = merge(remote, Vec::new(), None, &local_urls, 20);
        assert_eq!(merged.len(), 1);
        assert_eq!(first(&merged).session_id, "s1");
    }

    #[test]
    fn remote_different_cwd_different_repo_excluded() {
        let remote = vec![make_remote_with_repo(
            "s1",
            "other repo",
            "2026-03-01T00:00:00Z",
            "/home/bob/other",
            Some("git@github.com:org/other-repo.git"),
        )];
        let local_urls = vec!["github.com/org/repo".to_string()];
        let merged = merge(remote, Vec::new(), None, &local_urls, 20);
        assert_eq!(merged.len(), 0);
    }

    #[test]
    fn remote_ssh_vs_https_same_repo_matches() {
        let remote = vec![make_remote_with_repo(
            "s1",
            "ssh session",
            "2026-03-01T00:00:00Z",
            "/home/bob/repo",
            Some("git@github.com:org/repo.git"),
        )];
        let local_urls: Vec<String> = normalize_repo_url("https://github.com/org/repo.git")
            .into_iter()
            .collect();
        let merged = merge(remote, Vec::new(), None, &local_urls, 20);
        assert_eq!(merged.len(), 1);
    }

    #[test]
    fn remote_no_repo_url_and_different_cwd_excluded() {
        let remote = vec![make_remote_with_repo(
            "s1",
            "no url",
            "2026-03-01T00:00:00Z",
            "/other/path",
            None,
        )];
        let local_urls = vec!["github.com/org/repo".to_string()];
        let merged = merge(remote, Vec::new(), None, &local_urls, 20);
        assert_eq!(merged.len(), 0);
    }

    #[test]
    fn remote_no_repo_urls_passes_all_remotes_through() {
        let remote = vec![make_remote_with_repo(
            "s1",
            "any repo",
            "2026-03-01T00:00:00Z",
            "/some/path",
            Some("git@github.com:org/other.git"),
        )];
        let merged = merge(remote, Vec::new(), None, &[], 20);
        assert_eq!(merged.len(), 1);
    }

    // ── last_active_at merge tests ──────────────────────────────────────

    fn make_summary_with_last_active(
        id: &str,
        title: &str,
        updated: &str,
        last_active: Option<&str>,
    ) -> Summary {
        Summary {
            last_active_at: last_active.map(|s| s.parse().unwrap()),
            ..make_summary(id, title, updated)
        }
    }

    fn make_remote_with_last_active(
        id: &str,
        summary: &str,
        updated: &str,
        last_active: Option<&str>,
    ) -> SessionRecord {
        SessionRecord {
            last_active_at: last_active.map(Into::into),
            ..make_remote(id, summary, updated)
        }
    }

    #[test]
    fn last_active_at_local_newer_wins() {
        let local = vec![make_summary_with_last_active(
            "s1",
            "local",
            "2026-03-01T00:00:00Z",
            Some("2026-04-10T12:00:00Z"),
        )];
        let remote = vec![make_remote_with_last_active(
            "s1",
            "remote",
            "2026-03-01T00:00:00Z",
            Some("2026-04-05T12:00:00Z"),
        )];
        let merged = merge(remote, local, None, &[], 20);
        assert_eq!(merged.len(), 1);
        assert_eq!(
            first(&merged).last_active_at.as_deref(),
            Some("2026-04-10T12:00:00+00:00")
        );
    }

    #[test]
    fn last_active_at_remote_newer_wins() {
        let local = vec![make_summary_with_last_active(
            "s1",
            "local",
            "2026-03-01T00:00:00Z",
            Some("2026-04-01T12:00:00Z"),
        )];
        let remote = vec![make_remote_with_last_active(
            "s1",
            "remote",
            "2026-03-01T00:00:00Z",
            Some("2026-04-15T12:00:00Z"),
        )];
        let merged = merge(remote, local, None, &[], 20);
        assert_eq!(merged.len(), 1);
        assert_eq!(
            first(&merged).last_active_at.as_deref(),
            Some("2026-04-15T12:00:00Z")
        );
    }

    #[test]
    fn last_active_at_one_side_none_uses_other() {
        let local = vec![make_summary_with_last_active(
            "s1",
            "local",
            "2026-03-01T00:00:00Z",
            Some("2026-04-10T12:00:00Z"),
        )];
        let remote = vec![make_remote_with_last_active(
            "s1",
            "remote",
            "2026-03-01T00:00:00Z",
            None,
        )];
        let merged = merge(remote, local, None, &[], 20);
        assert_eq!(merged.len(), 1);
        assert_eq!(
            first(&merged).last_active_at.as_deref(),
            Some("2026-04-10T12:00:00+00:00")
        );

        // Reverse: local None, remote Some
        let local2 = vec![make_summary_with_last_active(
            "s1",
            "local",
            "2026-03-01T00:00:00Z",
            None,
        )];
        let remote2 = vec![make_remote_with_last_active(
            "s1",
            "remote",
            "2026-03-01T00:00:00Z",
            Some("2026-04-15T12:00:00Z"),
        )];
        let merged2 = merge(remote2, local2, None, &[], 20);
        assert_eq!(merged2.len(), 1);
        assert_eq!(
            first(&merged2).last_active_at.as_deref(),
            Some("2026-04-15T12:00:00Z")
        );
    }

    // ── generated_title / branch / repo_name / worktree_label merge tests ──

    fn make_summary_with_metadata(
        id: &str,
        session_summary: &str,
        updated: &str,
        generated_title: Option<&str>,
        head_branch: Option<&str>,
        git_root_dir: Option<&str>,
        worktree_label: Option<&str>,
    ) -> Summary {
        Summary {
            generated_title: generated_title.map(String::from),
            head_branch: head_branch.map(String::from),
            git_root_dir: git_root_dir.map(String::from),
            worktree_label: worktree_label.map(String::from),
            ..make_summary(id, session_summary, updated)
        }
    }

    #[test]
    fn generated_title_preferred_over_session_summary() {
        let local = vec![make_summary_with_metadata(
            "s1",
            "hi",
            "2026-03-01T00:00:00Z",
            Some("Refactor auth middleware"),
            None,
            None,
            None,
        )];
        let merged = merge(Vec::new(), local, None, &[], 20);
        assert_eq!(merged.len(), 1);
        assert_eq!(first(&merged).summary, "Refactor auth middleware");
    }

    #[test]
    fn session_summary_used_when_generated_title_absent() {
        let local = vec![make_summary_with_metadata(
            "s1",
            "Fix deployment bug",
            "2026-03-01T00:00:00Z",
            None,
            None,
            None,
            None,
        )];
        let merged = merge(Vec::new(), local, None, &[], 20);
        assert_eq!(first(&merged).summary, "Fix deployment bug");
    }

    #[test]
    fn empty_generated_title_falls_back_to_session_summary() {
        let local = vec![make_summary_with_metadata(
            "s1",
            "fallback summary",
            "2026-03-01T00:00:00Z",
            Some(""),
            None,
            None,
            None,
        )];
        let merged = merge(Vec::new(), local, None, &[], 20);
        assert_eq!(first(&merged).summary, "fallback summary");
    }

    #[test]
    fn branch_populated_from_head_branch() {
        let local = vec![make_summary_with_metadata(
            "s1",
            "summary",
            "2026-03-01T00:00:00Z",
            None,
            Some("feature/auth-refactor"),
            None,
            None,
        )];
        let merged = merge(Vec::new(), local, None, &[], 20);
        assert_eq!(
            first(&merged).branch.as_deref(),
            Some("feature/auth-refactor")
        );
    }

    #[test]
    fn repo_name_extracted_from_git_root_dir() {
        let local = vec![make_summary_with_metadata(
            "s1",
            "summary",
            "2026-03-01T00:00:00Z",
            None,
            None,
            Some("/home/user/projects/myrepo"),
            None,
        )];
        let merged = merge(Vec::new(), local, None, &[], 20);
        assert_eq!(first(&merged).repo_name.as_deref(), Some("myrepo"));
    }

    #[test]
    fn repo_name_handles_trailing_slash() {
        let local = vec![make_summary_with_metadata(
            "s1",
            "summary",
            "2026-03-01T00:00:00Z",
            None,
            None,
            Some("/home/user/repo/"),
            None,
        )];
        let merged = merge(Vec::new(), local, None, &[], 20);
        // On Unix, Path::file_name("/x/y/") returns Some("y")
        assert_eq!(first(&merged).repo_name.as_deref(), Some("repo"));
    }

    #[test]
    fn repo_name_none_when_git_root_not_set() {
        let local = vec![make_summary_with_metadata(
            "s1",
            "summary",
            "2026-03-01T00:00:00Z",
            None,
            None,
            None,
            None,
        )];
        let merged = merge(Vec::new(), local, None, &[], 20);
        assert!(first(&merged).repo_name.is_none());
    }

    #[test]
    fn worktree_label_surfaced_in_merged_session() {
        let local = vec![make_summary_with_metadata(
            "s1",
            "summary",
            "2026-03-01T00:00:00Z",
            None,
            None,
            None,
            Some("nuke-v-tables"),
        )];
        let merged = merge(Vec::new(), local, None, &[], 20);
        assert_eq!(
            first(&merged).worktree_label.as_deref(),
            Some("nuke-v-tables")
        );
    }

    #[test]
    fn all_metadata_fields_populated_together() {
        let local = vec![make_summary_with_metadata(
            "s1",
            "old summary",
            "2026-03-01T00:00:00Z",
            Some("Implement retry logic"),
            Some("feature/retry"),
            Some("/home/dev/xai"),
            Some("retry-feature"),
        )];
        let merged = merge(Vec::new(), local, None, &[], 20);
        assert_eq!(first(&merged).summary, "Implement retry logic");
        assert_eq!(first(&merged).branch.as_deref(), Some("feature/retry"));
        assert_eq!(first(&merged).repo_name.as_deref(), Some("xai"));
        assert_eq!(
            first(&merged).worktree_label.as_deref(),
            Some("retry-feature")
        );
    }

    #[test]
    fn remote_session_has_none_metadata_fields() {
        let remote = vec![make_remote("s1", "remote title", "2026-03-01T00:00:00Z")];
        let merged = merge(remote, Vec::new(), None, &[], 20);
        assert!(first(&merged).branch.is_none());
        assert!(first(&merged).repo_name.is_none());
        assert!(first(&merged).worktree_label.is_none());
        // Remote-only rows carry no local git enrichment.
        assert!(first(&merged).git_root_dir.is_none());
        assert!(first(&merged).git_remotes.is_empty());
        assert!(first(&merged).source_workspace_dir.is_none());
        assert!(first(&merged).session_kind.is_none());
    }

    #[test]
    fn query_filters_on_session_summary_display_uses_generated_title() {
        let local = vec![
            make_summary_with_metadata(
                "s1",
                "hi",
                "2026-03-01T00:00:00Z",
                Some("Kubernetes deployment fix"),
                None,
                None,
                None,
            ),
            make_summary_with_metadata(
                "s2",
                "unrelated session",
                "2026-03-01T00:00:00Z",
                Some("Database migration"),
                None,
                None,
                None,
            ),
        ];
        // Query filters on display_title (which prefers generated_title), session_summary, and session_id
        let merged = merge(Vec::new(), local, Some("hi"), &[], 20);
        assert_eq!(merged.len(), 1);
        assert_eq!(first(&merged).session_id, "s1");
        assert_eq!(first(&merged).summary, "Kubernetes deployment fix");
    }

    #[test]
    fn query_matches_generated_title() {
        let local = vec![make_summary_with_metadata(
            "s1",
            "plain summary",
            "2026-03-01T00:00:00Z",
            Some("Kubernetes deployment fix"),
            None,
            None,
            None,
        )];
        // "kubernetes" appears in generated_title, so the query matches via display_title()
        let merged = merge(Vec::new(), local, Some("kubernetes"), &[], 20);
        assert_eq!(merged.len(), 1);
        assert_eq!(first(&merged).summary, "Kubernetes deployment fix");
    }

    #[test]
    fn merge_keeps_fork_source_past_the_page_limit() {
        let parent = make_summary("parent-id", "Original session", "2020-01-01T00:00:00Z");
        let mut child = make_summary("child-id", "Forked copy", "2026-11-30T00:00:00Z");
        child.parent_session_id = Some("parent-id".into());
        child.session_kind = Some("fork".into());
        let ancient = make_summary("ancient-id", "Ancient", "2019-01-01T00:00:00Z");
        let merged = merge(Vec::new(), vec![ancient, parent, child], None, &[], 1);
        let ids: Vec<&str> = merged.iter().map(|session| session.session_id.as_str()).collect();
        assert!(
            ids.contains(&"child-id") && ids.contains(&"parent-id"),
            "fork source missing from the page: {ids:?}"
        );
        assert!(
            !ids.contains(&"ancient-id"),
            "an old session that is not a fork source stays off the page: {ids:?}"
        );
        let source = merged
            .iter()
            .find(|session| session.session_id == "parent-id")
            .expect("source");
        assert_eq!(source.summary, "Original session");
        let fork = merged
            .iter()
            .find(|session| session.session_id == "child-id")
            .expect("fork");
        assert_eq!(fork.parent_session_id.as_deref(), Some("parent-id"));
    }

    #[test]
    fn merge_names_an_untitled_fork_source() {
        let mut parent = make_summary("parent01", "", "2020-01-01T00:00:00Z");
        parent.num_messages = 0;
        parent.session_summary.clear();
        let mut child = make_summary("child-id", "Forked copy", "2026-11-30T00:00:00Z");
        child.parent_session_id = Some("parent01".into());
        let merged = merge(Vec::new(), vec![parent, child], None, &[], 1);
        let source = merged
            .iter()
            .find(|session| session.session_id == "parent01")
            .expect("untitled source");
        assert_eq!(source.summary, "New session #parent01");
    }

    #[test]
    fn merge_lists_an_unopened_fork_after_its_source() {
        let parent = make_summary("zzz-source", "Original session", "2026-07-01T00:00:00Z");
        let mut child = make_summary("aaa-fork", "Forked copy", "2026-07-03T00:00:00Z");
        child.parent_session_id = Some("zzz-source".into());
        child.session_kind = Some("fork".into());
        child.forked_at = Some("2026-07-03T00:00:00Z".parse().unwrap());
        let ancient = make_summary("ancient-id", "Ancient", "2019-01-01T00:00:00Z");
        let mut newer = make_summary("newer-id", "Newer work", "2026-07-04T00:00:00Z");
        newer.last_active_at = Some("2026-07-04T00:00:00Z".parse().unwrap());

        let merged = merge(
            Vec::new(),
            vec![
                child.clone(),
                ancient.clone(),
                newer.clone(),
                parent.clone(),
            ],
            None,
            &[],
            10,
        );
        let ids: Vec<&str> = merged
            .iter()
            .map(|session| session.session_id.as_str())
            .collect();
        assert_eq!(ids, ["newer-id", "zzz-source", "aaa-fork", "ancient-id"]);
        let copy = merged
            .iter()
            .find(|session| session.session_id == "aaa-fork")
            .expect("copy");
        assert!(copy.forked_at.is_some(), "the list row keeps forked_at");
        assert_eq!(copy.updated_at, "2026-07-03T00:00:00+00:00");

        let short = merge(Vec::new(), vec![child, ancient, parent], None, &[], 1);
        let short_ids: Vec<&str> = short
            .iter()
            .map(|session| session.session_id.as_str())
            .collect();
        assert_eq!(
            short_ids,
            ["zzz-source", "aaa-fork"],
            "a one-row page keeps the unopened copy after its source"
        );
    }

    #[test]
    fn merge_keeps_an_opened_fork_at_its_own_recency() {
        let parent = make_summary("zzz-source", "Original session", "2026-07-01T00:00:00Z");
        let mut child = make_summary("aaa-fork", "Opened copy", "2026-07-03T00:00:00Z");
        child.parent_session_id = Some("zzz-source".into());
        child.session_kind = Some("fork".into());
        child.forked_at = Some("2026-07-02T00:00:00Z".parse().unwrap());
        child.last_active_at = Some("2026-07-03T00:00:00Z".parse().unwrap());
        let merged = merge(Vec::new(), vec![parent, child], None, &[], 10);
        assert_eq!(
            merged.first().map(|session| session.session_id.as_str()),
            Some("aaa-fork")
        );
    }

    // ── dedup_empty_sessions tests ──────────────────────────────────────

    fn make_merged(id: &str, cwd: &str, updated: &str, num_messages: usize) -> MergedSession {
        MergedSession {
            session_id: id.into(),
            summary: String::new(),
            first_prompt: None,
            updated_at: updated.into(),
            created_at: "2026-01-01T00:00:00Z".into(),
            cwd: cwd.into(),
            hostname: None,
            source: "local".into(),
            model_id: None,
            num_messages,
            last_active_at: None,
            branch: None,
            repo_name: None,
            worktree_label: None,
            git_root_dir: None,
            git_remotes: Vec::new(),
            source_workspace_dir: None,
            last_turn_summary: None,
            last_recap: None,
            session_kind: None,
            parent_session_id: None,
            forked_at: None,
        }
    }

    #[test]
    fn dedup_empty_drops_unnamed_empty_sessions() {
        let mut sessions = vec![
            make_merged("newest", "/repo", "2026-04-01T00:00:00Z", 0),
            make_merged("middle", "/repo", "2026-03-01T00:00:00Z", 0),
            make_merged("oldest", "/repo", "2026-02-01T00:00:00Z", 0),
        ];
        dedup_empty_sessions(&mut sessions);
        assert!(sessions.is_empty());
    }

    #[test]
    fn dedup_empty_preserves_nonempty_and_drops_unnamed_empty() {
        let mut sessions = vec![
            make_merged("nonempty", "/repo", "2026-04-01T00:00:00Z", 5),
            make_merged("empty", "/repo", "2026-03-01T00:00:00Z", 0),
        ];
        dedup_empty_sessions(&mut sessions);
        assert_eq!(sessions.len(), 1);
        assert_eq!(first(&sessions).session_id, "nonempty");
    }

    #[test]
    fn dedup_empty_keeps_unnamed_empty_worktree() {
        let mut wt = make_merged("wt", "/repo", "2026-04-01T00:00:00Z", 0);
        wt.session_kind = Some("worktree".into());
        wt.worktree_label = Some("fix-bug".into());
        let mut sessions = vec![wt, make_merged("home", "/repo", "2026-03-01T00:00:00Z", 0)];
        dedup_empty_sessions(&mut sessions);
        assert_eq!(sessions.len(), 1);
        assert_eq!(first(&sessions).session_id, "wt");
    }

    #[test]
    fn dedup_empty_keeps_named_empty_session() {
        let mut named = make_merged("renamed", "/repo", "2026-04-01T00:00:00Z", 0);
        named.summary = "my title".into();
        let mut sessions = vec![
            named,
            make_merged("blank", "/repo", "2026-03-01T00:00:00Z", 0),
        ];
        dedup_empty_sessions(&mut sessions);
        assert_eq!(sessions.len(), 1);
        assert_eq!(first(&sessions).session_id, "renamed");
    }

    #[test]
    fn dedup_empty_different_cwds_drops_unnamed() {
        let mut sessions = vec![
            make_merged("e1", "/repo-a", "2026-04-01T00:00:00Z", 0),
            make_merged("e2", "/repo-b", "2026-03-01T00:00:00Z", 0),
        ];
        dedup_empty_sessions(&mut sessions);
        assert!(sessions.is_empty());
    }

    #[test]
    fn dedup_empty_noop_on_empty_input() {
        let mut v = vec![];
        dedup_empty_sessions(&mut v);
        assert!(v.is_empty());
    }

    #[test]
    fn dedup_empty_multi_cwd_keeps_only_nonempty() {
        let mut sessions = vec![
            make_merged("a-nonempty", "/repo-a", "2026-04-03T00:00:00Z", 3),
            make_merged("a-empty1", "/repo-a", "2026-04-02T00:00:00Z", 0),
            make_merged("a-empty2", "/repo-a", "2026-04-01T00:00:00Z", 0),
            make_merged("b-empty1", "/repo-b", "2026-03-03T00:00:00Z", 0),
            make_merged("b-nonempty", "/repo-b", "2026-03-02T00:00:00Z", 7),
            make_merged("b-empty2", "/repo-b", "2026-03-01T00:00:00Z", 0),
        ];
        dedup_empty_sessions(&mut sessions);
        assert!(sessions.iter().any(|s| s.session_id == "a-nonempty"));
        assert!(sessions.iter().any(|s| s.session_id == "b-nonempty"));
        assert!(
            !sessions
                .iter()
                .any(|s| s.session_id.ends_with("empty1") || s.session_id.ends_with("empty2"))
        );
        assert_eq!(sessions.len(), 2);
    }

    // ── limit applied after merge tests ─────────────────────────────────

    #[test]
    fn limit_applied_after_merge_not_per_source() {
        // 5 local and 5 remote sessions, limit 4
        let local: Vec<Summary> = (0..5)
            .map(|i| {
                make_summary(
                    &format!("local-{i}"),
                    &format!("local {i}"),
                    &format!("2026-01-{:02}T00:00:00Z", i + 1),
                )
            })
            .collect();
        let remote: Vec<SessionRecord> = (0..5)
            .map(|i| {
                make_remote(
                    &format!("remote-{i}"),
                    &format!("remote {i}"),
                    &format!("2026-02-{:02}T00:00:00Z", i + 1),
                )
            })
            .collect();
        let merged = merge(remote, local, None, &[], 4);
        assert_eq!(merged.len(), 4);
        // The remote timestamps (2026-02-xx) are newer than the local ones (2026-01-xx), so all four survivors are remote
        assert!(merged.iter().all(|s| s.session_id.starts_with("remote-")));
    }

    #[test]
    fn limit_preserves_sessions_from_multiple_cwds() {
        // Even though each cwd has fewer sessions than the limit, the total across cwds may exceed it; the limit is applied to the merged set
        let mut local = Vec::new();
        for cwd_idx in 0..3 {
            for sess_idx in 0..3 {
                let mut s = make_summary(
                    &format!("s-{cwd_idx}-{sess_idx}"),
                    &format!("session {cwd_idx}-{sess_idx}"),
                    &format!("2026-03-{:02}T{:02}:00:00Z", cwd_idx + 1, sess_idx + 1),
                );
                s.info.cwd = format!("/repo/cwd-{cwd_idx}");
                local.push(s);
            }
        }
        // 9 local sessions across 3 cwds, limit 5
        let merged = merge(Vec::new(), local, None, &[], 5);
        assert_eq!(merged.len(), 5);
    }

    fn write_resume_summary(root: &std::path::Path, cwd: &str, id: &str) {
        let mut summary = make_summary(id, "kept title", "2026-04-01T00:00:00Z");
        summary.info.cwd = cwd.to_owned();
        summary.num_messages = 3;
        summary.session_kind = Some("worktree".into());
        summary.worktree_label = Some("labeled".into());
        summary.last_active_at = Some(summary.updated_at);
        let encoded = crate::util::grok_home::encode_cwd_dirname(cwd);
        let dir = root.join("sessions").join(encoded).join(id);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("summary.json"),
            serde_json::to_vec(&summary).unwrap(),
        )
        .unwrap();
    }

    /// Sibling worktrees used to reload the session index once per cwd.
    #[tokio::test]
    #[serial_test::serial]
    async fn v51_resume_picker_loads_session_index_once() {
        let tmp = tempfile::TempDir::new().unwrap();
        let root = dunce::canonicalize(tmp.path()).unwrap();
        let home = root.join("grok-home");
        std::fs::create_dir_all(&home).unwrap();
        let repo = root.join("repo");
        std::fs::create_dir_all(&repo).unwrap();
        let init = std::process::Command::new("git")
            .args(["init"])
            .current_dir(&repo)
            .output()
            .unwrap();
        assert!(
            init.status.success(),
            "git init: {}",
            String::from_utf8_lossy(&init.stderr)
        );
        let cwd = repo.join("crates");
        std::fs::create_dir_all(&cwd).unwrap();
        let _env = xai_grok_test_support::EnvGuard::set("GROK_HOME", &home);
        let main = xai_grok_workspace::session::git::find_main_repo_root_from_path(&cwd).unwrap();
        let base = crate::session::worktree::worktree_base_dir(&main);
        for name in ["alpha", "beta", "gamma", "delta"] {
            let worktree = base.join(name);
            std::fs::create_dir_all(worktree.join("crates")).unwrap();
            std::fs::write(worktree.join(".git"), "gitdir: /unused\n").unwrap();
        }
        let cwd_str = cwd.to_string_lossy().into_owned();
        let discovered = crate::session::worktree::candidate_worktree_cwds_for_same_repo(
            std::path::Path::new(&cwd_str),
        )
        .unwrap();
        for name in ["alpha", "beta", "gamma", "delta"] {
            let worktree = dunce::canonicalize(base.join(name)).unwrap();
            let worktree = worktree.to_string_lossy().into_owned();
            assert!(
                discovered.iter().any(|candidate| candidate == &worktree),
                "worktree {name} missing from {discovered:?}"
            );
            let nested = format!("{worktree}/crates");
            assert!(
                discovered.iter().any(|candidate| candidate == &nested),
                "nested folder of {name} missing from {discovered:?}"
            );
        }
        assert!(
            discovered.len() >= 10,
            "expected the cwd, the main checkout, and each worktree plus its nested folder: {discovered:?}"
        );
        let mut expected = std::collections::HashSet::new();
        for (index, candidate) in discovered.iter().enumerate() {
            let id = format!("sib-{index:02}");
            write_resume_summary(&home, candidate, &id);
            expected.insert(id);
        }
        for index in 0..8 {
            write_resume_summary(
                &home,
                &format!("/unrelated/noise-{index}"),
                &format!("noise-{index:02}"),
            );
        }
        let loads = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let probe = std::sync::Arc::clone(&loads);
        let lanes = crate::session::persistence::SESSION_LIST_ROOT
            .scope(
                home,
                crate::session::storage::relocation::index_load_probe::INDEX_LOAD_PROBE.scope(
                    probe,
                    fetch_lanes(
                        None,
                        Some(cwd_str.as_str()),
                        CwdScope::WithSiblings,
                        None,
                        100,
                        HeadlessPolicy::Include,
                    ),
                ),
            )
            .await;
        let got: std::collections::HashSet<String> = lanes
            .local
            .iter()
            .map(|summary| summary.info.id.0.as_ref().to_owned())
            .collect();
        assert_eq!(
            got, expected,
            "sibling resume list must include every worktree cwd and no unrelated folder"
        );
        assert_eq!(
            loads.load(std::sync::atomic::Ordering::SeqCst),
            1,
            "session index walks for {} sibling cwds",
            discovered.len()
        );
    }
}
