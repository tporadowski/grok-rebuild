use anyhow::Result;

fn outln(line: impl std::fmt::Display) -> Result<()> {
    // `println!` panics when stdout closes (`grok sessions | head`) or the device is full.
    Ok(crate::util::println_stdout(line)?)
}
use clap::Subcommand;
use xai_grok_login::{AuthManager, try_ensure_fresh_auth};
use xai_grok_shell::agent::config::Config as AgentConfig;
use xai_grok_shell::session::merge::MergedSession;
use xai_grok_shell::util::grok_home::grok_home;
#[derive(Debug, clap::Args, Clone)]
pub struct SessionsArgs {
    #[command(subcommand)]
    command: SessionsCommand,
}

#[derive(Debug, Subcommand, Clone)]
enum SessionsCommand {
    /// List recent sessions (same as search with no query)
    List {
        /// Maximum number of sessions to show
        #[arg(short = 'n', long, default_value = "20")]
        limit: usize,
    },
    /// Search sessions by keyword
    Search {
        /// Search query (searches summaries and first prompts).
        query: String,
        /// Maximum number of sessions to show
        #[arg(short = 'n', long, default_value = "20")]
        limit: usize,
    },
    /// Permanently delete a session from history
    Delete {
        /// Session id to delete.
        id: String,
    },
}

pub async fn run(args: SessionsArgs, agent_config: &AgentConfig) -> Result<()> {
    // Best-effort only: never force an interactive public login here. Enterprise deployments may configure only a
    // deployment_key and a custom xai_api_base_url. Otherwise we still proceed so the SessionRegistryClient can use
    // the deployment_key when talking to the custom proxy.
    let auth = try_ensure_fresh_auth(
        &agent_config.grok_com_config,
        agent_config.endpoints.proxy_url(),
    )
    .await;

    let auth_manager = std::sync::Arc::new(AuthManager::new_with_proxy_base_url(
        &grok_home(),
        agent_config.grok_com_config.clone(),
        agent_config.endpoints.proxy_url(),
    ));

    let client = xai_grok_shell::agent::session_registry_client::SessionRegistryClient::new(
        agent_config.endpoints.proxy_url(),
        String::new(),
    )
    .with_deployment_key(agent_config.endpoints.deployment_key.clone())
    .with_alpha_test_key(agent_config.endpoints.alpha_test_key.clone())
    .with_auth(auth_manager.clone());

    let cwd = std::env::current_dir().unwrap_or_else(|_| ".".into());

    match args.command {
        SessionsCommand::List { limit } => {
            let cwd_text;
            let cwd_filter = match cwd.to_str() {
                Some(text) => Some(text),
                None => {
                    cwd_text = cwd.to_string_lossy().into_owned();
                    Some(cwd_text.as_str())
                }
            };
            let sessions = xai_grok_shell::session::merge::fetch_merged(
                Some(&client),
                cwd_filter,
                xai_grok_shell::session::merge::CwdScope::WithSiblings,
                None,
                limit,
                // The CLI listing is an inventory, not the resume picker.
                xai_grok_shell::session::visibility::HeadlessPolicy::Include,
            )
            .await;
            print_sessions_grouped(&sessions)?;
        }
        SessionsCommand::Search { query, limit } => {
            use std::collections::HashSet;
            use xai_grok_shell::session::merge::REMOTE_TIMEOUT;
            use xai_grok_shell::session::storage::search::{
                IndexDecision, SessionSearchRequest, execute_search,
            };

            // Search is the only subcommand that reads the index, so it is the only one to start one
            let search = xai_grok_shell::session::storage::search::start_if_enabled(agent_config);

            let req = SessionSearchRequest {
                query,
                cwd: Some(cwd.to_string_lossy().to_string()),
                limit,
                offset: 0,
                include_content: true,
            };
            let root = grok_home();

            let remote_limit = (limit * 3).max(100) as i64;
            let (local_resp, remote_results) = tokio::join!(
                execute_search(IndexDecision::settled(&search), &root, &req),
                async {
                    tokio::time::timeout(
                        REMOTE_TIMEOUT,
                        client.search(Some(&req.query), remote_limit),
                    )
                    .await
                    .unwrap_or_else(|_| {
                        eprintln!("warning: remote session search timed out");
                        Ok(Vec::new())
                    })
                    .unwrap_or_else(|e| {
                        eprintln!("warning: remote session search failed: {e}");
                        Vec::new()
                    })
                }
            );

            let resp = local_resp?;
            if let Some(by) = search.off_reason() {
                eprintln!(
                    "warning: local session search is off ({by}); searched remote sessions only."
                );
            }
            let local_ids: HashSet<&str> =
                resp.results.iter().map(|r| r.session_id.as_str()).collect();

            for hit in &resp.results {
                let title = display_search_title(&hit.title);
                let snippet = clean_session_snippet(hit.snippet.as_deref().unwrap_or(""));
                let time = format_local_search_time(hit.updated_at_unix);
                outln(format!(
                    "{} (score: {:.2})  {}\n  {}\n  {}",
                    hit.session_id,
                    hit.score,
                    time,
                    title,
                    snippet
                ))?;
            }

            let remaining = limit.saturating_sub(resp.results.len());
            let mut remote_shown = 0usize;
            for r in &remote_results {
                if remote_shown >= remaining {
                    break;
                }
                if local_ids.contains(r.session_id.as_str()) {
                    continue;
                }
                let title = display_search_title(&r.summary);
                let time = chrono::DateTime::parse_from_rfc3339(&r.updated_at)
                    .map(|dt| {
                        dt.with_timezone(&chrono::Local)
                            .format("%b %d, %l:%M%P")
                            .to_string()
                    })
                    .unwrap_or_default();
                let raw_snippet: String = r
                    .first_prompt
                    .as_deref()
                    .unwrap_or("")
                    .chars()
                    .take(80)
                    .collect();
                let snippet = clean_session_snippet(&raw_snippet);
                outln(format!(
                    "{} (remote)  {}\n  {}\n  {}",
                    r.session_id, time, title, snippet
                ))?;
                remote_shown += 1;
            }

            outln(format!("\nTotal: {}", resp.results.len() + remote_shown))?;
        }
        SessionsCommand::Delete { id } => {
            // Always attempt the remote delete when authenticated and not ZDR; `list` and `search` likewise query remote
            // unconditionally. Gating on storage mode is impossible here: the CLI builds config without remote settings. ZDR
            // teams never upload, so there is nothing remote to delete.
            let needs_remote = auth.as_ref().is_some_and(|a| !a.is_zdr_team());

            // Pass `cwd = None` so the session is found by id regardless of which workspace it was created in
            // The local delete still uses the resolved per-session cwd
            // No search handle: the eviction inside prunes the row from another process's index, so a delete never needs one of its own
            let deletion = xai_grok_shell::session::persistence::delete_session_history(
                &id,
                None,
                needs_remote,
                auth_manager.clone(),
                None,
            )
            .await?;

            if deletion.any_removed() {
                outln(format!("Deleted session {id}"))?;
            } else {
                outln(format!("No session found with id {id}."))?;
            }
        }
    }

    Ok(())
}

/// The placeholder every session listing shows for a blank title
pub(crate) fn summary_or_untitled(title: &str) -> &str {
    if title.trim().is_empty() {
        "(untitled)"
    } else {
        title
    }
}

/// List and search titles. CSI (`ESC [ … final`) and OSC (`ESC ] … BEL` or ST)
/// are removed first. A newline then becomes U+FFFD, tab and CR become a space,
/// DEL and bidi overrides become U+FFFD, and other C0/C1 controls are dropped.
/// Ends are trimmed. Ordinary spaces in the middle stay.
fn clean_session_title(raw: &str) -> String {
    let stripped = strip_esc_sequences(raw);
    let mut out = String::with_capacity(stripped.len());
    for c in stripped.chars() {
        match c {
            '\n' => out.push('\u{FFFD}'),
            '\t' | '\r' => out.push(' '),
            other => {
                if let Some(mapped) = map_session_char(other) {
                    out.push(mapped);
                }
            }
        }
    }
    out.trim().to_string()
}

/// One search snippet line. Same as [`clean_session_title`], except a newline
/// becomes a space, and a run that contains a newline, tab, or CR collapses to
/// one space. A run of only U+0020 is kept. FTS `[match]` markers stay.
fn clean_session_snippet(raw: &str) -> String {
    let stripped = strip_esc_sequences(raw);
    let mut out = String::with_capacity(stripped.len());
    let mut spaces = 0usize;
    let mut dirty = false;
    for c in stripped.chars() {
        match c {
            '\n' | '\t' | '\r' => {
                dirty = true;
                spaces += 1;
            }
            ' ' => spaces += 1,
            other => {
                flush_snippet_run(&mut out, &mut spaces, &mut dirty);
                if let Some(mapped) = map_session_char(other) {
                    out.push(mapped);
                }
            }
        }
    }
    flush_snippet_run(&mut out, &mut spaces, &mut dirty);
    out.trim().to_string()
}

fn flush_snippet_run(out: &mut String, spaces: &mut usize, dirty: &mut bool) {
    if *spaces == 0 {
        *dirty = false;
        return;
    }
    if *dirty {
        out.push(' ');
    } else {
        out.extend(std::iter::repeat(' ').take(*spaces));
    }
    *spaces = 0;
    *dirty = false;
}

fn display_search_title(raw: &str) -> String {
    let cleaned = clean_session_title(raw);
    summary_or_untitled(&cleaned).to_string()
}

/// Unix epoch is an absent imported date, not an activity time in 1970.
fn format_local_search_time(updated_at_unix: i64) -> String {
    if updated_at_unix == 0 {
        return String::new();
    }
    chrono::DateTime::from_timestamp(updated_at_unix, 0)
        .map(|dt| {
            dt.with_timezone(&chrono::Local)
                .format("%b %d, %l:%M%P")
                .to_string()
        })
        .unwrap_or_default()
}

fn session_list_summary(session: &MergedSession) -> String {
    let raw = if !session.summary.is_empty() {
        session.summary.clone()
    } else if let Some(line) = session
        .first_prompt
        .as_deref()
        .and_then(|text| text.lines().find(|line| !line.trim().is_empty()))
    {
        line.to_string()
    } else {
        return "(no summary)".to_string();
    };
    let cleaned = clean_session_title(&raw);
    let title = if cleaned.is_empty() {
        "(no summary)".to_string()
    } else {
        cleaned
    };
    // A title written before the first turn replaces the empty-session label.
    // The branch the session was created on still belongs on that row.
    if session.num_messages == 0
        && let Some(branch) = session
            .branch
            .as_deref()
            .map(str::trim)
            .filter(|branch| !branch.is_empty())
        && !title.contains(branch)
    {
        format!("{title} ({branch})")
    } else {
        title
    }
}

/// Drop ESC-introduced CSI and OSC. An 8-bit C1 CSI (`U+009B`) is left for the
/// character map, which drops the C1 and keeps the following text.
fn strip_esc_sequences(input: &str) -> String {
    let chars: Vec<char> = input.chars().collect();
    let mut out = String::with_capacity(input.len());
    let mut i = 0usize;
    while i < chars.len() {
        let Some(c) = chars.get(i).copied() else {
            break;
        };
        if c == '\u{1b}' {
            match chars.get(i + 1).copied() {
                Some('[') => {
                    i += 2;
                    while let Some(n) = chars.get(i).copied() {
                        i += 1;
                        if ('\u{40}'..='\u{7e}').contains(&n) {
                            break;
                        }
                    }
                    continue;
                }
                Some(']') => {
                    i += 2;
                    while let Some(n) = chars.get(i).copied() {
                        if n == '\u{7}' {
                            i += 1;
                            break;
                        }
                        if n == '\u{1b}' {
                            if chars.get(i + 1).copied() == Some('\\') {
                                i += 2;
                            }
                            break;
                        }
                        i += 1;
                    }
                    continue;
                }
                _ => {}
            }
        }
        out.push(c);
        i += 1;
    }
    out
}

/// DEL and bidi/isolate overrides become U+FFFD. Other C0 and C1 controls are dropped.
fn map_session_char(c: char) -> Option<char> {
    match c {
        '\u{7f}' => Some('\u{FFFD}'),
        '\u{200E}' | '\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}' => {
            Some('\u{FFFD}')
        }
        c if is_dropped_control(c) => None,
        c => Some(c),
    }
}

fn is_dropped_control(c: char) -> bool {
    matches!(c as u32, 0x00..=0x1F | 0x80..=0x9F)
}

const SESSION_ID_WIDTH: usize = 36;
const DATE_WIDTH: usize = 10;
const STATUS_WIDTH: usize = 10;
const SUMMARY_WIDTH: usize = 50;

/// First `DATE_WIDTH` bytes of an ISO timestamp, which is the calendar date.
/// A slice that would split a character keeps the original string.
fn session_date_cell(ts: &str) -> &str {
    ts.get(..ts.len().min(DATE_WIDTH)).unwrap_or(ts)
}

/// One sessions-table row. Cells that would paint past their column end in `…`
/// and stay inside that many terminal columns. The date prefix stays a cut of
/// the timestamp, with no ellipsis, so `2026-11-13T12:00:00Z` still reads `2026-11-13`.
fn format_session_row(
    session_id: &str,
    created_at: &str,
    updated_at: &str,
    source: &str,
    summary: &str,
) -> String {
    format!(
        "{}  {}  {}  {}  {}",
        crate::util::truncate_to_width(session_id, SESSION_ID_WIDTH),
        session_date_cell(created_at),
        session_date_cell(updated_at),
        crate::util::truncate_to_width(source, STATUS_WIDTH),
        crate::util::truncate_to_width(summary, SUMMARY_WIDTH),
    )
}

/// Print sessions grouped by worktree label, preserving the original table format with a `Label: <label>` header before each group.
fn print_sessions_grouped(sessions: &[MergedSession]) -> Result<()> {
    if sessions.is_empty() {
        return outln("No sessions found.");
    }

    // Group by worktree_label, sort alphabetically, None last.
    let mut groups: std::collections::BTreeMap<Option<&str>, Vec<&MergedSession>> =
        std::collections::BTreeMap::new();
    for s in sessions {
        groups
            .entry(s.worktree_label.as_deref())
            .or_default()
            .push(s);
    }

    let header = format!(
        "{:<SESSION_ID_WIDTH$}  {:<DATE_WIDTH$}  {:<DATE_WIDTH$}  {:<STATUS_WIDTH$}  {}",
        "SESSION ID", "CREATED", "UPDATED", "STATUS", "SUMMARY"
    );

    // Labeled groups first (alphabetical), then unlabeled last.
    let none_group = groups.remove(&None);
    let print_group = |label_line: &str, members: &[&MergedSession]| -> Result<()> {
        outln(format!("\n{label_line}"))?;
        outln(&header)?;
        for s in members {
            outln(format_session_row(
                &s.session_id,
                &s.created_at,
                &s.updated_at,
                &s.source,
                &session_list_summary(s),
            ))?;
        }
        Ok(())
    };

    for (label, members) in &groups {
        let line = format!("Label: {}", label.unwrap_or(""));
        print_group(&line, members)?;
    }
    if let Some(members) = &none_group {
        print_group("(no label)", members)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn summary_cell(row: &str) -> &str {
        row.rsplit_once("  ")
            .map(|(_, summary)| summary)
            .unwrap_or(row)
    }

    #[test]
    fn titled_session_before_the_first_turn_lists_its_branch() {
        let session = MergedSession {
            summary: "Ship the list".into(),
            num_messages: 0,
            branch: Some("feature/list".into()),
            ..MergedSession::default()
        };
        let shown = session_list_summary(&session);
        assert!(shown.contains("Ship the list"), "{shown}");
        assert!(shown.contains("feature/list"), "{shown}");

        let mut started = session.clone();
        started.num_messages = 1;
        assert_eq!(session_list_summary(&started), "Ship the list");
    }

    #[test]
    fn session_summary_stays_within_display_columns_and_uses_one_ellipsis() {
        let ascii = format_session_row(
            "id",
            "2026-11-13T12:00:00Z",
            "2026-11-13T12:00:00Z",
            "local",
            "hello",
        );
        assert!(ascii.contains("2026-11-13"));
        assert!(!ascii.contains('…'));
        assert!(ascii.ends_with("hello"));

        let fifty = "a".repeat(SUMMARY_WIDTH);
        let exact = format_session_row("id", "2026-11-13", "2026-11-13", "local", &fifty);
        assert!(summary_cell(&exact) == fifty.as_str());

        let wide = "日本語".repeat(20);
        let row = format_session_row("id", "2026-11-13", "2026-11-13", "both", &wide);
        let summary = summary_cell(&row);
        assert!(summary.ends_with('…'), "{summary}");
        assert!(crate::util::display_columns(summary) <= SUMMARY_WIDTH);
        assert!(!summary.contains(&wide));

        let warning = format!("{}abcd", "\u{26A0}\u{FE0F}".repeat(SUMMARY_WIDTH));
        let emoji_row = format_session_row("id", "d", "d", "local", &warning);
        let emoji = summary_cell(&emoji_row);
        assert!(emoji.ends_with('…'), "{emoji}");
        assert!(crate::util::display_columns(emoji) <= SUMMARY_WIDTH);
    }

    #[test]
    fn session_id_and_status_cut_with_the_same_ellipsis() {
        let id = format_session_row(&"あ".repeat(40), "2026-11-13", "2026-11-13", "remote", "s");
        let shown_id = id.split("  ").next().unwrap_or("");
        assert!(shown_id.ends_with('…'), "{shown_id}");
        assert!(crate::util::display_columns(shown_id) <= SESSION_ID_WIDTH);

        let status = format_session_row("id", "2026-11-13", "2026-11-13", "ステータス値", "s");
        let cells: Vec<&str> = status.split("  ").collect();
        let source = cells.get(3).copied().unwrap_or("");
        assert!(source.ends_with('…'), "{status}");
        assert!(crate::util::display_columns(source) <= STATUS_WIDTH);
    }

    #[test]
    fn absent_search_time_is_blank() {
        assert_eq!(format_local_search_time(0), "");
        assert!(!format_local_search_time(1_700_000_000).is_empty());
    }

    #[test]
    fn session_titles_and_snippets_clean_controls_onto_one_line() {
        assert_eq!(clean_session_title("NL\nX"), "NL\u{FFFD}X");
        assert_eq!(clean_session_title("TAB\tX"), "TAB X");
        assert_eq!(clean_session_title("CR\rX"), "CR X");
        assert_eq!(clean_session_title("SP  X"), "SP  X");
        assert_eq!(clean_session_title("AN \u{1b}[31mred\u{1b}[0m"), "AN red");
        assert_eq!(clean_session_title("OSC \u{1b}]0;PWN\u{7}Z"), "OSC Z");
        assert_eq!(clean_session_title("OSC \u{1b}]0;PWN\u{1b}\\Z"), "OSC Z");
        assert_eq!(clean_session_title("BI \u{202e}X"), "BI \u{FFFD}X");
        assert_eq!(clean_session_title("BEL \u{7}X"), "BEL X");
        assert_eq!(clean_session_title("  LEAD"), "LEAD");
        assert_eq!(clean_session_title("TRAIL   "), "TRAIL");
        assert_eq!(clean_session_title("NN\n\nX"), "NN\u{FFFD}\u{FFFD}X");
        assert_eq!(clean_session_title("MIX\n\t \rX"), "MIX\u{FFFD}   X");
        assert_eq!(clean_session_title("C1 \u{9b}[31mX"), "C1 [31mX");
        assert_eq!(clean_session_title("DEL \u{7f}X"), "DEL \u{FFFD}X");
        assert_eq!(clean_session_title("ZW \u{200b}X"), "ZW \u{200b}X");
        assert_eq!(clean_session_title("FE \u{200e}X"), "FE \u{FFFD}X");
        assert_eq!(clean_session_title("RLM \u{200f}X"), "RLM \u{FFFD}X");
        assert_eq!(clean_session_title("LRO \u{202a}X"), "LRO \u{FFFD}X");
        assert_eq!(clean_session_title("LRI \u{2066}X"), "LRI \u{FFFD}X");
        assert_eq!(clean_session_title("PDI \u{2069}X"), "PDI \u{FFFD}X");
        assert_eq!(clean_session_title("NUL\u{0}X"), "NULX");
        assert_eq!(clean_session_title("SOH\u{1}X"), "SOHX");
        assert_eq!(clean_session_title("BS\u{8}X"), "BSX");
        assert_eq!(clean_session_title("VT\u{b}X"), "VTX");
        assert_eq!(clean_session_title("FF\u{c}X"), "FFX");
        assert_eq!(clean_session_title("ESC\u{1b}X"), "ESCX");
        assert_eq!(clean_session_title("C1B\u{9c}X"), "C1BX");
        assert_eq!(
            clean_session_title(
                "Title **bold** `code`\nline2\t[link](http://example.com) \u{1b}[31mred\u{1b}[0m <b>html</b> \u{202e}RTL"
            ),
            "Title **bold** `code`\u{FFFD}line2 [link](http://example.com) red <b>html</b> \u{FFFD}RTL"
        );
        assert_eq!(display_search_title("   "), "(untitled)");
        assert_eq!(display_search_title("BEL \u{7}X"), "BEL X");

        assert_eq!(
            clean_session_snippet("find [zephyrA]\nnext\n\n\n\n"),
            "find [zephyrA] next"
        );
        assert_eq!(
            clean_session_snippet("find [zephyrK]\n\nX\n\n\n\n"),
            "find [zephyrK] X"
        );
        assert_eq!(
            clean_session_snippet("find [zephyrD]  next\n\n\n\n"),
            "find [zephyrD]  next"
        );
        assert_eq!(
            clean_session_snippet("find [zephyrL]\n\t \rX\n\n\n\n"),
            "find [zephyrL] X"
        );
        assert_eq!(
            clean_session_snippet("find [zephyrE] \u{1b}[32mgreen\u{1b}[0m"),
            "find [zephyrE] green"
        );
        assert_eq!(
            clean_session_snippet("find [zephyrF] \u{1b}]0;PWN\u{7}Z"),
            "find [zephyrF] Z"
        );
        assert_eq!(
            clean_session_snippet("find [zephyrG] \u{202e}X"),
            "find [zephyrG] \u{FFFD}X"
        );
        assert_eq!(clean_session_snippet("find [zephyrH] \u{7}X"), "find [zephyrH] X");
        assert_eq!(
            clean_session_snippet("find [zephyrN] \u{7f}X"),
            "find [zephyrN] \u{FFFD}X"
        );
        assert_eq!(
            clean_session_snippet(
                "Please find [zephyrtoken] in\n**markdown**\t<tag> and \u{1b}[32mgreen\u{1b}[0m text"
            ),
            "Please find [zephyrtoken] in **markdown** <tag> and green text"
        );
        assert_eq!(clean_session_snippet(" \u{7}"), "");

        let row = format_session_row(
            "id",
            "2026-12-01",
            "2026-12-01",
            "local",
            &clean_session_title("NL\nX"),
        );
        assert!(!row.contains('\n'), "{row}");
        assert!(row.contains("NL\u{FFFD}X"), "{row}");

        let mut session = xai_grok_shell::session::merge::MergedSession::default();
        session.summary = "NL\nX".to_string();
        assert_eq!(session_list_summary(&session), "NL\u{FFFD}X");
        session.summary.clear();
        session.first_prompt = Some("\n\n  hi\tthere \n".to_string());
        assert_eq!(session_list_summary(&session), "hi there");
        session.first_prompt = Some("\u{7}".to_string());
        assert_eq!(session_list_summary(&session), "(no summary)");
    }
}
