# Upstream port plan: 1.0.46 through 1.0.120

Living tracker for bringing this fork from package version **1.0.45** up to the behavior described in the official release notes. The port through **1.0.120** is stamped. The port through **1.0.87** (15 November 2026; stable on the 15 November 2026 fetch was still 1.0.77) was stamped on that earlier fetch. On 13 November 2026 the alpha channel pointed at **1.0.85** and stable at **1.0.77**, and this plan now includes 1.0.85 from that alpha fetch. On 14 November 2026 alpha pointed at **1.0.86**. On 15 November 2026 alpha pointed at **1.0.87**, and this plan now includes 1.0.87 from that fetch. On 17 November 2026 alpha and stable both pointed at **1.0.88**, and this plan now includes 1.0.88 from that alpha fetch. On 18 November 2026 alpha pointed at **1.0.90** and stable at **1.0.89**, and this plan now includes 1.0.89 and 1.0.90 from that alpha fetch. On 19 November 2026 alpha pointed at **1.0.91** and stable was still **1.0.89**, and this plan now includes 1.0.91 from that alpha fetch. On 23 November 2026 alpha pointed at **1.0.93** and stable at **1.0.92**, and this plan now includes 1.0.92 and 1.0.93 from that alpha fetch. On 29 November 2026 alpha pointed at **1.0.94** and stable at **1.0.92**, and this plan now includes 1.0.94 from that alpha fetch. On 19 December 2026 alpha pointed at **1.0.117** and stable at **1.0.116**, and this plan now includes 1.0.95 through 1.0.117 from that alpha fetch. On 23 December 2026 alpha pointed at **1.0.119** and stable at **1.0.116**, and this plan now includes 1.0.118 and 1.0.119 from that alpha fetch. On 24 December 2026 alpha pointed at **1.0.120** and stable at **1.0.116**, and this plan now includes 1.0.120 from that alpha fetch. The 12 November 2026 fetch had added 1.0.79 through 1.0.84. Public GitHub `xai-org/grok-build` stopped at the 29 September 2026 sync.

This approval **adds this document to the repo**. It does not start the port. A later session executes it when asked to run the upstream port plan.

Repo path after approval: `docs/upstream-port/PLAN.md`. This file is the only progress tracker and the only decision log. Do not open a second plan.

## How a later session runs this

1. Read this file from the top through the decision log. Trust decisions already recorded. Do not reopen them.
2. Work waves in this order: W1, W2, W3, W6, W4, W5, W7, W8, W9, W10, W11, W12, W13, W14, W15, then W16.
3. One wave per session. Inside W14 and W15, stop at the next version boundary after the version you started, so a session stays the size of one release's leftovers. Do not start the next wave in the same session.
4. Take the next `pending` item in that wave, in the catalog order below.
5. Search this tree before writing code. Set the item status using the policy in the next section. Update the status word in the catalog in the same change as the code.
6. Append a decision whenever the note does not map cleanly onto the code, whenever a fork behavior is touched, and whenever an item is `deferred` or `already`. Skip the log only for a straightforward implementation that matches the note.
7. Commit the code and the tracker together. Subject: `port: <id> <few words>`. One commit per item, or one commit for a tight cluster in the same function. Do not commit official binaries, `/tmp/grok-rea`, or a version bump.
8. Test the crate you changed: `cargo test -p <crate> -- <filter>`. Cargo takes one filter before `--`. Extra names go after `--`. Run from the crate that owns the test.
9. This is a terminal app. Do not use a browser to verify it. Use unit tests, and a pty scenario in `xai-grok-pager-pty-harness` only when the note is about keys, focus, or layout and there is no unit seam.
10. At the end of the session, refresh the summary counts, set **Next**, and write what the next session should pick up. Stop there.

Do not ask the user about a choice this policy already covers. Stop the session only when a change would remove a protected fork behavior or when continuing would invent a network protocol. Record `deferred` and move to the next item in those cases; do not block the wave.

If alpha has moved past 1.0.78, fetch `https://x.ai/cli/changelogs/<version>.external.md` for each new version and append new catalog rows. Do not rewrite rows that are already `done`, `already`, or `skipped`. A later note that reverses a `done` item becomes a new row, and the old row stays `done` with a decision pointing at the new row.

## Status words

| Status | Meaning |
|---|---|
| `pending` | Not started. |
| `in_progress` | This session is in the middle of it. Clear this before ending the session. |
| `done` | Implemented and tested in this tree. |
| `already` | The final behavior is already in this tree. Cite the file in the decision log. Do not rewrite it. |
| `skipped` | Do not implement. The reason is the flag and the decision log. |
| `deferred` | Real work, but this tree cannot do it faithfully. Say what is missing. |

## Decisions you take while executing

Search first. Then pick one outcome. Record it.

- **Already.** The final behavior from the latest note is present. Mark `already`. Do not rebuild an earlier version of it.
- **Partial.** An earlier form is present. Change it to the final note. The catalog row is that final behavior, not the intermediate one.
- **Absent.** Implement it in the module that already owns the nearest behavior. Match the surrounding style. No new crate, no new framework.
- **Cannot find it.** If a bug note names a symptom and the code path does not exist, mark `deferred` with what you searched. Do not invent a bug to fix. Feature notes still get implemented when the subsystem exists.
- **Unspecified.** `Minor bug fixes` and any note that does not describe an observable behavior stay `skipped`.
- **Superseded.** A later note replaced it. The skip list below is closed. If you discover another reversal, mark the earlier row `skipped`, point `covered` at the later id, and record a decision. Implement the later row only.
- **External.** Plan-usage APIs, Cursor cloud pool wire protocol, and any other service this tree does not already speak are `deferred`. Do not invent the protocol. If the client code for that call already exists, wire the note to it.
- **Fork conflict.** The protected list below wins over a note that would delete it. Adapt the upstream behavior around it and record the choice. The known compatible case is folder trust: trusted plugin hooks still register at session start (this fork), and an untrusted folder still runs only managed hooks (1.0.64).
- **Windows or macOS only.** Implement shared code. Run the Linux tests. Record that the platform itself was not verified.
- **Two notes disagree.** The higher version wins. Both ids go in the decision.
- **Wrong wave.** Fix the wave field and record it. Do not force the change into the wrong subsystem.

Never decompile the official `grok` binary and never paste recovered pseudocode into this repo. The notes and this source are the inputs.

## Decisions already made

Append new entries as `D-019`, `D-020`, and so on. Do not renumber.

### D-625 — Package version 1.0.120

The package version and the embedded changelog now include 1.0.120. `/release-notes` still prepends CDN `# ` sections whose headings are absent from that file. Every 1.0.120 row is terminal. Deferred rows stay out of the official GitHub section. There is no pending row.

### D-624 — The 1.0.120 system prompt was not written

Signed-out `grok-1.0.120` `--version` printed `grok 1.0.120 (c3499a3eb6d0)`. `auth.json` in the grok home is not a readable file, so it was not copied. The run exited with "Not signed in" and did not write `system_prompt.txt`. `templates/prompt.md` and `built_in_user_rules()` stay as they are. There is no pending row.

### D-623 — Package version 1.0.119

The package version and the embedded changelog now include 1.0.119. `/release-notes` still prepends CDN `# ` sections whose headings are absent from that file. Every 1.0.119 row is terminal. Deferred rows stay out of the official GitHub section. There is no pending row.

### D-622 — The 1.0.119 system prompt was not written

Signed-out `grok-1.0.119` `--version` printed `grok 1.0.119 (f3ac88c6cbf8)`. `auth.json` in the grok home is not a readable file, so it was not copied. The run exited with "Not signed in" and did not write `system_prompt.txt`. `templates/prompt.md` and `built_in_user_rules()` stay as they are. The next pending row is `v119-x01`.

### D-621 — Package version 1.0.118

The package version and the embedded changelog now include 1.0.118. `/release-notes` still prepends CDN `# ` sections whose headings are absent from that file. Every 1.0.118 row is terminal. Deferred rows stay out of the official GitHub section. The next pending row is `v119-x01`.

### D-620 — The 1.0.118 system prompt was not written

Signed-out `grok-1.0.118` `--version` printed `grok 1.0.118 (679acdc20aa7)`. `auth.json` in the grok home is not a readable file, so it was not copied. The run exited with "Not signed in" and did not write `system_prompt.txt`. `templates/prompt.md` and `built_in_user_rules()` stay as they are.

### D-619 — Alpha 1.0.120

On 24 December 2026 alpha was 1.0.120 and stable was 1.0.116. The package was 1.0.117, with `v1.0.117` on the fork. `1.0.120.external.md` and `.json` returned 200. The markdown file has only its own `# ` heading. The JSON list has the same descriptions and categories, with no breaking changes, but not in markdown order. The catalog follows the markdown.

1.0.120 adds 10 (0 pending, 0 already, 0 skipped, 10 deferred).

No session sidebar (D-606, D-362): `v120-f01`, `v120-f03`, `v120-x01`. No model mode beside reasoning effort. `/effort` takes one level, `--effort` resolves a level or a menu id onto `ReasoningEffort`, and `DeferredModelSwitch` has no mode field: `v120-f02`, `v120-f04`, `v120-f05`, `v120-x02`. No reaction hint under a prompt: `v120-f06`. No project on the welcome menu (`session_menu_rows` is resume, worktree, changelog, quit), and Ctrl+T is the todos pane: `v120-f07`. Session listing reads session files (`list_sessions` in `xai-grok-shell` jsonl storage), and the note does not say which reads to drop: `v120-p01`. None of these notes remove a protected fork behavior. `v120-f06` is W9 and `v120-f07` is W8 as a guess. The next pending row stays `v118-x01`.

### D-618 — Package version 1.0.117

The package version and the embedded changelog now include 1.0.117. `/release-notes` still prepends CDN `# ` sections whose headings are absent from that file. The only 1.0.117 row, `v117-x01`, stays deferred, so the GitHub Release does not publish that official section. The next pending row is `v118-x01`.

### D-617 — The 1.0.117 system prompt was not written

Signed-out `grok-1.0.117` `--version` printed `grok 1.0.117 (0255166865f1)`. `auth.json` is present in the grok home but not readable, so it was not copied. The run exited with "Not signed in" and did not write `system_prompt.txt`. `templates/prompt.md` and `built_in_user_rules()` stay as they are. The only 1.0.117 row, `v117-x01`, is already deferred.

### D-616 — Package version 1.0.116

The package version and the embedded changelog now include 1.0.116. `/release-notes` still prepends CDN `# ` sections whose headings are absent from that file. Every 1.0.116 row is terminal. Deferred rows stay out of the official GitHub section. The next pending row is `v118-x01`, after the 1.0.117 stamp.

### D-615 — A `[Copy]` row is not a cursor stop

`v116-x03`. In the code viewer, `ContentLine::is_selectable` is false for a `[Copy]` row, and `select_next` skips it. The plan viewer's `[Copy]` is a footer button, not a list row. A click there hits the button. Mermaid affordance rows in that viewer were already not selectable. The next pending row is `v116-x04`.

### D-614 — Windows console input keeps Ctrl+Z and Unicode keys

`v116-x05`. `windows_console_input_mode` clears processed input, so Ctrl+Z is a key instead of EOF, and clears virtual-terminal input, so a non-ASCII key stays a Unicode event. `configure_windows_console` applies that mode to stdin and sets the input code page to UTF-8. Window-resize input stays. Windows itself was not run. The next pending row is `v116-x02`.

### D-613 — The 1.0.116 system prompt was not written

Signed-out `grok-1.0.116` `--version` printed `grok 1.0.116 (d45bc0d81417)`. `auth.json` is present in the grok home but not readable, so it was not copied. The run exited with "Not signed in" and did not write `system_prompt.txt`. `templates/prompt.md` and `built_in_user_rules()` stay as they are. The next pending row is `v116-x05`.

### D-612 — Package version 1.0.115

The package version and the embedded changelog now include 1.0.115. `/release-notes` still prepends CDN `# ` sections whose headings are absent from that file. Every 1.0.115 row is terminal. Deferred rows stay out of the official GitHub section. The next pending row is `v116-x05`.

### D-611 — Typed compact has no paginated history page

`v115-x04`. A typed `/compact` is already a host-turn echo (`persist_typed_compact_prompt` in `crates/codegen/xai-grok-shell/src/session/acp_session_impl/turn.rs`) and reload paints that row. Session-list pagination is a different list. Nothing pages a session's turns, and nothing drops a `/compact` because the oldest turn on a page had no prompt. The next pending row is `v116-x05` after the 1.0.115 stamp.

### D-610 — No config-rule paste scan skips backticks

`v115-x03`. Secret text is redacted by `redact_secrets` in `crates/codegen/xai-grok-secrets/src/sanitizer.rs`. A backtick is already a boundary, so a key or token inside markup still matches. Nothing else scans pasted config rules for keys or tokens, and the note does not name the warning or the rule field. The next pending row is `v115-x04`.

### D-609 — No launcher mirror to stop waiting on

`v115-x01`. `grok update` downloads from `https://x.ai/cli`, then from the GCS fallback when that host cannot be reached (`CLI_BASE_URLS` in `crates/codegen/xai-grok-update/src/version.rs`). The download client already bounds a request at 20 minutes (`DOWNLOAD_REQUEST_TIMEOUT`). Nothing in this tree names a launcher mirror. Shortening that budget or adding another host would invent the hang the note does not describe. The next pending row is `v115-x03`.

### D-608 — There is no Windows Grok launcher here

`v115-x02`. This tree ships `grok` as the pager binary. Nothing names a separate Windows launcher or a state folder that launcher owns. `windows_payload` installs grove hooks and MinGit and treats a missing payload as best-effort; that is not a launcher state folder. There is no error to report and no continue-past-failure path to close. The next pending row is `v115-x01`.

### D-607 — The 1.0.115 system prompt was not written

Signed-out `grok-1.0.115` `--version` printed `grok 1.0.115 (f90fb72b7fc7)`. `auth.json` is present in the grok home but not readable, so it was not copied. The run exited with "Not signed in" and did not write `system_prompt.txt`. `templates/prompt.md` and `built_in_user_rules()` stay as they are. The next pending row is `v115-x02`.

### D-606 — Alpha 1.0.118 and 1.0.119

On 23 December 2026 alpha was 1.0.119 and stable was 1.0.116. The package was 1.0.114. `1.0.118.external.md` and `.json`, and the same for 1.0.119, returned 200. Each markdown file has only its own `# ` heading. Each JSON list has the same descriptions and categories as that version's markdown, with no breaking changes, but not in markdown order. The catalog follows the markdown.

1.0.118 adds 9 (5 pending, 1 already, 3 deferred). 1.0.119 adds 5 (1 pending, 4 deferred). Pending: 6. Already: 1. Skipped: 0. Deferred: 7.

`v118-x02` is already present. An expanded verb group keeps its header when a thought inside it opens (`verb_group_opened_thought_stays_transparent_inside_fold`, `verb_group_leading_thought_anchors_run_and_expands` in `crates/codegen/xai-grok-pager/src/scrollback/state/selection_tests.rs`).

Deferred because the subsystem or the symptom is not enough to implement. No session sidebar (the timeline rail is a different surface, D-362): `v118-f03`, `v118-f04`. No pull-request status to color a chat link: `v118-f01`. The memory-file note does not name the editor or the refusal: `v119-x02`. The always-approve note does not name which prompt still asks: `v119-x03`. No enterprise member-spend figure on `/usage`: `v119-x04`. The subagent memory note does not name what a long session retains: `v119-x05`.

`v118-f02` points `/sessions` at the session picker. `/agents-dashboard` stays the dashboard alias. `v118-x03` is the dashboard list only; the sidebar half is the same missing surface as `v118-f04`. None of these notes remove a protected fork behavior. The next pending row stays `v115-x02`.

### D-605 — Package version 1.0.114

The package version and the embedded changelog now include 1.0.114. `/release-notes` still prepends CDN `# ` sections whose headings are absent from that file. Every 1.0.114 row is terminal. Deferred rows stay out of the official GitHub section. The next pending row is `v115-x02`.

### D-604 — Math images are not rendered here

`v114-p02`. Math is unicode text (`latex_to_unicode_inline` and `latex_to_unicode_display` in `crates/codegen/xai-grok-markdown/src/latex`). Kitty graphics place images and mermaid diagrams, not formulas. There is no formula image whose size or scroll placement can change. The next pending row is `v115` after the 1.0.114 stamp.

### D-603 — The 1.0.114 system prompt was not written

Signed-out `grok-1.0.114` `--version` printed `grok 1.0.114 (ad88f7d60910)`. `auth.json` is present in the grok home but not readable, so it was not copied. The run exited with "Not signed in" and did not write `system_prompt.txt`. `templates/prompt.md` and `built_in_user_rules()` stay as they are. The next pending row is `v114-x01`.

### D-602 — Package version 1.0.113

The package version and the embedded changelog now include 1.0.113. `/release-notes` still prepends CDN `# ` sections whose headings are absent from that file. Every 1.0.113 row is terminal. Deferred and skipped rows stay out of the official GitHub section. The next pending row is `v114-x01`.

### D-601 — A paste drops keystrokes that are its own first characters

`v113-x16`. A paste can arrive as keys for its first characters and then as the whole paste. Those keys stay in the composer as typed input. A plain character inserted in the last 100ms, at most 32 bytes, is removed when the paste starts with that text and the cursor is still on it. Older typing, and typing that is not that prefix, stays. The next pending row is `v113-x17`.

### D-600 — A subagent already waits out a rate limit and retries

`v113-x05`. A subagent turn that is rate limited waits and submits again (`run_turn_via_sampler` in `crates/codegen/xai-grok-shell/src/session/acp_session_impl/sampler_turn.rs`, budget in `rate_limit_waits.rs`). The sampler does not absorb that 429 while the pacer is on. The turn fails only after the wait budget is spent. `subagent_429_wait_is_owned_and_capped_by_the_pacer` covers the retry. The next pending row is `v113-x10`.

### D-599 — Quit confirmation replaces a centered modal's footer

`v113-f04`. The quit chord was already accepted while a centered modal was open, and the second press quit. The confirmation never appeared, because the modal is drawn instead of the shortcuts bar, and minimal returns before the hint under the prompt. The confirmation now replaces that modal's footer shortcuts, in the full window and in minimal. The next pending row is `v113-x05`.

### D-598 — Session info names the held login, or that there is none

`v113-x18`. `/session-info` reads the login this process still holds (`AuthManager::current_or_expired`). An API key says `API key`, and `API key (XAI_API_KEY)` when that variable is set. OIDC, browser login, a legacy web login, and an external provider all say `OAuth`. No held login says `not signed in`. The same row is in the full-window session fields and in the minimal scrollback. An API key in minimal scrollback still suggests `grok login`. The next pending row is `v113-f04`.

### D-597 — A Windows auth lock held by another process is contention

`v113-x12`. Login, renewal, and logout take `auth.json.lock`. Unix reports a held lock as `WouldBlock`, and the waiter stays until the holder finishes. Windows `LockFileEx` reports `ERROR_LOCK_VIOLATION` (33), which was a hard failure, so a second process stopped instead of waiting. That code is contention now. Windows was not run. The next pending row is `v113-x18`.

### D-596 — The update notice names installing or already installed

`v113-x11`. The background check already downloads only when the on-disk install is behind the pointer (`check_update_background`). The notice used to say the version was available either way. A download still running says the version is installing. A version already on disk says it is already installed and names the restart. The next pending row is `v113-x12`.

### D-595 — A refused server sign-out is a failed full logout

`v113-x04`. An unscoped logout is the full logout: it asks the issuer to revoke the browser refresh token, then clears the login on this computer. A revocation the server rejects used to look the same as a completed sign-out. It now reports `Logged out on this computer. The server sign-out could not be completed.` The local login is still cleared. `grok logout` exits with that failure. A scoped logout does not call the issuer. The next pending row is `v113-x11`.

### D-594 — Doctor reads a config file that failed to load

`v113-x03`. `grok doctor` reports a config file that does not load by reading that file (`startup_config_blockers_at` calls `load_config_file` in `crates/codegen/xai-grok-config/src/startup_blockers.rs`). A syntax error names the file and the line. Doctor does not consult `managed_config_cache.json`. The next pending row is `v113-x04`.

### D-593 — SSE servers do not drop a tool list this tree loaded

`v113-x09`. MCP tools from an SSE server should finish loading instead of the list being dropped. `McpServer::Sse` uses the same streamable HTTP client as `McpServer::Http` (`start_mcp_server` in `crates/codegen/xai-grok-mcp/src/servers.rs`). `list_tool_registrations` keeps every page until `next_cursor` is absent. A stdio read already keeps a long tools/list line across an interrupted read (`v72-x09`). The SSE reconnect throttle backs off a stream that dies immediately; it does not discard a tools/list body. There is no SSE reader here that throws away a list it has started. The next pending row is `v113-x03`.

### D-592 — A short tail stays in the dictation transcript

`v113-x08`. The clip route promoted an interim when less than 250ms of audio followed its snapshot, and that tail never reached the transcript. The final now reuses an interim only when the snapshot is the whole clip. Any audio after it is transcribed with the recording. The next pending row is `v113-x09`.

### D-591 — No keyboard-library failure turns Ctrl+letter into quit

`v113-x06`. On Windows, Ctrl+letter should stay in the session when the system keyboard library cannot be loaded. This tree does not load that library. Crossterm 0.28 translates a control character with `ToUnicodeEx` (`get_char_for_key`). A failed translation drops the key. Quit is Ctrl+C and Ctrl+D as letter chords (`handle_unconsumed_input`), plus the registry quit binding. A raw U+0002 is rewritten to Ctrl+B and is not quit. The Windows console handler is Ctrl+C, close, logoff, and shutdown. Raw mode clears processed input, so a letter chord is not a console signal. The sandbox that would block Windows UI libraries, including a keyboard layout DLL, is `v112-x21` (D-570) and is not in this tree. Windows was not run. The next pending row is `v113-x08`.

### D-590 — Ctrl+D in the line viewer confirms quit

`v113-f03`. The line viewer used to take Ctrl+D as a page key, so it never reached quit. It now returns quit, and the existing double-press confirmation arms before the process exits. The viewer stays open until that second press. The next pending row is `v113-x06`.

### D-589 — A worktree stops when the git folder cannot be written

`v113-x02`. `git worktree add` writes the new registration under the source repository's git folder. That write is checked before checkout (`ensure_source_git_folder_writable` in `crates/codegen/xai-fast-worktree/src/git/worktree.rs`). A folder that cannot take the file is named: `Cannot create a worktree: the git folder <path> cannot be written`. The same check runs on the plain checkout path. The next pending row is `v113-f03`.

### D-588 — SubagentStart context is in the child before its first request

`v113-f02`. `SubagentStart` used to run after the parent saw the spawn, and the result was dropped. It now runs from the parent's hook registry while the child is built (`subagent_start_context`). Context from a hook that exits 0 is a system reminder ahead of the child's first request. A deny, a failure, and a non-zero exit add no context and do not stop the spawn. The next pending row is `v113-x02`.

### D-587 — Session info names the profile's network hold

`v113-x07`. `/session-info` already names the applied sandbox profile. It now also says whether that profile lets a command open network connections (`command_network_hold` in `crates/codegen/xai-grok-sandbox/src/lib.rs`). A blocking profile says commands cannot open them. An open profile says they can. `off` says commands use this process's network. The modal and the minimal scrollback both use `session_info_fields`. The next pending row is `v113-f02`.

### D-586 — No team holds a permission card

`v113-x01`. Shell approval cards already name an Auto-review block or a missed review (`auto_review_notice`, `enqueue_permission`). The hub permission payload does not carry that notice (`request_permission_via_hub`). Searched permission cards, Auto-review meta, the dashboard peek, sandbox holds, and team policy. Nothing names a team that holds a permission card, so there is no missing note to put back. The next pending row is `v113-x07`.

### D-585 — Typed commands stay ahead of compaction lines

`v113-x19`. A typed command is still in the persistence merge buffer when a compaction line is written. Rewind markers and compaction checkpoints already flushed that buffer. Compact start, completion, failure, and cancel now do too, so a reopen that contains goal rounds shows `/context` and `/compact` before `auto_compact_started`. A compaction line sent first still stays first. The next pending row is `v113-x01`.

### D-584 — A reconnect with a lost turn result closes that turn

`v113-x15`. A cold load already writes an interrupted `TurnCompleted` when `events.jsonl` still has an open turn (`record_interrupted_turn`). A reconnect to a live session skipped that, and `x.ai/runningPromptId` kept the turn running. An idle session now closes the same way, clears that prompt id, and the pager paints the interrupted stop as a failed turn. A session that is still busy keeps the turn. The next pending row is `v113-x19`.

### D-583 — A stopped queued `/compact` opens the next turn

`v113-x13`. Stopping a turn drops a `/compact` that was still queued (`drop_queued_compact_commands` in `crates/codegen/xai-grok-pager/src/app/dispatch/turn.rs`). That command never started, so the transcript skipped it. Once the turn is idle, the pager paints the typed command and then "Compaction cancelled", ahead of the next prompt. A Grok Build 2.0 chat records the same line (`record_resume_visible_command`), so reload keeps the host-turn echo and the conversation item. The compact still does not run. The next pending row is `v113-x15`.

### D-582 — `grok --fork` copies the newest session here

`v113-f01`. `--fork` is not an alias of `--fork-session`. Bare `--fork-session` still starts an empty session. Bare `--fork` is a `ForkFrom` of the most recent session in this directory, on the existing copy path, so the original stays running. With `--resume` or `--continue`, `--fork` uses that session as the source, the same as `--fork-session`. The two flags conflict. Either one with `--worktree` is refused, and `--chat` refuses both. A screen-mode relaunch drops `--fork` so the new process resumes in place. The next pending row is `v113-x13`.

### D-581 — The 1.0.113 system prompt was not written

Signed-out `grok-1.0.113` `--version` printed `grok 1.0.113 (73cb19915d32)`. It exited with "Not signed in" and did not write `system_prompt.txt`. `auth.json` is not in the signed-in home, so it was not copied. `templates/prompt.md` and `built_in_user_rules()` stay as they are. The next pending row is `v113-f01`.

### D-580 — Package version 1.0.112

The package version and the embedded changelog now include 1.0.112. `/release-notes` still prepends CDN `# ` sections whose headings are absent from that file. Every 1.0.112 row is terminal. Deferred and skipped rows stay out of the official GitHub section. The next pending row is `v113-f01`.

### D-579 — File-name tails use the same judge cap

`v112-p01`. A long command with redirects and many file names was stalling the permission side-query because the full command was the proposed-action detail. `build_classifier_messages` already cuts that detail at `CLASSIFIER_TURN_MAX_LEN` (D-578). The same bound covers a command whose tail is file names. The next pending row is `v113-f01`.

### D-578 — A long redirected command is judged from a bounded prefix

`v112-x28`. A command with a redirect and thousands of numbers after it was sent in full to the permission side-query (`build_classifier_messages` in `crates/codegen/xai-grok-workspace/src/permission/auto_mode/mod.rs`). That text is now cut with the same 400-byte cap as recorded decision args (`CLASSIFIER_TURN_MAX_LEN`). The redirect stays in the prefix. A short command is unchanged. `a_redirect_followed_by_thousands_of_numbers_stays_bounded` covers the cap. The next pending row is `v112-p01`.

### D-577 — Session info has no stale team pick

`v112-x07`. `/session-info` should name the team the session is running as, not a stored pick that is no longer that team. `session_info_fields` (`crates/codegen/xai-grok-pager/src/app/effects/mod.rs`) prints `app.team_name` from the current auth meta (`apply_auth_meta` in `crates/codegen/xai-grok-pager/src/app/app_view.rs`). The session record has no team of its own (D-516). There is no `/team` list and no stored pick that can disagree with that credential (`v112-f04`). The next pending row is `v112-x28`.

### D-576 — grok logout does not enter the sandbox

`v112-x13`. `grok logout` does not enter the sandbox profile, including when this process is already confined (`startup_sandbox_gate` in `crates/codegen/xai-grok-pager-bin/src/main.rs`). A profile that hides the login folder does not wrap that command, so the saved sign-in stays writable. `login_and_logout_skip_the_sandbox` covers logout. macOS was not run. The next pending row is `v112-x07`.

### D-575 — Logout has no Cursor CLI session to leave signed in

`v112-x02`. On macOS, a failed logout should not leave the session signed in while Cursor CLI is active. `perform_logout` (`crates/codegen/xai-grok-login/src/flow.rs`) deletes the saved sign-in after a rejected server sign-out. Nothing here reads a Cursor CLI credential or keeps that sign-in because Cursor CLI is running. macOS was not run. The next pending row is `v112-x13`.

### D-574 — A running turn does not paint an image attachment twice

`v112-x29`. An image the running turn takes in is one user row. The painted bubble keeps the placeholder, and a later image chunk only marks that row (`note_sent_image_chunk` in `crates/codegen/xai-grok-pager/src/acp/tracker.rs`). `replayed_user_prompt_marks_sent_and_struck_image_placeholders` checks the chunk does not add a row. Turn-start adoption reuses the painted bubble and drops a trailing copy of the same text (`apply_turn_start_shim` in `crates/codegen/xai-grok-pager/src/app/dispatch/queue.rs`). The note does not name a second copy this path still paints. The next pending row is `v112-x02`.

### D-573 — Session composer hints already start on the left

`v112-x25`. A regular session paints `Shortcuts` and its key at the left of the footer (`paint_collapsed_shortcuts_hint` in `crates/codegen/xai-grok-pager/src/app/agent_view/render.rs`). The compact hint row starts at the same edge (`ShortcutsBar` in `crates/codegen/xai-grok-pager/src/views/shortcuts_bar.rs`). A tip above the composer sits one column inside that border (`hint_text_area`). A dashboard overlay keeps its own chips. The next pending row is `v112-x29`.

### D-572 — Hook load errors are session lines

`v112-f03`. A hook file that fails to load is a system line, `Hook not loaded: …`, when the session starts and when hooks reload. `announce_hook_load_errors` (`crates/codegen/xai-grok-shell/src/session/acp_session_impl/hooks_plugins.rs`) sends `HooksChanged` at start. Reload already sends that update. The pager writes each new error into the transcript even when the Hooks tab is closed, and a repeat of the same line is not added again (`hook_load_errors_are_session_lines_when_the_hooks_tab_is_closed`). The Hooks tab still lists them. The next pending row is `v112-x25`.

### D-571 — A dangling symlink match names the deny pattern

`v112-x23`. A deny glob that matches a symlink with no openable target fails before the profile starts. The error names the pattern, the symlink, and `sandbox.toml` (`insert_match` in `crates/codegen/xai-grok-sandbox/src/deny/glob.rs`). A symlink that does point at a file is still masked at that file. `a_dangling_symlink_match_names_the_pattern_and_the_fix` covers the error. The next pending row is `v112-f03`.

### D-570 — No Windows UI-library sandbox to start in

`v112-x21`. On Windows, Grok should start inside a sandbox that has disabled the Windows UI libraries. This tree's sandbox is Landlock and bubblewrap on Linux, and Seatbelt on macOS (`crates/codegen/xai-grok-sandbox`). Nothing here disables Win32 UI libraries or starts a Windows sandbox. There is no profile to enter. Windows itself was not run. The next pending row is `v112-x23`.

### D-569 — A deny spelling with .. or a symlink still starts

`v112-x19`. A deny path is collapsed and, when it exists, followed to the real path before the profile binds it (`normalize_deny_spelling` in `crates/codegen/xai-grok-sandbox/src/deny/mod.rs`). Bubblewrap gets a destination with no `..` and no symlink to mount over. `a_deny_spelled_through_dotdot_or_a_symlink_is_a_real_path` covers both spellings. The next pending row is `v112-x21`.

### D-568 — An unreadable TMPDIR is not a profile grant

`v112-x14`. A custom `TMPDIR` is added to a profile's writable paths only when `read_dir` succeeds (`push_readable_temp_dir` in `crates/codegen/xai-grok-sandbox/src/paths.rs`). A missing path, a file, or a directory this process cannot read stays out, so the minimal profile still grants `~/.grok` and `/tmp`. `/fork` writes the new session under that home. `a_custom_tmpdir_is_granted_only_when_it_can_be_read` covers the filter. The next pending row is `v112-x19`.

### D-567 — Token and API-key sign-in have no team sandbox fetch

`v112-x04`. A team that turns sandboxing off should leave Grok without that profile when the sign-in is a token file or an API key. `resolve_profile` (`crates/codegen/xai-grok-shell/src/agent/config.rs`) already lets a requirements `[sandbox] profile` of `off` win for every sign-in (`v110-x14`). Nothing reads a team sandbox setting from a token file or `XAI_API_KEY`, and there is no team-settings fetch to consult (`v112-x03`). The next pending row is `v112-x14`.

### D-566 — No profile allow list for git over SSH

`v112-f02`. On Linux, git over SSH should reach hosts a sandbox profile's network allow list permits. A profile has `restrict_network` and no host list (`ProfileConfig` in `crates/codegen/xai-grok-sandbox/src/profiles.rs`). The command sandbox's allow rows are `NetHost` grants, and its kernel policy is loopback to the egress proxy or no network (`NetworkPolicy` in `crates/codegen/xai-grok-sandbox/src/command/policy.rs`). That proxy accepts `CONNECT` and then a TLS client hello (`crates/codegen/xai-grok-egress-proxy/src/connect.rs`). OpenSSH does not speak that, and child seccomp blocks a direct connect when the profile restricts network. There is no SSH path to open. The next pending row is `v112-x04`.

### D-565 — A prompt-cut fork keeps a compact typed during a goal

`v112-x18`. A host-turn `/compact` is not a prompt boundary (`rewind_step_for_line` in `crates/codegen/xai-grok-shell/src/session/storage/mod.rs`). A fork cut at a prompt keeps every line until the next counted user turn (`surviving_line_indexes` in `crates/codegen/xai-grok-shell/src/session/storage/jsonl/copy.rs`), including a `/compact` typed while goal rounds are in the transcript. Reload and export walk that copied transcript. Goal status events are not the compact line. The next pending row is `v112-f02`.

### D-564 — grok about has no team membership check

`v112-x17`. `grok about` is `grok version` (`rewrite_about_argv` in `crates/codegen/xai-grok-pager/src/app/cli.rs`). That command prints the version line, or the version object with `--json`. It does not check team membership and it never prints "Couldn't check". There is no membership request to skip. The next pending row is `v112-x18`.

### D-563 — A typed /compact stays without a compaction record

`v112-x16`. `CompactSession` writes the typed `/compact` before compaction runs (`remember_chat_typed_command` and `persist_typed_compact_prompt` in `crates/codegen/xai-grok-shell/src/session/acp_session_impl/run_loop.rs`). A compact that records nothing does not remove that host-turn line. Reload keeps it (`rewind_keeps_a_typed_compact_prompt_after_the_marker` in `crates/codegen/xai-grok-shell/src/session/storage/mod.rs`) and paints it as a prompt row. Export walks that transcript, so the line is in the markdown when `updates.jsonl` has no compaction checkpoint (`export_after_rewind_keeps_builtin_commands_in_send_order`). The typed command stays out of the model transcript. The next pending row is `v112-x17`.

### D-562 — The 1.0.112 system prompt was not written

Signed-out `grok-1.0.112` `--version` printed `grok 1.0.112 (87734434fd21)`. It exited with "Not signed in" and did not write `system_prompt.txt`. `auth.json` is not in the signed-in home, so it was not copied. `templates/prompt.md` and `built_in_user_rules()` stay as they are. The next pending row is `v112-x16`.

### D-561 — Package version 1.0.111

The package version and the embedded changelog now include 1.0.111. `/release-notes` still prepends CDN `# ` sections whose headings are absent from that file. Every 1.0.111 row is terminal. `v111-f02`, `v111-f03`, `v111-f04`, `v111-x02`, `v111-x04`, `v111-x10`, `v111-x12`, `v111-x13`, `v111-x15`, `v111-x16`, `v111-x18`, `v111-x20`, `v111-x21`, `v111-x22`, and `v111-x23` are deferred, so the GitHub Release does not publish the official 1.0.111 section. The next pending row is `v112-x16`.

### D-560 — Linux read-denies share two placeholders

`v111-p01`. A long deny list was preparing the bwrap placeholder again for every path. File denies now share one placeholder and directory denies share another (`bwrap_reexec_command_ex` in `crates/codegen/xai-grok-sandbox/src/lib.rs`). Each path is still stat'd so a directory is not bound as a file. The next pending row is `v112-x16`.

### D-559 — No command brace expander to bound

`v111-x23`. A command with a very deep or very large brace expansion should not stall Grok. Shell command reading (`shell_commands` in `crates/codegen/xai-grok-tools/src/computer/local/shell_state.rs`) does not expand braces. Permission splitting does not either. Bash expands them when the command runs. The only in-process expander is the LSP watch glob `expand_braces` (`crates/codegen/xai-grok-tools/src/implementations/lsp/watched_files.rs`), which is not a command. There is no command expander here to cap. The next pending row is `v111-p01`.

### D-558 — No folder error names the wrong directory

`v111-x10`. Error messages about folders should name the folder that failed. Session-create text, the unwritable-folder notice, `--add-dir`, `--plugin-dir`, and the missing working-directory notice already include the path they were given. Nothing in those sentences substitutes a parent, a session id, or another directory. The note does not name which message was wrong. The next pending row is `v111-x23`.

### D-557 — An open dock section folds back to the conversation

`v111-x01`. Clicking an expanded dock section header folds that section and moves focus to the conversation. A collapsed header still opens and keeps the dock focused. Left and Enter on the header stay keyboard toggles and do not move focus. The next pending row is `v111-x09`.

### D-556 — The session shortcuts footer is one clickable hint

`v111-f01`. A session's shortcuts footer paints `Shortcuts` and the cheatsheet key (`Ctrl+.`, or `Ctrl+X` when that chord is unreliable). A click on that span opens the cheatsheet. A double-press confirmation still replaces the row. A question, permission, or other blocking surface keeps its own keys. The dashboard overlay footer keeps its cycle, stop, and dashboard chips. The next pending row is `v111-x01`.

### D-555 — Opening the dashboard has no full-screen frame to remove

`v111-x02`. Opening the dashboard should not flash a full-screen view first. `Action::OpenDashboard` is applied and then presented once (`crates/codegen/xai-grok-pager/src/app/event_loop.rs`). A screen clear is already avoided so the frame is not blank. The note does not name which full-screen view appears. There is no earlier full-screen paint on that action to skip. The next pending row is `v111-x06`.

### D-554 — A worktree removal refusal names the full path

`v111-x07`. `refuse_unforced_removal` (`crates/codegen/xai-fast-worktree/src/api/rm_guard.rs`) now ends with `grok worktree rm -f` and the absolute path, single-quoted. Copying that command removes the worktree that was refused. The next pending row is `v111-x02`.

### D-553 — A hook has no sandbox proxy endpoint to use

`v111-x22`. Hooks under a network profile should use the sandbox proxy instead of their own. The egress proxy address is chosen inside `network_for` (`crates/codegen/xai-grok-sandbox/src/command/policy.rs`) for sandboxed commands. The hook runner (`crates/codegen/xai-grok-hooks/src/runner/command.rs`) only installs the child-network filter. It has no proxy port to set, and hook specs have no proxy field of their own. There is no endpoint to point them at. The next pending row is `v111-x07`.

### D-552 — Sandbox notices show invisible characters in a folder name

`v111-x17`. A folder name with a zero-width or bidi character is written as `\u{hex}` in sandbox notices. `visible_notice_path` in `crates/codegen/xai-grok-sandbox/src/profiles.rs` is used for the unwritable-folder sentence, the sandbox.toml read failure, and the worktree refusal. Ordinary paths stay unchanged. The next pending row is `v111-x22`.

### D-551 — An unreadable Claude settings file is a session warning

`v111-x14`. A Claude settings file that exists but cannot be loaded is a skipped permission, not a silent miss. `load_claude_settings_status` records `unreadable` or `not valid JSON` (`crates/codegen/xai-grok-permission-rules/src/claude_settings.rs`). Session start prints `grok: permission rules not loaded: {path} -- {reason}` (`skipped_permission_warning`, and the eprintln in `crates/codegen/xai-grok-shell/src/session/acp_session_impl/spawn.rs`). `invalid_claude_settings_json_is_reported_as_not_loaded` covers a broken file. The next pending row is `v111-x17`.

### D-550 — The unwritable-folder notice names the folder

`v111-x03`. Starting a session in a folder the sandbox profile cannot write already shows `The current sandbox profile cannot write to {folder}`. `unwritable_session_folder_warning` in `crates/codegen/xai-grok-sandbox/src/profiles.rs` puts the folder in that sentence. `announce_unwritable_session_folder` sends it when the session opens. `read_only_session_folder_warning_names_the_folder` checks the path. The next pending row is `v111-x14`.

### D-549 — A long turn does not drop its compaction row

`v111-x19`. A compaction is its own session event (`SessionEvent::CompactStarted` and `CompactCompleted` in `crates/codegen/xai-grok-pager/src/scrollback/blocks/session_event.rs`). Replay sends that update even when it is longer than a task completion: `refit_recorded` leaves every other update unchanged (`crates/codegen/xai-grok-shell/src/tools/task_completed_frame.rs`). A long agent message does not remove the compaction row. There is no display cap that hides it. The next pending row is `v111-x03`.

### D-548 — Commands before the first prompt stay in the transcript

`v111-x11`. A loaded session replays host-turn built-in commands that were typed before the first prompt. Export walks that same transcript, so `/context` and `/session-info` stay ahead of the first question. `export_keeps_builtin_commands_typed_before_the_first_prompt` covers that order. The next pending row is `v111-x19`.

### D-547 — A fork keeps built-in commands in send order

`v111-x05`. A rewind already leaves built-in slash commands in the order they were sent. `filter_rewind_updates` keeps host-turn lines in file order and drops the discarded branch (`crates/codegen/xai-grok-shell/src/session/storage/mod.rs`). A full fork copies `updates.jsonl` in that order (`copy_updates_streaming` in `crates/codegen/xai-grok-shell/src/session/storage/jsonl/copy.rs`). Reload and export both walk the filtered transcript, so history and the markdown export show `/context`, then `/session-info`, then `/compact`. `rewind_keeps_builtin_commands_in_send_order` and `export_after_rewind_keeps_builtin_commands_in_send_order` cover that sequence. The typed command stays out of the model transcript. The next pending row is `v111-x08`.

### D-546 — The 1.0.111 system prompt was not written

Signed-out `grok-1.0.111` `--version` printed `grok 1.0.111 (91a282f2b6fb)`. It exited with "Not signed in" and did not write `system_prompt.txt`. `auth.json` in the signed-in home is unreadable, so it was not copied. `templates/prompt.md` and `built_in_user_rules()` stay as they are. The next pending row is `v111-x05`.

### D-545 — Package version 1.0.110

The package version and the embedded changelog now include 1.0.110. `/release-notes` still prepends CDN `# ` sections whose headings are absent from that file. Every 1.0.110 row is terminal. `v110-f02`, `v110-x03`, `v110-x11`, `v110-x12`, `v110-x16`, `v110-x17`, `v110-x18`, `v110-x21`, `v110-x23`, `v110-x24`, and `v110-x25` are deferred, so the GitHub Release does not publish the official 1.0.110 section. The next pending row is `v111-x05`.

Signed-out `grok-1.0.110` did not write `system_prompt.txt` (D-526).

### D-544 — Signing in again uses the login file logout left behind

`v110-x22`. After `/logout`, strict and minimal still have `auth.json` because they cannot remove it (`v110-x08`, D-542). The file is empty. The next sign-in writes into that file, including when a temp file beside it is refused (`v110-x05`, D-541). The same process picks up the new login. A restart is not required. macOS itself was not run. The next pending row is `v110-f01`.

### D-543 — A missing access scope has no sign-in page to open

`v110-x11`. A refused turn for a missing access scope should open the xAI sign-in page once, depending on the plan, and ask for the message again. Searched login errors, turn refusals, and auth refresh. Nothing names an access scope, a plan-dependent sign-in page, or that resend. There is no page to open. The next pending row is `v110-x22`.

### D-542 — Logout clears the saved login when the file cannot be removed

`v110-x08`. `/logout` and `grok logout` drop the saved sign-in by deleting `auth.json`. Strict and minimal cannot remove a file in the Grok home, and a failed delete was ignored, so the next start was still signed in. The file is rewritten empty instead. macOS itself was not run. The next pending row is `v110-x11`.

### D-541 — An expired login rewrites its file under strict and minimal

`v110-x05`. Strict, and a profile named minimal, can write only `sessions/` under the Grok home, so a renewed login could not replace `auth.json`. Those profiles now write an existing `auth.json` and `auth.json.lock`. When the sandbox refuses the temp file beside them, the new login is written into the existing file. macOS itself was not run. The next pending row is `v110-x08`.

### D-540 — The welcome prompt waits for the account card

`v110-f03`. Eager sign-in that misses the startup budget used to paint the welcome prompt, then replace it when the account and access gate arrived. The prompt stays off, and a new session waits, until that late account is applied. A gate then shows the account card with no prompt in front of it. The next pending row is `v110-x05`.

### D-539 — A team allowance for user MCP has no local-server gate

`v110-x24`. In Grok Build 2.0, local MCP servers should start when the team allows user MCP servers. Searched the session MCP merge, managed allow and deny lists, remote settings, and the team managed-config fetch. Local stdio servers already start from config when those lists permit them. Nothing here reads a team switch that allows user MCP servers outside those lists, and there is no dashboard command-pattern allowlist or user-MCP network denylist to apply. There is no gate to open. The next pending row is `v110-f03`.

### D-538 — A new session names its branch before the list paints

`v110-x07`. `remember_cwd_git_info` (`crates/codegen/xai-grok-pager/src/git_info.rs`) records the branch when a session or worktree session is created. The session list reads that cache and `current_branch` on the first paint, instead of waiting for the background refresh. The next pending row is `v110-x24`.

### D-537 — Worktree removal unmounts a file the sandbox hid

`v110-x20`. `remove_worktree_directory` (`crates/codegen/xai-fast-worktree/src/api.rs`) unmounts mount points inside the worktree and deletes the folder again. A sandbox bind over a file no longer stops `grok worktree rm` and leaves the directory. This process cannot create a bind mount, so that unmount was not run here. The next pending row is `v110-x07`.

### D-536 — A worktree session keeps user and plugin hooks

`v110-x06`. `session_is_another_checkout` (`crates/codegen/xai-grok-workspace/src/session/git.rs`) is a linked worktree, or a directory under the Grok worktrees folder. Session start and hook reload then keep user hooks and plugin hooks for that folder. Project hooks still wait until the folder is trusted. The next pending row is `v110-x20`.

### D-535 — A team network limit has no shell prompt to rewrite

`v110-x25`. With the sandbox off, a team network limit should be explained instead of an empty shell allowlist. Searched permission rules, the command sandbox, the egress proxy, and managed settings. None of them tell the user the shell allowlist is empty, and managed settings have no team network allowlist. There is no prompt to change. The next pending row is `v110-x06`.

### D-534 — A long Grok home does not stop workspace or read-only

`v110-x21`. Workspace and read-only should start when the Grok home path is long. `SandboxManager::apply` (`crates/codegen/xai-grok-sandbox/src/lib.rs`) continues when Landlock cannot be applied, the same path as strict and minimal (`v110-x03`, D-529). Nothing in that startup refuses because the home path is long. A 108-byte unix-socket path is not checked here. There is no refusal to change. The next pending row is `v110-x25`.

### D-533 — A permission refusal quotes the rule text

`v110-x19`. `parse_permission_rule` (`crates/codegen/xai-grok-permission-rules/src/rules.rs`) keeps the rule string. A deny match quotes that string (`Denied by permission policy: Bash(git:*)`) instead of rewriting it as a lower-case tool and pattern. A rule built in code, with no source string, keeps the older sentence. The next pending row is `v110-x21`.

### D-532 — Appearance and mouse settings wait in the session folder

`v110-x15`. A sandbox that cannot write `config.toml` used to roll those changes back. Appearance and mouse values now stay in memory. `sessions/pending-ui-settings.json` holds them, which strict can still write. The next process applies that file before the sandbox starts. Other settings still roll back. The next pending row is `v110-x19`.

### D-531 — A team profile of off does not start the workspace sandbox

`v110-x14`. A team requirements file can set `[sandbox] profile`. `apply_sandbox` (`crates/codegen/xai-grok-shell/src/config/mod.rs`) reads that after managed policy is healed, and `SandboxSettingsConfig::resolve_profile` lets it win over the saved session, the command line, and the user config. `off` is `ProfileName::Off`, so the workspace profile is not applied. With no requirement the default is already `off`. The next pending row is `v110-x15`.

### D-530 — The workspace profile writes the GnuPG agent socket

`v110-x04`. Landlock treats `connect` on a pathname socket as a write of that inode. The workspace profile could read `~/.gnupg` and could not write it, so `gpg` could not reach `S.gpg-agent`. `essential_writable_paths` (`crates/codegen/xai-grok-sandbox/src/paths.rs`) now adds an existing `S.gpg-agent` under `GNUPGHOME`, `~/.gnupg`, or `/run/user/<uid>/gnupg`. The grant is that socket file, not the directory, so `private-keys-v1.d` stays unwritable. Strict and read-only do not gain it. The next pending row is `v110-x14`.

### D-529 — A long Grok home has no startup refusal to lift

`v110-x03`. Strict and minimal should start on Linux when the Grok home path is long. Sandbox apply continues when Landlock cannot be applied (`SandboxManager::apply` in `crates/codegen/xai-grok-sandbox/src/lib.rs`). The bwrap sentinel, hook write-deny, and deny-glob expansion refuse startup for other reasons, and none of them keys on the length of the Grok home. A 108-byte unix-socket path and `ENAMETOOLONG` are not checked here. There is no refusal to change. The next pending row is `v110-x04`.

### D-528 — A submodule checkout already writes its git dir

`v110-x02`. A submodule's `.git` is a gitfile, the same shape as a linked worktree. `linked_worktree_git_dirs` (`crates/codegen/xai-grok-sandbox/src/paths.rs`) already adds that git dir to the workspace profile's write list (`v108-x01`, D-493). `git commit` inside the submodule writes objects there. Strict does not gain the grant. `workspace_profile_writes_a_submodule_git_dir` covers the submodule layout. The next pending row is `v110-x03`.

### D-527 — A symlinked container socket is the target runtime socket

`v110-x01`. `materialize_runtime_socket_deny_paths_from` (`crates/codegen/xai-grok-sandbox/src/runtime_sockets.rs`) used to refuse every socket path that was a symlink, so strict, read-only, and minimal could not start. A symlink whose target is a `docker.sock`, `podman.sock`, or `containerd.sock` socket is now that target, and the profile denies the target. A symlink to a file stays an error. The next pending row is `v110-x02`.

### D-526 — A too-large turn still has no loader

`v110-x17`. A typed `/compact` already stays in Grok Build 2.0 history (`persist_host_turn_user_echo` in `crates/codegen/xai-grok-shell/src/session/acp_session_impl/turn.rs`). Session load still reads `chat_history.jsonl` with no byte cap (`usize::MAX` in `crates/codegen/xai-grok-shell/src/session/storage/jsonl/mod.rs`). Nothing skips a turn because it is too large, the same gap as `v109-x21` (D-509). There is no drop to keep `/compact` out of. The next pending row is `v110-x01`.

Signed-out `grok-1.0.110` `--version` printed `grok 1.0.110 (f243aa6ba900)`. It exited with "Not signed in" and did not write `system_prompt.txt`. `auth.json` in the signed-in home is mode 600 and could not be copied. `templates/prompt.md` and `built_in_user_rules()` stay as they are.

### D-525 — Package version 1.0.109

The package version and the embedded changelog now include 1.0.109. `/release-notes` still prepends CDN `# ` sections whose headings are absent from that file. Every 1.0.109 row is terminal. `v109-f01`, `v109-f02`, `v109-f04`, `v109-f05`, `v109-x11`, `v109-x15`, `v109-x17`, `v109-x18`, `v109-x21`, and `v109-x25` are deferred, so the GitHub Release does not publish the official 1.0.109 section. The next pending row is `v110-x17`.

Signed-out `grok-1.0.109` `--version` printed `grok 1.0.109 (5c723cf07778)`. It exited with "Not signed in" and did not write `system_prompt.txt`. `auth.json` in the signed-in home is mode 600 and could not be copied. `templates/prompt.md` and `built_in_user_rules()` stay as they are.

### D-524 — The build-access prompt has no Wait choice

`v109-x25`. Choosing Wait should show the build-access prompt again without a restart. The access gate (`grok_build_access_gate`, `GateInfo` in `crates/codegen/xai-grok-login/src/meta.rs`) is the welcome paywall: Upgrade, Logout, Quit, and Refresh. Credit-limit and SuperGrok upsells, and the consent notice, have no Wait choice that hides a prompt until restart. There is no prompt to bring back. The next step is the 1.0.109 prompt capture and stamp. The next pending row after that is `v110-x17`.

### D-523 — A broken project config warns in the session

`v109-x24`. A project `.grok/config.toml` that cannot be parsed drops the rules in that file. `broken_project_config_warnings` (`crates/codegen/xai-grok-permission-rules/src/resolution.rs`) names the file with the same sentence the spawn path already prints for a trusted folder. Opening, resuming, or creating a worktree session writes that sentence into the session (`note_broken_project_config`). A missing file stays quiet. The user config still stops startup. The next pending row is `v109-x25`.

### D-522 — Windows signature checks are not in this tree

`v109-x18`. A check that cannot run should say the signature could not be checked. Nothing in this tree runs a Windows signature check. Searched `xai-grok-update` (the npm and smoke-test signature text is `v109-x20`), `windows_payload.rs` (sha256 of MinGit, not Authenticode), hooks, doctor, and the rest of the tree for Authenticode, WinVerifyTrust, and Get-AuthenticodeSignature. There is no check whose failure-to-run can be reworded. The next pending row is `v109-x19`.

### D-521 — A failed mode switch says it stayed put

`v109-x16`. `SetSessionModeFailed` (`crates/codegen/xai-grok-pager/src/app/dispatch/task_result.rs`) still clears the optimistic mode. It now toasts and writes `Couldn't switch… Staying in the current mode.` The next pending row is `v109-x18`.

### D-520 — Windows shells start from the path that was found

`v109-x10`. `WindowsShell` (`crates/codegen/xai-grok-config/src/shell.rs`) keeps the executable path for `pwsh`, PowerShell, and `cmd`. `invocation_for` and the PTY spawn use that path. `where` output keeps its first line (`first_where_path`). PowerShell uses `C:\Windows\System32\WindowsPowerShell\v1.0\powershell.exe` when that file exists. Windows itself was not run. The next pending row is `v109-x16`.

### D-519 — A failed local plugin install removes its partial folder

`v109-x08`. `install_from_source_with_label` (`crates/codegen/xai-grok-agent/src/plugins/git_install.rs`) deletes the destination when the local copy fails. A later retry does not see that half-written folder. The next pending row is `v109-x10`.

### D-518 — An unacked prompt is sent again after reconnect

`v109-x05`. `finalize_reload_and_maybe_adopt` (`crates/codegen/xai-grok-pager/src/app/agent_view/session.rs`) keeps a prompt whose ack watch is still armed and, when the reload does not adopt that prompt as already running, puts it at the front of the queue. The post-reconnect drain sends it. An acknowledged prompt is left as it was. The next pending row is `v109-x08`.

### D-517 — A manifest-less repository root uses the marketplace name

`v109-x02`. An index entry whose source is `.` and that has no plugin manifest is listed as the index name (`scan_marketplace` in `crates/codegen/xai-grok-plugin-marketplace/src/scanner.rs`). Installing that root, or a remote clone of it, uses the same name instead of the staging directory (`discover_plugins_in_dir`). The next pending row is `v109-x05`.

### D-516 — `/session-info` names the session's team

`v109-f03`. The session record has no team of its own. `/session-info` shows the signed-in account's `team_name` (`session_info_fields` in `crates/codegen/xai-grok-pager/src/app/effects/mod.rs`) as `Team`. A personal account with no team name omits the row. The next pending row is `v109-x02`.

### D-515 — An update refusal says the installed Grok still runs

`v109-x22`. `explain_update_refusal` (`crates/codegen/xai-grok-update/src/version.rs`) adds `Your current Grok installation remains usable.` A skipped release, a required minimum newer than the latest release, a pin below the floor, and a sandboxed `grok update` use that sentence. The next pending row is `v109-f03`.

### D-514 — A bare tool-gated slash command shows usage without a session

`v109-x04`. `/loop`, `/imagine`, and `/imagine-video` stay out of the menu until their tool is advertised. `sessionless_bare_usage` (`crates/codegen/xai-grok-pager/src/slash/mod.rs`) still runs the builtin with empty args. The welcome screen and the dashboard show that usage text and do not start a session. A prompt after the command still starts one. The next pending row is `v109-x22`.

### D-513 — A trusted repo whose `.git` is a file stays trusted from a subfolder

`v109-x13`. Strict and minimal grant the launch folder, not its parent. When that parent is already trusted and its `.git` is a file, `ancestor_gitfile_read_paths` (`crates/codegen/xai-grok-sandbox/src/profiles.rs`) adds the file and the git dir it names to the profile read list (`register_trusted_subfolder_hook_reads`). A `.git` directory is unchanged. The next pending row is `v109-x04`.

### D-512 — A symlinked company certificate is on the strict and minimal read list

`v109-x09`. `ca_paths_for_spelling` (`crates/codegen/xai-grok-sandbox/src/profiles.rs`) keeps the env path and, when a symlink is on that path, adds `canonicalize` of the file. Strict and a profile named `minimal` already read those paths (`v108-x22`, D-488). The next pending row is `v109-x13`.

### D-511 — Screen-mode fallback restart keeps the active sandbox profile

`v109-x07`. The exec fallback (`build_screen_mode_relaunch_args_with_profile` in `crates/codegen/xai-grok-pager/src/app/screen_mode_relaunch.rs`) replaces a stale `--sandbox` with `configured_profile_name()` and the failed-exec hint includes that same flag. macOS was not run; the Linux unit test covers the argv. The next pending row is `v109-x09`.

### D-510 — Commands survive an in-place upgrade of the Grok executable

`v109-x03`. Replacing the executable unlinks the file this process is running. `reexec_program` (`crates/codegen/xai-grok-sandbox/src/lib.rs`) still starts that image under the sandbox profile, from a copy of `/proc/self/exe` when the on-disk path is gone. Download cleanup treats a `/proc` path ending in ` (deleted)` as that binary (`proc_exe_path` in `crates/codegen/xai-grok-update/src/cleanup_downloads.rs`), so a command still executing it is not removed. The next pending row is `v109-x06`.

### D-509 — A too-large turn has no loader to keep builtin output in

`v109-x21`. Builtin output already stays in history (`v108-x19`). Replay drops only a task completion that cannot be shrunk (`fitted_replay_params` in `crates/codegen/xai-grok-shell/src/agent/mvp_agent/replay.rs`). Chat rebuild keeps a host-turn assistant line (`ChatReducer::on_agent_chunk`). Session load reads `chat_history.jsonl` with no byte cap (`usize::MAX`). Nothing skips a turn because it is too large, so there is no drop to carve the builtin output out of. The typed `/compact` form of the same gap is `v110-x17`. The next pending row is `v109-x23`.

### D-508 — A signature failure on update names the version

`v109-x20`. An npm integrity or signature failure, and a downloaded binary whose startup error mentions a signature, now say which Grok version failed the check and give the reinstall step. `explain_npm_failure_for` (`crates/codegen/xai-grok-update/src/version.rs`) keeps the npm text and adds that sentence. The install wrapper does not print the reinstall step twice. The next pending row is `v109-x21`.

### D-507 — A built-in and a compaction keep send order

`v109-x14`. A compaction checkpoint used to be written while the previous command was still in the transcript buffer, so a built-in sent first replayed after the compaction. The buffer is flushed before that checkpoint, the same way it is before a rewind marker. In a Grok Build 2.0 chat, a built-in typed while compaction is queued or running waits behind it and runs when compaction finishes. A built-in sent first still runs first. The next pending row is `v109-x20`.

### D-506 — A new chat session records the commit it opened on

`v109-x12`. Grok Build 2.0 chat does not write `summary.json`. Writing one would make a later load look local and skip the remote transcript. `record_start_head` (`crates/codegen/xai-grok-shell/src/session/persistence.rs`) stores the opening commit in `start_head.json` when the chat session is created. A later write leaves that file alone. Code restore uses it when `summary.head_commit` is empty, including a worktree resume. A directory that is not a git repo writes nothing. The next pending row is `v109-x14`.

### D-505 — Package version 1.0.108

The package version and the embedded changelog now include 1.0.108. `/release-notes` still prepends CDN `# ` sections whose headings are absent from that file. Every 1.0.108 row is terminal. `v108-b01` and `v108-x27` are deferred, so the GitHub Release does not publish the official 1.0.108 section. The next pending row is `v109-x12`.

Signed-out `grok-1.0.108` did not write `system_prompt.txt`. `templates/prompt.md` and `built_in_user_rules()` stay as they are.

### D-504 — A model switch drops the previous model's protected reasoning

`v108-x15`. Sealed reasoning (`encrypted_content`) belongs to the model that wrote it. The next model cannot decrypt it, and the request fails. `strip_protected_reasoning` (`crates/codegen/xai-grok-shell/src/session/acp_session_impl/model_switch.rs`) clears that field when the model id changes. Visible reasoning text stays. The same model keeps the seal. The next step is the 1.0.108 stamp.

### D-503 — A marketplace path of `.` or `./` is the repository

`v108-x07`. `MarketplaceRelativePath::parse` (`crates/codegen/xai-grok-plugin-marketplace/src/types.rs`) rejected `.` and `./` as a current-directory component. Both now name the marketplace root, so the install copies that repository. `./plugins/foo` stays `plugins/foo`. A `.` later in the path is still rejected. The next pending row is `v108-x15`.

### D-502 — Login does not crash on an unusual expiration

`v108-x26`. Building a sign-in from `expires_in`, and printing `expires_at`, panicked when the date did not fit. `expiry_after_seconds` and `expiry_after_signed_seconds` (`crates/codegen/xai-grok-login/src/token_output.rs`) return no date instead. `format_expires_at` prints a unix timestamp when the year is outside RFC3339. An expiration too early to subtract the freshness buffer counts as expired. The next pending row is `v108-x07`.

### D-501 — Login and logout do not enter the sandbox

`v108-x08`. `grok login` and `grok logout` write the saved sign-in. A strict profile, and a profile named `minimal`, can write only `sessions/` under `~/.grok`, so that write failed once the sandbox was applied. `startup_sandbox_gate` (`crates/codegen/xai-grok-pager-bin/src/main.rs`) leaves both commands outside the sandbox. `grok update` still refuses when the process is already confined. Headless reads `--trust` before `cwd` moves out of the launch args, which is what lets this binary compile. The next pending row is `v108-x26`.

### D-500 — Linux shows the MCP sign-in link when the sandbox blocks the browser

`v108-x21`. On Linux, confining profiles other than devbox deny the session bus. `xdg-open` uses that bus, so the browser does not open, and the OAuth URL stayed in the log. `profile_blocks_browser_open` (`crates/codegen/xai-grok-sandbox/src/lib.rs`) is that check. `open_consent_browser` (`crates/codegen/xai-grok-mcp/src/oauth.rs`) sends the URL instead of spawning the opener. The session pushes `x.ai/mcp/sign_in_link`. The MCP panel paints the URL, and scrollback keeps `Open this URL to sign in to {server}:` plus the URL on the next line. Headless prints that same notice. Devbox, a custom profile that extends devbox, and other operating systems still try the browser. The next pending row is `v108-x08`.

### D-499 — The MCP trust hint already says the command allows repo-local servers

`v108-x18`. `skip_verdict_checks` (`crates/codegen/xai-grok-shell/src/mcp_doctor.rs`) says `re-run with `grok --trust mcp` to allow repo-local servers`. That is the command from `v108-x05` and the allowance this note names. The next pending row is `v108-x21`.

### D-498 — MCP doctor says when a server needs sign-in

`v108-x06`. A server that needs sign-in used to be reported as a handshake failure, or as the caller's generic label. `format_mcp_error` (`crates/codegen/xai-grok-shell/src/mcp_doctor.rs`) now uses `is_auth_rejection` and reports `sign-in required`. A handshake that is not an auth rejection stays a handshake failure. The next pending row is `v108-x18`.

### D-497 — MCP trust hint quotes `grok --trust mcp`

`v108-x05`. The doctor's untrusted-folder hint quoted `grok --trust`. Repo-local MCP is what that hint is for, and the command is `grok --trust mcp`. `skip_verdict_checks` (`crates/codegen/xai-grok-shell/src/mcp_doctor.rs`) now quotes that. `--trust` still trusts the folder, and `--trust mcp` is the same grant. The sentence that the command allows repo-local servers stays `v108-x18`. The next pending row is `v108-x06`.

### D-496 — Headless exit follows the turn after a failed prompt

`v108-x09`. A headless prompt that failed set the process exit immediately. A follow-up turn can still finish after that failure. `apply_final_turn_after_failed_prompt` (`crates/codegen/xai-grok-pager/src/headless.rs`) uses that later turn: a clean stop exits success, and a refused or errored stop replaces the prompt error. The failed prompt's own completion does not count. A prompt that succeeded keeps its exit. The run waits for a pending follow-up before leaving. The next pending row is `v108-x05`.

### D-495 — Resume accepts a folder path that is not UTF-8

`v108-x17`. `AbsPathBuf::new` rejected any absolute path that was not UTF-8, so opening or resuming a session in that folder failed before the session list could see it. `AbsPathBuf` now keeps the real path. `as_str` is the same lossy text the session list already uses as the directory key. `grok sessions list` passes that text instead of dropping the folder when `to_str` is empty. The next pending row is `v108-x09`.

### D-494 — A fork opens in the source session's plan mode

`v108-x04`. Plan mode selected before the first plan prompt is `Pending`. Restoring a snapshot used to collapse that to inactive, and the load response carried no mode, so `/fork` and `--fork-session` opened the copy in agent mode. `from_snapshot` keeps `Pending`. `session_prompt_mode` reports plan for it, so the first prompt does not reconcile the mode away. `restored_plan_session_modes` (`crates/codegen/xai-grok-shell/src/agent/mvp_agent/session_setup.rs`) puts that mode on the load response. Ask and agent stay on the copied transcript. The next pending row is `v108-x17`.

### D-493 — Workspace sandbox writes a linked worktree's git dir

`v108-x01`. The workspace profile grants the session folder. A linked worktree's `.git` is a gitfile. `git add` writes the index under the main repository's `.git/worktrees/<name>`, and `git commit` writes objects in the common git dir. Those directories sit outside the worktree, so the sandbox refused them. `essential_writable_paths` (`crates/codegen/xai-grok-sandbox/src/paths.rs`) now adds both when the gitfile and `commondir` name directories that exist. A normal `.git` directory adds nothing. The main checkout itself stays out. Strict does not gain the grant. The next pending row is `v108-x04`.

### D-492 — Bare feedback and goal status stay in a chat resume

`v108-x14`. A Grok Build 2.0 chat already keeps `/session-info`, `/context`, and `/compact`. Bare `/feedback` never becomes a prompt: the pager opens the form and returns. `/goal status` was only a host-turn echo, which the chat transcript drops. `typed_chat_history_command` now accepts those two lines. A chat prompt of `/goal status` joins the conversation, including when the command is refused. Bare `/feedback` paints a prompt row and `x.ai/session/record_typed` asks the session to keep it. A turn that is already running writes the session-log echo and leaves the live sample alone. `/feedback` with text and `/goal pause` stay out. A Build session does not record them. The next pending row is `v108-x01`.

### D-491 — Subfolder startup reads the trusted repository's hooks

`v108-x24`. A strict profile, and a profile named `minimal`, grant the launch folder. Hooks for a repository live at its root (`.grok`, `.claude`, `.cursor`). Starting in a subfolder left those directories outside the grant, so the hooks were not readable. `register_trusted_subfolder_hook_reads` (`crates/codegen/xai-grok-shell/src/config/mod.rs`) adds them when that repository is already trusted. `ancestor_hook_read_dirs` (`crates/codegen/xai-grok-sandbox/src/profiles.rs`) names the directories that exist above the launch folder. The launch folder itself is unchanged. An untrusted repository adds nothing. The next pending row is `v108-x14`.

### D-490 — A hook disable with nothing loaded says so

`v108-x23`. Disabling a hook wrote the name into the disabled-hooks file and reported success even when that name was not loaded. `disable_named_hook` (`crates/codegen/xai-grok-shell/src/session/acp_session_impl/hooks_plugins.rs`) now writes only a hook the session registry has loaded. A disable, and a bulk disable, with an empty registry returns `No hook is loaded.` A name that is not among loaded hooks returns `No hook named {name} is loaded.` A managed-policy hook is still refused before that. `disable_reports_when_no_hook_is_loaded` leaves the disabled-hooks file unchanged. The next pending row is `v108-x24`.

### D-489 — Session-only permission mode uses the short toast

`v108-x25`. A permission mode the sandbox cannot write into `config.toml` stays on the session (`v108-x02`). That pick used the same toast as a mode that was saved. `session_only_permission_mode_toast` (`crates/codegen/xai-grok-pager/src/app/dispatch/modes.rs`) is the shorter line: the mode name, without the saved-setting sentence. `permission_mode_toast_returns_brand_consistent_strings` checks each session line is shorter than the saved one. The plan-mode always-approve warning stays the long line. The next pending row is `v108-x23`.

### D-488 — Custom CA files are readable under strict and minimal

`v108-x22`. `strict` and a profile named `minimal` do not grant a default read of the filesystem. `GROK_EXTRA_CA_BUNDLE`, `SSL_CERT_FILE`, and `NODE_EXTRA_CA_CERTS`, when non-empty, are added to that profile's read list (`include_custom_ca_reads` in `crates/codegen/xai-grok-sandbox/src/profiles.rs`). An empty value adds nothing. The same path is listed once. A file grant uses `allow_file`; a directory still uses `allow_path`. `workspace` is unchanged. This tree has no separate built-in minimal profile; a profile whose name is `minimal` gets the same read. Company certificates reached only through a symlink stay `v109-x09`. The next pending row is `v108-x25`.

### D-487 — A session folder the sandbox cannot write names itself

`v108-x03`. Opening a session in a folder the requested sandbox profile cannot write sends one session message, `The current sandbox profile cannot write to {folder}`. `unwritable_session_folder_warning` (`crates/codegen/xai-grok-sandbox/src/profiles.rs`) is the sentence. `announce_unwritable_session_folder` runs from `new_session` and from `attach_session` (`crates/codegen/xai-grok-shell/src/agent/mvp_agent/session_setup.rs`). `read-only` warns for a project folder. `workspace` and `strict` write that folder, so they stay quiet. No requested profile stays quiet. The later note that the notice names the folder is `v111-x03`. The next pending row is `v108-x22`.

### D-486 — Permission mode stays when the sandbox cannot save config

`v108-x02`. Choosing a permission mode writes `[ui].permission_mode` and, on a write failure, rolls the session back to the previous mode. A strict sandbox profile can read `~/.grok` and can write only `sessions/`, so that write cannot succeed. `requested_profile_blocks_user_config_write` (`crates/codegen/xai-grok-sandbox/src/lib.rs`) is that check. `persist_permission_mode_and_notify` then skips the write, tells the open session the selected mode, and returns `SettingPersisted` so the session is not rolled back. A profile that grants `~/.grok`, including `workspace` and `read-only`, still saves the file. `strict_blocks_user_config_write_and_workspace_does_not` and `persist_permission_mode_sticks_for_the_session_when_config_write_is_blocked` cover the two sides. The next pending row is `v108-x03`.

### D-485 — A typed command during a goal stays in the log

`v108-x28`. A Grok Build 2.0 chat records `/session-info`, `/context`, and `/compact`. While a turn is already running, `remember_chat_typed_command_when_idle` used to skip the conversation, so a `/context` typed during a goal never landed in the session log. That path now writes a host-turn user echo at that moment (`persist_host_turn_user_echo` in `crates/codegen/xai-grok-shell/src/session/acp_session_impl/turn.rs`). A later load shows the command before the goal's later rounds. The live conversation the goal is sampling does not gain the command. `chat_context_during_a_running_goal_lands_in_the_session_log` keeps `goal round` as the only conversation line and persists one host-turn `/context`. The next pending row is `v108-x02`.

### D-484 — Cross-device chat resume warning is unnamed

`v108-x27`. The note says resuming a Grok Build 2.0 chat that was started on another device no longer shows an incorrect warning. It does not name that warning. Nothing in the resume path keys a user-visible sentence on that origin. A picker row with `source == "conversation"` loads through `dispatch_load_session` (`crates/codegen/xai-grok-pager/src/app/dispatch/session/load.rs`) and skips the remote-restore toast and `Session not found locally`. `offer_fork_instead_of_load` fires only when another live local pid holds the id. `chat_mode_refuses_local_build_load` refuses a same-cwd Build disk row, and a conversation entry is exempt. `conversation_to_row` stores no hostname. `ChatKindClaim::from_meta` is always false, `reject_chat_kind_without_feature` rejects `kind: "chat"`, and `x.ai/session/load_history` returns method-not-found (`crates/codegen/xai-grok-shell/src/extensions/chat_conversation_history.rs`). There is no sentence here to drop, and no cross-device chat transcript to attach that drop to. The next pending row is `v108-x28`.

### D-483 — Goal controls and bare deep-research replay on load

`v108-x20`. `/goal status`, `/goal pause`, `/goal clear`, and bare `/deep-research` already take the shared host-turn echo in the builtin arm of `handle_turn_input_inner` (`crates/codegen/xai-grok-shell/src/session/acp_session_impl/turn.rs`). `/goal resume` that continues the turn did not, so a later load showed the resumed turn without the typed command. That path now writes the same echo before the resume reminder. `replay_keeps_goal_controls_and_bare_deep_research_after_rewind` keeps those five lines after a rewind to the start. The next pending row is `v108-x27`.

### D-482 — Builtin command output stays in session history

`v108-x19`. A built-in command's reply is a host-turn agent chunk. Replay and the chat-history rebuild used to drop that chunk, so a rewind that restores the conversation, and a cancel that snapshots it, lost the text. The typed command stays out of the model transcript. The reply is an assistant item: `handle_agent_chunk` in `crates/codegen/xai-grok-shell/src/session/helpers/replay.rs`, `ChatReducer::on_agent_chunk` in `crates/codegen/xai-grok-shell/src/session/storage/mod.rs`, and `send_host_turn_slash_command_output` in `crates/codegen/xai-grok-shell/src/session/acp_session.rs`. `replay_keeps_builtin_output_after_rewind_to_start` keeps `Loaded hooks (0)` after a rewind to the start and drops the discarded turn. `rebuild_keeps_builtin_command_output` keeps the same reply in `chat_history.jsonl`. The next pending row is `v108-x20`.

### D-481 — A slash after rewind-to-start replays on load

`v108-x16`. The persistence actor holds the latest ACP chunk until the next one. A `RewindMarker` used to be written while that chunk was still buffered, so the chunk landed after the marker. Rewinding to the start then replayed that discarded turn ahead of the slash commands typed next. `SessionUpdate::Xai` for `RewindMarker` now drains the buffer first (`crates/codegen/xai-grok-shell/src/session/persistence.rs`). `slash_after_rewind_to_start_replays_after_the_marker` leaves `old prompt` before the marker and replays `/compact` then `/session-info`. The next pending row is `v108-x19`.

### D-480 — Chat history keeps typed session commands

`v108-x13`. A Grok Build 2.0 chat (`is_chat_kind`) writes a typed `/session-info`, `/context`, or `/compact` into the conversation and into that session's prompt history. `remember_chat_typed_command` (`crates/codegen/xai-grok-shell/src/session/acp_session_impl/turn.rs`) is the write. A prompt turn records the line before the builtin runs. `CompactSession` records `/compact`. A typed `/session-info` or `/context` from the pager is sent on `x.ai/session/info` as `typedCommand`, and that path records it only while no other turn is running. The pager paints those two as prompt rows. `/compact` already paints its own. A Build session does not record them. `/context-window` and `/status` stay out. Where a typed command sits while a goal is running stays `v108-x28`. The next pending row is `v108-x16`.

### D-479 — Chat follow-ups each join the running turn

`v108-x12`. A Grok Build 2.0 chat (`is_chat_kind`) promotes every plain follow-up into the running turn at the next safe point, even when `[ui].follow_up_behavior` is `queue`. `drain_interjections_at_safe_point` (`crates/codegen/xai-grok-shell/src/session/acp_session_impl/interjection.rs`) is that gate. A Build session still waits for Steer. `chat_turn_delivers_each_follow_up_while_steer_is_off` sends two follow-ups and both land in the conversation. The next pending row is `v108-x13`.

### D-478 — A checkout during a turn is the commit code restore reads

`v108-x11`. `maybe_notify_git_branch` (`crates/codegen/xai-grok-shell/src/session/acp_session_impl/turn_end.rs`) already notices a commit or branch change after a tool. It now writes that `GitHead` before the turn ends, so a later code restore follows the switch. An unchanged HEAD is not written again. `checkout_during_a_turn_persists_the_new_commit` detaches to the older commit and sees that oid on the persistence channel. The next pending row is `v108-x12`.

### D-477 — A fork checks out the source session's saved commit

`v108-x10`. `fork_session_in` (`crates/codegen/xai-grok-shell/src/session/fork.rs`) copies `head_commit`, then checks that commit out in the new directory before it returns. A saved commit wins over the branch tip. A branch is used only when no commit was saved. A directory that is not there is left alone, and a checkout that cannot run does not fail the fork. `fork_checks_out_the_source_saved_commit` moves `HEAD` from the branch tip back to the saved commit. A switch during a turn stays `v108-x11`.

`grok-1.0.108` `--version` printed `grok 1.0.108 (bcd508ee0c51)`. A signed-out run in a fresh `GROK_HOME` exited with "Not signed in" and did not write `system_prompt.txt`. The signed-in `auth.json` is mode `600` owned by `grokbox`, so this process could not copy it. `templates/prompt.md` and `built_in_user_rules()` stay as they are.

### D-476 — Package version 1.0.107

The package version and the embedded changelog now include 1.0.107. `/release-notes` still prepends CDN `# ` sections whose headings are absent from that file. Every 1.0.107 row is terminal. `v107-x01` and `v107-x03` stay deferred. The next pending row is `v108-x10`.

`grok-1.0.107` `--version` printed `grok 1.0.107 (2c8805ead908)`. A signed-out run in a fresh `GROK_HOME` exited with "Not signed in" and did not write `system_prompt.txt`. The signed-in `auth.json` is mode `600` owned by `grokbox`, so this process could not copy it. `templates/prompt.md` and `built_in_user_rules()` stay as they are.

### D-475 — `/logout` warns when no server sign-out was posted

`v107-x10`. `perform_logout` (`crates/codegen/xai-grok-login/src/flow.rs`) already records `server_sign_out`. The warning is `Logged out on this computer. No server sign-out was sent.` when that outcome is `not_browser`, `no_issuer`, `no_client`, `no_refresh_token`, or `not_sent`. `revoked` and `rejected` posted a sign-out, so they stay quiet. `not_attempted` (nothing stored, or a scoped `remove_scope`) stays quiet. Hosted-replica finalize stays `v107-x04` and is not this warning. `x.ai/auth/logout` returns the sentence on `warning`. `grok logout` prints it after the existing logged-out line. `/logout` keeps it on the login screen in the warning color, in the full welcome, the short welcome, and minimal mode. A failed sign-in stays red. Account switch still calls logout and drops the sentence, because the next frame is a new sign-in. `browser_sign_in_logout_of_an_api_key_does_not_call_the_idp`, `browser_sign_in_logout_without_a_revocation_endpoint_stays_local`, `browser_sign_in_logout_without_a_refresh_token_warns`, `logout_with_nothing_stored_does_not_warn`, and `scoped_logout_does_not_warn_about_a_server_sign_out` cover the login outcomes. `logout_warns_when_an_api_key_sends_no_server_sign_out` drives `x.ai/auth/logout`. `logout_without_a_server_sign_out_keeps_the_warning` and `logout_warning_on_the_login_screen_uses_the_warning_color` cover the pager. `logout_without_a_server_sign_out_uses_the_warning_color` covers minimal mode. The next pending row is `v107-x11`.

### D-474 — `grok update` names the next step when npm rejects the login

`v107-x06`. `npm view` (`fetch_npm_tag` in `crates/codegen/xai-grok-update/src/version.rs`) and `npm install` (`install_npm` in `crates/codegen/xai-grok-update/src/auto_update.rs`) already fail when the registry rejects the request. A rejection is `E401`, `ENEEDAUTH`, `401 Unauthorized`, or `need auth`. A corporate mirror's `E403` security-policy text stays the raw npm error. The added sentence tells the user to run `npm login` or set `NPM_TOKEN` (the token `create_temp_npmrc` already writes into a temporary `.npmrc`), then run `grok update` again. `grok update` prints that sentence from the failed `npm view`. `grok update --check` stores the same sentence on `UpdateStatus.error` and prints it. `grok update --version` skips the view, so a rejected `npm install` carries the same sentence inside the existing reinstall hint. `npm install` reads stderr through `output()` so the rejection is visible; other install failures still say to try again. `grok_update_names_the_next_step_when_npm_rejects_credentials` drives `fetch_npm_tag_for_test`, `check_update_status`, `print_update_status`, `run_update`, and `run_install_script`. `npm_security_policy_403_is_not_a_rejected_login` keeps the E403 text. The warning when no server sign-out is sent is `v107-x10`. The next pending row is `v107-x10`.

### D-473 — Logout ends the hosted session before revoking the login

`v107-x04`. In Grok Build 2.0, `/logout` ends the hosted session. `SessionRegistryClient::finalize` (`crates/codegen/xai-grok-shell/src/agent/session_registry_client.rs`) POSTs `/sessions/{id}/replicas/finalize`. Explicit close already sends that call, then drops the local session (`finalize_session_replica` in `crates/codegen/xai-grok-shell/src/agent/mvp_agent/session_lifecycle.rs`). `handle_logout` (`crates/codegen/xai-grok-shell/src/extensions/auth.rs`) awaits `end_hosted_sessions_for_logout` after it cancels resident turns and before `perform_logout`, when the request has no scope. The local session stays resident. `grok logout` remains the browser-grant revoke from D-472. A registry client that is absent records the same finalize note close records. `logout_ends_hosted_replicas_before_clearing_the_login` drives `x.ai/auth/logout` with an empty object, sees each resident id finalized once while the login is still present, then sees the login gone and both sessions still open. The warning when no server sign-out is sent is `v107-x10`. The next pending row is `v107-x06`.

### D-472 — Logout revokes the browser grant before deleting it

`v107-x02`. `/logout` and `grok logout` share `perform_logout` (`crates/codegen/xai-grok-login/src/flow.rs`). An OIDC login with a refresh token is the browser sign-in. Before that `auth.json` entry is deleted, logout reads the issuer's discovery document and, when it advertises `revocation_endpoint`, POSTs the refresh token there (`revoke_refresh_token` in `crates/codegen/xai-grok-login/src/oidc/protocol.rs`, `token_type_hint=refresh_token`, the stored client id). `https://auth.x.ai` publishes `https://auth.x.ai/oauth2/revoke` and does not publish an end-session endpoint. An API key, a login with no refresh token, and an issuer with no revocation endpoint stay local. A rejected or unreachable revocation still deletes the local login. The warning when no server sign-out is sent is `v107-x10`. Ending the Grok Build 2.0 session is `v107-x04`. `browser_sign_in_logout_revokes_the_refresh_token_before_deleting_it` sees the refresh token still on disk when the issuer accepts the POST, then sees the file gone. `browser_sign_in_logout_clears_local_when_revocation_is_rejected`, `browser_sign_in_logout_of_an_api_key_does_not_call_the_idp`, and `browser_sign_in_logout_without_a_revocation_endpoint_stays_local` cover the other paths. The next pending row is `v107-x04`.

### D-471 — Session list and search show a rename at once

`v107-x07`. A rename writes the title, then the session list and search show it without waiting for the dashboard poll or the search debounce. `publish_session_title` (`crates/codegen/xai-grok-shell/src/agent/mvp_agent/session_lifecycle.rs`) stores the title on `resident_roster_titles` and emits `x.ai/sessions/changed`: `push_roster_delta_upserted` for a resident session, a dormant row otherwise. A reset that clears the pin sends an empty title. Hidden and headless sessions stay off that list. A resident chat rename updates the same cache and does not write the search index. `SearchIndexManager::enqueue_now` (`crates/codegen/xai-grok-session-search/src/manager.rs`) upserts that session immediately and drops a debounced upsert for the same key. Content edits still wait `SEARCH_INDEX_DEBOUNCE_MS`. `note_shown_session_title` (`crates/codegen/xai-grok-pager/src/app/app_view.rs`) applies that title to the open session list, the dashboard roster, and search hits already on screen. A roster upsert with no title leaves those rows alone. Resume-by-title stays D-468. `rename_publishes_the_new_title_on_the_resident_roster`, `rename_publishes_the_new_title_for_a_dormant_session`, `renamed_title_is_searchable_before_the_content_debounce`, and `rename_shows_the_new_title_on_open_lists` cover it. The next pending row is `v107-x02`.

### D-470 — Send Now while a goal is starting joins that goal

`v107-x08`. Send Now while `/goal` is still starting, before `create_goal`, joins that goal. `setup_goal` calls `begin_goal_start` before the token and git awaits, and `GoalStartGuard` clears the latch when setup returns. `queue_input` and `handle_interject_queued_prompt` treat `joins_goal` (an active goal or that latch) as a merge: the text is planner steering and an interjection, and the turn is not cancelled. `steer_planner` keeps that text in `pending_steering` while the start latch is set and the goal is not active yet. `create_goal` leaves it in place. `maybe_run_goal_planner` takes it into the planner objective. An active goal stays D-424 and D-444. Bash stays queued. `send_now_during_goal_start_joins_instead_of_cancelling` and `steering_during_goal_start_is_kept_until_the_goal_exists` cover the start window. The next pending row is `v107-x07`.

### D-469 — Code restore checks out the commit a Grok session saved

`v107-x13`. A session load with code restore checks out the commit that session saved. `restore_session_code` (`crates/codegen/xai-grok-shell/src/agent/mvp_agent/session_setup.rs`) calls `checkout_saved_session_head` with `summary.head_commit` and `summary.head_branch` when the load asks for code restore and the working directory is the session's own. `resume_local_session_in_worktree` (`crates/codegen/xai-grok-shell/src/session/worktree.rs`) reads those fields from `summary.json` and calls `checkout_persisted_head_in_worktree`. `checkout_persisted_head_checks_out_older_commit` checks out that saved commit. A commit saved with no branch stays detached (`checkout_saved_session_head_keeps_a_detached_commit`). Keeping a branch switched while idle is `v107-x09`. A switch during a turn is `v108-x11`. Recording the start commit before the first turn is `v109-x12`. A fork using the source commit is `v108-x10`. The next pending row is `v107-x08`.

### D-468 — Resume by title reads the renamed title

`v107-x12`. `/rename` writes `generated_title` before it returns (`update_session_title` in `crates/codegen/xai-grok-shell/src/extensions/session_admin.rs`, `SummaryPatch.generated_title` in `crates/codegen/xai-grok-shell/src/session/storage/summary_write.rs`). `display_title()` prefers that field (`crates/codegen/xai-grok-shell/src/session/persistence.rs`). `grok --resume <title>` and `/resume <title>` match it: `select_by_title` in `crates/codegen/xai-grok-pager/src/app/session_title_resolve.rs`, the session-list query in `merge` (`crates/codegen/xai-grok-shell/src/session/merge.rs`), and `unique_exact_resume` on that list's summary. A rename that has returned is visible to the next resume. The session list and search display staying on the old title is `v107-x07`. The next pending row is `v107-x13`.

### D-467 — Package version 1.0.106

The package version and the embedded changelog now include 1.0.106. `/release-notes` still prepends CDN `# ` sections whose headings are absent from that file. Every 1.0.106 row is terminal. The next pending row is `v107-x09`.

Signed-in `grok-1.0.105` and `grok-1.0.106` wrote system prompts that match. The empty-name built-in user rule matches. `templates/prompt.md` and `built_in_user_rules()` stay as they are.

### D-466 — Repeated content search uses the index for a session that was never opened

`v106-p01`. Content search reads each session's `updates.jsonl` into the SQLite index (`collect_all_indexable_content_single_pass` in `crates/codegen/xai-grok-shell/src/session/storage/search_content.rs`). A later pass skips a transcript whose title and text still hash the same (`upsert_unless_unchanged` in `crates/codegen/xai-grok-session-search/src/doc.rs`, `test_build_session_doc_hashes_content`). After that index has a completed marker, another search in this process only rechecks the marker (`SearchIndexJob::RecheckBootstrap` in `crates/codegen/xai-grok-session-search/src/manager.rs`). `test_recheck_adopts_marker_completed_after_its_probe` and `test_waiter_adopts_peer_marker_without_reindexing` keep that recheck from reading the transcripts again. `restart_search_finds_an_unused_fork` finds a session that was never opened. Opening the session is not what fills the index. The next step is the 1.0.106 stamp. The next pending row after that is `v107-x09`.

### D-465 — Windows VS Code and Cursor are not asked for a terminal version

`v106-x02`. A version reply reaches the prompt only after this process writes the query. `gate_allows_probe` (`crates/codegen/xai-grok-pager-render/src/terminal/xtversion.rs`) admits Unknown, Kitty, WezTerm, Ghostty, iTerm2, and Rio. VS Code and Cursor are not on that list, so `probe_at_startup` records Skipped and does not write `CSI > 0 q`. On Windows `send_query` writes nothing either: ConPTY is not asked. DA2 stays Alacritty-only and `da2::probe_at_startup` is not called. The keyboard query that carries primary DA is Unix-only and returns without writing. The host version those terminals already export is `TERM_PROGRAM_VERSION` (`detect_env_term_version` in `crates/codegen/xai-grok-pager-render/src/terminal/term_version.rs`). `vscode_and_cursor_are_not_asked_for_xtversion` locks the gate. Windows was not run. The next pending row is `v106-x03`.

### D-464 — A long third-party turn compacts before its context window fills

`v106-x13`. Auto-compact does not look at the host. Before the next sample, `check_auto_compact_needed` (`crates/codegen/xai-grok-shell/src/session/compaction.rs`) compares the estimated total — provider `total_tokens` plus tool-result bytes since that usage — with the sampling config's `context_window` and the session threshold. `x-compaction-at` stays off when `compaction_at_tokens` is unset, which is how a third-party model is configured. `third_party_long_turn_compacts_before_its_context_window_fills` records usage under the threshold on `https://third-party.example/v1`, then pushes a tool result that crosses the threshold and stays under that window. The pre-sampling check fires. `check_preflight_overflow` does not, because the estimate has not passed the window. The turn loop in `crates/codegen/xai-grok-shell/src/session/acp_session_impl/turn.rs` runs that check before the next sample and continues after `run_compact_only`. The next pending row is `v106-x04`.

### D-463 — A request retries over HTTP/1.1 after an HTTP/2 protocol error

`v106-x12`. The first retryable transport failure rebuilds the sampling client with `force_http1` (`RetryDecision::RetryWithClientRebuild` in `crates/codegen/xai-grok-sampler/src/retry.rs`, applied in `run_request_task`). `request_retries_over_http1_when_proxy_does_not_negotiate_http2` is a proxy that completes TLS with HTTP/2 selected and then sends GOAWAY / PROTOCOL_ERROR. A direct `conversation_stream` fails with `unspecific protocol error detected`. `SamplerActor::submit_and_collect` retries that request on the HTTP/1.1 client, and the turn completes from the chunk only that listener serves. The next pending row is `v106-x13`.

### D-462 — `/loop` runs on an xAI API key and on another model endpoint

`v106-x11`. `/loop` resolves when `scheduler_create` is registered (`BuiltinGate::Scheduler` in `crates/codegen/xai-grok-shell/src/session/slash_commands.rs`, set from the registered tool names in `build_local_command_availability`). The grok-build toolset includes that tool (`grok_build_core_toolset_with` in `crates/codegen/xai-grok-agent/src/config.rs`). `loop_resolves_when_scheduler_is_available` turns `/loop 5m check deploy` into `loop_schedule_instruction`, which calls `scheduler_create` with `fire_immediately: true`. The scheduler actor fires a `general-purpose` child and leaves `runtime_overrides.model` empty (`background_fire_spawns_loop_subagent` in `crates/codegen/xai-grok-tools/src/implementations/grok_build/scheduler/actor.rs`). `AgentDefinition::general_purpose` inherits the parent model. `run_shell_child` resolves that through `resolve_effective_model_config`. `loop_iteration_keeps_an_xai_api_key_and_a_custom_endpoint` runs that inherit under `xai.api_key` for the public API key on `https://api.x.ai/v1` and for a custom endpoint key on its own base URL, with and without a session object present. Both keep the key and the URL, and neither installs a bearer resolver, so the sampler keeps the endpoint credential. The next pending row is `v106-x12`.

### D-461 — A slash after a `!` command stays after that command on reload

`v106-x10`. A `!` command is one text block of the raw command with `bash_command` content meta (`Effect::SendBashCommand` in `crates/codegen/xai-grok-pager/src/app/effects/mod.rs`). `handle_turn_input` (`crates/codegen/xai-grok-shell/src/session/acp_session_impl/turn.rs`) takes that block into `handle_direct_bash_command` before slash resolution. The user chunk is written to persistence immediately, and the Execute tool goes out through the session event queue. `flush_to_disk` waits until that queue has forwarded the tool call and its completion. The pager holds a following slash until the bash turn is idle (`maybe_drain_queue`). `/compact` then persists with `persist_typed_compact_prompt`, and any other host-turn slash uses `persist_host_turn_user_echo`. Reload walks `prepare_replay_lines` and `ReplayToolCollapser` in that file order (`replay_session_updates`). `slash_after_a_finished_bash_command_reloads_after_that_command` runs this schedule: the command row and the execute card are already before `/compact` and a later host-turn `/help`. The next pending row is `v106-x11`.

### D-460 — A fork of an imported chat keeps a typed `/compact`

`v106-x08`. `x.ai/session/import` (`write_import` in `crates/codegen/xai-grok-shell/src/extensions/session_state.rs`) writes the mirrored `updates.jsonl` and deletes `chat_history.jsonl` so load rebuilds. A typed `/compact` is the host-turn echo in that transcript (`persist_typed_compact_prompt`, D-447), not a chat-history row. `fork_session_in` copies with `fork_filter` left off and `copy_compaction_segments` on. A missing chat file is an empty history (`read_chat_history_sync_bounded`) and does not skip the updates copy. `fork_of_an_imported_chat_keeps_a_typed_compact` builds that shape (a UUID id, a host-turn `/compact`, no chat cache) and the fork's replay still has the echo. A full copy of a local session stays `v104-x11` (D-449). The next pending row is `v106-x10`.

### D-459 — `gork` runs the same CLI as `grok`

`v106-f01`. The installers lay down `gork` beside `grok` and `agent`: a symlink to the same download on Unix (`install.sh`, `install-enterprise.sh`, including a PATH directory), and a copy named `gork.exe` on Windows (`install.sh`'s Windows branch, `install.ps1`, `install-enterprise.ps1`). `swap_managed_bin_links` moves `gork` with those two, and a managed install repoints a missing or stale `gork` at `grok`. `cursor-agent` stays the free-name link (D-387). `PagerArgs::try_parse_os` keeps argv0 `gork`, so usage names that alias. Any other argv0 still parses as `grok`. Windows was not run on this host. The next pending row is `v106-x08`.

### D-458 — Package version 1.0.105

The package version and the embedded changelog now include 1.0.105. `/release-notes` still prepends CDN `# ` sections whose headings are absent from that file. Every 1.0.105 row is terminal. The next pending row is `v106-f01`.

Signed-in `grok-1.0.104` and `grok-1.0.105` wrote system prompts that match. The empty-name built-in user rule matches. `templates/prompt.md` and `built_in_user_rules()` stay as they are.

### D-457 — A long session load keeps the earlier turns

`v105-x02`. A session load replays `updates.jsonl` from the first kept line. `prepare_replay_lines` (`crates/codegen/xai-grok-shell/src/session/storage/replay.rs`) walks the file in order. With no cursor, `start` is 0. A missing cursor, or a tail that is not event-id bounded, also returns the whole file (`prepare_replay_cursor_not_found_returns_all`, `prepare_replay_cursor_refused_when_tail_has_event_id_less_line`). `replay_session_updates` (`crates/codegen/xai-grok-shell/src/agent/mvp_agent/replay.rs`) reads that file and forwards every kept line, then drains the completion window of 64. `replay_transcript_gate` (`crates/codegen/xai-grok-shell/src/agent/mvp_agent/session_setup.rs`) waits for that replay and the delta flush before the load response.

The pager paints those updates while `loading_replay` is set. `handle_session_loaded` (`crates/codegen/xai-grok-pager/src/app/dispatch/session/load.rs`) ends the batch, clears `loading_replay`, and removes the loading placeholder. The painted turns stay. `LATE_REPLAY_GRACE` (`crates/codegen/xai-grok-pager/src/app/agent_view/session.rs`) is 30 seconds after that response during which a replay update is still applied. `drop_unexpected_replay` (`crates/codegen/xai-grok-pager/src/app/acp_handler/session_notification.rs`) refuses a replay update after that. The entries already painted stay.

A reconnect stashes the transcript first (`begin_session_reload`). The re-init budget is 30 seconds plus 30 seconds per session, capped at 300 (`crates/codegen/xai-grok-pager/src/app/event_loop.rs`). When that budget ends, each reload finalizes with `ok` false, and `apply_reload_outcome` puts the stash back. A finished full replay keeps the rebuilt transcript, which begins at the first kept line. A finished cursor replay puts the stash back and appends the tail. A fresh `session/load` uses `session_rpc_timeout` (`crates/codegen/xai-grok-pager/src/app/effects/helpers.rs`), whose floor is 180 seconds, and a timeout fails that request.

Searched this tree for a load that discards the prefix of turns after 30 seconds and keeps the later turns. The load that exists is the replay above.

### D-456 — A click beside question or peek text copies no leftover glyph

`v105-x01`. A click beside the question card or the dashboard peek copied the glyph already in that cell. `Buffer::set_style` changes color and leaves the symbol, and `set_line` / `set_string` stop at the painted text, so the padding kept the previous frame (the prompt under the card, the dispatch box under the peek). `render_question_view` and `render_peek_panel` now blank their area with spaces before painting, the same way the dispatch box does. A selection of that padding copies spaces. A drag that starts and ends beside one line and copies the nearest letter stays `v106-x06`. The peek's in-app transcript drag still copies only a non-empty drag (`finish_peek_text_drag`).

### D-455 — Package version 1.0.104

The package version and the embedded changelog now include 1.0.104. `/release-notes` still prepends CDN `# ` sections whose headings are absent from that file. Every 1.0.104 row is terminal. The next pending row is `v105-x01`.

`v104-x06` stays deferred (D-445). `v104-x08` stays deferred (D-446). The GitHub Release lists the shipped rows and names those rows under Not in this build.

Signed-in `grok-1.0.103` and `grok-1.0.104` wrote system prompts that match. The empty-name built-in user rule matches. `templates/prompt.md` and `built_in_user_rules()` stay as they are.

### D-454 — Opening /model fetches past a fresh model cache

`v104-x01`. `fetch_catalog` (`crates/codegen/xai-grok-cloud-config/src/remote_settings/backend.rs`) returns `models_cache.json` while it is inside `CACHE_TTL` (300 seconds) and does not call the network. Opening `/model` never asked for a refresh, so a model added in those few minutes stayed off the list. `fetch_catalog_ignoring_fresh` skips that fresh-cache return. `refresh_from_server` is the only caller (`fetch_models_now` on `ModelsEndpoint`). Startup `fetch_catalog`, the etag refresh, and `fetch_and_apply` keep the cache. Opening the list is the transition into the `/model` or `/m` argument menu, Ctrl+M, or the command palette's model picker. That open queues `RefreshModels { quiet: true }`. `/models` still queues `quiet: false` and toasts `Refreshed N models.` An open model argument picker and the dashboard's snapshotted model list rebuild from `x.ai/models/update`. A filter keystroke and that rebuild do not fetch again.

### D-453 — Inspect and mcp doctor name a Cursor mcp.json

`v104-x02`. Cursor servers already load from `~/.cursor/mcp.json` and a project's `.cursor/mcp.json` (`cursor_resolutions` in `crates/codegen/xai-grok-config/src/mcp_servers/json_config.rs`). Both origins become `McpServerOrigin::McpJson`, so `display_short` and `display_label` (`crates/codegen/xai-grok-tools/src/types/config_source.rs`) named that file `.mcp.json`. `is_cursor_mcp_json` treats a path whose file is `mcp.json` and whose parent directory is `.cursor` as the Cursor file, and those labels say `.cursor/mcp.json`. `discover_servers` (`crates/codegen/xai-grok-shell/src/mcp_doctor.rs`) counts those servers apart from a plain `.mcp.json` and lists the project path and `~/.cursor/mcp.json` through `append_cursor_mcp_sources` when the file exists. The untrusted-folder hint quotes `grok --trust`, the flag the pager already parses. The later `grok --trust mcp` wording stays `v108-x05`. A project's `.mcp.json` and `.grok/config.toml` labels stay (`v89-x07`).

### D-452 — Headless continue suggests --fork-session when another Grok holds the session

`v104-x05`. `grok -p <prompt> -c` resolves a resume (`MaterializedStartup::Resume`) and would load that session in place (`headless_resume_fork_suggestion` in `crates/codegen/xai-grok-pager/src/headless.rs`). Another live Grok is a row in `active_sessions.json` whose pid is still alive (`other_window_hold` in `crates/codegen/xai-grok-pager/src/app/other_window_fork.rs`). That resume stops before the session opens and prints a line that names `--fork-session`. The same process's pid and a dead pid leave the resume in place. `--fork-session` still copies the session. A resume into a new worktree still opens there. The interactive notice stays Ctrl+F or `/fork`. An unopened copy's place in the session list stays `v104-x07`.

### D-451 — An unopened fork copy lists after its source

`v104-x07`. The session list and `--continue` share one newest-first order (`sort_summaries_for_session_list` in `crates/codegen/xai-grok-shell/src/session/persistence.rs`, the same key in `merge` in `crates/codegen/xai-grok-shell/src/session/merge.rs`, and `merge_and_paginate` in `crates/codegen/xai-grok-shell/src/session/unified_list/cursor.rs`). An unopened `--fork-session` copy is kind `fork` with `forked_at` set and `last_active_at` absent or still before that copy. When its source is on the list, the copy sorts at the source's recency, immediately after the source, so `--continue` opens the source. A copy that has had a turn keeps its own recency and can be the continue target. An empty worktree fork stays kind `worktree` and stays the continue target. `forked_at` rides on the merged row, so the unified list sorts the same way after it sorts again. The copy's displayed time stays its own. A short page that ends on the source still keeps the copy. `grok -p -c` fork-session stays `v104-x05`.

### D-450 — Queued prompts stay shown after the session list stops

`v104-x03`. Prompts queued behind a running turn are the shell queue broadcast `x.ai/queue/changed` (`handle_queue_changed` in `crates/codegen/xai-grok-pager/src/app/acp_handler/queue.rs`), mirrored into `shared_queue`, plus local `pending_prompts`. `QueuePane::sync_from_merged` (`crates/codegen/xai-grok-pager/src/views/queue_pane.rs`) paints them and leaves out the running id. The agent view calls `sync_queue_pane` on the next frame. The session list stops updating when `TaskResult::RosterLoaded` or `DashboardSessionsLoaded` (`crates/codegen/xai-grok-pager/src/app/dispatch/task_result.rs`) lands, when `SessionListLoaded` lands (`handle_session_list_loaded` in `crates/codegen/xai-grok-pager/src/app/dispatch/session/foreign.rs`), and when `x.ai/sessions/changed` upserts a roster row (`handle_sessions_changed`). Those paths leave the queue in place. The next pane sync still paints the queued rows. Session-list order of an unopened `--fork-session` copy stays `v104-x07`.

### D-449 — A full session copy already keeps the typed `/compact` row

`v104-x11`. `--fork-session` calls `fork_session_in` (`crates/codegen/xai-grok-shell/src/session/fork.rs`), which copies through `copy_session_data_sync`. A full copy leaves `target_prompt_index` unset, so `copy_updates_streaming` writes every `updates.jsonl` line, including the host-turn echo `persist_typed_compact_prompt` writes (D-447). `prepare_replay_lines` keeps that echo, and reload paints it as the prompt row. A `/compact` that sat in a rewound branch stays rewound. Opening a `/btw` answer as its own session stays `v103-x04` (D-435).

### D-448 — A `/compact` after `/rewind` stays in the reloaded transcript

`v104-x10`. The typed command is the host-turn echo `persist_typed_compact_prompt` writes (D-447). `/rewind` appends `RewindMarker` before that echo (`persist_xai_update_only` in `crates/codegen/xai-grok-shell/src/session/acp_session_impl/rewind.rs`). `filter_rewind_lines` keeps updates that follow the marker and drops a compact that sat in the rewound branch. Reload paints the kept echo as the prompt row. A full copy that keeps the row stays `v104-x11`.

### D-447 — A typed `/compact` is a prompt row after reload

`v104-x09`. A typed `/compact` is a local queue command (`QueueEntryKind::Command` in `crates/codegen/xai-grok-pager/src/app/dispatch/queue.rs`). The drain paints that text as a prompt row, then `CompactStarted`. `SessionCommand::CompactSession` in `crates/codegen/xai-grok-shell/src/session/acp_session_impl/run_loop.rs` writes the same text with `persist_typed_compact_prompt` before `run_compact`. Reload paints that host-turn echo as a prompt row, then the start and result lines from the stored completion (`v103-x12`). The outcome of a compact is inserted before the first prompt that follows that run's `CompactStarted`. The echo stays out of the model conversation. A `/compact` typed right after `/rewind` stays `v104-x10`. A full copy that keeps the row stays `v104-x11`.

### D-446 — Usage from a `/btw` answer has no session to read

`v104-x08`. `grok usage` reads one session's `usage.json` (`crates/codegen/xai-grok-pager/src/usage_cmd.rs`, `SessionUsageFile::load_for_session`). A `/btw` answer is a `BtwEntry` on the parent session's `btw_history.jsonl`. Its `btw_session_id` is `btw-…`, and that id is not a session directory (D-435). The overlay and the folded row copy or close. They do not open a session. There is no session whose usage can include the source. Opening that session stays `v103-x04`. A full copy that keeps a typed `/compact` row stays `v104-x11`.

### D-445 — A failed start still has no supervisor to name the Node binary

`v104-x06`. The note names the Node binary a failed start of Grok Build 2.0 cannot run, instead of telling you to install Node. That sentence belongs to `gateway_bridge::local_workspace_supervisor::start_own`, the same starter as D-426, D-431, and D-436. `start_own_local_workspace_if_needed` in `crates/codegen/xai-grok-shell/src/agent/mvp_agent/agent_ops.rs` is compiled only for `local-workspace` on Unix. `xai-grok-shell` leaves `local-workspace` off by default (`default = []`). The shell crate has no `mod gateway_bridge`. A search for a Node lookup on that start found no message to change. The only "Install Node.js" sentence is the npm update hint in `xai-grok-update`. A supervisor added so a missing binary can be named would invent the starter. `v103-x05` stays deferred (D-436).

### D-444 — Send Now after the planner round still steers the next plan

`v104-x04`. Send Now into an active goal is planner steering plus a mid-turn interjection (D-424). Steering lived only on the planner run. When that run was already taken, the text was discarded. A message that arrives after the round is taken and before planning commits is kept and folded into the next plan. A message after the plan is committed stays an interjection. The in-run cancel and replan (`send_now_restarts_planner_with_all_steering`) is unchanged. The planning badge still clears before the plan file is published.

### D-443 — Copied tables also offer an HTML table

`v104-f01`. The buttons under a finished table stay `[TSV]`, `[CSV]`, and `[Markdown]` (D-160). A click still writes that button's plain text. The same cells are also offered as `<table border="1">`, one `<td>` per cell. `&`, `<`, and `>` are escaped. A newline inside a cell is `<br>`. Drag-select of a table still copies TSV as the plain text, and that drag offers the HTML table for the cells it copied. One cell is a one-cell table. A drag that falls back to a linear sweep stays plain text, and so does a code-block copy. OSC 52 and the tmux buffer stay plain text. On macOS the HTML pasteboard is written by `osascript` so this process does not link AppKit. On Linux and Windows, arboard writes `text/html` after the plain copy, and that write does not follow with `wl-copy`. macOS and Windows pasteboards were not exercised.

### D-442 — Package version 1.0.103

The package version and the embedded changelog now include 1.0.103. `/release-notes` still prepends CDN `# ` sections whose headings are absent from that file. Every 1.0.103 row is terminal. The next pending row is `v104-f01`.

`v103-x04` stays deferred (D-435). `v103-x05` stays deferred (D-436). `v103-x11` stays deferred (D-439). The GitHub Release lists the shipped rows and names those rows under Not in this build.

Signed-in `grok-1.0.102` and `grok-1.0.103` wrote system prompts that match. The empty-name built-in user rule matches. `templates/prompt.md` and `built_in_user_rules()` stay as they are.

### D-441 — A collapsed shell command paints the header only

`v103-x02`. `v93-x01` stays done (D-352). That row painted one line per openable link on a collapsed execute row. This note leaves the collapsed row as the header.

`DisplayMode::Collapsed` in `ExecuteToolCallBlock::output` (`crates/codegen/xai-grok-pager/src/scrollback/blocks/tool/execute.rs`) pushes the header lines and stops. `DisplayMode::Expanded` and `DisplayMode::Truncated` still call `render_with_truncation`, which paints stdout through `render_terminal_lines`. The scrollback link overlay scans those painted lines. Opening the command is how a link in the output is copied or opened. A URL already written on the header stays on the header. A bare path stays in the opened body. When the command printed no stdout, the opened row paints the error text, and an error URL is opened from that text.

### D-440 — A second `/compact` is already refused while the first is still waiting after the turn ends

`v103-x06`. A `/compact` typed during a turn is a local command row (`pending_prompts`, `QueueEntryKind::Command`). `another_compact_is_queued` in `crates/codegen/xai-grok-pager/src/app/dispatch/turn.rs` is true while that row is still there. `dispatch_send_prompt_inner` in `crates/codegen/xai-grok-pager/src/app/dispatch/prompt.rs` refuses the next empty `/compact` before the composer is cleared. The toast is `A compaction is already queued`. Minimal mode writes that sentence to the scrollback. The typed command stays in the composer.

A live `TurnCompleted` leaves the driver in `TurnRunning` until `PromptResponse`. `finalize_turn_from_terminal` in `crates/codegen/xai-grok-pager/src/app/turn_completion.rs` arms the reconcile and leaves the turn running, so the drain stays blocked and the compact stays queued. Enter on a second `/compact` in that window returns no effects. A `PromptResponse` whose server queue still holds the next turn also leaves the local compact waiting, and the same Enter is refused. A compaction that is already running still accepts one follower into the queue (`compact_behind_a_running_compaction_still_queues`). Refusing a compact that is already queued while the turn is running stays `v101-x09`.

### D-439 — A refused send or a model switch that does not fit has no literal mark to keep

`v103-x11`. A prompt the server refused goes back through `restore_refused_prompt_for_manual_resend` in `crates/codegen/xai-grok-pager/src/app/dispatch/auth.rs`. That writes `InFlightPrompt` text, chips, images, and the cursor into an empty composer. A send the agent never acknowledges goes back through `rewind_in_flight_prompt` in `crates/codegen/xai-grok-pager/src/app/dispatch/turn.rs`, which `fire_fail_safe` in `crates/codegen/xai-grok-pager/src/app/dispatch/prompt_ack.rs` calls. That restore writes the same fields.

A model switch that does not fit is `SwitchModelError::IncompatibleAgent` in `handle_switch_model_complete` (`crates/codegen/xai-grok-pager/src/app/dispatch/session/lifecycle.rs`). It opens `open_agent_type_mismatch_question`, which calls `prompt.stash()`. Closing the question restores that snapshot in `submit_question_answers` (`crates/codegen/xai-grok-pager/src/app/agent_view/interactions.rs`) via `prompt.restore`. `StashedPrompt` in `crates/codegen/xai-grok-pager/src/views/prompt_widget/mod.rs` stores text, cursor, images, chips, the image counter, and the image undo stash.

`InFlightPrompt` and `StashedPrompt` have no field for a literal mark. The send path's `literal` argument still skips slash parsing for that one call only (D-427). The next Enter on the restored text has nothing to read, so an unmarked `/compact` still runs as a command (`v54-x14`). Keeping literal and run-alone options on any unsent restore stays `v100-x01` (D-408).

### D-438 — `/context` already keeps the rewound turn count after a reload that missed that turn's start

`v103-x09`. `/context` reads `ContextInfo.turn_count` from `build_session_info` in `crates/codegen/xai-grok-shell/src/session/acp_session_impl/session_setup.rs`. That field is `signals.turn_count`. A conversation rewind clips the counter to the rewind target and queues `PersistenceMsg::Signals` from `handle_rewind` in `crates/codegen/xai-grok-shell/src/session/acp_session_impl/rewind.rs`. Cold load in `crates/codegen/xai-grok-shell/src/session/acp_session_impl/spawn.rs` calls `restore_signals` when `signals.json` is present. With no file, `seed_counts` uses the user-item count minus one and counts tool calls from assistant items. A reload whose rewind turn never stored its start still returns the clipped count and the tool-call count stored in that file. Reseeding the reloaded transcript produces a different turn count and a tool-call count of zero.

### D-437 — `/rewind` already stays closed while a turn is settling

`v103-x07`. Slash `/rewind` (`crates/codegen/xai-grok-pager/src/slash/commands/rewind.rs`) returns `Action::RewindShowPicker`, and `dispatch_send_prompt` runs that action immediately. `dispatch_rewind_show_picker` in `crates/codegen/xai-grok-pager/src/app/dispatch/rewind.rs` installs `RewindPhase::CancelOffer` and returns no effects while `AgentState::is_busy()`. `dispatch_rewind` uses that same gate.

A live `TurnCompleted` leaves the driver in `TurnRunning` until `PromptResponse`. `finalize_turn_from_terminal` in `crates/codegen/xai-grok-pager/src/app/turn_completion.rs` arms the reconcile and leaves the turn running. `/rewind` in that window installs the cancel offer, and the point list stays closed. Accepting the offer emits `CancelTurnThenFetchRewindPoints`. `handle_rewind_points_loaded` then opens `RewindPhase::Picker`, including while the session is `TurnCancelling`. The shell lists points from `get_rewind_points` with no busy check. The pager owns the closed list.

### D-436 — A failed start still has no supervisor to name the missing folder

`v103-x05`. The note names the missing working folder when a failed start of Grok Build 2.0 cannot find Node for that reason. That sentence belongs to `gateway_bridge::local_workspace_supervisor::start_own`, the same starter as D-426 and D-431. `start_own_local_workspace_if_needed` in `crates/codegen/xai-grok-shell/src/agent/mvp_agent/agent_ops.rs` is compiled only for `local-workspace` on Unix. `xai-grok-shell` leaves `local-workspace` off by default (`default = []`). The shell crate has no `mod gateway_bridge`. A search for a Node lookup on that start found no message to change. A supervisor added so a missing folder can be named would invent the starter. The Node binary a start cannot run stays `v104-x06`.

### D-435 — A /btw answer still has no path into its own session

`v103-x04`. The note keeps images, attached files, and code citations when a finished `/btw` answer is opened as its own session. D-309 still holds. `x.ai/btw` (`crates/codegen/xai-grok-shell/src/extensions/btw.rs`) sends `SessionCommand::SideQuestion` and returns the answer. `handle_side_question` stores a `BtwEntry` on the parent session's `btw_history.jsonl` under a `btw-` id. That id is not a session directory. The overlay (`crates/codegen/xai-grok-pager/src/views/btw_overlay.rs`) offers copy and close. The folded row (`crates/codegen/xai-grok-pager/src/scrollback/blocks/btw.rs`) offers copy. Neither calls `switch_to_agent` or `dispatch_new_session_from_tab`. A same-directory fork that already keeps those prompt parts stays `v100-x03` (D-404). Usage on a session opened from a `/btw` answer stays `v104-x08`. A full copy that keeps a typed `/compact` row stays `v104-x11`.

### D-434 — Package version 1.0.102

The package version and the embedded changelog now include 1.0.102. `/release-notes` still prepends CDN `# ` sections whose headings are absent from that file. Every 1.0.102 row is terminal. The next pending row is `v103-x03`.

`v102-x04` stays deferred (D-426). `v102-x06` stays deferred (D-427). `v102-x12` stays deferred (D-431). `v102-x13` stays deferred (D-433). The GitHub Release lists the shipped rows and names those rows under Not in this build.

Signed-in `grok-1.0.101` and `grok-1.0.102` wrote system prompts that match. The empty-name built-in user rule matches. `templates/prompt.md` and `built_in_user_rules()` stay as they are.

### D-433 — Cursor CLI chat lookup is absent

`v102-x13`. The note says a Cursor CLI chat lookup treats a symlink under a chat id as no chat. `scan_foreign_sessions` in `crates/codegen/xai-grok-foreign-sessions/src/lib.rs` supplies a cursor scanner that returns no sessions. `ForeignSessionSource::CursorCli` is a label on summaries that scanner never produces. Opening a Cursor row formats `/resume-cursor {id}` in `crates/codegen/xai-grok-pager/src/app/foreign_sessions.rs` and does not read a chat directory. No path in this tree joins a Cursor chat id to a file. The chat-id directory layout is absent, so there is no symlink check to add. The compat `sessions` cell stays staged until a scanner exists.

### D-432 — Rewind moves past a steer under steers that vanished together

`v102-x14`. `/rewind` opens the picker on the newest listed point. When that point's row is gone, the highlight moves to the nearest older point that still has a row. That older point can be a steer that is still on screen. When at least two newer listed points also have no row, those steers disappeared together, and the highlight moves past the steer under them to the next older point that still has a row. When that steer is the only row left, the highlight stays on the newest listed point. One vanished steer above a steer that is still there leaves the highlight on that steer. A newest steer that still has a row stays the highlight. The vanished points stay in the list.

### D-431 — A Windows start stops when the service cannot be read

`v102-x12`. On Windows, a failed start of Grok Build 2.0 stops as soon as it cannot read the service, instead of waiting out the startup deadline. That read belongs to `gateway_bridge::local_workspace_supervisor::start_own`, the same starter as D-426. `start_own_local_workspace_if_needed` in `crates/codegen/xai-grok-shell/src/agent/mvp_agent/agent_ops.rs` is compiled only for `local-workspace` on Unix. `xai-grok-shell` leaves `local-workspace` off by default. The shell crate has no `mod gateway_bridge`. A search for the Windows service manager (`OpenSCManager`, `OpenService`, `QueryService`) and for a startup deadline found no such read. `parse_gateway_url` in `crates/codegen/xai-grok-shell-base/src/env.rs` keeps the process in local mode. The official 1.0.102 user guide does not describe this stop. A supervisor added so a missing service read can return before a deadline would invent the starter. The missing working folder when Node cannot be found stays `v103-x05`. The Node binary that cannot be run stays `v104-x06`.

### D-430 — A `/compact` during a turn keeps its rows after a reconnect

`v102-x11`. A `/compact` typed while a turn is running is queued, then paints `CompactStarted` and its outcome in the local scrollback. Those lines are not written to the session. A reconnect that replays the session keeps the rebuilt transcript and drops the stash, so the lines disappear. `run_compact` also stores `AutoCompactCompleted` with no elapsed time. Replay paints that as `CompactionCompleted`, which this client hid while the command was in flight.

When that replay finishes, the local lines are copied back into the gap before the next user prompt. One replayed completion with no elapsed time is removed for each restored `CompactCompleted`. A reconnect that keeps the stash already has the lines. A failed reconnect restores the stash. An automatic compaction's own start and result stay on the replay. Keeping the lines after a reload, including in minimal mode, stays `v103-x12`. A typed `/compact` showing as a prompt row after a reload stays `v104-x09`.

### D-429 — `/context` already omits a prompt an exit left unfinished

`v102-x08`. `/context` prints `Turns:` from `ContextInfo.turn_count`. `build_session_info` fills that from `signals.turn_count`. The counter moves when a prompt starts (`AgentTask::new_prompt` calls `increment_turn`). `signals.json` is written from the turn-end snapshot (`report_turn_delta`) and from a rewind clip.

`/exit` and a signal quit dispatch `Action::Quit`. The agent worker then runs `flush_all_sessions`, which sends `Shutdown(Graceful)`. That arm persists resume status and runs session-end hooks. It does not cancel the running turn, so it does not call `emit_turn_completed`. The open increment stays in memory and dies with the process. The file on disk is still the last finished turn.

The next load restores that file, and `/context` shows the finished count. With no file, the seed is the user-message count minus one, so a transcript that already contains the unfinished prompt still shows a count without it. A prompt the user stopped with Esc or Ctrl+C, and a prompt a session close or delete cancelled, still settle and stay in the count. Those turns ended. Keeping the count across a reload that missed a rewind turn's start stays `v103-x09`.

### D-428 — Rewind starts past a steer point whose row is gone

`v102-x07`. `/rewind` opens the picker on the newest listed point. A steer takes the next prompt index, and that index stays on the steer row. After that row is removed, the shell can still list the index. The highlight moves to the nearest older point whose row is still in the transcript. The vanished point stays in the list. A newest point that still has a row stays the highlight, including a steer that is still there. A transcript with no prompt indices stays on the newest point. A later steer that is still listed when the steers above it disappear together stays `v102-x14`.

### D-427 — A steer or Send Now has no literal mark to keep

`v102-x06`. A prompt given back unsent from a steer or Send Now is `rewind_in_flight_prompt` in `dispatch/turn.rs`, or the `SendPromptNowFailed` requeue in `dispatch/task_result.rs`. Those paths put the text, chips, and images back. `InFlightPrompt`, `QueuedPrompt`, and `StashedPrompt` store those fields. The send path's `literal` argument skips slash parsing for that one call. Plan revise and a chip click pass it. A steer and Send Now do not, and the value is not stored on the composer. Composer modes are Normal, Bash (`! `), and Remember (`# `). The pager has no typed `\` in front of `/`. Official 1.0.102's keyboard and slash pages do not describe this mark. An unmarked `/compact` or `/help` on Send Now still runs as a command (`v54-x14`). The same mark on a refused send or a model switch that does not fit stays `v103-x11`. Keeping literal and run-alone options on any unsent restore stays `v100-x01` (D-408).

### D-426 — A failed start that repeats a system error

`v102-x04`. The note is the first line of the failed-start series. Later lines name a Windows service read (`v102-x12`), the missing working folder when Node cannot be found (`v103-x05`), and the Node binary that cannot be run (`v104-x06`). That starter is `gateway_bridge::local_workspace_supervisor` (`start_own`). `local-workspace` is off in this build, and the module is not in the tree. The TUI start that does exist reports a timeout, a managed-requirements failure, or a session-create failure once. Adding a supervisor so it can stop repeating an error it does not print would invent it. Those later rows stay pending until their own turns.

### D-425 — `/context` turn count follows a rewind

`v102-x03`. After a rewind, `/context` shows how many turns remain. That number is the rewind target, so the count still updates when the transcript never stored that turn's start. A preview that does not rewind leaves the count where it is, and a files-only rewind leaves it where it is. The next turn still counts. An unfinished prompt left by an exit stays `v102-x08`. Keeping the count across a reload that missed the rewind turn's start stays `v103-x09`.

### D-424 — Send Now during a running goal drops a recap that would omit it

`v102-x02`. Send Now during an active goal merges into planner steering and a mid-turn interjection. A session recap keeps human turns only, so that message would be missing. The recap epoch bumps again immediately before that merge. Composer Send Now already bumped when the prompt was accepted, so that path bumps twice. A queued-row Send Now bumps once there. A recap whose transcript would still omit the message is not shown. Manual `/recap` reports that none is available. An automatic recap already painted after the last human prompt is removed when the steer is painted while the goal is active. A goal that is not active, a manual recap, and a recap from before an earlier human prompt stay. A later human turn lets a recap include the session again.

### D-423 — Package version 1.0.101

The package version and the embedded changelog now include 1.0.101. `/release-notes` still prepends CDN `# ` sections whose headings are absent from that file. Every 1.0.101 row is terminal. The next pending row is `v102-x02`.

`v101-x08` stays deferred (D-417). The GitHub Release lists the shipped rows and names that row under Not in this build.

Signed-in `grok-1.0.100` and `grok-1.0.101` wrote system prompts that match. The empty-name built-in user rule matches. `templates/prompt.md` and `built_in_user_rules()` stay as they are.

### D-422 — A vanished steer confirms the point before it

`v101-x07`. `/rewind` keeps an exact steer index when that point is still listed. When the index is gone, it confirms the greatest remaining point before that index. When every remaining point is later, the picker opens on the closest of those instead of confirming one. Removing the selected steer leaves the highlight on the enclosing user prompt, so the next prompt does not become the rewind target. Picker preselect in Grok Build 2.0 stays `v102-x07` and `v102-x14`.

### D-421 — Exit 127 says the shell could not start the command

`v101-x03`. Session refresh and the per-model auth helper both parse the command through `parse_token_output`. A command the shell runs that exits 127 reports that the shell could not find or start the command, and the status stays in that error. A direct spawn the process cannot launch reports `command failed to start`.

### D-420 — Cursor `.mdc` rules load from frontmatter

`v101-f01`. A direct `*.mdc` child of `.cursor/rules` uses the same frontmatter as the read path. `alwaysApply: true` puts the body in the session instructions, and that path is marked injected so a later read does not attach it again. A `globs` pattern with `alwaysApply` false stays out of the session set; a matching read still attaches the body. A `description`, with neither of those, loads the description and tells the agent to read the file when the description matches. A file with none of the three is left for an explicit mention. `*.md` rules stay in the session instructions. Nested files under `.cursor/rules` stay on the read path.

### D-419 — An incompatible model switch drops an unsent upgrade retry line

`v101-x06`. The transcript sentence is `Subscription upgraded to {tier}. Retrying…`, painted when a credit-limit recheck queues the stashed prompt. `maybe_drain_queue` holds that prompt while `model_switch_pending` is set. `SwitchModelError::IncompatibleAgent` returns before the drain, so the prompt stays queued. That line has no following user prompt and is removed. A line that already has a user prompt stays. Canceling the queued retry is `v102-x10`. Deleting it with `x` is `v103-x08`.

### D-418 — A worktree fork keeps source prompt attachments

`v101-x05`. A worktree fork copies through `copy_session_data_sync` with a different cwd, so `transform_conversation_cwd` rewrites workspace paths in the copied chat text. The image content part stays as stored. `updates.jsonl` is copied line by line, and the notification session id becomes the child's.

`worktree_fork_keeps_images_attached_files_and_code_citations` forks `/repo` into `/repo-worktree`. The copied prompt still has `<attached_files>`, `<code_selection>`, and `fn kept() {}`. The selection path is `/repo-worktree/src/lib.rs`. The image placeholder path follows the worktree. The image part stays `file:///repo/shot.png`. The four user chunks are still the text, the image bytes, the file link, and the citation body. Same-directory copy stays `v100-x03`.

### D-417 — Large-attachment fork has no size error that reaches the UI

`v101-x08`. Forking creates the child directory in `create_session_dir_owner_only` before the copy returns. The following load uses `acp_send_bounded` (180s). Headless reports the same order: the fork id is already known, then the load error is reported. That is the UI failure the note describes, and it needs a call that fails because the attachments are large.

The copy path drops or strips oversized bytes and still returns success. `copy_updates_streaming` discards a line past 64 MiB. A torn line is skipped. `strip_invalid_images` replaces a data URI over 20 MiB decoded and still returns the items. Chat history is read with `usize::MAX`, so the byte and item caps stay open. Checkpoints and sidecars copy as files or are skipped. `copy_session_dir_to_memory` warns on a read error and still returns the snapshot.

Replay of an image `session/update` goes through `forward_raw_replay_line`, `JsonRpcMessage::wrap`, and `write_message` of `ServerMessage::Acp`. `replayed_pager_image_stays_inside_the_leader_frame` measures that path. Base64 grows one byte on the updates line and one byte in the leader frame. For this notification the frame is 163 bytes longer than the disk line. A pager image stops at 50_000_000 raw bytes (`MAX_SEND_BYTES`). That base64 frame is 66,667,260 bytes. The leader cap is 67,108,864, so the image fits with 441,604 bytes of room. A kept updates line of the full 64 MiB frames 163 bytes over the cap. The pager image's room is larger than that overflow, so `write_outbound` breaking on `MessageTooLarge` does not fire for an image this tree will send.

The 8 MiB simplex write waits while its buffer is full. The response reader runs on its own task. The ACP line cap and the leader frame cap are both 64 MiB. The 32 KiB fitter applies to `x.ai/task_completed`. `replay_leaves_other_oversized_records_alone` still forwards every other record. A file over 5_000 tokens is stored under `pasted/` or `attachments/` instead of one ACP line. Worktree image retention stays `v101-x05`. The same-directory copy of image chunks stays `v100-x03`.

Searched the fork copy, chat-history load, replay, the leader frame, the pager session-load timeout, and the image send cap. An attachment this tree stores does not take one of those paths into a UI error.

### D-416 — A held rewind stays on its row after reconnect

`v101-x04`. A rewind that is already open stays open across a reconnect. It stores a prompt index. A full replay replaces the transcript, and follow then highlights the last reply and scrolls to the bottom. That leaves the rewind's row unselected, or off the page.

When the reload window closes, the open rewind resolves its prompt index in the transcript that is now live. The next layout selects that row. When the row is off the page, the layout scrolls it into view. Follow is off for that layout so the bottom pin cannot hide the row. A row already on the page keeps its scroll offset. The picker cursor stays on the point the user had. Picker preselect when a steer row disappears stays `v101-x07`, `v102-x07`, and `v102-x14`.

### D-415 — A queued prompt opens on its own page

`v101-x02`. When a queued prompt's turn starts and page-flip is on, the viewport top is that prompt. System notes directly above it, including a worktree-ready line and a model-switch result, stay in the transcript above the new page. The first prompt still keeps earlier rows when they fit on the opening page.

This replaces the viewport anchor from `v73-x08` (D-093) and `v75-x01` (D-095). Those rows stay done.

### D-414 — /context lists the loaded instruction files

`v101-x01`. The AGENTS.md row in `/context` keeps its token estimate and its file count. Under that row, each path in `prompt_context().agents_md_files` is listed on its own line, in load order. That vector is the AGENTS.md files and the project rules files the session already loaded. A session that loaded none of them still omits the row.

`.cursor/rules/*.mdc` loading stays `v101-f01`. Turn-count updates stay `v102-x03`, `v102-x08`, and `v103-x09`.

### D-413 — Package version 1.0.100

The package version and the embedded changelog now include 1.0.100. `/release-notes` still prepends CDN `# ` sections whose headings are absent from that file. Every 1.0.100 row is terminal. The next pending row is `v101-x01`.

`v100-x01` stays deferred (D-408). The GitHub Release lists the shipped rows and names that row under Not in this build.

Signed-in `grok-1.0.99` and `grok-1.0.100` wrote system prompts that match. The empty-name built-in user rule matches. `templates/prompt.md` and `built_in_user_rules()` stay as they are.

### D-412 — Send Now says the queued row is still waiting

`v100-x07`. Send Now on a queued row toasts `Queued prompt is still waiting` when `can_send_now()` is false, and the row stays queued. The queue shortcut is the gesture. Idle, a turn that is cancelling, and a wake whose cancel is already in flight all take this path. The row is still in `pending_prompts` or the server mirror.

`Queued prompt is no longer in the queue` stays when delete or edit finds the mirror no longer lists the row. A pane id the mirror already dropped stays silent on this shortcut. A protected row still returns without a toast. Empty Enter on the composer does not toast, because that key is Send Now only while `can_send_now()` is true.

### D-411 — Rewind from a selected steer opens on that steer

`v100-x04`. A drained steer takes the next `prompt_index` slot. The chat-state counter increments, `prompt_texts` stores the typed buffer text, the conversation item records that index, and the persisted chunk stores `_meta.promptIndex` plus `displayText` of that typed text. The pager stamps the index onto the existing interjection block through `x.ai/session/interjection` with `promptIndex`. `shell_prompt_index_at` returns that index when the selected block is the indexed steer. A later entry in the same turn still maps to the turn's starting prompt. An interjection with no `promptIndex` stays out of the positional count. Cancelling the running turn uses `active_message_parent_prompt_index` while that index is below the prompt counter, so the turn remains the cancel cut after a mid-turn steer. File snapshots stay on the turn index. Picker preselect when a steer row disappears is `v101-x07`, `v102-x07`, and `v102-x14`.

### D-410 — MCP sign-in continues when the credential file cannot be read

`v100-x08`. A missing `mcp_credentials.json` is already an empty store. A file that cannot be read or parsed made `McpCredentialStoreAdapter::load` return `AuthError::InternalError`. rmcp's HTTP auth client sends the request that starts sign-in only when `get_access_token` is `AuthorizationRequired`, which is `load` returning `Ok(None)`. Any other load error aborts before that request, and `initialize_from_store` fails hydration instead of reporting that no credentials were stored.

`load` now warns and returns `Ok(None)` when the store cannot be read or parsed. A readable store is unchanged. `save` and `clear` already rebuild from an empty store when the read fails.

### D-409 — stream-json names read and shell tool calls

`v100-f01`. A file read is `tool_call.readToolCall` and a shell command is `tool_call.shellToolCall`. Other tools stay `function` with the raw result, and a failed one of those still uses subtype `failed`.

`args.path` is the model's `path`, `target_file`, or `file_path`. `offset` and `limit` are written when the model sent them, `0` included. A completed read uses `FileContent.raw_output` as `content` (that is the file text; `content` on the struct is the line-numbered view). `totalLines` is omitted at `0`. `isEmpty` is written only when that text is empty. `path` is `absolute_path` when it is non-empty. Image and PDF-page reads are `success` with neither `content` nor `path`. A failed read is `result.error.errorMessage` on subtype `completed`.

Shell `stdout` is the combined output bytes as text, not `output_for_prompt`. Exit `0` and the `-1` placeholder omit `exitCode`. `outputTruncated`, `outputTotalBytes` (a decimal string), and `isBackground` are written when the `Bash` result carries them. `outputLocation.filePath` is written when that output was cut short. A `timeout` or `max_runtime` stop, or `timed_out`, is `failure` with `aborted` and `SHELL_ABORT_REASON_TIMEOUT`. `cancelled` or `killed` uses `SHELL_ABORT_REASON_USER_ABORT`. `signal 15` is `SIGTERM`; `oom` omits `signal`. `BackgroundTaskStarted` is `success` with `isBackground` true, the output file, and `pid` when known. A shell that failed before a `Bash` result is `spawnError`.

Wire names `read_file`, `read`, and `hashline_read` are reads. `bash`, `run_terminal_cmd`, `run_terminal_command`, and `shell` are shells. A renamed tool follows `x.ai/tool` kind `read` or `execute`.

### D-408 — Unsent composer restore has no literal or run-alone options

`v100-x01`. A prompt returned to the composer before the server acknowledges it is `rewind_in_flight_prompt` in `dispatch/turn.rs`. That restore puts the stashed text, chips, images, and cursor back. `InFlightPrompt` stores those fields. `StashedPrompt` stores text, cursor, images, chips, and the image undo stash.

The send path's `literal` argument skips slash parsing for that one call. Plan revise and follow-up notes pass it. The value is not stored on the in-flight prompt or the composer, so the next Enter has nothing to read. Searched the pager, the shell prompt request, `PromptBlockMeta`, `QueueEntryMeta`, and the prompt-queue combine gates for `run_alone`, `run-alone`, and a per-prompt opt-out of combine. None of those is a composer option. The keyboard and slash pages do not describe one. Headless `--verbatim` skips `<user_query>` wrapping on `-p`. The 1.0.100 bullet does not name the key, the meta field, or how the options are set.

`v102-x06` and `v103-x11` name a literal mark on a steer, Send Now, a refused send, and a model switch. Those rows stay pending.

### D-407 — A blocked prompt is not the next model send

`v100-x09`. A `UserPromptSubmit` block requeues that prompt at the front of the local queue and arms `hook_block_hold`. A later composer submit, bash line, interjection, or send-now removes that row before anything drains. A follower parked behind it is the next send, and the new text waits behind that follower. The blocked-prompt card closes, and its composer draft returns.

Explicit Resend and saving an edit of the blocked row still drain that row. `v100_x09_next_prompt_does_not_send_blocked_text`, `v100_x09_follower_resumes_without_blocked_text`, `v100_x09_bash_does_not_send_blocked_text`, and `v100_x09_next_prompt_restores_the_card_draft` lock the new submission. `v100_x09_resend_still_sends_blocked_text` and `v100_x09_edited_blocked_row_still_sends` lock those two sends.

### D-406 — Session content search finds an unused fork

`v100-x06`. `fork_session_in` copies `updates.jsonl` and stamps `session_kind` `"fork"`, `parent_session_id`, and `forked_at`. That child is not an unused optimistic husk. The search source lists every non-hidden session, and a launch bootstrap reindexes that list even when a completed marker already exists. The query is scoped to the fork's working directory. The copied user text is the match.

`restart_search_finds_an_unused_fork` indexes the parent, drops that process, forks without opening the child, and searches again. The child row matches on content.

### D-405 — Extra file links stay named

`v100-x05`. `parse_prompt_with_skills` collects every `@` token in `collect_file_references` and reads each one. A meta-less resource link the typed text does not already name is copied into the query as `@path` and listed under Referenced resources. A file that cannot be read stays in that query and in that list, and it has no `<file_contents>` body. A readable file's body is attached once, with its path on the tag.

Nothing in that loop stops after a count. `MAX_PLACEHOLDERS_PER_PROMPT` bounds image placeholders. The 1.0.100 user guide's `@` section states no mention cap. `file_links_past_the_image_placeholder_cap_stay_named` sends one more file link than that image cap, plus a missing file, and every link is named.

### D-404 — A fork already keeps source prompt parts

`v100-x03`. A same-directory fork copies `chat_history.jsonl` through `copy_session_data_sync`. The user item keeps its text, including `<attached_files>` and `<code_selection>`, and its image part. `updates.jsonl` is copied line by line, so the text chunk, image chunk, file link, and embedded citation stay. The notification session id becomes the child's. `transform_conversation_cwd` stays off when the working directory is unchanged, and it leaves image URLs alone.

`fork_keeps_images_attached_files_and_code_citations` loads that child and checks those parts. A worktree fork's path rewrite is `v101-x05`.

### D-403 — `--add-dir` refuses a shared parent

`v100-x02`. The 1.0.100 user guide refuses `--add-dir` when every folder of the session sits directly in one parent folder. The 1.0.99 guide had the trust refusal and the working-directory-only refusal, and lacked that parent clause. Short help now says the folder is in addition to the working directory.

`refuse_untrusted_add_dirs` takes the session working directory. A relative `--add-dir` is joined to that directory. A missing folder and an untrusted folder still fail with those messages. When every named folder exists and is trusted, the set is refused if the working directory and each `--add-dir` have the same immediate parent. A folder under another parent, including a nested folder, is kept. Sandbox extra write roots and the headless `additional_directories` attachment stay on that path.

Signed-in local-model runs of `grok-1.0.99` and `grok-1.0.100` rejected every `additionalDirectories` list before a parent check, with `additionalDirectories is not supported: a session works only in its cwd`. That sentence is absent from this tree. Interactive `NewSessionRequest` does not attach startup dirs. `new_session` ignores `additional_directories`.

### D-402 — Package version 1.0.99

The package version and the embedded changelog now include 1.0.99. `/release-notes` still prepends CDN `# ` sections whose headings are absent from that file. Every 1.0.99 row is terminal. The next pending row is `v100-x02`.

These 1.0.99 rows stay deferred: `v99-f04` (D-385), `v99-x03` (D-395), `v99-x06`, `v99-x08`, `v99-x10`, `v99-x11`, `v99-x12`, `v99-x14`, `v99-x15` (D-400), `v99-p01` (D-401), `v99-p02`. The GitHub Release lists the shipped rows and names those under Not in this build.

Signed-in `grok-1.0.98` and `grok-1.0.99` wrote system prompts that match. The empty-name built-in user rule matches. `templates/prompt.md` and `built_in_user_rules()` stay as they are.

### D-401 — Multi-image attachment checks have no named hot path

`v99-p01`. The note says image attachment checks are faster for messages with multiple images. It does not say which check was slow, or what changed.

`normalize_images_in` awaits each image before the next. Each in-cap image takes a header probe (`validate_image_bytes_with`, full decode off), a structural walk (`image_structurally_complete`), and a full pixel decode (`validate_image_bytes`). `NormalizeCache` stays off unless remote settings enable it. `load_for_send_limited` reads each pasted image once. `recover_orphan_placeholders_with_prefixes_and_caps` canonicalizes the allowlist once, then each placeholder once. `extract_base64_images` scans the text once. `ScrollbackImageRef::from_path_with_alt` reads each scrollback ref once. None of those re-check the whole set for every image.

Overlapping the awaits, dropping the full decode, or turning the cache on would pick a speedup the note does not name.

### D-400 — Send Now does not cancel a second queued copy

`v99-x15`. The note says Send Now tells the user when a copy of the row was also queued and could not be cancelled. No path here queues a second copy of that row and then tries to cancel the copy.

`force_interject_queue_row` removes a prompt-like local row and sends `SendPromptNow`, or sends `QueueInterjectShared` for a server row. A non-prompt local row toasts `Can't send this now: it runs when the current turn ends` and stays queued. A server row that cannot send now returns with no toast. An unconfirmed optimistic echo waits in `send_now_awaiting_confirm` until `x.ai/queue/changed`.

`dispatch_send_prompt_now` paints the user block, echoes one server row, and sends `Effect::SendPromptNow`. Reconnect puts the text back on `pending_prompts` and toasts `Reconnecting, please wait…`. `TaskResult::SendPromptNowFailed` retires that echo and toasts `Send now failed: {reason} (requeued)` through `requeued_failure_toast`. That is the send failing, not a leftover copy.

`handle_interject_queued_prompt` removes the matching editable row and reinserts it as `send_now`, or merges it into an active goal. A miss that still has `new_text` queued saves the edit. Otherwise it logs `queue send-now no-op` and rebroadcasts. `queue_input`'s send-now insert does not look for another row with the same text. `cancel_turn_for_send_now` cancels the running turn and leaves the queue untouched. An unsettled cancel returns with no client message. `Effect::QueueInterject` and `Effect::QueueRemove` only log when the notification fails to send. `handle_queue_changed` reconciles the broadcast, retires painted blocks the broadcast no longer lists, and fires a parked send-now. It does not toast a sibling that remains. `visible_held_server_row` hides a server row that is the running id, the send-now id, or already painted. `interject_edited_queued` toasts `Queued prompt is no longer in the queue` when the edited row is gone, and `Still queueing, try again in a moment` for an unconfirmed echo. Mouse Send Now uses those same actions. Parent-message admission sets `send_now: false`. Combine only decides which plain prompts may merge.

Nothing in that set cancels a second queued copy, so there is no silent cancel to surface. The note does not name the second row, when the cancel runs, or the sentence. `Queued prompt is no longer in the queue` stays (`v100-x07`).

### D-399 — A linked file the prompt already names is echoed once

`v99-x13`. `parse_prompt_with_skills` copied every meta-less resource link into the query as `@path` and listed it under Referenced resources. A prompt that already named that file then showed the name twice, and both `@` tokens attached the body.

The copy stays when the typed text does not name the file. When it does — the path, `@path`, the link name, or an `@` token whose path is that file or a `/`-bounded suffix of the link path — the extra `@path` stays out of the query and that link stays out of Referenced resources. An `@` mention that resolves to the same path still attaches the body once. A bare name with no such mention attaches the body once and does not add `@path`. A later token that resolves to a path already attached is skipped.

Editor links carry metadata, so they are not copied into the query. Model-authored prompts still do not expand file bodies (`InputAuthority::ModelAuthoredUntrusted`).

### D-398 — Opening a followed session selects the last reply

`v99-x09`. A fresh transcript starts with follow on and no selection. Opening a session fills that transcript, then the first layout calls `handle_follow_mode`. That pass highlighted the last selectable row, so a tool, thought, subagent, or background task after the reply took the highlight.

The empty-selection pass now highlights the last non-empty assistant message in the visible range. A transcript with no such message still highlights the last selectable row. Follow stays on, so the viewport remains at the latest output. An empty streaming placeholder is not a reply.

`response_anchor_in_range` stops at a trailing tool, and `prev_response` turns follow off. A selection already on the tail stays on the tail (`follow_auto_select`). End, PageDown, and send-now still use `goto_bottom`, which keeps the last selectable row. `on_activate` has no caller.

### D-397 — An unsent upgrade retry does not survive reconnect

`v99-x07`. The credit-limit recheck paints `Subscription upgraded to {tier}. Retrying…` and queues the stashed prompt. The drain sends that prompt only when the session can start a turn. A reconnect keeps the line when that drain already painted the user prompt and the send was acknowledged (`prompt_ack` clear). A line with no following user prompt was never sent. A line whose user prompt is still the unacked in-flight row was not accepted. A line painted on the reload staging transcript was not sent either: `loading_replay` blocks the drain. Those lines are removed when the reload window closes. The queued prompt stays. An acknowledged send keeps the line.

### D-396 — Attachment blocks replay in the order they were stored

`v99-x05`. A prompt's blocks are stored in send order, and a session reload forwards that order.

The pager builds one text block, leaving `[Image #N]` chips in the text, then image blocks in paste order (`build_content_blocks_with_prefixes_and_caps_ref`). The shell writes one `UserMessageChunk` per block in that vector's order (`turn.rs`). `replay_session_updates` forwards `updates.jsonl` through `prepare_replay_lines`. `filter_rewind_lines` drops rewind-killed turns and does not regroup the rest. `ReplayToolCollapser` holds tool calls only; other updates, including user chunks, pass through. `strip_context_wrappers` edits text in place.

`ChatReducer::on_user_chunk` appends text parts and uri-bearing image parts in chunk arrival order. `rebuild_chat_history_preserves_user_images` keeps text then image when those chunks arrived that way. `ExportedMessage::from_notification` serializes each notification as stored.

The pager paints the text row. A later image chunk of the same `promptIndex` only marks placeholders already in that text (`handle_user_message`, `note_sent_image_chunk`). It does not open a row or move the chips. `replayed_user_prompt_marks_sent_and_struck_image_placeholders` covers that resume order. No reload path sorts images before text, or text before images, contrary to the stored order.

### D-395 — A header tool list is not a source this tree has

`v99-x03`. Official 1.0.98 and 1.0.99 both accept a hidden `--header` / `-H` value shaped `Name: Value`. With `-p`, `--print`, or `--prompt-file`, both binaries exit 1 before sign-in: `--header is only supported when the session runs on the daemon`. `--version` accepts the flag and does not name a tool-list header. `--leader`, `--no-leader`, and `GROK_DAEMON` / `GROK_SESSION_DAEMON` / `GROK_ON_DAEMON` / `GROK_USE_DAEMON` do not enable that daemon. `grok agent` rejects `--header`.

This tree has no root `--header`. `is_daemon_session_row` is always false. MCP `headers_helper` stays deferred (`v88-f02`, D-328; `v94-x10`, D-357). Agent frontmatter `tools` / `disallowedTools` is a different list: `--tools` and `--disallowed-tools` replace it through `CliAgentOverrides::apply_to_definition` for both the headless session and the interactive session (`apply_interactive_tool_flags`). `joined_cli_tools` joins repeated flags on both paths. Nothing in that path reads an HTTP header as a tool list, and official `-p`'s `startupHints.printRun` is not a field here. The note does not name the header or the merge, so this row does not invent one.

### D-394 — MCP sign-in uses Grok's client metadata document when the server asks for one

`v99-x01`. When authorization-server metadata sets `client_id_metadata_document_supported` and the server has no configured `oauth_client_id`, sign-in uses `https://grok.com/oauth/mcp-client.json` as the `client_id` and binds `http://127.0.0.1:8787/callback`, the loopback redirect that document lists. A pre-registered `oauth_client_id` still wins. A server that does not advertise the flag still uses dynamic client registration and an ephemeral loopback port. If port 8787 is busy and the server also advertises `registration_endpoint`, sign-in falls back to dynamic registration. If 8787 is busy and that is the only registration method, sign-in reports that the published redirect port is in use.

### D-393 — Retry prompts stay in the stashed transcript during reconnect

`v99-x04`. While a reconnect reload window is open, the turn-start shim still adopts the running prompt (`current_prompt_id`, turn boundary, prompt ack) and clears the user-echo skip. It does not push a user-prompt row, follow a new turn, or store an `in_flight_prompt` for a staging entry that the stash already holds. A live `UserMessageChunk` in that window is dropped when its text equals a non-interjection user prompt in the stash, or when its `promptId` equals the prompt id already current. Replayed chunks paint into the rebuild. A live user message with different text and a different prompt id paints and stays on the cursor-tail merge. The guard is `session_reload`, so a fresh session load that only sets `loading_replay` still paints its user prompt.

### D-392 — Held queue rows show their full text while waiting on a subagent

`v99-f02`. While the turn is waiting on a subagent, each held queue row paints its stored text in full: every line, wrapped to the queue width, without a first-line cut and without a `(+N lines)` suffix. ` · protected` and the editing marker stay. The queue's requested height is the wrapped row count. The scrollback floor (`SCROLLBACK_MIN_ROWS`) still bounds the layout, and a taller message scrolls inside the queue. Those rows skip the shared preview overlay. Other waits keep the one-line row. `/queue` still prints the first line plus the line-count suffix.

### D-391 — `--resume=-N` is an index into the current directory

`v99-f06`. Official 1.0.99 `--resume=-N` (the `=` form) is a 1-based index into the same current-directory list `--resume=-1` already uses. Newest is first. Headless rows count only for a headless launch. Equal timestamps keep the smaller session id first. `-0` and `-01` are the newest. A number past the end, and a digit string that does not fit in `u64`, resumes the oldest admissible session. An empty directory prints the existing no-session message. A numeric index is not a title match, including a title that is literally `-2`. Official clap rejects the spaced form (`--resume -2`). This tree still accepts it, from `v97-f09`, and applies the same index once the value is parsed. Pin rewrites `N > 1` to that session id and its sandbox profile before the sandbox and before title resolution. `-1` stays on the existing most-recent path.

### D-390 — `workflow` is already a `--tools` name

`v99-f01`. Official 1.0.98 and 1.0.99 both accept `workflow` in `--tools` and `--disallowed-tools`. `--tools workflow` sends `search_tool`, `use_tool`, and `workflow`. `--tools read_file,workflow` adds `read_file`. `--disallowed-tools workflow` sends the default set without `workflow`. `Workflow` is not that name. Top-level `--help` matches on both binaries. This tree already does that on the parent grok-build toolset: `grok_build_core_toolset_with` includes `WorkflowTool` (`GrokBuild:workflow`), and `listed_tools` matches the short name `workflow`. An allowlist keeps that tool plus the MCP meta-tools. A denylist removes it. Child sessions still omit the workflow tool.

### D-389 — A changed `[auth]` command already runs on refresh

`v99-x02`. Official 1.0.99 stores `auth_command_sha256` on the external credential when `[auth] auth_provider_command` runs. A credential inside the 120-second fresh-mint guard is still served after that command changes, including when the stored hash is zeroed. A credential outside that guard, and an expired one, is replaced by running the command in the current config with `GROK_AUTH_EXPIRED=1`. Official 1.0.98 already did that refresh. This tree does too: `AuthManager::auth` serves a live credential, and an external refresh runs `grok_com_config.auth_provider_command` from the config loaded for this process. A `[auth_provider.*] command` edit already drops that helper's in-memory token (`token_identity`).

### D-388 — The Windows installer already publishes bundled Git

`v99-f08`. The Grok Build 2.0 Windows installer downloads bundled MinGit from `grok-<version>-<platform>-mingit.version`, `.zip`, and `.zip.sha256` into `%LOCALAPPDATA%\grok\git\<mingit-version>\`. This tree's `crates/codegen/xai-grok-pager/scripts/install.ps1` already does that in `Install-WindowsPayload`, which runs after `grok.exe` and `agent.exe` are installed. A missing or unusable payload is a note, and the grok install still succeeds. `install-enterprise.ps1` publishes the same tree. `xai-grok-update`'s `windows_payload` publishes it on update and selects schannel (`v83-x03`, D-239). The current official unified PowerShell installer also writes `http.sslBackend = schannel` while it lays the tree down. This `install.ps1` leaves that write to the updater and to a child that receives the bundled git. Windows was not run on this host.

### D-387 — `install.sh` links `cursor-agent` when the name is free

`v99-f07`. The Grok Build 2.0 installer links `~/.local/bin/cursor-agent` to `agent-host` when that path is neither a file nor a symlink, and skips the link while a Cursor CLI switch owns the command names. This tree ships `install.sh`. That script links `cursor-agent` to `agent` in `~/.grok/bin`, and in the PATH directory where it already links `grok` and `agent`, under the same free-name check. An existing file or symlink stays, including a dangling symlink. `install.ps1` does not create the command. The official unified PowerShell installer does not either.

### D-386 — `--api-key` and `--auth-token` are accepted and unused

`v99-f05`. Official 1.0.99 hides `--api-key <KEY>` and `--auth-token <TOKEN>`. A missing value is clap's required-value error and exits 2. A value that is empty after trimming prints `grok:` plus the flag in backticks and `got an empty value, so it sets nothing`. Any other value prints one `grok:` line that both flags set nothing because this build has no sign-in that reads them. The command still runs. `--version`, `doctor`, and `help` return before that notice. The flags stay off `XAI_API_KEY` and `GROK_AUTH`.

### D-385 — `grok generate-rule` stays a prompt

`v99-f04`. Official 1.0.99 leaves `generate-rule` as a prompt word. `grok help generate-rule` reports an unrecognized subcommand, and `--help` does not list the name. The embedded user guide does not describe it. Signed out, the process exits with the same not-signed-in message as any other prompt. With a local model fixture, the user text is `<user_query>\ngenerate-rule\n</user_query>` and the system prompt matches the system prompt for a different prompt word. The client writes no rule file. The note does not name the questions, the destination path, or the file body. This row is deferred so the port does not invent that wizard.

### D-384 — `grok about` prints the version command

`v99-f03`. Official 1.0.99 `grok about` prints the same text as `grok version`, and `grok about --json` prints the same object (`currentVersion`, `channel`). It does not print account or system fields. The name stays out of `--help`, and `grok help about` is an unrecognized subcommand. `about` is rewritten to `version` only when that argv parses as `version`, including `--help`. A flag or extra word `version` rejects, such as `about --cwd /tmp` or `about extra`, is left as the prompt.

### D-383 — Package version 1.0.98

The package version and the embedded changelog now include 1.0.98. `/release-notes` still prepends CDN `# ` sections whose headings are absent from that file. Every 1.0.98 row is terminal. The next pending row is `v99-f03`.

Signed-in `grok-1.0.97` and `grok-1.0.98` wrote system prompts that match. The empty-name built-in user rule matches. `templates/prompt.md` and `built_in_user_rules()` stay as they are.

### D-382 — headless lists MCP servers without waiting for connections

`v98-p01`. A headless session (`startupHints.non_interactive`) uses progressive MCP init: the first prompt lists servers that are still connecting and does not wait for their handshakes. `MCP_INIT_STRATEGY` still overrides that. A session that names delivery tools still waits for MCP initialization before the first prompt. Interactive sessions stay progressive.

### D-381 — `grok update` names an unreachable update server

`v98-x04`. When `grok update` cannot reach the update server, stderr is `Error: Couldn't reach the Grok CLI update server. Check your internet connection and try again.` `grok update --check` prints that sentence after `Update check failed:` and exits 0. `--check --json` puts the same sentence in `error`. An HTTP status from the server still names that status. A pinned `grok update --version` that fails during download still reports the download error.

### D-380 — `grok update` names a write failure

`v98-x03`. When `grok update` cannot write its files, stderr is `Error: Auto-update failed: Grok CLI couldn't write its files (Permission denied (os error 13)). If it was installed with sudo or as another user, make sure your user owns Grok CLI's files, or reinstall without sudo.` followed by a blank line and the existing reinstall hint (`Please reinstall via:` and `curl -fsSL https://x.ai/cli/install.sh | bash` for an internal install). The os error stays in parentheses. A download failure, a missing npm, and an activate failure that is not a write denial keep their current sentences. The unreachable-server message stays `v98-x04`.

### D-379 — MCP sign-in URL selects cleanly over SSH or tmux

`v98-x01`. Over SSH (`SSH_CONNECTION`, `SSH_TTY`, or `SSH_CLIENT`) or inside tmux, including Byobu on tmux, the managed-connectors sign-in panel paints `https://…` from column 0 across the full terminal width, one character per cell and no spaces inside the URL. A row that fills the width has no trailing space before the next row. Mouse capture is released while that panel is open, the same hold the login raw-URL screen uses. `c` and `[copy the URL]` still copy the full URL. A local session that is not in tmux keeps the centered wrap inside the popup. A per-server OAuth URL shown because the sandbox blocked the browser stays `v108-x21`.

### D-378 — plain and json refuse `--stream-partial-output` before sign-in

`v98-x02`. The flag is hidden and takes no value. Plain and json exit before sign-in with `--stream-partial-output requires --output-format stream-json` (the printer adds `Error:`). `stream-json` and `streaming-messages-json` accept it. `streaming-messages-json` turns on the same partial stream as `--include-partial-messages`. `streaming-json` warns with the existing include-partial sentence and continues. `stream-json` does not warn. `--include-partial-messages` on plain or json still warns and continues.

### D-377 — a mismatched pinned commit does not suggest `--force`

`v98-x06`. When `grok plugin marketplace add --git-ref <full sha>` checks out a different commit than that pin, stderr is `Fetching plugins from <url>...` and `Not adding "<url>": the git repository there gave commit <got> when asked for <wanted>.` That line does not suggest `--force`, and the source is not written. A missing commit, and a fetch that fails, still suggest `--force`. An empty tree fetched at the pinned commit still suggests `--force`.

### D-376 — marketplace list JSON adds gitUrl, gitRef, and scope

`v98-f01`. `grok plugin marketplace list --format json` prints the same document as `--json`. Passing both flags exits 2. `--format` accepts `text` or `json`; any other value, including `JSON`, exits 2. Text output is unchanged. Each JSON object keeps `name`, `kind`, and `source`. A git source also has `gitUrl`. `gitRef` is present when `branch` is set: a `refs/heads/` or `refs/tags/` prefix is removed when the rest is not empty, and every other branch value is copied as stored, including an empty string. `scope` is `local` on every row. An empty list is `[]`.

### D-375 — Package version 1.0.97

The package version and the embedded changelog now include 1.0.97. `/release-notes` still prepends CDN `# ` sections whose headings are absent from that file. Every 1.0.97 row is terminal. The next pending row is `v98-f01`.

Signed-in `grok-1.0.96` and `grok-1.0.97` wrote system prompts that match. The empty-name built-in user rule matches. `templates/prompt.md` and `built_in_user_rules()` stay as they are.

### D-374 — `NODE_EXTRA_CA_CERTS` joins `SSL_CERT_FILE` unless a grok bundle is set

`v97-f05`. Official 1.0.97 trusts a PEM from `NODE_EXTRA_CA_CERTS` on MCP HTTPS. A non-empty `SSL_CERT_FILE` is loaded as well, and an empty `NODE_EXTRA_CA_CERTS` does not turn that file off. A set `GROK_EXTRA_CA_BUNDLE` stays the only extra file: a path ignores both of the others, and an empty value loads no extra file. The same roots feed the shared HTTPS clients and MCP's HTTP client. A missing or unusable file is skipped.

### D-373 — stream-json already includes a workflow child's agent text

`v97-x11`. stream-json already appends every ACP agent-message chunk on the headless connection, including a workflow child's session, because children share the parent gateway and `handle_headless_acp_message` does not filter by session id. Official 1.0.97 probe of user workflow `ping`: the child session's `agent_message_chunk` is concatenated into the same assistant and result string as the parent reply, with no separator and no new event type. The workflow tool result stays the launch object (`type: Workflow`, run id). `log()` lines, `WorkflowUpdated`, and `SubagentFinished.output` are not extra lines. A slash `/workflow` launch still ends the host turn without waiting.

### D-372 — open badges follow Enter

`v97-x07`. `v97-f01` already paints the word `open` only when Enter would switch to that session's tab. `OpenSessionRows::row_badge` in `crates/codegen/xai-grok-pager/src/views/session_picker.rs` uses the same `agent_tab_enter_would_focus` scan as `focus_if_session_already_open`. A loaded id in the other lane, a non-replaying placeholder, and a foreign row stay unmarked.

### D-371 — `--sandbox enabled` is the workspace profile

`v97-f02`. An explicit `--sandbox enabled` (any ASCII case) starts the workspace sandbox. The flag is rewritten to `workspace` before resume comparison, so a session saved as `workspace` matches. Clap stores `GROK_SANDBOX` in the same field; the alias runs only when that field's value source is the command line, so the environment variable and `[sandbox] profile` keep the custom name `enabled`. A profile key in `~/.grok/sandbox.toml` equal to the flag's exact spelling keeps that custom name (`ENABLED` does not match a key spelled `enabled`). A missing or empty global file still aliases. A global file that cannot be read or parsed refuses startup with `error: sandbox profile settings in <path> could not be read: …` and exits 1. A project's `.grok/sandbox.toml` is not consulted. `startup_profile_name` is unchanged, including the `disabled` alias.

### D-370 — marketplace update matches a name, URL, or path

`v97-x06`. `grok plugin marketplace update <arg>` updates every configured source with that name. When the argument is not a name, it matches one source by git URL or by local path, including a path relative to the working directory, using the same resolution as `marketplace remove`. The printed lines stay the `v97-x02` text.

### D-369 — marketplace list, remove, and update are one line

`v97-x02`. Plain `marketplace list` pads each name to the longest, then two spaces, the word `local`, three spaces, and the path or git URL. That middle word is `local` for a directory and for a git URL. JSON still reports `kind` as `local` or `git`, and a missing branch is `null`. An empty list or an update with no sources prints `No marketplaces configured.` `marketplace remove` prints `✓ Removed marketplace <name>`. A name, URL, or path that matches nothing prints `No marketplace matches "<input>".` and, when any source is configured, ` Available: <names>`. `marketplace update` prints `✓ Updated marketplace <name>: N plugin(s) indexed` for each source it could read. A source with no plugins prints `<name>: no installable plugins found` on stderr. A git refresh that fails prints `<name>: ` plus the git error on stderr. Success lines stay on stdout. Any of those failures exits 1, and the process does not add an `Error:` prefix. Update still selects by source name.

### D-368 — marketplace add lists plugins before it saves

`v97-f07`. `grok plugin marketplace add` reads the source unless `--force` is set. A local directory is scanned in place. A git URL prints `Fetching plugins from <url>...` and is cloned into the marketplace cache. The names are whatever `scan_marketplace` returns: an index selects the entries, otherwise each `plugins/<name>/` directory counts, and a manifest name replaces the directory name. Success prints `✓ Added marketplace <name> (N plugin|plugins)`, each name indented two spaces, then `Tip: use /plugins in interactive mode to install plugins from this marketplace.` An empty source is not written. Its stderr is `No installable plugins found in <path-or-url>` and `Re-run with --force to add it anyway.` A git read that cannot be fetched adds `git clone failed: …` and `Not adding "<url>": the git repository there could not be fetched. Re-run with --force to add it anyway (e.g. a host only reachable on VPN).` `--force` skips the read, writes the source, and prints the checkmark and tip with no count. These lines are the command's own stdout and stderr, with no `Error:` prefix.

### D-367 — `--git-ref` is stored on `branch`

`v97-f06`. `grok plugin marketplace add --git-ref` writes the existing `branch` key. A branch or tag is resolved with `git ls-remote` to `refs/heads/…` or `refs/tags/…`. A full commit that exists in a local repository is stored as that sha; a missing name is refused. `--force` does not read the repository: a bare name is stored as `refs/heads/<name>`, and a `refs/…` value or a full sha is stored as given. A full commit is cloned without `--branch`, then fetched. `--git-ref` on a local path is an error. A blank ref or a ref that starts with `-` is an error.

### D-366 — `--system-prompt` reads a file when the value is one

`v97-b01`. `--system-prompt` is no longer an alias of `--system-prompt-override`. A value that is a regular file, including a symlink to a file, is the override text. A directory or other non-file, a read error, or a missing path that contains a path separator stays the value itself and prints a warning. A missing name with no separator, including `~prompt` and a backslash on Linux, is the value with no warning. `--system-prompt-override` stays literal text. `--system-prompt-file` still errors when the file cannot be read. The three flags conflict.

### D-365 — Package version 1.0.96

The package version and the embedded changelog now include 1.0.96. `/release-notes` still prepends CDN `# ` sections whose headings are absent from that file. Every 1.0.96 row is terminal. The next pending row is `v97-b01`.

Signed-in `grok-1.0.95` and `grok-1.0.96` wrote system prompts that match. The empty-name built-in user rule matches. `templates/prompt.md` and `built_in_user_rules()` stay as they are.

### D-364 — Subagent activity uses the turn-status phrase

`v96-x01`. The collapsed subagent row, the tasks pane, and the fullscreen header stamp `turn_status_activity_text`: `Thinking…`, `Responding…`, `Compacting…`, `Run {command}`, `Search {query}`, `Fetch {url}`, `Waiting on answers for {detail}`, the status retry clause, and `Waiting…` when the child is busy with no activity. The terminal title and the dashboard parent row keep the shorter title wording (`Thinking`, `Running: {command}`).

### D-363 — Package version 1.0.95

The package version and the embedded changelog now include 1.0.95. `/release-notes` still prepends CDN `# ` sections whose headings are absent from that file. Every 1.0.95 row is terminal. The next pending row is `v96-x01`.

Signed-in `grok-1.0.94` and `grok-1.0.95` wrote system prompts that match. The empty-name built-in user rule matches. `templates/prompt.md` and `built_in_user_rules()` stay as they are.

### D-362 — Alpha 1.0.95 through 1.0.117

On 19 December 2026 alpha was 1.0.117 and stable was 1.0.116. The package was 1.0.94. Every `.external.md` and `.json` from 1.0.95 through 1.0.117 returned 200. Several files also contain older `# ` headings: 1.0.96 bundles 1.0.95 through 1.0.93, 1.0.100 bundles 1.0.99, 1.0.104 bundles 1.0.101 through 1.0.103, 1.0.106 bundles 1.0.105, 1.0.112 bundles 1.0.107 through 1.0.111, and 1.0.116 bundles 1.0.113 through 1.0.115. Those sections were ignored. Each JSON list includes those bundled neighbors, so it is a superset of that version's own markdown bullets, and the order differs. No own-section bullet is missing from that version's JSON. The catalog follows the markdown. `v97-b01` is under Features in the markdown and `breaking_change: true` in the JSON, so the row is Breaking Changes.

1.0.95 adds 9 (9 pending, 0 deferred) 1.0.96 adds 1 (1 pending, 0 deferred) 1.0.97 adds 23 (23 pending, 0 deferred) 1.0.98 adds 9 (9 pending, 0 deferred) 1.0.99 adds 25 (18 pending, 7 deferred) 1.0.100 adds 10 (10 pending, 0 deferred) 1.0.101 adds 11 (11 pending, 0 deferred) 1.0.102 adds 18 (18 pending, 0 deferred) 1.0.103 adds 12 (12 pending, 0 deferred) 1.0.104 adds 12 (12 pending, 0 deferred) 1.0.105 adds 2 (2 pending, 0 deferred) 1.0.106 adds 15 (15 pending, 0 deferred) 1.0.107 adds 13 (11 pending, 2 deferred) 1.0.108 adds 29 (28 pending, 1 deferred) 1.0.109 adds 30 (23 pending, 7 deferred) 1.0.110 adds 29 (24 pending, 5 deferred) 1.0.111 adds 28 (17 pending, 11 deferred) 1.0.112 adds 35 (17 pending, 18 deferred) 1.0.113 adds 23 (23 pending, 0 deferred) 1.0.114 adds 6 (6 pending, 0 deferred) 1.0.115 adds 5 (4 pending, 1 deferred) 1.0.116 adds 6 (4 pending, 2 deferred) 1.0.117 adds 1 (0 pending, 1 deferred). Pending: 297. Already: 0. Skipped: 0. Deferred: 55.

Deferred because the subsystem or protocol is not in this tree. Do not invent it. No Remote Control screen or device-to-device session protocol (`is_daemon_or_remote_control_row` is always false): `v99-x14`, `v108-b01`, `v109-x11`, `v109-x15`, `v109-x17`, `v110-x12`, `v110-x16`, `v110-x18`, `v111-f03`, `v111-x12`, `v111-x13`, `v112-f01`, `v112-x20`. No cloud-send client; `&` and `grok cloud send` are not commands here: `v99-x08`, `v99-x11`, `v99-x12`, `v99-p02`. No `/team`, `grok team`, or account-server team-switch API: `v109-f01`, `v109-f02`, `v109-f04`, `v109-f05`, `v110-f02`, `v111-x15`, `v111-x16`, `v112-f04`, `v112-x03`, `v112-x04`, `v112-x05`, `v112-x06`, `v112-x17`, `v112-x07`, `v112-x08`, `v112-x09`, `v112-x10`, `v112-x11`, `v112-x12`, `v112-x15`, `v112-x22`, `v112-x24`, `v112-x27`, `v112-x30`. No SuperGrok sign-in path, route choice, or account-unification card: `v107-x01`, `v107-x03`, `v111-f02`, `v111-f04`, `v111-x04`, `v112-x01`, `v112-x26`. No project dock: `v116-x01`, `v117-x01`. No Node.js background service: `v99-x06`, `v99-x10`, `v110-x23`, `v111-x18`, `v111-x20`, `v111-x21`. No session sidebar (the timeline rail is a different surface): `v115-f01`, `v116-f01`.

Wave is the subsystem the note names. Headless `stream-json` rows are W11. A pager symptom that names no earlier subsystem is W14. None of these notes remove a protected fork behavior.

### D-361 — `grok mcp login` opens the browser when no token is stored

`v94-f04`. Standalone sign-in starts in interactive mode. Discovery can return an OAuth manager before any access token exists. `has_auth` is then true, and treating that as signed-in skips the browser flow. Login runs the browser flow unless an access token is already present.

### D-360 — Package version 1.0.94

The package version and the embedded changelog now include 1.0.94. `/release-notes` still prepends CDN `# ` sections whose headings are absent from that file. Every 1.0.94 row is terminal. `v94-x01` stays deferred (D-357). `v94-x10` stays deferred (D-357). `v94-f02` was already present (D-357). `v94-x08` was already present (D-358). `v94-x07` was already present (D-359).

Signed-in `grok-1.0.93` and `grok-1.0.94` wrote system prompts that match after trailing-newline normalization. The empty-name built-in user rule matches. `templates/prompt.md` and `built_in_user_rules()` stay as they are.

### D-359 — Closing the startup session picker leaves sign-in notices up

`v94-x07`. The startup session picker is the welcome resume list. It is open while `session_picker_entries` is set or `session_picker_loading` is true (`render_welcome_done`). Esc clears the entries, and `dispatch_session_picker_closed` clears the loading flag and invalidates the in-flight list (`invalidate_picker_fetch_on_dismiss`). A late list cannot paint the picker again (`welcome_esc_drops_in_flight_fetch_response`, `build_welcome_esc_during_load_dismisses_without_resurrection` in `dispatch/tests/session/load.rs`). With the picker gone, that frame paints the sign-in screen's notices: the startup-warning banner (`render_startup_warnings`), the access-gate message, the model notice, tips, the changelog, and the privacy banner. `welcome_toast` is not cleared by the close; it expires only in `AppView::tick`. Consent and folder-trust notices paint instead of the picker while they are pending. Closing without a pick does not drop those notices.

### D-358 — Turn token counts already include tool calls and results

`v94-x08`. `estimate_item_tokens` counts an assistant tool call's arguments and a tool result's body (`xai-chat-state/src/actor/state.rs`). `estimate_messages_tokens` sums those into the context message count (`estimate_messages_tokens_excludes_system_and_sums_rest`). A turn's sampling total adds every model call's prompt and completion (`TurnSpanTotals::record` in `acp_session_impl/turn.rs`), and the next call's prompt includes the tool result. No separate turn counter drops them.

### D-357 — Alpha 1.0.94

On 29 November 2026 alpha was 1.0.94 and stable was 1.0.92. The package was 1.0.93. `1.0.94.external.md` and `.json` both returned 200. The markdown file is only its own heading. The JSON has the same 14 notes, no breaking changes, and is not in markdown order. The catalog follows the markdown. 1.0.94 adds 14 rows. Pending: 11. Already: 1 (`v94-f02`). Deferred: 2 (`v94-x01`, `v94-x10`). Skipped: 0.

`v93-x06` stays done. `v94-x03` removes the one-second wait. A later note replaces that behavior, and a done row is not rewritten.

`v94-f02` is already present. A shell card names an Auto-review block or a review that did not finish (`auto_review_notice` in `xai-grok-workspace/src/permission/types.rs`). Ctrl+F opens the reviewer text and leaves the command collapsed (`shell_card_says_when_auto_review_blocked_and_ctrl_f_shows_the_explanation`, `shell_card_says_when_auto_review_could_not_review` in `xai-grok-pager/src/app/acp_handler/permissions.rs`). A failure stores its text on the notice (`ClassifierOutcome::failure`).

`v94-x01` does not name which Bash commands stop prompting, or what the clearer option labels are. The TUI shell card already offers "Yes, proceed" and a reject row, and remember rows are separate. A new allowlist or new labels would invent the policy.

`v94-x10` asks `/mcps` sign-in to rerun a `headers_helper`. That command still has no output contract (`v88-f02`, D-328). Rerunning it would invent the helper.

W3 holds the Auto-review card (`v94-f02`), the Bash prompt policy (`v94-x01`), `--sandbox disabled` (`v94-x05`), and the shell cursor after Always allow (`v94-x06`). W9 holds the follow-up wait (`v94-x03`). W10 holds tmux 3.3+ clipboard (`v94-x02`). W11 holds headless `--image` (`v94-f01`) and the turn token count (`v94-x08`); the count lives on the shell turn ledger, next to tool calls, rather than on a transcript row. W12 holds `grok mcp list-tools` (`v94-f03`), `grok mcp login` (`v94-f04`), and the headers helper (`v94-x10`). W13 holds sign-in after Esc (`v94-x04`), a picker that closes without a pick (`v94-x07`), and the wrapped login URL (`v94-x09`). Trusted plugin hooks still register at session start.

### D-356 — Package version 1.0.93

The package version and the embedded changelog now include 1.0.93. `/release-notes` still prepends CDN `# ` sections whose headings are absent from that file. Every 1.0.93 row is terminal. `v93-x03` stays deferred (D-353). `v93-x04` stays deferred (D-354). `v93-x05` stays deferred (D-348). `v93-x02` was already present (D-355).

Signed-in `grok-1.0.92` and `grok-1.0.93` wrote system prompts that are byte-identical after trailing-newline normalization (5066 bytes). `templates/prompt.md` and `built_in_user_rules()` stay as they are.

### D-355 — A subagent transcript already keeps one Worked-for line

`v93-x02`. The note says subagent task output no longer shows a duplicate "Worked for …" line. That sentence is produced only by `SessionEvent::TurnCompleted` (`scrollback/blocks/session_event.rs`). A second `TurnCompleted` for the same child prompt is ignored (`finalize_child_view_turn`). When the subagent finishes, `finalize_finished_child_view` appends a footer only if the transcript does not already end on a turn-terminal marker. Restoring a replay that already carries that footer does not append another (`restore_or_finalize_after_replay`). A later turn still gets its own footer after new content. The subagent row keeps `Session ID` on the collapsed header and in the expanded body (`scrollback/blocks/subagent.rs`).

### D-354 — Pasted API keys have no timeout that stays terminal

`v93-x04`. The note says pasted xAI API keys retry on transient timeout errors. The sign-in field strips a saved `XAI_API_KEY=` assignment (`pasted_saved_key_value`, `v89-x16`) and submits the value as `x.ai/auth/submit_code`. `parse_pasted_input` treats a bare string as an OAuth authorization code. The only HTTP after that paste is `exchange_code`, one POST with a 15 second timeout and no retry. That call exchanges a code, not an API key. Retrying it would also retry browser-callback codes. `x.ai/setApiKey` stores a key and does not validate it, and the pager does not call it. API-key `authenticate` reads `XAI_API_KEY` from the environment and stores it with no HTTP. The only `/api-key` request is `probe_xai_api_key`. It already retries a timeout once, then fails open, and it reads only the environment key. A pasted value never reaches it. Model calls already retry a reqwest timeout (`is_retryable_reqwest`). `AuthRetryMiddleware` retries 401 only. Login `/user` enrichment and the paywall poll log a timeout and return without failing the sign-in. Device-code polling and the login-config fetch do not retry, and neither is a pasted key. The telemetry names `api_key_entry` and `api_key_wait` appear only in a doc comment. There is no pasted-key request that treats a transient timeout as terminal. Adding a retry to `exchange_code`, or probing a paste as an API key, would invent that request.

### D-353 — Wrap image paste has no paired off switch

`v93-x03`. The note says image paste with `grok wrap` turns off both paste routes together, including when wrap requirements cannot be read. Both request forms, a bare OSC and a tmux DCS, already share `try_handle_wrap_image_request`, and a nested wrap already forwards both (`v92-x05`, D-349). The host answer is `host_clipboard_image_frame`, which calls `system_clipboard_get_image`. The local Cmd/Ctrl+V probe uses `attachment_probe_gate` inside `system_clipboard_probe_attachments`. That gate is a pasteboard snapshot: it skips an image read when the text paste has no raster. It does not read requirements. `requirements.toml` and the feature registry have no clipboard, paste, or wrap pin. An unreadable `requirements.toml` arms managed `fail_closed` for the orphan-policy wipe only. Image capability markers under `/usr/share/grok/capabilities.d` fail closed for sandbox tokens; `image_capabilities().has` is not called from the paste path. The user guide documents `GROK_CLIPBOARD_NO_OSC52` and `GROK_CLIPBOARD_NO_DATA_CONTROL` as copy routes. `GROK_CLIPBOARD_NO_NATIVE_READ` skips the macOS native read and still falls through to osascript. There is no user-guide file `22-environment-variables.md`. Adding a pin or a kill switch would invent the protocol.

### D-352 — Collapsed shell rows list output links

`v93-x01`. A collapsed execute row painted its header only. The link overlay scans painted lines, so a URL in the command output had no hit target until the row was expanded. The collapsed row now paints one line for each openable link in the displayed output: http and https URLs, email addresses, and local `file://` URLs, in first-seen order, with duplicates omitted. A link already painted on the header is omitted. Bare filesystem paths in the output are omitted, because a directory listing would otherwise turn the collapsed row into the file list. Header paths stay linkified. Expanded and truncated rows keep the full output and do not add these lines. The scan reads the command output after terminal emulation. Error text is left out.

### D-351 — A repeated Enter sends the queued follow-up after one second

`v93-x06`. Bare Enter while a turn is running submits a follow-up and dispatch clears the composer. The same key then repeats. Empty Enter used to send the top queued row immediately, which cancels the running turn. The dashboard already treats an empty Enter within one second of a send as an echo of that send, and repeated Enter does not move that stamp (`SEND_ECHO_WINDOW` in `views/dashboard/state.rs`). The agent prompt now does the same for bare Enter. The Enter that submits starts a one-second window. Repeated bare Enter inside it leaves the queued row in place. The next bare Enter, once that second has passed, sends the top row and starts a new window so the following row waits its own second. The send-now chord still sends while the window is open. Any other key closes it. A single tap still leaves the follow-up queued until the turn ends or that later Enter.

### D-350 — Package version 1.0.92

The package version and the embedded changelog now include 1.0.92. `/release-notes` still prepends CDN `# ` sections whose headings are absent from that file. Every 1.0.92 row is terminal. `v92-x03` stays deferred (D-346). `v92-p01` stays deferred (D-347).

Signed-in `grok-1.0.91` and `grok-1.0.92` each wrote a 59-line, 5065-byte `system_prompt.txt` under the throwaway session directory, and `chat_history.jsonl`. The raw prompts are byte-identical and the user_rule blocks match. `templates/prompt.md` and `built_in_user_rules()` stay as they are.

### D-349 — A nested wrap forwards the host image request

`v92-x05`. Remote tmux wraps the private image-request OSC as a DCS passthrough (`ESC P tmux ; ESC ESC ] 999;GrokWrapClipboardImage? BEL ESC \`). `try_handle_tmux_osc52` only accepted OSC 52, so that request was passed to the outer terminal and the host clipboard was never read. The tmux body is now handled before OSC 52, by the same image-request check as a bare OSC.

A second `grok wrap` inherits `GROK_OSC52_SINK` / `LC_GROK_OSC52_SINK` from the outer wrap. Answering there would read the inner clipboard and swallow the request. When that sink is already set on the wrap process, the filter forwards the request, bare or tmux-wrapped, and still consumes OSC 52. The outermost wrap does not have the sink on itself, so it answers and injects the bracketed paste. Turning both paste routes off together stays `v93-x03`.

### D-348 — A subagent stop failure has no repeated prefix

`v93-x05`. The note says subagent stop failure messages no longer repeat the prefix text. The subagent block paints one `failed in {time}` line with the error in parentheses (`scrollback/blocks/subagent.rs`). The stop panel closes when its turn finishes (`v85-x13`). Hook `StopFailure` text carries an exit code and stderr once (`xai-grok-hooks`). None of those strings repeats a prefix. The note does not quote the prefix, so dropping one would invent which copy is the duplicate.

### D-347 — Branch tracking does not walk every directory

`v92-p01`. The note says grok no longer watches every directory when only tracking the current git branch. `select_top_level_watch_dirs` already caps workspace watches at `MAX_TOP_LEVEL_FANOUT` (64) and skips `.git`. A branch change is `GitMetaKind::HeadChanged` on `.git/HEAD` (`xai-fsnotify/src/event.rs`), not a walk of the worktree. Nothing watches every directory only to track the current branch. A new cache would invent that hot path.

### D-346 — Resume errors do not name the shared instruction

`v92-x03`. The note says session resume errors give the same helpful instruction on every route instead of suggesting the TUI picker. `refuse_headless_resume` has two sentences: the flag-follower line `grok -p "PROMPT" --resume SESSION`, and `--resume requires a valid session ID.` Neither mentions a TUI picker. Other resume routes were searched for a picker suggestion and do not have one. The note does not quote the shared instruction. Rewriting them would invent the sentence, the same gap as D-228.

### D-345 — Alpha 1.0.92 and 1.0.93

On 23 November 2026 alpha was 1.0.93 and stable was 1.0.92. The package was 1.0.91. `1.0.92.external.md` and `.json` both returned 200, and the same for 1.0.93. `1.0.94.external.md` returned 404, so the range stops at 1.0.93. The 1.0.92 markdown file also contains `# 1.0.91` and `# 1.0.90`; those sections are ignored. Its JSON mixes those neighbor notes, has the same nine 1.0.92 descriptions and categories, no breaking changes, and is not in markdown order. The catalog follows the markdown. 1.0.93 markdown is only its own heading. Its JSON has the same six bug fixes, in that order, and no breaking changes. 1.0.92 adds 9 rows and 1.0.93 adds 6. Pending: 12. Deferred: 3 (`v92-x03`, D-346; `v92-p01`, D-347; `v93-x05`, D-348). W2 holds the positional headless prompt (`v92-f01`). W3 holds minimal question cards (`v92-x01`). W4 holds inspect hooks (`v92-x04`). W8 holds resume errors (`v92-x03`). W9 holds the follow-up delay (`v93-x06`). W10 holds `file://` links and collapsed shell links (`v92-f03`, `v93-x01`). W11 holds the headless silence stop (`v92-x02`). W12 holds MCP images and wrap paste (`v92-f02`, `v92-x05`, `v93-x03`). W13 holds pasted API-key retry (`v93-x04`). W14 holds the subagent duration line and the stop prefix (`v93-x02`, `v93-x05`). W15 holds the branch watch (`v92-p01`). Trusted plugin hooks still register at session start (D-006). `v92-x04` shows the hooks a headless run would load and annotates folder trust; it does not drop those hooks. Subagent session ids stay on the parent row and the child window while `v93-x02` removes only a duplicate duration line.

### D-344 — Alpha is still 1.0.91

After the 1.0.91 stamp, `https://x.ai/cli/alpha` was `1.0.91` and `https://x.ai/cli/stable` was `1.0.89`. No newer changelog was fetched.

### D-343 — Package version 1.0.91

The package version and the embedded changelog now include 1.0.91. `/release-notes` still prepends CDN `# ` sections whose headings are absent from that file. Every 1.0.91 row is terminal. `v89-x15` stays deferred (D-332).

### D-342 — The 1.0.91 prompt matches 1.0.90

Signed-in `grok-1.0.90-linux-x86_64` and `grok-1.0.91-linux-x86_64` (gzip) each wrote a 58-line `system_prompt.txt` from an empty directory. After dates, the kernel line, the shell, and the workspace path, the prompt text matches. `templates/prompt.md` and `built_in_user_rules()` stay as they are. The throwaway homes and binaries were deleted.

### D-341 — Alpha 1.0.91

On 19 November 2026 alpha was 1.0.91 and stable was 1.0.89. The package was already 1.0.90. `1.0.91.external.md` and `.json` both returned 200. The markdown file contains only its own `# ` heading. The JSON list has the same ten descriptions and categories as the markdown, with no breaking changes, but not in markdown order. The catalog follows the markdown. Pending: 10. W2 holds `--system-prompt-file` and `-p` (`v91-f03`, `v91-f04`). W4 holds the hooks row (`v91-x02`). W8 holds fork offers and session switching (`v91-f02`, `v91-f05`, `v91-x05`). W9 holds welcome arrows and the Konsole wheel (`v91-f01`, `v91-x03`). W11 holds headless JSON errors (`v91-x01`). W12 holds direct MCP truncation (`v91-x04`).

### D-340 — Package version 1.0.90

The package version and the embedded changelog now include 1.0.90. `/release-notes` still prepends CDN `# ` sections whose headings are absent from that file. Every 1.0.90 row is terminal. `v89-x15` stays deferred (D-332).

### D-339 — The 1.0.90 prompt matches 1.0.89

Signed-in `grok-1.0.89-linux-x86_64` and `grok-1.0.90-linux-x86_64` (gzip; `zstd` is not installed) each wrote a 59-line `system_prompt.txt` and two `<user_rule>` blocks. After dates, the kernel line, the shell, and the workspace path, the prompt text matches and the rules match. `templates/prompt.md` and `built_in_user_rules()` stay as they are. The throwaway homes and binaries were deleted.

### D-338 — Package version 1.0.89

The package version and the embedded changelog now include 1.0.89. `/release-notes` still prepends CDN `# ` sections whose headings are absent from that file. Every 1.0.89 row is terminal. `v89-x15` stays deferred (D-332). The next pending row is `v90-x06`.

### D-337 — A silent accept stops at the response-header wait

`v89-x17` bounds the wait for HTTP response headers on sampling turns and compaction. `execute_until_response_headers` wraps `Client::execute`, which returns when the status line arrives, so the SSE body keeps the existing chunk idle timeout. The bound is 300s, the same as the default idle timeout, overridable with `GROK_RESPONSE_HEADERS_TIMEOUT_SECS`. The sampler does not retry it. Compaction treats it as deterministic. The failure is still `SamplingErrorKind::Http`, so a turn keeps the shell's existing transport resubmit.

### D-336 — The peek already takes keys and pastes during a dispatch image wait

`v89-x04` says the dashboard peek still accepts keys and pastes while a dispatch send waits on an image. `DashboardState::handle_input` already routes those events through `peek_owns_input` and `handle_peek_key`, and `take_deferred_sends_after_paste` only releases `deferred_dispatch_send` when `dispatch_paste_probes` hits zero. `peek_accepts_keys_and_pastes_while_dispatch_send_waits_on_an_image` types and pastes into the peek while that send stays parked and the dispatch draft stays put.

### D-335 — Inspect already names the project MCP file

`grok inspect` reports the file that defined a project MCP server (`v89-x07`). `list_mcp_servers` in `crates/codegen/xai-grok-shell/src/inspect/mod.rs` keeps the origin from `merge_managed_mcp_servers_sourced`. A server in `pkg/.grok/config.toml` renders `config: …/pkg/.grok/config.toml`. A server in `pkg/.mcp.json` renders `.mcp.json: …/pkg/.mcp.json`. Repo-root files stay on the root paths. `project_mcp_servers_name_their_declaring_file` locks that.

### D-334 — The official binary writes no prompt before sign-in

`grok-1.0.88-linux-x86_64`, `grok-1.0.89-linux-x86_64`, and `grok-1.0.90-linux-x86_64` were downloaded from `https://x.ai/cli` (gzip; `zstd` is not installed) and run with a fresh `GROK_HOME`, `[cli] auto_update = false`, and no `XAI_API_KEY`. Each binary printed its version and then exited with "Not signed in" before creating a session. No `system_prompt.txt` and no `chat_history.jsonl` were written. The rendered system prompt and the built-in user rule were not taken from those binaries. The throwaway homes and binaries were deleted.

### D-333 — Alpha 1.0.89 and 1.0.90

On 18 November 2026 alpha was 1.0.90 and stable was 1.0.89. The package was already 1.0.88. `1.0.89.external.md` and `.json` both returned 200, and the same for 1.0.90. Each markdown file contains only its own `# ` heading. Each JSON list has the same descriptions and categories as that version's markdown, with no breaking changes, but not in markdown order. The catalog follows the markdown. 1.0.89 adds 23 rows and 1.0.90 adds 24. Pending: 46. Deferred: 1 (`v89-x15`, D-332). W2 holds `/models` and `grok inspect` (`v89-f02`, `v89-x07`). W3 holds question cards, settings saves, and sandbox reports (`v89-x02`, `v89-x10`, `v90-x06`, `v90-x09`, `v90-x16`, `v90-x17`). W4 holds the `/hooks` row layout (`v89-f03`). W5 holds workflow file view and goal pause (`v89-f05`, `v89-x12`, `v90-x07`). W7 holds the worktree fork title (`v90-x13`). W8 holds dashboard rename, peek, model removal, resume, compaction, and subagent notes (`v89-f01`, `v89-x04`, `v90-f03`, `v90-f04`, `v90-x05`, `v90-x10`, `v90-x12`, `v90-x14`, `v90-x15`, `v90-x18`). W9 holds the prompt caret, Ctrl+W, and short tab completion (`v89-x03`, `v90-x01`, `v90-x08`). W10 holds transcript placement, the block viewer, dead links, the expand-all hint, queued subagent text, and LaTeX (`v89-f06`, `v89-x05`, `v89-x08`, `v89-x11`, `v90-f05`, `v90-x02`). W11 holds the header hang and headless `--continue` (`v89-x17`, `v90-x11`). W12 holds hosted `/mcps` sections and `grok mcp disable` (`v89-f04`, `v89-x06`, `v90-f01`, `v90-f02`). W13 holds update output, sign-in copy, the terms notice, and a late access gate (`v89-x13`, `v89-x16`, `v90-x03`, `v90-x04`). W14 holds `/btw`, invalid filters, and the tasks duration (`v89-x01`, `v89-x09`, `v89-x14`, `v90-x19`). None of these notes remove a protected fork behavior.

### D-332 — A default-model error has no experiment dismissal to save

The note says picking a default model shows a generic error when experiment dismissal cannot be saved (`v89-x15`). Searched the pager model picker, the settings writers, and the shell for an experiment dismissal, an experiments table, and `GROK_DISABLE_EXPERIMENTS`. Nothing saves that dismissal. The earlier experiments switch is already deferred (`v70-f02`, D-217). A generic error for a save that does not exist would invent the dismissal.

### D-331 — A limit-hit switch has no label to show

The note says a limit-hit model switch shows the settings it will select, for example "Switch to Auto (Standard, Terse)" (`v88-x57`). That is the label for the switch `v88-x37` deferred (D-329). There is still no limit-box or limit-hit model switch, and no payload that names a model, an effort, and a window together. Effort labels are None, Minimal, Low, Medium, High, X-High, and Max. Nothing names Standard or Terse. Drawing the example sentence would invent the switch.

### D-330 — The tasks status row is not a task

Clicking the search or filter row must not select a task the filter hid, or a task scrolled off screen (`v88-x50`). `item_hit_area` already stops above that row. That bound landed with the scrolled-click fix (`v88-x47`). `status_row_click_does_not_select_a_hidden_task` locks the open filter row, the accepted filter status, and the search row.

### D-329 — A limit-box model switch has no settings payload

The note says a limit-box model switch applies the exact settings the backend suggested (`v88-x37`). The related label is `v88-x57`. Searched the pager, the shell, and the sampler for a limit box, a limit-hit model switch, and a suggested model, effort, or window payload. Rate-limit and credit-limit flows open an upsell question (`open_credit_limit_upsell`, `open_free_usage_upsell`) with upgrade and retry choices, not a model switch. `ModelChoice` already carries effort and a context window for `/model`. Nothing names a limit box or the fields a backend suggestion would contain. Applying one would invent that contract.

### D-328 — A headers helper command has no output contract

The note says an MCP server can name a `headers_helper` command that supplies request headers. HTTP servers already take a static `headers` map and a `bearer_token_file` (`McpServerTransportConfig::StreamableHttp` in `xai-grok-config/src/mcp_server_config.rs`, applied in `xai-grok-mcp/src/servers.rs`). Searched the config keys, the MCP crate, and the user guide for `headers_helper`. Nothing names the command or what it prints. Running one would invent that contract (`v88-f02`).

### D-327 — Alpha 1.0.88

On 17 November 2026 alpha was 1.0.88 and stable was 1.0.88. The package was already 1.0.87. `1.0.88.external.md` and `.json` both returned 200. The markdown file also contains 1.0.79 through 1.0.87; those sections were ignored. The JSON list is the same 63 descriptions as the 1.0.88 markdown, with the same categories and no breaking changes, but not in markdown order. The catalog follows the markdown. All 63 are pending. W3 holds permission and question cards (`v88-x12`, `v88-x19`, `v88-x30`, `v88-x35`, `v88-x55`, `v88-x56`). W4 holds the empty hook file (`v88-x21`). W5 holds the `/tasks` scheduled-loop row and minimal plan-revise refusals (`v88-x14`, `v88-x28`). W8 holds dashboard commands and peek, resume, sessions, and usage (`v88-f01`, `v88-x01`, `v88-x05`, `v88-x07`, `v88-x15`, `v88-x25`, `v88-x38`, `v88-x39`, `v88-x41`, `v88-x43`, `v88-x45`, `v88-x51`, `v88-x52`, `v88-x53`, `v88-x54`, `v88-x58`). W9 holds the prompt border, the shared loading indicator, parked-card Tab, pane keys, and `/queue` (`v88-x02`, `v88-x16`, `v88-x20`, `v88-x24`, `v88-x42`). W10 holds the link pointer, scrollback selection and wrapping, tips, the block viewer, and the first prompt (`v88-f03`, `v88-x08`, `v88-x11`, `v88-x13`, `v88-x18`, `v88-x22`). W12 holds MCP headers, media, and URL cards (`v88-f02`, `v88-x17`, `v88-x23`, `v88-x46`, `v88-x49`). W13 holds minimal sign-in and `/doctor` (`v88-x29`, `v88-x32`, `v88-x33`, `v88-x34`, `v88-x36`). W14 holds the rest. W15 holds both startup notes (`v88-p01`, `v88-p02`). The tasks-pane layout rows sit in W14 with the earlier tasks-pane wording. The loading indicator sits in W9 with file search. `/doctor` sits in W13 with the other doctor checks. `v88-f01` opens the existing release-notes modal on the dashboard and keeps the embedded history. Windows voice copy is shared and will be tested on Linux. None of these notes remove a protected fork behavior.

### D-326 — A voice error uses the toast that is actually painted

`v87-x13`. The agent toast is fitted to the scrollback row, which is the draw rect minus the outer padding (two columns each side, one each side in compact mode). The dashboard toast is the dispatch chip, which leaves four columns for the border. A voice error is saved when that painted slot cuts the line. A line that fits the slot stays a toast. This correction is after the `v1.0.87` tag.

### D-325 — Stamp 1.0.87

On 15 November 2026 every 1.0.87 row was terminal. Stable was still 1.0.77. Alpha was still 1.0.87. `1.0.87.external.md` and `.json` returned 200. The four packages, `Cargo.lock`, `package_version_is_the_ported_release`, and `CHANGELOG.md` are 1.0.87. Tag `v1.0.87`.

### D-324 — A narrow minimal footer keeps whole words

`v87-x17`. A minimal panel footer that does not fit keeps whole hints, then whole words, and ends with `…` when something is left off. It does not stop inside a word.

### D-323 — A narrow settings row keeps the label

`v87-x16`. The restart tag is ` · restart`, ten columns, and only while the row is expanded. A row that cannot hold that whole tag shows the label. It does not paint a cut ` · resta`.

### D-322 — A cut-off voice error stays in scrollback

`v87-x13`. A voice error the one-line toast cannot hold is written to the agent's scrollback in full. The toast collapses repeated spaces, and a cut replaces `...`, `……`, or `...…` with one `…`. A hint that was already longer than the toast still lands in scrollback. A short error with no hint stays a toast only.

### D-321 — /voice names the terminal missing Microphone permission

`v87-x12`. On macOS the grant belongs to the terminal, not to grok. `/voice` names that app — Terminal, iTerm2, Ghostty, and the other hosts the pager already recognizes — and says to turn it on under System Settings → Privacy & Security → Microphone, then restart that app. tmux is not the app in that list. When the host cannot be told apart, the sentence says your terminal and gives the same steps. Linux tests call the shared sentence. The macOS permission pane was not opened.

### D-320 — Expanded agent details already end with an ellipsis

`v87-x11`. An expanded `/agents` line that does not fit is cut with `…` before it is painted (`fit_agent_detail_line` in `views/agents_modal.rs`). A source path still keeps the file name. A description with no spaces wraps inside the content rect. Locked by `expanded_agent_details_end_with_an_ellipsis`.

### D-319 — Foreign terminal text is cleared

`v87-x07`. A finished tool call and the end of a turn request a full clear, so text another program wrote on this terminal does not stay on screen. Focus returning does that clear on a plain terminal as well as inside a multiplexer.

### D-318 — Wide persona text stays inside the agents modal

`v87-x02`. A persona name is cut with `…` before its scope badge, so the badge stays on the row. A description with no spaces, including CJK, wraps on display columns instead of painting past the window.

### D-317 — Minimal /mcps has the search bar, the hints, and the forms

`v87-x04`. The row under the title is the full view's search bar, with the status filter on the right. The footer lists the same actions: Tab, refresh, add, auth, Space, remove, Ctrl+O, and Esc. `a` opens the add form. `i` on a server that still needs setup opens the setup form. Those forms use the full view's fields and footers, and they replace the server list.

### D-316 — Minimal /mcps uses the full list's loading, error, and rows

`v87-x03`. A loading minimal `/mcps` paints the centered `Loading…` spinner and advances it on the same tick as the extensions modal. It does not add a lowercase `loading…` subtitle. A failed fetch is a row `Error: …`, not an empty list. Server rows use the full list's bracketed status, and a disabled server is dimmed. The managed section shows the connectors lines, with the URL underlined. Plugin sections start collapsed. The search bar, the action-key footer, and forms stay on `v87-x04`.

### D-315 — An empty Use Tool says (no output)

`v87-x18`. A finished Use Tool with no text, or only blank lines, paints `(no output)` on the collapsed row and in the opened body. A running call does not, and an error stays the error.

### D-314 — A reply link underlines under the pointer

`v87-x09`. Moving the pointer over a link in a reply underlines it, without holding Ctrl or Cmd. A terminal that already paints that hover keeps it. Opening a URL still takes the link modifier. A plain click still opens a subagent link.

### D-313 — A spanning drag leaves out collapsed tools and the turn marker

`v87-x05`. A drag from the prompt through `Worked for …` copies the prompt, the reply, and an expanded tool. A collapsed tool call and that turn marker stay out of the copy and out of the highlight. A drag that stays on one of those rows still copies it.

### D-312 — Rex takes the in-app Cmd+A

`v87-x08`. Select-all was Ghostty only. Rex is `REX_SESSION`, `REX_BLOCK`, `TERM=xterm-rex`, or `TERM_PROGRAM=rex`. That brand uses the same prompt select-all. Its other capabilities stay unclassified. The tests set the brand on Linux; the macOS key was not pressed.

### D-311 — A letter on the reject row is feedback

`v87-x06`. The reject row says to type feedback. `j` and `k` were option walks, so the first letter of that sentence moved the highlight and the rest never reached the model. On that row a typed letter, including `j` and `k`, opens the follow-up and Enter sends it (`PermissionFollowup`). On any other row `j` and `k` still walk. Arrows, Tab, and the digit shortcuts are unchanged. `e` still opens the pattern editor off the reject row.

### D-310 — Fullscreen dialog hints do not name the new case

`v87-x01`. Fullscreen dialog footers (`render_modal_shortcuts` in `views/modal_window.rs`) already split each hint into a key and a lowercase action: `Esc close`, `Enter select`, `Space toggle`, `y confirm`, `i search`, `type to filter`, `c copy session ID`. Key names are title case from `v81-x08` (`KeyShortcut::display` in `xai-grok-pager-render/src/input/key.rs`). The note does not say which dialog is wrong, or whether the action word should become `Close` or the key should become `esc`. Rewriting every footer would invent that copy.

### D-309 — A /btw answer has no path into its own session

`v87-x15`. The note moves prompt focus to the new session only after that tab is open. This tree never opens a finished `/btw` answer as a session. The overlay (`views/btw_overlay.rs`) offers `[Copy]` and `[Esc]` (`hit_btw_copy`, `hit_btw_close` in `app/agent_view/input.rs`). `SendBtw` and `BtwResponse` (`app/dispatch/notes.rs`) show Loading, Done, or Error on the same agent. The shell side question (`extensions/btw.rs`, `SessionCommand::SideQuestion`) returns an answer and does not create a session. The folded transcript row (`scrollback/blocks/btw.rs`) copies the answer. `switch_to_agent` (`app/dispatch/ctx.rs`) and `dispatch_new_session_from_tab` are not called from any of those paths. `/fork` branches the current session, not the side answer. Adding a new command and a focus-after-tab rule would invent the control the note does not name.

### D-308 — A resume snippet keeps the match

`v87-x10`. A content hit cut the snippet at 80 columns from the start, so `[cargo]` past that cut never reached the row. The snippet now uses the list's description width and keeps that marked match on the row. A wide character counts as two columns.

### D-307 — Alpha 1.0.87

On 15 November 2026 alpha was 1.0.87 and stable was still 1.0.77. The package was already 1.0.86. `1.0.87.external.md` and `.json` both returned 200 and list the same 19 bug fixes, in the same order. All 19 are pending. W8 holds resume snippets, the /btw session handoff, and the minimal delete confirmation (`v87-x10`, `v87-x15`, `v87-x19`). W9 holds dialog key hints, permission-card typing, Rex Cmd+A, and dropdown arrows under /btw (`v87-x01`, `v87-x06`, `v87-x08`, `v87-x14`). W10 holds drag selection, link hover, and an empty Use Tool block (`v87-x05`, `v87-x09`, `v87-x18`). W12 holds the two minimal /mcps rows (`v87-x03`, `v87-x04`). W14 holds the rest. macOS `/voice` copy is shared and will be tested on Linux.

### D-306 — Stamp 1.0.86

On 15 November 2026 every 1.0.86 row was terminal. Stable was still 1.0.77. Alpha had moved to 1.0.87. `1.0.86.external.md` returned 200. The four packages, `Cargo.lock`, `package_version_is_the_ported_release`, and `CHANGELOG.md` are 1.0.86. Tag `v1.0.86`. The 1.0.87 notes are not in this commit.

### D-305 — A shorter activity does not leave the previous letters

`v86-p01`. The tasks pane paints into the frame the terminal reuses. A subagent's activity went from a long `Running: …` line to `Thinking`, and the old letters stayed on the row. The pane now clears those cells, keeping the background, before it paints the row again.

### D-304 — A long setting description uses the modal's remaining rows

`v86-x44`. An expanded description in /settings kept only eight wrapped lines, so the rest was cut off while the dialog still had empty rows. It now wraps to the modal width and paints every line that still fits in the list. The row's height is that full wrap, so a description that fits is scrolled into view whole.

### D-303 — A trailing slash does not hide the folder

`v86-x43`. `shorten_path` treated a trailing `/` as the last component, so a tight column turned `…/views/` into `…/v/`. Trailing slashes are now kept, and the folder in front of them is the name that stays whole. Several slashes stay several slashes.

### D-302 — A how-to tip keeps the last folder

`v86-x36`. When the how-to tip was narrower than the docs path, it cut the path from the end, so `user-guide` disappeared. The tight tip now shortens parent folders first and keeps that last folder.

### D-301 — A persona source path keeps the file name

`v86-x35`. An expanded agent's `Source:` line cut the path from the end, so a narrow row hid `reviewer.md`. That line now shortens parent directories first and keeps the file name.

### D-300 — An overflow of one item uses the singular

`v86-x30`. A collapsed overflow said `1 tool calls & thoughts`. One item now says `1 tool call & thought`. Two or more keep `N tool calls & thoughts`. A plain overflow still says the exact count, `1 more` or `8 more`.

### D-299 — A selected picker row highlights every line

`v86-x27`. A selected picker item painted the highlight on its title line only. The summary under it stayed on the plain background. The highlight now covers every line that item painted.

### D-298 — The extensions modal is as wide as a standard dialog

`v86-x25`. The extensions modal used 65% of the terminal (78 columns on a 120-column screen). A standard dialog uses 90% (108 columns there). The extensions modal now uses that same width.

### D-297 — Minimal plan approval uses the fullscreen words

`v86-x24`. Minimal said `Plan ready for review`, `s revise`, and `q keep planning`. Fullscreen says `Waiting for plan approval`, `request changes`, and `quit plan`, and `approve w/ comments` when comments are open. The minimal header and controls now use those words. An empty plan says `No plan written: approve or request changes`, the fullscreen status line.

### D-296 — A narrow cancel panel keeps the color and the ellipsis

`v86-x20`. A narrow cancel-turn panel clipped the title, the count, and a choice, and the last letter was just cut off. Those rows now end in `…` in the color of the text that was cut: the title's accent, the count's gray, and the choice label.

### D-295 — A failed action names the reason in one sentence

`v86-x19`. `grok plugin update` counted failures (`2 of 2 plugin update(s) failed`) and left each reason on its own line. That error is now one sentence naming every repo and why, including a reason that arrived on two lines. A missing plugin said `Plugin "demo" not found.` and then told you to run `grok plugin list` on the next line. An install that was already present said `Already installed (key: acme). Use Update to reinstall.` Those are one sentence now. `/plugins uninstall` uses the same shape and names `/plugins list`.

### D-294 — Reset notices and voice errors match their own toasts

`v86-x17`. A reset that changes nothing said `Compact mode: already at default` and `Subagent model inheritance: nothing to reset`. A saved setting already says `✓ Label: detail`, and the fork-model reset did too. Those reset notices now use that line. A voice pipeline that never starts, or that dies while listening, said `Voice could not start…` and `Voice stopped unexpectedly…`. Other voice toasts say `Voice: …`. Those two now use that prefix.

### D-293 — A too-small dialog still says Esc

`v86-x16`. Settings and feedback use the shared modal frame. When the terminal is too small for that frame, the dialog now paints `Esc to close` instead of a blank rect.

### D-292 — An extension result stays up as long as a toast

`v86-x15`. A finished extension action left its notice for 75 ticks. A toast stays for 90. The result notice now uses that same count.

### D-291 — Minimal /mcps shows source and the tool summary

`v86-x14`. The minimal MCP list put `N tools` on the right and left the source off the row. The right side is now the source, as in the full list, and the line under the server is the same tool summary: `4 tools (2 enabled)`, or why the list is empty.

### D-290 — Pending extension labels start with a capital

`v86-x12`. The extensions modal showed `toggling...`, `removing...`, `adding...`, and `authenticating...`. Those labels now start with a capital and use `…`, the same mark as `Processing…`.

### D-289 — Wide text in a preview is cut on columns

`v86-x11`. A message preview and a picker row took one character per column. A character two columns wide ran past the row and the last glyph was clipped. Those cuts now use display columns and end with `…`.

### D-288 — An export notice names the size

`v86-x08`. `/copy` to a file says how many characters and lines were written. `/export` to a file named only the path. The export line now uses that same size suffix, and `grok export` does too, including `1 line` when there is one.

### D-287 — Status lines start with a capital

`v86-x06`. The terminal title already says `Waiting` and `Thinking`. The status row said `loading skills` and `waiting`. A painted status line now starts with a capital. The stored step stays lowercase, so a timeout can still say "while loading your plugins".

### D-286 — A toggle's feedback uses the row's label

`v86-x05`. Turning a setting on said `Thinking blocks`, `Vim scrollback`, or `Undo hint` while the row said `Show thinking blocks`, `Vim scrollback navigation`, or `Undo`. The toast and the `/vim-mode` line now use that row's label. The value stays `on` or `off`.

### D-285 — A narrow column keeps the file name

`v86-x04`. An expanded Read header cut a long path from the front, so the row showed the start of the directory and the file name was gone. That path now uses `shorten_path`: parent directories shrink first, and when the file name itself is wider than the column the cut keeps the end of the name. A collapsed row already shows the base name. The change-directory picker, persona source, how-to tip, and @-file row stay on their own notes.

### D-284 — Loading lines and placeholders use `…`

`v86-x01`. Sign-in waits, session loading, rewind, retry, and the empty prompt still ended in three ASCII dots while other status lines already used `…`. Those messages and the input placeholders (`Type a message`, `Paste your token here`, memory filter) now use U+2026. A path clipped with `...` stays three dots; that mark is truncation, not a loading message.

### D-283 — A list row counts files and folders

`v86-x09`. The collapsed list row counted every non-empty line as an entry, so the listed directory, a subtree summary, and a notice all changed the number. The row now says how many files and how many folders are in the listing. The first unindented directory bullet is the directory being listed. A `[N files in subtree]` line adds those files and is not itself an item. A zero count stays off the row.

### D-282 — A drag on the blank part of a row does not select text

`v86-x42`. A press on the empty cells of a row snapped to the nearest glyph and started a text selection, so a fold click on that blank area was lost once the pointer moved. A text drag now starts only on the glyphs. A press on the blank part of a row that already has text stays a click or a block drag, including when the pointer later moves onto the glyphs. A press on chrome or a gap, which has no glyphs on that row, still becomes a text selection when the pointer enters text.

### D-281 — A `%20` file link opens the spaced file

`v86-x41`. A file link whose text spells a space as `%20` opened that spelling, so the file was missing. Resolution now uses the spaced path when that file exists and the literal path does not. A path that already exists is unchanged, so a session directory literally named `%2F…%20…` stays encoded. `%2F` is not decoded.

### D-280 — Ctrl or Cmd+click opens a link over the permission card

`v86-x40`. The permission confirmation card handled every mouse event itself, so a modified click never armed a transcript link. A Ctrl or Cmd press on a link now arms that link and the release opens it. A click on a card option still selects the option.

### D-279 — A typed user URL uses the assistant link style

`v86-x39`. Assistant links are `link_fg` plus underline (`Theme::link_style`, the same formula as markdown `link_text`). A URL typed in a user message was ordinary prompt text. That span is now the link style. The click overlay already opens the same characters.

### D-278 — Double-click folds a thinking block again

`v86-x33` replaces `v85-x02`. Double-click on a thinking block selects text today, including when word-select is off. It folds or expands the block again. A blank thought still does not fold. Other blocks still select a word only in word-select mode.

### D-277 — Pretty mode renders a reference link like an inline link

`v86-f01`. Pretty mode already turns `[text](url)` into `text (url)`. A reference link `[text][id]` stayed as source. When the id resolves, pretty mode now rewrites that span the same way. The definition line is still the source line under the paragraph.

### D-276 — An @-file row keeps the file name

`v86-x37`. A narrow file-search row painted the path from the left and put `…` on the last cell, so the file name was the part that disappeared. The row now shortens with `shorten_path`, which keeps the file name. Match highlights stay on a path that still fits. A shortened path drops them, because those indexes address the original string.

### D-275 — The change-directory path keeps its last folder

`v86-x34`. The picker row cuts a right-hand label from the end, and that column is only half the row. The directory path is now shortened to that column with `shorten_path`, so the last folder stays and the front of the path is what gives way. The row's own name stays whole.

### D-274 — Short terminals shrink the file-search and history panels

`v86-x23`. Both panels were painted at their full height above the prompt. On a 6-row terminal the clear walked off the buffer (`fit_panel_above` in `app/agent_view/render.rs`). Each panel now uses only the rows that fit, and skips the paint when the anchor is already off-screen.

### D-273 — The dashboard file picker shrinks above a short dispatch box

`v86-x46`. A full `@` list is 8 rows plus two borders. On a terminal shorter than 10 rows that panel was painted at its full height, and the bottom border landed outside the buffer. The panel now uses only the rows above the dispatch box, at least one item row, and draws nothing when even that does not fit.

### D-272 — A multi-line prompt ellipsis stays on its row

`v86-x45`. An expanded resume card already clips `first_prompt_preview` with `truncate_str` (`build_session_entry_data` in `views/session_picker.rs`). A value that ends in `…` is painted on that field's row (`value_is_clipped`, D-268). A newline inside the prompt does not move the ellipsis: the row painter drops the control character, so the mark stays on the Prompt row.

### D-271 — Content search uses the shorter heading

`v86-x29`. Content hits were grouped under `Extended search results (remote and local sessions)`. The resume guide already names that heading `Extended search results`. The picker now uses that shorter label. The loading line stays `Searching session content…`.

### D-270 — Dashboard footer inset and location hover

`v86-x28`. The dashboard footer reserved two columns on the left and none on the right. It now reserves two on both sides, matching the agent view's `block_pad_left` and `block_pad_right`. The location caption's folder uses `text_secondary` at rest and `text_primary` on hover, the same brighter role the action buttons use, and it keeps the underline. On the terminal palette those two roles are both Reset, so the color change shows on RGB themes.

### D-269 — Welcome tip wording is not a named change

`v86-x26`. The note says a few welcome-screen tips and labels use more consistent wording. It names neither the tips nor the labels nor the new wording. The rotating tips are strings from config (`resolve_tips` in `xai-grok-shell/src/util/config/tips.rs`); the welcome paints `p.tip` as given. The signed-in menu (`session_menu_rows` in `views/welcome/mod.rs`) and the one-row welcome (`views/welcome/short.rs`) already share `Resume session`, `Quit`, `Login with …`, `Switch account`, `Connecting...`, `Waiting for login to complete...`, `Window too small`, `Yes, proceed`, and `No, quit`. `v86-x01` owns the Unicode ellipsis on placeholders. `v86-x18` owns update-notice alignment. Rewriting these strings would invent the copy.

### D-268 — A clipped resume card value stays on one row

`v86-x02`. An expanded resume card stored a recap already ending in `…`, then the picker wrapped that string. The ellipsis landed on a later row, split from the text. A value that already ends in `…` is painted on the field's own row, clipped to that row (`value_is_clipped` in `views/picker.rs`). A value that is not clipped still wraps.

### D-267 — Permission key hints end on a word

`v86-x22`. A narrow permission card clipped `edit pattern` and `narrow scope` inside the word. The footer label now keeps whole words and uses `…` when something is dropped (`truncate_hint_label` in `views/shortcuts_bar.rs`). The hint on the card itself drops a token that does not fit, including a key whose label word does not fit (`permission_key_hint_line` in `views/permission_view.rs`).

### D-266 — grok -p --resume names the other flag

`v86-x32`. `grok -p --resume SESSION` with no prompt was reported as a missing `--single` value. `--resume` immediately followed by another flag left the session id empty and then said the id was invalid. `--resume` with `--continue` reprinted a usage line that still showed both flags. `--session-id` with `--resume` and no `--fork-session` was printed as `Error: Error:` plus a sentence that read as if `--session-id` were only legal with `--resume`. Those four cases now name the flags (`clearer_p_resume_error`, `refuse_headless_resume`, `StartupFlagError`). A headless JSON run writes the flag conflict as one error object. A blank `--resume` with no following flag still says it needs a valid session id (`v82-x06`).

### D-265 — CLI punctuation and path quoting is not a named rule

`v86-x21`. The note says several CLI subcommand messages use consistent punctuation and path quoting. It names neither the subcommands, the punctuation, nor the quote style. CLI success messages already omit a trailing period (`v81-x17`). `--agent-profile` quotes a missing path in single quotes and prints a path that is not a file bare (`resolve_agent_profile_path` in `xai-grok-pager-bin/src/main.rs`). A span profile and a crash report print `path.display()` with no quotes. Worker and workspace errors wrap command names in backticks and disagree on a final period. `v86-x32` owns the `grok -p --resume` flag errors. Rewriting these strings would invent the copy.

### D-264 — Alpha 1.0.86

On 14 November 2026, after 1.0.85 was stamped, alpha pointed at 1.0.86 and stable was still 1.0.77. `1.0.86.external.md` and `.external.json` both returned 200. JSON and markdown list the same 48 bullets. Order differs: JSON leads with fixes and places the pretty-mode feature and the tasks-pane performance note ahead of later fixes. Ids follow the markdown order. 48 new rows, all pending.

### D-263 — Stamp 1.0.85

On 14 November 2026 every 1.0.85 row was terminal. Stable was still 1.0.77. Alpha had moved to 1.0.86. `1.0.85.external.md` returned 200. The four packages, `Cargo.lock`, `package_version_is_the_ported_release`, and `CHANGELOG.md` are 1.0.85. Tag `v1.0.85`. The 1.0.86 notes are not in this commit.

### D-262 — tmux resize bursts repaint from a clear

`v85-x29`. tmux reflows a pane during a resize burst, including one that ends at the size grok already has, so `autoresize` does not clear and the next diff paints over the reflow. The settled draw after that burst now clears first when the terminal repaints panes out of band (`settled_resize_needs_full_repaint`, `event_loop.rs`). A plain terminal still diffs.

### D-261 — Space folds a skills group and the filter label stays whole

`v85-x24`. Space on a Skills group header was the enable/disable action, so it asked for a skill row and left the group open. That header now folds (`agent_view/modals.rs`), and the footer says fold. A skill row still toggles. The status word on the search row shared its columns with a long query, so a query character sat in the gap inside the label. The search bar reserves `filter_indicator_width` and stops before that word (`picker.rs`, `extensions_modal.rs`).

### D-260 — The stop panel closes when its turn finishes

`v85-x13`. The stop panel (`cancel_turn_view`) already closed on a driver `PromptResponse` through `finish_turn_view`. A viewer and a subagent child finish on `TurnCompleted`, which calls `mark_turn_finished` and left the panel open. That function now closes the panel and its hit targets (`agent_view/session.rs`). A driver `TurnCompleted` still only arms reconcile, so the panel stays until the turn finishes. A child finish does not close the parent's panel.

### D-259 — /skills with a name filters the Skills tab

`v85-f03`. `/skills` opened the Skills tab with an empty search. A name after the command is now `skills_query` on `OpenExtensionsModal`, and the Skills tab opens with that search active (`slash/commands/plugin.rs`, `dispatch/transcript.rs`). Bare `/skills` still opens the full list.

### D-258 — Question, MCP input, and plan approval share the permission notification

`v85-f01`. A permission request fires `NotificationEventKind::ApprovalRequired`. A question, an MCP elicitation, and a plan-approval card now call the same `notify_approval_required` helper (`acp_handler/permissions.rs`, `interactions.rs`). The once-per-batch suppress is the one permissions already use.

### D-257 — Inspect hides untrusted plugin hooks and project LSP

`v85-x28`. A session skips plugin hooks and repo-local LSP servers when the folder is untrusted, and still runs a trusted plugin's LSP. `list_hooks` already omits a plugin that is not trusted. `list_lsp_servers` now drops `ConfigSource::Project` servers through `lsp_servers_for_folder_trust` when `project_scope_allowed` is false, and still skips an untrusted project plugin's LSP file (`inspect/mod.rs`).

### D-256 — Update cleanup does not wait out a stuck process scan

`v85-x15`. Cleanup asks whether an old download is still running by walking the process table and canonicalizing each executable. A path on a stuck mount never returns, so `grok update` stays in cleanup. `executable_is_in_use` now waits at most two seconds (`cleanup_downloads.rs`). On Linux a scan that does not finish is treated as not-in-use, the same as a failed scan. On macOS it stays in-use so a live binary is not deleted.

### D-255 — Inspect counts inline plugin hooks and MCP servers

`v85-f05`. A plugin row's `provides` ignored hooks and MCP servers written inline in `plugin.json`. `list_plugins` now sets `hooks` when the manifest has inline hooks, and counts inline MCP servers with `plugin_setup_server_configs`, skipping an entry that does not parse (`inspect/mod.rs`). A plugin that only has an `.mcp.json` file still counts as one MCP server.

### D-254 — Headless plain and json start a paragraph after a tool call

`v85-x20`. Plain and json concatenate assistant chunks. A tool call between them did not break the paragraph, so the next sentence continued on the same line. `note_tool_call_breaks_paragraph` marks the next plain or json chunk (`headless.rs`). That chunk is prefixed with a blank line unless the text already ended on one. A tool call before any text does not indent the first paragraph. Streaming formats are unchanged.

### D-253 — Skill bodies expand braced arguments

`v85-x19`. `apply_substitutions` already expanded `$ARGUMENTS`, `$ARGUMENTS[N]`, and `$N`. Those patterns are not substrings of the braced forms, so `${ARGUMENTS}` and `${ARGUMENTS[N]}` stayed literal and the arguments were appended as a suffix. The same function now expands the braced tokens and still suppresses that suffix (`skills/skill.rs`). `$N` and the path tokens are unchanged.

### D-252 — Ctrl+C cancels a queued /compact

`v85-x14`. A `/compact` queued while a turn is running is a local command row (`pending_prompts`, `QueueEntryKind::Command`). Ctrl+C still cancels that turn and still promotes any other queued prompt. `drop_queued_compact_commands` removes only those compact rows first (`dispatch/turn.rs`), including a compact queued behind a running compaction or a wake. `/dream` and `/flush` stay. The shared queue is not rewritten, and no `QueueRemove` is emitted. When the cancelled turn ends, the drain does not start the removed compact.

### D-251 — Follow-ups survive a turn that stops at its cap or on repeated tools

`v85-x09`. A follow-up typed into a running turn stays in the queue when that tool batch is the last one the model will see. `follow_ups_stay_queued` is true for the turn cap and for a run of identical tool calls, the same way a rejected or cancelled permission already kept the queue (`tool_calls.rs`). A permission follow-up message still drains, because that turn continues.

### D-250 — A turn-limited subagent returns its work and wakes the parent

`v85-x07`. Hitting `max_turns` is not a user cancel. `reduce_prompt_turn_result` keeps `cancelled` false and leaves the child's text in `output` (`prompt_turn_result.rs`). `should_auto_wake_subagent` therefore still injects the completion, and `returned_subagent_output` includes that text on the finished event. A real cancel still suppresses the wake.

### D-249 — A reloaded skill read keeps the advertised name

`v85-x27`. Replay drops the in-progress title update, so a skill read comes back as numbered tool text (`1→---`) under a path or folder title. `advertised_skill_name` strips those read-tool markers and still reads the frontmatter `name` (`skills/discovery.rs`, applied in `ReadToolCallBlock::with_content`). Loading the skill also reports `SkillInfo::label` as `skill_name`, so the completion title does not switch to the folder (`opencode/skill/mod.rs`). Subagent session ids are unchanged.

### D-248 — Tool-search rows lead with Search

`v85-x26`. A tool-search row leads with `Search`, the same word as a file-search row. The scrollback header was `Search Tools` (`search_tool.rs`). The shell title was `Search tools: "query"` and is now `Search "query"` (`search_tool_row_title`). Markdown export was `IntegrationSearch (MCP tool discovery)` and is now `Search: {query}`, matching a file search's `Search: {pattern}`. The folded group noun stays `tool search` (`v46-x02`).

### D-247 — Skill reads title the advertised name

`v85-x25`. A `SKILL.md` read uses the name the skill advertises. The shell title is `Skill: {label}` (`SkillInfo::label`: frontmatter `display_name`, else the command identity) from `read_file_tool_title` in `session/acp_session_impl/tool_calls.rs`. Scrollback paints that title before the file arrives (`advertised_skill_name_from_title`), then replaces it with the frontmatter `name` from the body (`advertised_skill_name` in `skills/discovery.rs`, applied in `ReadToolCallBlock::with_content`). A path that is not `SKILL.md` stays a Read of that path. Subagent session ids are unchanged. `v85-x27` is still the reload case.

### D-246 — A second dictation wait is already refused

`v85-x12`. A press while a clip is uploading or stopped on the clip route does not start another recording. `VoiceState::blocks_new_capture` is true for `Transcribing` and for `Stopping` on `VoiceRoute::Clip` (`app/voice_state.rs`). `dispatch_voice_toggle` and `dispatch_enable_voice_mode` toast and return before `voice_begin_recording` (`app/dispatch/voice.rs`). `press_while_a_clip_is_outstanding_is_refused_with_a_toast` in `app/dispatch/tests/voice_clip.rs`.

### D-245 — Alpha 1.0.85

On 13 November 2026 the package was 1.0.84, stable was 1.0.77, and alpha was 1.0.85. This fetch planned alpha only. 1.0.85 returned its own `.external.md` and `.external.json` (no 404). JSON and markdown list the same bullets. Order differs: the JSON interleaves fixes ahead of later features. Ids follow the markdown order. 35 new rows: 32 pending, 2 already, 0 skipped, 1 deferred.

Already. `v85-f02` searches session contents while the `/resume` query changes and lists those hits so Enter can open them (`effective_filter_query`, `build_virtual_list` in `views/session_picker.rs`; the index is D-112). `v85-x08` strips ANSI and control characters from a session title before it is stored and before it is painted (`sanitize_rename_title` in `session/persistence.rs`, `sanitize_display_text` in `views/session_title.rs`).

Deferred. `v85-x03` says a network-restricted profile starts on a Mac when OrbStack is installed. This tree's Mac backend is seatbelt (`command/backend/seatbelt.rs`). Nothing looks for OrbStack, its socket, or a Linux VM. The note does not say which check failed or what OrbStack is supposed to provide. Do not invent that launch.

Wave. `v85-f01` is the pager terminal notification next to permission cards (`NotificationEventKind::ApprovalRequired` in `app/acp_handler/permissions.rs`). W14 owns that pager path. `v85-x21` stays with `/rewind` in W2.

Fork. None of these notes remove a protected behavior. `v85-x02` must not drop sticky Edit headers, copyable tool errors, or the tool-step chords. `v85-x25` and `v85-x27` must not drop the subagent session id. `v85-x10` must not move `Ctrl+Shift+Y`.

### D-244 — Package version 1.0.84

The lockstepped packages `xai-grok-version`, `xai-grok-shell`, `xai-grok-pager`, and `xai-grok-pager-bin` are `1.0.84`. `crates/codegen/xai-grok-shell/CHANGELOG.md` gained 1.0.84's own section, directly under `# Changelog`. `/release-notes` still prepends CDN `# ` sections whose headings are absent from that file.

### D-243 — The API-key model note is not a line on a model list

The note says that note appears only in the first list the user actually sees, and does not come back under a modal. `v82-f03` is the earlier wording of the same note and stays skipped.

`/model` and `/context-window` are slash dropdown rows (`views/slash_dropdown.rs`). Ctrl+M opens `ActiveModal::ArgPicker` and paints it with `render_picker_in_modal` (`app/modals.rs`). Settings builds its model choices from `DynamicEnumSource::ActiveModelCatalog`. None of those paint a line about `XAI_API_KEY`. `PickerConfig.header_note` is the pinned line above a picker list. The model picker leaves it empty. The welcome resume picker uses it for a session count.

`grok models` prints `You are using XAI_API_KEY.` on every run (`xai-grok-pager/src/models.rs`). That command has no modal, and nothing records that the line was seen. The welcome badge `Logged in with API key` is the sign-in screen. A per-model `notice` in ACP meta is the banner above the prompt (`views/model_notice_banner.rs`).

The note does not give the sentence, which list counts as the one the user sees, or how a list under a modal differs from the model picker itself. A once-flag and a new line would invent both (`v84-x03`).

### D-242 — Package version 1.0.83

The lockstepped packages `xai-grok-version`, `xai-grok-shell`, `xai-grok-pager`, and `xai-grok-pager-bin` are `1.0.83`. `crates/codegen/xai-grok-shell/CHANGELOG.md` gained 1.0.83's own section, directly under `# Changelog`. `/release-notes` still prepends CDN `# ` sections whose headings are absent from that file.

### D-241 — A one- or two-row welcome screen keeps an action visible

The note says welcome screens display correctly on a terminal with one or two rows, or with fewer than eight columns. The stacked welcome layout spends those rows on a top margin, a top bar, a logo, and a three-row prompt, so the action the screen is for never gets a cell. On the access gate that same collapse writes the tier line one row past the buffer. A shortcut wider than the row (`Ctrl+Q`, `Ctrl+R`) underflows while the welcome is narrower than eight columns.

A terminal of one or two rows skips that layout and gives every row to the body. Two rows are a status line and an action line. One row is the action, and Quit stays on the right when it still fits beside the other label. The home screen puts the prompt on the first of those rows (the arrow, then the draft or "Type a message...") and the session menu on the second; on a single row the prompt stays on the left and Quit on the right. A shortcut wider than its row is clipped to the row. Consent on this path reports an illegible notice, so Accept is withheld and Quit is the only menu row. Signing in paints the waiting line and a quit hint, with no menu. Resume paints "Resume session" and the selected summary, or "Loading…" or "No sessions".

From three rows up, a welcome narrower than eight columns drops the horizontal margin and the welcome inset, clips a shortcut that does not fit, and paints an access-gate line only when that row is inside the screen. The resume list on that width is a plain column of summaries, because the bordered picker frame starts at ten columns. Eight and nine columns keep the usual inset. The session composer still draws nothing below four columns; the welcome prompt paints a sliver there (`tiny_welcome_screens_stay_visible`) (`v83-x01`).

### D-240 — A follow-up welcome click after trust or consent waits for the frame

The note says a follow-up click after accepting the consent notice or trusting a folder does not act on the next screen before that screen is drawn. Accepting either gate updates `trust_state` or `consent_state` immediately (`finish_trust`, `finish_consent`) and leaves `welcome_click_frame` alone. The frame is replaced only when the welcome view paints (`draw_inner`).

A left click in that gap compares the painted frame with the live one (`stale_welcome_left_click`). `trust_pending` and `consent_version` are part of that frame, so clearing either gate makes them differ, and the click is dropped. It is not run as the next screen's action. Keys still answer. The same comparison already drops a click when the trust prompt appears, and when sign-in becomes the session menu (`welcome_click_after_a_screen_change_waits_for_the_next_frame`). This note is that comparison in the other direction (`v83-x02`).

### D-239 — Bundled MinGit selects schannel in its system config

The note says bundled MinGit on Windows uses the schannel backend for HTTPS. This tree already locates that payload and puts its `cmd` directory on a child's `PATH` (`prepend_bundled_git_path`), and the installer publishes the same tree (`install_mingit`). Git for Windows reads `<version>/etc/gitconfig` as the system config for the `mingw64`, `mingw32`, and `clangarm64` prefixes (`ETC_GITCONFIG` is `../etc/gitconfig` relative to those prefixes).

When a child actually receives that `cmd` directory, and when the installer publishes a version directory, that file gains `http.sslBackend = schannel` if the last plain `[http]` value is not already schannel. A `[http "url"]` entry is left as it is. Global and repo config still override the system file. A child whose `PATH` was removed, or a policy base with no `PATH`, does not get the bundled git and does not get this write. Injecting the key through `GIT_CONFIG_COUNT` would override the user's own backend and would apply to every other `git.exe` that child runs.

This host is Linux, so the Windows binary and the installer path were not run (`system_gitconfig_selects_schannel_once`, `url_scoped_backend_does_not_block_the_plain_http_default`, `bundled_git_on_path_writes_schannel_and_a_removed_path_does_not`) (`v83-x03`).

### D-238 — Package version 1.0.82

The lockstepped packages `xai-grok-version`, `xai-grok-shell`, `xai-grok-pager`, and `xai-grok-pager-bin` are `1.0.82`. `crates/codegen/xai-grok-shell/CHANGELOG.md` gained 1.0.82's own section, directly under `# Changelog`. `/release-notes` still prepends CDN `# ` sections whose headings are absent from that file.

### D-237 — There is no `/debug tps` rate

The note says `/debug tps` excludes model retry and auto-compaction waits from the tokens-per-second rate. `/debug` toggles the scroll HUD, the FPS overlay, and the scroll flight recorder (`slash/commands/debug.rs`). None of those is a token rate. Nothing in the pager, the shell, or the sampler formats tokens per second. Model retry and auto-compaction exist, and each has its own timing, but there is no rate that currently includes those waits. Adding `/debug tps` would invent the overlay and the formula (`v82-x08`).

### D-236 — A stale welcome click is dropped

Welcome hit rects come from the last paint. The action for a rect index is chosen from the screen that is current: sign-in, access, ZDR, folder trust, consent, the resume picker, an open welcome dialog, and which menu rows are present. A left click that arrives after that screen changes, and before the next welcome frame, is dropped. It is not replayed as the action the painted screen would have run.

Keys, paste, resize, scroll, and pointer movement still use the current screen. A click before the first welcome frame keeps today's behavior, because no frame has been stored (`welcome_click_after_a_screen_change_waits_for_the_next_frame`).

That drop also covers a left click after trust or consent clears and before the next welcome frame. The follow-up click in that gap is the separate note `v83-x02`, which stays pending (`v82-x15`).

### D-235 — `grok update` hands off to the managed build

`grok update` replaces this process with `$GROK_HOME/bin/grok` (default `~/.grok/bin/grok`) when that file is a non-empty executable and this process is not already that file. The same arguments are passed, including `--check`. `GROK_UPDATE_DELEGATED` is set so the build does not hand off again.

A missing, empty, dangling, or non-executable path stays in this process. A Homebrew cask path and a WinGet package path stay too, so those installs still print their own commands. An npm install that already is that file still updates through npm. The message that explains a different copy is `v84-x02`. Linux tests cover the handoff. The Windows `grok.exe` name was not executed here (`v82-f01`).

### D-234 — Headless sessions skip the turn-summary model call

`Summary::is_headless` is a one-shot `grok -p` session (`session_kind` `headless`). The roster drops those rows, so the dashboard line that model writes is not shown. `restart_turn_summary` returns before it spawns the call when spawn stamped `StartupHints.headless_session` from that kind.

An interactive session still gets the call, including when `grok -p --resume` continues it. That session stays on the dashboard. The leader's first `initialize` can belong to another client, so `nonInteractive` is not the headless bit. Title refresh is a separate call and still runs. `features.turn_summary` still turns the call off for interactive sessions. A headless session skips the call even when the feature is on (`v82-x11`).

### D-233 — Ctrl+O copies the latest assistant reply

Session Ctrl+O is `CopyLatestReply`. It dispatches `CopyAssistantMessage { n: 1 }`, the markdown `/copy` writes for the newest assistant message. A selected older message stays selected and is not the copy. Ctrl+Shift+Y and F6 stay `CopyMarkdownSource`.

These still take the key before that copy. A press that would send now does, including Apple Terminal while a turn is running and while a queued row is being edited. Minimal mode still opens the transcript (`minimal_ctrl_o_opens_transcript`), including when a pinned upgrade prompt yields into that path. A pinned upgrade prompt on the session keyboard opens the call to action. Dashboard Ctrl+O still toggles always-approve on the selected row. Welcome Ctrl+O still opens the upgrade call to action.

Session always-approve moves off Ctrl+O onto Shift+Tab and `/always-approve`. `ToggleYolo` has no default key. Invoking that action still toggles, or opens a pinned upgrade prompt. On a permission card, Ctrl+O copies when the key is not send-now. On Apple Terminal the card swallows the key, so it neither copies nor flips always-approve (`send_now_does_not_enable_always_approve_on_a_permission_card`). A subagent fullscreen view still swallows Ctrl+O (`v82-f05`).

### D-232 — Grok's own Node settings are not a hook identity in this tree

The note says hooks no longer share an identity when Grok's own Node settings are present. Nothing in this tree is named that. `xai-grok-hooks` has no Node settings path, config key, or loader. `~/.grok/settings.json` is marketplace config, not a hook source. Discovery loads `~/.grok/hooks`, Claude `settings.json`, and Cursor `hooks.json`.

The identities that do exist are not this bug. One pre-tool batch's `HookRunStarted` and `HookExecution` share `(event_name, tool_name, prompt_id)` on purpose (`pre_tool_batch_start_and_outcome_share_one_identity`). Discovery collapses a byte-identical hook from several origins on `(canonical event, command_raw, url_raw, configured_matcher)`. Generated names are `{file stem}:{event}[i].hooks[j]` plus `global/` or `project/`. A `command` of `node` with different `args` would collapse at discovery, and dispatch's run key already includes `args`, but the note does not say the shared field is the command or that `args` is what was missing. The word "node" elsewhere is a filesystem mount or inode, not a Node.js settings file. Splitting one of those identities would invent the fix (`v82-x02`).

### D-231 — Package version 1.0.81

The lockstepped packages `xai-grok-version`, `xai-grok-shell`, `xai-grok-pager`, and `xai-grok-pager-bin` are `1.0.81`. `crates/codegen/xai-grok-shell/CHANGELOG.md` gained 1.0.81's own section, directly under `# Changelog`. `/release-notes` still prepends CDN `# ` sections whose headings are absent from that file.

### D-230 — There is no density preview in Settings

The note says the density preview in Settings now appears at the same narrow widths as the other preview in the same modal. The only preview that modal draws is the max-thoughts-width wrap sample (`render_max_thoughts_width_preview` in `views/settings_modal/render.rs`). It already paints at 30 columns (`MAX_THOUGHTS_WIDTH_PREVIEW_MIN_WIDTH`, `max_thoughts_width_preview_renders_at_just_fits_width`). `tool_call_density` is an enum list with `supports_preview: false` (`settings/defs.rs`). Nothing else in the settings modal is a density preview, a sample transcript, or a second width gate. The note does not say what that preview draws. Adding one would invent it (`v81-x29`).

### D-229 — The tool-usage pane has no title to retitle

The note says the tasks pane empty state and the tool-usage pane title now match surrounding UI wording. With done tasks hidden, the empty tasks pane said `Press h to show all.` The same `h` on the tasks, dock, and todo panes is already `show done` or `hide done` (`build_hints` in `views/agent.rs`). That empty line now says `to show done.` (`empty_tasks_pane_says_show_done`). `No tasks or agents.` stays: the groups are Workflows, Subagents, Tasks, and Watchers, and the note does not give a replacement sentence. The periods stay, matching the todo pane's `No todo items.` and `All done.` Dock `RevealRemaining` still says `show all`; that control is a different key. There is no tool-usage pane title. Layout sets `_tool_usage_height` to 0 (`app/agent_view/render.rs`). `tool_usage.rs` only aggregates stats, `ToolCategory::label` has no callers, and nothing paints a tool-usage title. Drawing that pane would invent UI the note does not describe (`v81-x21`).

### D-228 — Resume picker error wording is not specified

The note says resume picker error messages now use consistent wording and punctuation. The picker surfaces these sentences today: `Couldn't load sessions: {error}`, `Couldn't load your chats: log in with /login`, and `Couldn't load conversations: retry` (`app/dispatch/session/foreign.rs`, `app/effects/session_list.rs`); `Couldn't load session: …` and `Couldn't restore session: …` (`app/dispatch/session/load.rs`); `Session not found locally`; and the worktree refusals `External sessions can't be resumed in a worktree`, `Chat conversations can't be resumed in a worktree`, and `Sessions from the daemon or another machine can't be resumed in a worktree`. None of those sentences ends with a period. The note does not say which sentence changed or what the shared wording is. Neighbor notes own trailing periods (`v81-x14`) and empty-picker text (`v81-x25`). Rewriting these strings would invent the copy (`v81-x19`).

### D-227 — Package version 1.0.80

The lockstepped packages `xai-grok-version`, `xai-grok-shell`, `xai-grok-pager`, and `xai-grok-pager-bin` are `1.0.80`. `crates/codegen/xai-grok-shell/CHANGELOG.md` gained 1.0.80's own section, directly under `# Changelog`. `/release-notes` still prepends CDN `# ` sections whose headings are absent from that file.

### D-226 — Package version 1.0.79

The lockstepped packages `xai-grok-version`, `xai-grok-shell`, `xai-grok-pager`, and `xai-grok-pager-bin` are `1.0.79`. `crates/codegen/xai-grok-shell/CHANGELOG.md` gained 1.0.79's own section, directly under `# Changelog`. `/release-notes` still prepends CDN `# ` sections whose headings are absent from that file.

### D-225 — Link cards are not a surface in this tree

The note says link cards now appear by default for links that cannot be opened. Searched the pager, the markdown renderer, config types, and the user guide for a link card, a card display mode, or a flag that turns one on. Nothing is named that. A click the browser cannot open already appends `browser_unavailable_message` and a toast (`AgentView::open_url_or_show` in `agent_view/notices.rs`). An MCP URL elicitation already paints a consent card, including when `check_elicit_url` rejects the address (`elicitation_view/state.rs`). Web search stays a collapsed domain line (`web_search.rs`). Image and video blocks already paint an `[Open]` row when the terminal has no inline graphics (`other.rs`). The note does not say what the card draws, which links it covers, or which default it flips. Building one would invent that UI (`v79-f02`).

### D-224 — Alpha 1.0.79 through 1.0.84

On 12 November 2026 the package was 1.0.78, stable was 1.0.77, and alpha was 1.0.84. This fetch planned alpha only. Each of 1.0.79, 1.0.80, 1.0.81, 1.0.82, 1.0.83, and 1.0.84 returned its own `.external.md` and `.external.json` (no 404). JSON and markdown list the same bullets. Order differs for 1.0.79, 1.0.80 (the large-paste performance note and the Shift+drag fix swap), 1.0.82, and 1.0.84. 1.0.81 and 1.0.83 match. Ids follow the markdown order. 101 new rows: 69 pending, 30 already, 1 skipped, 1 deferred.

Already. `v79-f01` truncates the paged transcript in place (`dispatch_rewind_success`, `scrollback.remove_from` in `dispatch/rewind.rs`). `v79-f07` counts background commands on the end-of-turn marker (`format_still_running` in `views/turn_status.rs`). `v79-x02` drops a deleted session from the pickers and the title index (`remove_session_from_pickers` in `dispatch/session/load.rs`, `evict_session` in `session/storage/search.rs`). `v79-x03` keeps the whole delete error (`session_delete_error_keeps_the_whole_reason`). `v79-x04` remaps chrome for an 8-colour terminal (`Theme::ansi16_chrome_overrides`). `v79-x05` replaces a sign-in dump with one sentence (`sign_in_failure_message`). `v79-x09` shows copy feedback only after `reported_success`. `v79-x10` closes a view with `close_subagent_fullscreen` and stops a task only from `kill_button_rects`. `v79-x11` seeds slash commands before `AvailableCommandsUpdate` (`acp/mod.rs`). `v79-x12` opens a saved draft from the session (`feedback_draft_open_action`). `v79-x13` keeps LaTeX inside a link label (`bracket_math_inside_link_label_keeps_link_target`). `v80-x03` leaves thinking expanded while it streams after Ctrl+E (`user_expanded_running_thinking_stays_expanded_on_finish`). `v80-x08` draws the dashboard peek from `render_peek_panel`. `v80-x09` falls back scrollback glyphs on a legacy Windows console (`glyphs::is_legacy_windows_console`). `v80-x10` uses compact dashboard rows below 44 columns (`MIN_DASHBOARD_WIDTH = 40`). `v80-p01` reads a long unbracketed paste without stalling (`long_unbracketed_paste_is_read_completely`). `v82-x01` hides the welcome logo on a legacy Windows console (`logo_hidden`); that console was not run here. `v82-x03` replays startup typeahead only after trust is `Done` (`ready_for_startup_typeahead`). `v82-x04` keeps the composer draft when the queued row vanishes (`cancel_editing_queued_for_lost_row`). `v82-x05` leaves the caret style alone unless `[ui].cursor_blink` is set (`CursorStylePolicy::Inherit`). `v82-x07` autoscrolls a drag at the pane edge (`compute_autoscroll`). `v82-x09` puts bundled MinGit on `PATH` for Git helpers (`prepend_bundled_git_path`); Windows was not run. `v82-x13` refuses a refresh that would restore a login another window removed (`refresh_would_undo_logout`). `v82-x14` resets the sign-in screen on logout and on a cancelled login (`show_welcome`, `auth_code_input.reset`). `v84-f02` replaces the catalog the model picker reads when `x.ai/models/update` arrives (`handle_models_update`); an open `/model` dropdown is `v84-f01`. `v84-x01` orders setting writes with `SAVE_LOCK` and drops a stale `coding_data_write_seq`. `v84-x04` clears a deferred Ctrl+N when sign-in is abandoned (`clear_startup_actions`). `v84-x06` does not treat the turn a send-now just started as the turn to cancel (`arm_send_now_expectation`). `v84-x07` returns before drawing a question into a zero-area rect (`question_view.rs`). `v84-x09` treats a double Ctrl+O in minimal mode as opening the transcript (`minimal_ctrl_o_opens_transcript`).

Skipped. `v82-f03` said the API-key model note shows on the first open of any model list and never again. `v84-x03` replaces that with the first list the user actually sees, and not under a modal. `covered` is `v84-x03`.

Deferred. `v82-f04` adds a `minimal` sandbox profile and a `workspace_write` option. `ProfileName` is only Workspace, Devbox, ReadOnly, Strict, Off, and Custom (`xai-grok-sandbox/src/profiles.rs`). The note does not say what `minimal` allows. Do not invent it.

Not already, despite a nearby path. `/vim-mode all` still returns an error (`slash/commands/vim_mode.rs`); `VimKeys::All` edits the prompt only when config already says `all`, so `v79-f03` stays pending. Welcome clicks still hit `welcome_menu_rects` from the last paint, so `v82-x15` stays pending. Consent's paint gate is the separate note `v83-x02`.

Fork. `v79-x14` may toggle the prompt queue on Ctrl+Y only in WSL inside Windows Terminal. Everywhere else Ctrl+Y stays yank (`ctrl_y_from_the_prompt_is_still_yank`). `v82-f05` may bind Ctrl+O to copying the latest assistant reply. Ctrl+Shift+Y and F6 stay the markdown-source copy. Ctrl+O today is also ToggleYolo, interject, and the minimal transcript opener; that adaptation must not move the fork chord.

`v83-x03` (bundled MinGit on Windows uses schannel) stays pending. Implement it only where this tree already configures the bundled Git. Otherwise mark it deferred when that row is taken. Windows itself is not verified on this host.

### D-223 — Package version is the ported release

The catalog through alpha 1.0.78 is terminal. The lockstepped packages `xai-grok-version`, `xai-grok-shell`, `xai-grok-pager`, and `xai-grok-pager-bin` are `1.0.78`, the release this plan covered. `crates/codegen/xai-grok-shell/CHANGELOG.md` stays the 1.0.45 history, so `/release-notes` still prepends CDN notes whose headings are absent from that file, including 1.0.46 through 1.0.78. D-001 recorded the hold while the port was open (`package_version_is_the_ported_release`).

### D-222 — Linux file watching already skips ignored trees

Linux defaults to `WatchStrategy::PerDir` (`watch_strategy`). `select_per_dir_watch_dirs` walks with `pruning_walker`, which honors gitignore and does not descend into ignored directories, `.git`, `.sl`, or another workspace. Nested `node_modules` and `target` add no watches (`select_per_dir_prunes_nested_gitignored_dirs`). Starting the watcher confirms the same layout: twenty nested `web/node_modules` packages and `.git/objects` contribute nothing, and the count stays at the six source and ref directories (`test_per_dir_watch_count_excludes_ignored_and_git_internals`). `.git` itself is a few non-recursive watches, not one per object directory (`per_dir_git_watches`). A recursive fan-out watch cannot skip those trees, and that layout is what kept a core busy for about a minute after startup. It is not the Linux default. The post-ready arm loop only installs the already-pruned backlog, a chunk at a time. No second cache (`v74-p05`).

### D-221 — A long single-line paste already lays out as a chip

`PromptWidget::handle_paste` chips a paste once it is longer than `PASTE_CHIP_DISPLAY_BYTES` (10_000), including a single line of logs, JSON, or base64. `TextArea::wrapped_lines` then uses `element_aware_wrap_ranges`, which treats that chip as one unit, and `render_lines` paints the short display label. The composer height stays one text row (`long_single_line_paste_lays_out_as_one_row`). `Event::Paste` still runs `try_read_dropped_paths` first; a prose line is not a drop, so it falls through to that chip. Ctrl+Shift+V remains the explicit inline insert and does not chip. No second cache (`v74-p04`).

### D-220 — Windows exits after a startup failure, a screen-mode switch, or a signal

`std::process::exit` flushes stdio and can block on a console lock still held after the terminal is restored, so `grok.exe` stays running. A startup failure (the exit after `app::run` returns the error), the Windows parent of a `/minimal` or `/fullscreen` relaunch, and signal teardown call `exit_after_restore`, which uses `ExitProcess` on Windows. Unix keeps `process::exit` on those paths. A screen-mode switch on Unix still `exec`s. This host is Linux, so `grok.exe` was not executed (`windows_startup_screen_switch_and_signal_end_the_process`) (`v74-x11`).

### D-219 — Quitting ends the process after the terminal is restored

Once teardown has given the terminal back, a Windows quit ends `grok.exe` with `ExitProcess`. `std::process::exit` flushes stdio and can block on a console lock still held after restore, so the shell waits with no prompt. The quit watchdog uses that same immediate exit if the tail never returns. Unix keeps `_exit` for the watchdog and returns from the quit tail. This host is Linux, so `grok.exe` was not executed (`quitting_ends_the_process_once_the_terminal_is_restored`) (`v73-x01`).

### D-218 — Outside plugin skill links are counted, not walked

A skill directory or `SKILL.md` that is a symlink resolving outside the plugin root does not load and is not part of `skill_count`. Each such link counts once. The walk does not enter the outside tree (`skill_counts_skip_a_symlink_that_leaves_the_plugin`). `/plugins` says how many were skipped (`plugin_fields_name_skills_skipped_for_outside_links`). A symlink that stays inside the plugin still loads (`v70-x01`).

### D-217 — There is no experiments table to turn off

Searched `xai-grok-config-types`, the shell config loader, and telemetry for an `[[experiments]]` table or `GROK_DISABLE_EXPERIMENTS`. The only experiment fields are optional ids on feedback and metadata types. There is no loader, no `[experiments] enabled` flag, and nothing that applies a local experiment entry. Adding the switch would invent that system (`v70-f02`).

### D-216 — `simple_mode` no longer moves focus

`AgentView::new` does not read `load_simple_mode`. A new session uses `InputMode::Simple` and stays on the prompt whether the key is true, false, or absent (`new_agent_ignores_simple_mode_and_opens_on_the_prompt`). `set_simple_mode_inner` still stores the bool, so `/settings` can save it and `grok doctor` still names the retired key (`v69-x02`). Toggling it does not change an open session's input mode or pane (`set_simple_mode_does_not_change_the_open_session`). Prompt vim editing stays `[keys] vim = "all"`. A child view still opens on its transcript (`v69-x01`).

### D-215 — The mode-switch banner colors Agent, Plan, and Ask

The Shift+Tab banner is `Switched to mode: ` plus the mode name. Published names are Agent, Plan, and Ask. Plan uses `accent_plan` and Ask uses `accent_success`, the accents the composer already uses for those modes. Agent has no separate accent, so its name uses `text_primary`. Normal, Auto-review, and Always-Approve stay in `text_secondary`, and so does the label in front of the name. The fade still blends the name toward the background (`mode_switch_banner_paints_agent_plan_and_ask_in_their_own_colors`) (`v68-f04`).

### D-214 — A prompt sent while startup resume is loading is queued, then sent

`dispatch_send_prompt_submission` enqueues a plain prompt and clears the composer when `immediate_server_send_eligible` is false. That helper stays false while `loading_replay` is set, and `maybe_drain_queue` will not send during that flag. `handle_session_loaded` clears `loading_replay` and then drains, so the held prompt becomes `Effect::SendPrompt`. Enter on the loading composer is that send (`handle_prompt_key`). Startup resume is `Action::LoadSession`, which opens the agent with `loading_replay` (`dispatch_load_session_ungated`). A failed load still returns one held row to an empty composer (`restore_prompts_held_during_load`). An unsent draft is left in the composer. Searched startup typeahead replay, the welcome draft carry (`take_welcome_composer_onto_agent`), `dispatch_initial_prompt`, and the shell's in-flight load wait (`prompt_sent_while_startup_resume_loads_is_queued_then_sent`) (`v54-x03`).

### D-213 — A command status line sees the prompt id and start time only during a turn

`build_status_context` copies `current_prompt_id` onto the payload and sets `turn` from `live_turn`. That helper keeps `started_at_ms` only while a prompt id is set, because chat state leaves the stamp after the turn ends. `run_status_command` writes that `StatusLineContext` JSON to the script's stdin. `prompt_id` and `turn` are omitted when they are absent (`command_payload_has_the_prompt_id_and_start_only_while_the_turn_runs`, `a_turn_is_on_the_wire_only_while_one_is_running`). Searched the status-line context, the command runner, and the turn-start stamp (`v52-f05`).

### D-212 — A fast model name in the footer is not wrapped twice

`ModelState::footer_label` prints the served name, or the current catalog name, and appends ` ({effort})` only when a reasoning effort is set. That token is the snake_case effort (`low`, `high`), not a second Fast tag. `render_info_line` paints that string as given. The welcome screen, the dashboard dispatch badge, and minimal mode use the same `{name} ({effort})` shape. `modes_to_model_state` copies the mode title, and `to_acp_model_info` copies the catalog name. Nothing rewrites a trailing `Fast` into `(Fast)`, so `Grok 4 Fast` stays `Grok 4 Fast (low)` and a name that is already `Grok 4 (Fast)` is not turned into `((Fast))` (`fast_model_footer_does_not_wrap_fast_in_parentheses`). Searched `footer_label`, `render_info_line`, the dashboard badge, the welcome model line, minimal `render_prompt_info`, `session::model_display_name`, and the served-model notification (`v51-x114`).

### D-211 — An approval answer after the turn ends does not approve that turn

`finish_turn_view` drains cards that belonged to the ended turn and answers each with `Cancelled` (`drain_ended_turn_permissions`). A later Allow or follow-up has no parent card left to select, so it cannot replace that cancel (`approval_answer_after_the_turn_ends_does_not_select_the_ended_turn`). A card whose session is a background subagent that is still running stays, and the later answer goes to that card. The permission actor also abandons a prompt when the turn drops the waiter (`respond_to.closed`, `requester_gone_timeout_prompt_preserves_consecutive_denials`). An in-turn plan review is cancelled when the turn ends (`dismiss_in_turn_plan_review`); a post-turn approve starts `ExecutePlan` and does not answer the ended turn's ext method. Searched permission dispatch, `finish_turn_view`, the permission actor's closed-waiter path, and plan-review unmount (`v51-x94`).

### D-210 — A file under commands/ keeps its own slash name

`parse_skill_files` names a markdown file that is not `SKILL.md` from its file stem. `commands/deploy.md` is `deploy` and `commands/rollback.md` is `rollback`, with or without frontmatter (`command_file_name_derivation_with_and_without_frontmatter`). `available_commands` advertises that name, and the completion row is `/{name}`. Searched command discovery, the slash catalog, and the pager registry (`v51-x39`).

### D-209 — A skill in the start folder is local

`scope_for_config_dir` marks a config directory whose parent is the working directory as `SkillScope::Local` before a git-root directory becomes `Repo`. `list_skills_with_plugins` uses that scope. A skill in the directory grok was started in, inside a git repo, is local, and a skill at the repo root stays repo (`skill_in_the_start_folder_is_local_inside_a_repo`). Slash metadata and the skills list carry that scope as `local`, and the extensions row draws it as `(local)`. Searched skill discovery, `skill_source_str`, and the available-commands scope field (`v51-x33`).

### D-208 — A model-call retry names the attempt

`RetryState::Retrying` sets the turn activity to `TurnActivity::Retrying` (`apply_retry_state`, `set_retry_activity`). The tracker reports that activity ahead of a blank wait (`activity`). The status row then uses `format_retry_activity_label` with the status style, so it reads `Retrying (attempt N)...` or a headline plus that clause (`retry_activity_label_uses_request_failure_headline`). The title uses the compact `Retrying (N/M)` form (`activity_label_retrying`). `Waiting…` is only the label when the turn has no activity. Searched the retry notification, the turn-status row, and the title activity writer (`v51-x09`).

### D-207 — A background wake applies a requested plan or mode change

A wake turn is synthetic, so its placeholder `Agent` declaration does not leave plan mode (`resolve_turn_prompt_mode`, `a_synthetic_turn_inherits_plan_mode_instead_of_ending_it`). A plan or mode change the turn actually requests still applies: `PlanModeEntered` and `PlanModeExited` update the tracker and publish `CurrentModeUpdate` (`plan_mode_entered_emits_current_mode_update_plan`, `plan_mode_exited_does_not_arm_exit_reminder_by_default`). A switch off that waited for the turn finishes in turn completion (`complete_deferred_exit`). The pager applies a `Plan` update before the prompt-id gate, so a wake’s plan list is not dropped. Searched wake prompt construction, `resolve_turn_prompt_mode`, the plan-mode tool notifications, and the pager session-update gate (`v51-x08`).

### D-206 — Interactive sessions name the user guide directory

The base prompt renders `<user_guide>` only when `is_non_interactive` is false. That block tells the agent the guides are `.md` files in `~/.grok/docs/user-guide/` and to read the matching file when the user asks how to use the TUI (`interactive_renders_shell_prefix_tip_and_user_guide`). A headless session omits the block (`non_interactive_suppresses_shell_prefix_tip_and_user_guide`). Searched `templates/prompt.md` and `render_base` (`v51-f20`).

### D-205 — A request form does not fill passwords or card numbers

There is no page-fill path for a password or a card number. `xai-grok-browser-tools` is absent, `xai-grok-tools` has no `browser` feature, `browser_tab_chrome_e2e.rs` is only a comment, and `shutdown_browser_service` is empty. The MCP elicitation form collects ordinary fields and returns them to the server. An accepted form is not copied into the tool-result note the model sees (`accepted_elicitation_leaves_the_call_result_alone`). The MCP form schema has no password or card field, and that spec tells servers to use URL mode for those secrets. Adding a fill protocol would invent the browser service (`v51-f07`).

### D-204 — Slash completion follows skills added or changed in the session

A skills-directory watcher injects `reload_skills` when a `SKILL.md` is added or rewritten (`SkillsFileWatcher`, `spawn_skills_file_watcher`). `reload_skills_from_disk` replaces the baseline and always sends `AvailableCommandsUpdate` (`send_available_commands_update`), including when the only change is the skill text. The pager stores that catalog and bumps `available_commands_generation` (`replace_available_commands`). The open prompt copies it with `sync_acp_commands`, which replaces the skill rows and refreshes the dropdown (`set_acp_state`, `refresh_slash`). An open menu gains a command that was not there (`sync_acp_commands_updates_registry_and_refreshes`). A qualified skill is a completion row beside the builtin (`shell_prequalified_skill_appears_beside_builtin`). Searched the skills watcher, `reload_skills_from_disk`, `available_commands`, and the prompt slash sync (`v51-f06`).

### D-203 — An admin pin turns title refresh off

`resolve_title_refresh` ranks `requirements.title_refresh` above `GROK_TITLE_REFRESH`. A requirements file with `[features] title_refresh = false` stays off, and the source is the requirement, while the environment is `1` (`apply_requirements_pins_title_refresh_over_the_environment`). Searched `resolve_title_refresh` and the requirements applier (`v50-x17`).

### D-202 — A session line over 4 MiB stays connected

The ACP session reader accepts one NDJSON line up to 64 MiB. A line of 4 MiB plus one byte is delivered whole (`a_line_past_four_mib_stays_connected`). The leader frame cap is also 64 MiB. Searched the ACP line reader, the leader protocol, and the agent-client-protocol crate for a 4 MiB disconnect (`v50-x07`).

### D-201 — A stalled model call retries before the turn fails

`transient_retry_eligible` treats `IdleTimeout` as a turn-level retry. `handle_sampling_failure` returns `RetryTransient` while the step budget remains, and fails the turn once `MAX_TRANSIENT_TURN_RETRIES` is spent (`idle_timeout_first_failure_requests_resubmit`, `exhausted_budget_falls_through_to_terminal`). The sampler still marks an idle timeout non-retryable internally; the turn resubmits it. Searched `SamplingError::is_retryable`, `classify_error`, and `handle_sampling_failure` (`v50-x05`).

### D-200 — Live preview pins are not in this tree

Searched `preview_supervisor.rs`, the dashboard peek (`views/dashboard/preview.rs`), and the pager for a pin that records an app behind a URL. The supervisor only restarts `/usr/local/bin/xai-grok-preview-proxy` and forwards its CLI flags. There is no pin type, and no field for whether an app was observed. Adding one would invent the proxy's protocol (`v50-f08`).

### D-199 — A targeted cancel stops one response

`ActorState::cancel` removes only the named in-flight request and cancels its token. Another request stays registered and is not cancelled (`cancel_one_request_leaves_the_other`). A session cancel aborts the running turn, which drops that turn's sampler request, and leaves a later queued prompt (`cancel_resolves_front_when_running_task_is_none`). Searched `session/cancel` `_meta` (`promptId` names the rewind target), `SamplerHandle::cancel`, and `ActorState::cancel` (`v50-f04`).

### D-198 — Minimal "Sign-in failed" is the error color

`render_auth` paints the title `Sign-in failed` with `theme.accent_error` and bold. The warning color stays on the trust warning, not this title (`failed_sign_in_wraps_on_a_narrow_row`) (`v74-x32`).

### D-197 — An empty download does not become the installed `grok`

`download_with_progress` still writes the body, including an empty one, to a temp file. `reinstall_paths` keeps that file off the live binary when one already exists. `smoke_test_binary` then runs it. An empty file or a proxy page fails that check, the staged file is deleted, and the install returns an error instead of success (`failed_same_version_reinstall_keeps_the_live_binary`) (`v74-x17`).

### D-196 — A download is run before it replaces `grok` and `agent`

`download_verified_from_base` smoke-tests the downloaded file, then `activate_verified_download` calls `swap_managed_bin_links` for `grok` and `agent`. A failed check, including a file that is not a runnable build, returns before that swap, so the existing links stay. The check is shared with Windows. This host is Linux, so `grok.exe` itself was not executed (`v74-x15`).

### D-195 — A confined process does not start its own update

`sandbox_blocks_auto_update` is true only while this process is inside bwrap, and `auto_update_checks_allowed` stays false then. Startup prints `Grok is sandboxed and will not update itself. Run grok update outside the sandbox.` when an update check would otherwise run (`update_skips_sandbox_unless_already_confined`). The `grok` binary still does not compile for two older errors, so that test was not re-run (`v74-x12`).

### D-194 — `grok update` skips the sandbox unless this process is already confined

`update_under_sandbox` returns `SkipSandbox` for an update command that is not inside bwrap, so `GROK_SANDBOX`, `--sandbox`, and a configured profile do not wrap the installer. The same command inside bwrap returns `RefuseConfined` and exits before the install (`update_skips_sandbox_unless_already_confined`). Background checks stay off only while the process is confined (`sandbox_blocks_auto_update`). The `grok` binary still does not compile for two older errors, so that test was not re-run (`v74-x05`).

### D-193 — A refused prompt waits for the user to send it after login

A 401 still stashes the prompt that was in flight, including one held across auto-compact. `handle_auth_complete` no longer enqueues that prompt or drains the queue. The sign-in block (`ReAuthRequired`) is removed once login succeeds, and an empty composer gets the refused text, chips, and images back. The user sends it. A composer that already has a draft is left as it is, and the refused prompt is not sent (`auth_complete_restores_refused_prompt_for_manual_resend`, `auth_complete_keeps_a_composer_draft_on_manual_resend`). Cancelling login still drops the stash. A credit-limit retry after a tier upgrade still sends. The shell's in-turn 401 resubmit, after a token refresh that did not show the sign-in block, is unchanged (`v48-x06`).

### D-192 — Web search mints an external auth token before the snapshot

The search model's external auth provider is cache-only on a sync read. A cold cache used to turn web search off, so the first turn and a subagent never searched. `resolve_web_search_sampling_config_ready` mints that token, then resolves. Session start uses it. Subagent spawn mints again before its sync snapshot, so a child started while the cache is still cold gets the same token (`web_search_auth_provider_mints_for_the_first_turn_and_a_subagent`). A sync read with no mint still refuses to send an empty bearer (`v64-x03`).

### D-191 — Non-xAI chat completions see the inline MCP tool schema

`use_tool`'s file-form schema is a root `oneOf`. Chat Completions hosts outside xAI reject that schema, and a turn that advertises it fails once MCP is connected. `mcp_file_forms_hidden` drops the file forms for every Chat Completions base URL that is not a trusted xAI HTTPS endpoint (`api.x.ai`, `*.x.ai`, and the production cli-chat-proxy). A local OpenAI-compatible server is outside xAI. The Responses API still advertises the file forms. xAI chat hosts still do (`messages_backend_advertises_inline_only_use_tool`) (`v63-x05`).

### D-190 — Auto mode reviews a shell command unless every command is allowlisted

`classify_bash` allows without the classifier only when every parsed command is on the built-in allowlist. The words are the argv bash passes: quotes removed, and an unquoted backslash folded, so `l\s` is `ls` (`auto_mode_skips_review_only_when_every_command_is_allowlisted`). Permission rules use those same words (`permission_rules_read_the_words_bash_passes`). A drive-letter path such as `C:\Windows` keeps its backslashes. A command that is not fully allowlisted still goes to the classifier. The classifier may approve it, and a block or a missed review asks the user (v74-f05). Allow rules are not a closed allowlist (`v64-f02`).

### D-189 — A self-matching pkill or pgrep is refused before the shell starts

`BashTool::run` calls `self_matching_pkill_pattern` before it starts the command. A `pkill -f` or `pgrep -f` whose pattern appears again later in that command is rejected. `pgrep -f` is rejected when the rest of the command also kills. A `pgrep -f` with no later kill still runs (`pkill_then_run_self`, `pgrep_pipe_xargs_then_run_self`, `pgrep_without_kill_allowed`) (`v49-x04`).

### D-188 — Allow once covers the command on the card

`Allow once` allows the shell command the card is asking about. `record_prompt_outcome` writes a session allow for `AllowAlways`, `AllowAlwaysBashCommand`, and `AllowAlwaysBashGlob`. `AllowOnce` writes nothing, so a later shell command is asked again (`v49-x03`).

### D-187 — Cancelling one tool call stops only that call's command

Dropping a shell tool call while its command is still in the foreground signals that command's process group (`KillThisCallOnDrop` calls `kill_by_tool_call_id`). The match is the call's `tool_call_id`. Every other command on the terminal keeps running. A command that has already moved to the background stays up for `kill_task`. Turn and session teardown still stop every foreground command through `kill_foreground_commands` (`killing_one_tool_call_leaves_the_parallel_command_running`, `cancelling_one_bash_call_leaves_the_parallel_command_running`) (`v48-x05`).

### D-186 — Inter-agent messages are left-aligned under the bullet

A delivered `send_subagent_message` from a subagent is copied into the main session transcript as one left-aligned row under the tool bullet. The row names the sender and the recipient (`Subagent “scan src/” → Subagent “index docs/”`). It is not centered. The sender's own tool row stays `Message sent to …`, so the delivery verb remains. Consecutive deliveries with the same sender and recipient fold into that row and show a count (`· N`). A different pair is its own row: one left-aligned line cannot name two pairs. Those rows do not collapse into `Sent N messages`. A rejected or still-sending call stays off the main transcript until it is accepted (`delivered_subagent_message_is_a_left_aligned_row`) (`v74-f01`).

### D-185 — Gruvbox dark hard is a selectable theme

`/theme gruvbox-dark-hard` (alias `gruvbox`) selects Gruvbox dark at hard contrast. The canvas is the published `#1d2021`. The theme does not require truecolor, so a 256-color terminal keeps it. Syntax highlighting uses the existing dark theme file. Settings lists the same name (`theme_command_selects_gruvbox_dark_hard`) (`v73-f05`).

### D-184 — A `/btw` drag scrolls the answer at the panel edge

Dragging a selection in a `/btw` answer scrolls that answer while the pointer stays on the panel's edge or past it. The same edge zone the transcript uses applies to the panel. The interior of the panel does not scroll. The transcript stays where it is. After the answer moves, the selection follows the new lines (`btw_drag_on_the_panel_edge_scrolls_the_answer`) (`v73-f03`).

### D-183 — A finished reply names a subagent by its label

A finished agent reply shows the subagent's label where it wrote that subagent's id. The label is `subagent_display_label`, and it stays a link that opens the subagent. A reply that is still streaming keeps the raw id. Code, inline code, and a token glued to the id stay unchanged (`finished_reply_shows_the_subagent_label_instead_of_its_id`) (`v72-f04`).

### D-182 — Transcript ids open the subagent or the task

A subagent id or a background task id painted in the transcript is a link when this session knows that id. The id is at least 8 characters and is not glued to a longer token. Modifier click, or Enter on the highlighted link, opens that subagent's view or the task's output. A shorter id stays plain text. The link is not an OSC 8 URL (`mentioned_ids_in_the_transcript_open_their_view`, `wrapped_id_mention_links_the_known_id_across_rows`) (`v72-f02`).

### D-181 — Answered questions are separated unless compact mode is on

An expanded or truncated AskUserQuestion result puts a blank row between each answered question and the next. The answer stays on the line under its question. Compact mode leaves those pairs adjacent. The collapsed row stays the header only (`answered_questions_have_a_blank_line_between_them_unless_compact`) (`v70-f01`).

### D-180 — Terminal theme prompts sit on a reported-color band

The terminal theme draws a band behind each user prompt. The color is a short step from the background the terminal reported toward its foreground. OSC 11 supplies that background. `COLORFGBG` supplies the ANSI colors when the probe did not. A missing report uses a black or white canvas from the known polarity. The prompt text stays bold. Minimal mode leaves the row unfilled (`terminal_theme_prompt_sits_on_the_reported_color_band`, `subtle_band_stays_closer_to_the_reported_background`) (`v68-f03`).

### D-179 — The settings theme picker restores unless Enter confirms

Closing the theme picker in Settings without Enter puts the previous theme back. A click outside the window, and the close button, send the same preview revert Esc already sends. Enter still saves the highlighted theme (`settings_theme_picker_click_outside_restores_the_previous_theme`) (`v67-x02`).

### D-178 — Headless exits once the turn has read a finished task or subagent

`grok -p` stops waiting on a background task or subagent when the same turn reads a finished result. A `get_task_output` result with status completed, failed, cancelled, or timed out releases that id. A subagent completion and an await that names the task do the same. A still-running read keeps the wait. A later backgrounded notice for that task does not start it again. A new subagent attempt still does (`reading_finished_output_in_the_turn_releases_the_headless_wait`) (`v67-x01`).

### D-177 — Shift+Y in the markdown viewer copies the code block under the cursor

The fullscreen markdown viewer, for a thinking block or an agent reply, copies the fence body when Shift+Y is on one of that fence's lines. The copy is the code. A line outside a fence copies nothing. Lowercase y still copies the selected line. A terminal that sends `Y` or `y` with Shift matches the same key (`shift_y_in_the_markdown_viewer_copies_the_code_block_under_the_cursor`) (`v60-f02`).

### D-176 — Copy rows follow minimal and fullscreen through the scrollback cache

Painted scrollback lines are cached by width, raw mode, theme, selection, and working directory. Minimal mode omits the blank diagram button row, and the table and code copy rows shift with it. The cache stores whether inline overlays are forced off and misses when that flag changes. The truncated-height cache uses the same flag. Table and code labels stay in both modes. The diagram row is reserved when inline overlays are allowed (`copy_rows_follow_the_screen_mode_through_the_output_cache`) (`v59-x06`).

### D-175 — Finished replies get a labeled copy button under each code block

A finished agent reply draws `[Copy]` under each fenced code block. The label is the fence language, or the file name of a `start:end:path` citation. A fence with no info is just `[Copy]`. The button copies the fence body and is not part of the message copy. A reply that is still streaming does not draw it. A mermaid fence keeps the diagram buttons instead. Raw mode shows the fence (`finished_reply_puts_a_labeled_copy_button_under_each_code_block`, `code_copy_label_uses_the_language_or_the_file_name`) (`v59-f03`).

### D-174 — A wrapped shell command copies as one line

A shell command that wraps because the row is narrow copies back as the original line. The spaces the wrap skipped are put back. A command that really contains a newline still copies with that newline, in the tool row and in a background task's command (`wrapped_shell_command_copies_as_one_line_and_keeps_a_real_newline`, `preamble_long_command_stays_one_line_for_copy`) (`v53-f01`).

### D-173 — A wrapped address does not include the wrap decoration

A URL that wraps in a user prompt or a quote is one link to the whole address. The spaces that indent a prompt continuation, and the `│` bar repeated on a quote continuation, are not part of that address. A real line break still starts a new link (`wrapped_url_in_prompt_and_quote_links_the_whole_address`, `scan_wrapped_url_skips_continuation_indent`) (`v52-x14`).

### D-172 — Background subagent approval cards outlive the parent turn

Ending the parent turn cancels approval cards for that turn: the parent session, a foreground subagent, and a background subagent that has already finished. A card whose session is a background subagent that is still running stays on screen, and its request is not cancelled. Continue to run uses that same split. Stopping the subagents still cancels those cards (`background_subagent_approval_stays_when_the_parent_turn_ends`, `continue_to_run_keeps_a_background_subagent_approval`, `stop_running_cancels_a_background_subagent_approval`) (`v52-x05`).

### D-171 — Scroll time does not run backwards under load

A scroll sample can be handled after a later tick or wheel event has already moved the scroll clock. The state machine lifts that sample to the latest instant it has used. Gap, redraw, and acceleration intervals saturate at zero instead of wrapping backwards. The scroll log's `ts_ms` stays in order (`late_scroll_sample_keeps_log_and_accel_time_moving_forward`) (`v51-x104`).

### D-170 — Density and the legacy fold flags share one tier

`tool_call_density`, `group_tool_verbs`, and `collapsed_edit_blocks` are one family. A legacy flag counts only from a tier at least as high as the tier that set the density. A lower tier's `group_tool_verbs = false` does not turn folding off against a higher density, and a lower tier's `collapsed_edit_blocks` does not force edit collapse against it. On the winning tier, those flags still apply. Nothing set stays `compact-all-grouped`, with grouping on and edit collapse off. Requirement beats env, then user, managed, and remote (`higher_density_ignores_a_lower_legacy_flag`, `higher_legacy_flag_still_changes_a_lower_density`, `user_density_beats_managed_legacy_flags`) (`v51-x93`).

### D-169 — Background subagents keep the parent's permission actor

A child is given the parent's `PermissionHandle` and does not open a second manager. Always-approve is that actor's yolo flag, which allows before a prompt. A saved bash allow is a rule on the same actor. Ending the parent turn clears the prompt id and `is_turn_active`. It does not reset the actor. A child `cp` still allows under yolo and under `Bash(cp:*)` (`subagent_inherited_handle_keeps_yolo_and_saved_allow`). A card that is still waiting for an answer is `v52-x05` (`v51-x81`).

### D-168 — Quoted `/cd` paths unescape before `~`

`/cd` and the location picker resolve a folder after removing a matching outer quote pair. On Unix, `\X` in a double-quoted or unquoted path is `X`, so `\ ` is a space. Inside single quotes, and on Windows where `\` is a separator, backslashes stay. An unclosed quote is left as typed. `~` and `~/` still expand after that, including `"~/My Documents"`. A leading `\~` stays a literal tilde and is not the home directory. Empty `""` or `''` is no path (`resolve_location_input_accepts_quoted_and_escaped_paths`, `location_path_completion_unquotes_before_listing`, `dashboard_change_location_quoted_path_resolves`) (`v51-x43`).

### D-167 — Headless `--no-subagents` uses the CLI tier

`grok -p` was resolving subagents with no CLI value, so `--no-subagents` never reached the resolver. Headless now passes `Some(false)` for that flag, the same tier the TUI uses. Omitting the flag still leaves env and config in charge (`no_subagents_disables_headless_even_when_config_enables_them`) (`v51-x35`).

### D-166 — `--disallowed-tools` accepts model-facing names

The shell tool's id is `run_terminal_cmd` and the model sees `run_terminal_command`. The subagent tool's id is `task` and the model sees `spawn_subagent`. A denylist entry matches either the id or that rename, on the main agent and on the session clamp (`disallowed_tools_accepts_the_names_shown_to_the_model`, `denylist_accepts_the_names_shown_to_the_model`) (`v51-x28`).

### D-165 — Mode-switch rows already name the mode

`enter_plan_mode` is titled `Plan: Enter` and `exit_plan_mode` is titled `Plan: Exit` when the tool call is updated (`tool_calls.rs`). The transcript row names plan. There is no separate switch-mode tool whose title omits the destination (`v51-x03`).

### D-164 — File-access notice is once per new session

An editor that offers both file read and file write gets one transcript line when the session is created: "The agent reads and writes files on disk." Read-only or write-only offers nothing. Resume and load do not send it again (`file_access_notice_is_one_session_message_when_the_editor_offers_both`) (`v51-f18`).

### D-163 — Tool call density

`/density` and the Appearance setting `[ui].tool_call_density` choose how much of each tool call the transcript shows. The values are `detailed`, `compact-shells`, `compact-ungrouped`, `compact-grouped`, and `compact-all-grouped`. An absent value and an unknown string mean `compact-all-grouped`. `GROK_TOOL_CALL_DENSITY` overrides the file when it names one of those modes.

`detailed` leaves shells and edits open, opens an agent shell when it finishes, and folds nothing. `compact-shells` keeps shell rows on their title, leaves edits open, and folds nothing. `compact-ungrouped` starts shells and edits compact and folds nothing. `compact-grouped` folds reads, searches, and lists, and leaves shells and edits separate. `compact-all-grouped` folds every tool call, including shells and edits, and starts edits as a one-line diffstat.

`group_tool_verbs = false` still turns every fold off. `collapsed_edit_blocks = true` still forces edit collapse. The three compact-edit modes collapse edits even when that flag is off. User `!` bash still finishes expanded. Subagent lifecycle rows still fold whenever `group_tool_verbs` is on. Combining the legacy keys with density across config tiers stays `v51-x93` (`compact_all_grouped_folds_shell_and_edit_into_the_read_run`, `default_density_collapses_a_fresh_edit_when_the_legacy_flag_is_off`, `detailed_density_expands_agent_shells_on_finish`, `density_picker_enter_on_grouped_dispatches_that_mode`) (`v51-f04`).

### D-162 — Continue to run leaves a background subagent's command running

Continue to run cancels the parent turn and does not cancel subagents. Those subagents share the parent's terminal. The foreground kill for that cancel is limited to this session's owner, the same kill a subagent teardown already uses (`owner_scoped_foreground_kill_leaves_another_sessions_command`). Stop still kills every foreground command. A send-now that cannot move a command to the background still kills every foreground command. Background tasks were already left running, because that cancel does not set `kill_background_tasks` (`v50-x24`).

### D-161 — Dock subagent rows use a middle dot, not an em dash

The tasks pane, the fullscreen subagent title, and the turn-status line already separate activity with ` · `. The dock row was the one still writing ` — ` in front of a subagent's activity, and in front of its finished status (`all_sections_render_with_counts_and_collapse_state`). That separator is now the same middle dot. Text the user or the model wrote is left as it is (`v50-x04`).

### D-160 — Table copy buttons export TSV, CSV, and Markdown

A finished agent message draws `[TSV]  [CSV]  [Markdown]` on a non-selectable row under each rendered table. The labels are in the block text. Clicks use hit rects, the same way Mermaid buttons do, and are not painted a second time. Raw mode shows the source table and no buttons. `/btw` does not get the row, because its output prepends a header. The line viewer shows the labels and does not register clicks. Drag-select still copies TSV. Message copy does not include the button labels.

TSV joins cells with tabs and turns a tab or a newline inside a cell into a space. CSV quotes a field that contains a comma, a quote, or a newline, and doubles a quote inside it. Markdown uses the first cell row as the header, then a `---` separator, escapes a pipe, and turns a newline into a space. A tab stays. The cells are the renderer's original cell text, header then body (`table_copy_buttons_export_tsv_csv_and_markdown`, `agent_message_shows_table_copy_buttons_under_the_table`). Copy rows that must survive minimal and fullscreen stay `v59-x06` (`v50-f10`).

### D-159 — Timestamps are off, minimal, or on

Old `show_timestamps = false` is off and `true` is on. An absent value stays on. Minimal shows the short clock and does not expand it. On keeps that short clock and shows the date when the pointer is on the clock (`minimal_keeps_the_short_clock_and_on_expands_it_on_hover`, `timestamps_command_cycles_and_accepts_a_mode`, `timestamps_picker_enter_on_minimal_dispatches_that_mode`). `/timestamps` with no argument cycles off, minimal, on. Settings opens that same list. Off and on still save as the old bool. Minimal saves as the word `minimal` (`v50-f06`).

### D-158 — Compact mode collapses recaps and keeps inner spacing on a tall terminal

Compact mode collapses recaps. A new recap starts collapsed while compact is on, and turning compact on collapses recaps that are still open. A fold the user already changed stays. A pinned fold stays when manual folds are kept (`compact_mode_collapses_recaps_and_keeps_inner_spacing_on_a_tall_terminal`). Turning compact off opens recaps that are still on that collapsed default.

Inner spacing stays on a tall terminal. That is the blank lines inside a user prompt and the gap row above the prompt. Those drop only when the terminal is at or below 20 rows. Outer padding still goes to zero in compact mode. The blank line between answered questions stays `v70-f01` (`v50-f01`).

### D-157 — @ mentions take :N and a leading ! for hidden files

`:N` attaches that one line. `:N-M` stays an inclusive range. A leading `!` (`@!.env`) is the hidden-file marker and is not part of the path (`at_mention_colon_n_and_bang_hidden_file`). The `@` picker already restarts its walk to include hidden and gitignored files when the query starts with `!` (`hidden_mode`). Listing other outside-workspace roots stays `v74-f09` (`v78-f03`).

### D-156 — Typed @~/ paths resolve to the home folder

Editing a picked `@` chip in place is already the Backspace and arrow behavior from `v74-f10` (`backspace_at_file_ref_end_reopens_the_picker`, `arrows_enter_a_picked_file_path`). A typed `@~/...` or `@~` mention resolves under the home directory when the prompt attaches the file and when the line viewer opens that chip (`typed_at_tilde_slash_resolves_to_the_home_folder`). `@~other` stays relative to the working directory. Listing `/`, `~/`, and `../` from the picker, and the `[ui] at_picker_outside_workspace` switch, stay `v74-f09` (`v78-f01`).

### D-155 — Ctrl+L redraws on screens that used to swallow it

An unclaimed Ctrl+L repaints every cell without clearing first. That covers the welcome screen, the login screen, the goal panel, the workflow list, the image and video viewers, the line viewer, the block viewer, and a doc viewer (`ctrl_l_redraws_on_the_welcome_screen`, `ctrl_l_redraws_goal_detail_without_closing_it`, `ctrl_l_redraws_the_workflow_list_without_closing_it`, `ctrl_l_redraws_the_block_viewer_without_closing_it`, `ctrl_l_redraws_the_video_viewer_without_seeking`). Video `h` and `l` seek only with no modifier held, so Ctrl+L does not move the playhead. Fold `h`/`l`, picker tab `h`/`l`, and welcome gate letters are bare keys. A scrollback selection still quotes. Dashboard Ctrl+L stays the location picker. VS Code prompt Ctrl+L stays send-now. A question card still uses Ctrl+L to change questions. An extensions confirmation still dismisses on any key other than `y`. An edit's `y` copies a unified diff, so the hint says `copy patch`; `Y` still says `copy path` and copies the path (`edit_copy_hint_names_the_patch_that_copy_text_returns`, `edit_copy_hint_names_the_patch_on_the_scrollback_footer`) (`v77-x03`).

### D-154 — kitty_keyboard query asks an unidentified terminal

`[ui] kitty_keyboard = "query"` drops only the unidentified-terminal skip and runs the Kitty keyboard probe. A yes pushes the flags, so Shift+Enter arrives as a modified Enter and the existing newline insert handles it. Unset, or any other word, still skips that terminal and does not probe. VTE, screen, old tmux, Zed, and Windows Terminal still skip (`query_mode_lets_an_unidentified_terminal_negotiate_shift_enter`, `kitty_keyboard_query_is_read_from_ui_config`). This is the unidentified-terminal case left by D-146 (`v77-f01`).

### D-153 — Unclaimed Ctrl+L redraws in place

When nothing else claims Ctrl+L, the agent screen repaints every cell without clearing first. A screen clear would flash blank before the frame (`prepare_in_place_redraw_repaints_without_a_screen_clear`, `ctrl_l_redraws_in_place_when_the_scrollback_has_nothing_to_quote`). A scrollback selection still quotes (`ctrl_l_with_a_selected_message_quotes_instead_of_redrawing`). VS Code prompt Ctrl+L stays send-now. Dashboard Ctrl+L stays the location picker. Screens that do not go through the agent key handler are left for `v77-x03` (`v76-f01`).

### D-152 — Scrollback Ctrl+L quotes; Extensions stay on /plugins

Ctrl+L in the scrollback quotes into the prompt. A text highlight is quoted when one is showing. Otherwise the selected message is quoted. The quote uses the same blockquote insert as the block viewer (`ctrl_l_in_the_scrollback_quotes_the_selected_message`, `ctrl_l_in_the_scrollback_quotes_highlighted_text`). Extensions no longer use Ctrl+L. `/plugins` and `/hooks` open that modal. The key is left alone when the scrollback has nothing to quote, so a later redraw (`v76-f01`, `v77-x03`) can take that case. VS Code-family prompt Ctrl+L stays send-now. Dashboard Ctrl+L stays the location picker. Copy markdown stays Ctrl+Shift+Y / F6 (D-015) (`v75-f09`).

### D-151 — Send-now footer says Enter Enter when Ctrl+Enter is plain Enter

Where Ctrl+Enter arrives as a plain Enter, the send-now footer shows `Enter Enter`. That covers old tmux and tmux with `extended-keys` off. A terminal that delivers Ctrl+Enter keeps that chord. Apple Terminal stays on Ctrl+O, and VS Code-family terminals stay on Ctrl+L (`ctrl_enter_arrives_as_plain_enter_for_tmux_defaults`, `send_now_footer_shows_enter_enter_when_ctrl_enter_arrives_as_plain_enter`) (`v75-f03`).

### D-150 — Cmd+Up and Ctrl+Home cover the whole prompt

Cmd+Up and Ctrl+Home move the cursor to the start of the whole prompt. Cmd+Down and Ctrl+End move it to the end. Holding Shift selects from the cursor to that end. Home and End without Ctrl stay on the current line (`cmd_up_and_ctrl_home_move_through_the_whole_buffer`, `cmd_up_and_ctrl_home_move_through_the_whole_prompt`) (`v75-f02`).

### D-149 — Dialog labels that do not fit end in an ellipsis

A dialog tab or footer shortcut wider than its row ends in `…`. A label that fits is left whole. A settings row whose own label does not fit already ends in `…` (`dialog_tab_and_shortcut_that_do_not_fit_end_in_ellipsis`, `pathologically_narrow_truncates_label_with_ellipsis`) (`v74-x27`).

### D-148 — Ctrl+Y on a question card yanks, it does not dismiss

Ctrl+Y on a question card no longer closes it without an answer. While an answer is being typed, Ctrl+Y pastes the text Ctrl+K cut. On the option list, Ctrl+Y does nothing. (`ctrl_y_on_a_question_card_yanks_a_cut_answer`) (`v74-x02`).

### D-147 — Shell cards name an Auto-review block

A shell approval card says when Auto-review blocked the command (`auto_classifier_deny`, `auto_denial_limit`) or could not review it (`auto_classifier_timeout`, `auto_classifier_unavailable`). Ctrl+F shows the reviewer's explanation when one was recorded, and does not also expand the command. Other prompts, including an ordinary ask, stay quiet. A long command still expands with Ctrl+F when there is no explanation (`auto_review_notice_maps_block_and_unavailable_reasons`, `shell_card_says_when_auto_review_blocked_and_ctrl_f_shows_the_explanation`, `shell_card_says_when_auto_review_could_not_review`) (`v74-f05`).

### D-146 — Shift+Enter is a newline in xterm.js terminals

VS Code, Cursor, Windsurf, and Grok Desktop negotiate the Kitty keyboard protocol, so Shift+Enter arrives as Enter with Shift and the prompt inserts a newline. Zed's terminal is not xterm.js and still skips the protocol. VS Code still swallows Ctrl+. for its own palette. Unidentified terminals stay on `v77-f01` (`kitty_protocol_on_for_xtermjs_shift_enter`, `shift_enter_inserts_newline`) (`v74-f02`).

### D-145 — Windows symbol and AZERTY digit chords ignore an extra Shift

A Ctrl, Alt, or Super chord on a non-letter still matches when the event also has Shift. Windows reports that bit for a symbol that needs Shift, and AZERTY reports it for a digit. A bare slash stays different from Shift+slash, a letter chord still requires its own Shift, and Shift+1 still does not pick a permission or cancel option (D-127). The matcher is shared. This run did not execute it on Windows (`windows_shift_symbol_and_azerty_digit_match_the_shortcut`) (`v73-x05`).

### D-144 — Minimal mode leads its info row with the vim mode

When `[keys] vim` is `all`, the minimal prompt info row starts with `INSERT` or `NORMAL`. `NORMAL` is bold. `INSERT` is not. `off` and `nav` leave that row unchanged (`prompt_info_starts_with_the_vim_mode_and_bolds_normal`) (`v71-f11`).

### D-143 — Prompt vim cursor is a block or a bar

With `[keys] vim = "all"`, Normal uses a block cursor and Insert a bar. `[ui].cursor_blink = false` makes both steady. `true`, and an unset value while vim editing is on, makes both blink. Unset while vim editing is off still leaves the terminal cursor alone. The shape is sent only when it changes. The minimal-mode info row stays `v71-f11` (`vim_prompt_cursor_is_a_block_in_normal_and_a_bar_in_insert`, `vim_prompt_cursor_style_is_sent_once`) (`v71-f10`).

### D-142 — Prompt vim editing is `[keys] vim = "all"`

`[keys] vim = "all"` puts the prompt in Insert, and Esc enters Normal without clearing the draft. Normal has counts, `h` `l` `j` `k` `w` `b` `e` `0` `$`, `x`, `d` (`dw`, `dd`), and `u`. The prompt info line shows `INSERT` or `NORMAL`. `nav` still only changes navigation. `load_vim_mode` stays true for both `nav` and `all`, so Tab still leaves a suggestion. Ctrl+R still opens the session picker. The cursor shape and the minimal-mode row stay `v71-f10` and `v71-f11` (`all_mode_switches_and_shows_the_mode_on_the_info_line`, `normal_mode_count_motion_operator_and_undo`, `nav_does_not_enter_prompt_vim`) (`v71-f05`).

### D-141 — One Ctrl+C quits only when nothing would be lost

`[ui].single_ctrl_c_quit` defaults off, so Ctrl+C still asks for a second press. When it is on, one Ctrl+C quits an idle session whose composer, queue, cards, and subagents are empty. A draft is still cleared first, and a running turn is still cancelled. The switch is under Editor in `/settings` (`single_ctrl_c_quits_when_nothing_would_be_lost`, `single_ctrl_c_still_confirms_when_a_draft_would_be_lost`, `single_ctrl_c_still_confirms_while_a_turn_is_running`) (`v71-f01`).

### D-140 — Vim navigation is `[keys] vim`

`[keys] vim` is `off`, `nav`, or `all`. A parsed value wins over `[ui] vim_mode`. When `[keys] vim` is absent, `vim_mode = true` still means `nav`. `/vim-mode` toggles, and `/vim-mode off` or `nav` sets it. A bool save writes `nav` or `off` plus the legacy bool so the two do not drift. `all` navigates like `nav`; prompt editing stays `v71-f05`, and `/vim-mode all` does not rewrite a file (`keys_vim_wins_over_the_legacy_bool`, `legacy_bool_is_nav_when_keys_vim_is_absent`, `write_vim_mode_stores_keys_vim_and_the_legacy_bool`, `vim_mode_toggles_or_sets_off_and_nav`) (`v68-f02`).

### D-139 — Prompt suggestions follow vim navigation

With `[ui].vim_mode` on, Tab moves from a visible suggestion to the scrollback. Right and Ctrl+Right accept it, and Esc on an empty prompt still dismisses it. Vim off keeps Tab as accept. The switch is `load_vim_mode`. `[keys] vim` is not in this tree yet (`v68-f02`); `nav` and `all` must keep this path on (`vim_mode_tab_focuses_scrollback_instead_of_accepting`, `vim_mode_right_and_ctrl_right_accept_the_suggestion`) (`v67-f02`).

### D-138 — Rex OSC 7501 reports each session and each running subagent

The focused session is the root record. Every other open session and every running subagent is its own record. `[ui.notifications.program_status] children = false` emits only that root record and clears the others. A turn that ends while the terminal is away is `done`, a failed turn is `error` until that session is focused, and a permission or question card is `blocked`. This is the 1.0.63 shape. The single process-wide status in `v52-f01` stays skipped (`children_report_each_open_session_and_running_subagent`, `children_false_reports_only_the_main_status`) (`v63-f01`).

### D-137 — A post-turn plan review keeps a typed draft in the notes

`open_post_turn_plan_review` restores a non-empty composer into the notes and focuses the prompt, the same way in-turn `handle_exit_plan_mode` does. The next letter inserts. An empty composer stays on the preview, so `a` still approves (`post_turn_review_keeps_a_typed_draft_so_a_does_not_approve`, `post_turn_review_with_an_empty_draft_still_approves_on_a`) (`v63-x01`).

### D-136 — Send-now on a slash command runs or queues the command

Ctrl+Enter while a turn is running submits a `/` line through the normal command path. `/compact` is queued as a command. `/help` opens the command palette. A plain sentence still cancels the turn and sends as a prompt (`send_now_on_a_slash_command_queues_it_as_a_command`, `send_now_on_help_runs_the_command`) (`v54-x14`).

### D-135 — Expanded tool groups stay open, and Ctrl+E folds thinking in one pass

An expanded verb group or "N more" group keeps its members visible when another call joins (`expanded_tool_group_stays_expanded_when_a_new_call_joins`, `expanded_truncation_group_stays_expanded_when_a_new_call_joins`). Ctrl+E rekeys each expanded run once and marks truncated groups from one verb-run scan (`expand_all_thinking_untruncates_dense_run_across_adjacent_verb_fold`, `verb_group_leading_thought_anchors_run_and_expands`) (`v52-f02`).

### D-134 — @ file search does not move or accept while results are scoring

Up, Down, and the mouse leave the highlight where it is until the matcher finishes, and Tab does not commit a row. A settled snapshot still accepts (`scoring_file_search_ignores_highlight_and_accept_keys`, `scoring_does_not_move_the_highlight_or_return_a_hit`) (`v51-x78`).

### D-133 — @-file completion does not accept a match from an earlier query

Changing the `@` query drops the hits on screen, and a snapshot scored for another query is not installed. Typing `b` after `@a` leaves `@ab`; Tab does not insert the file that matched `@a` (`typing_quickly_does_not_accept_the_earlier_file_match`, `typing_a_longer_query_drops_the_earlier_match`, `poll_rejects_hits_scored_for_an_earlier_query`). Esc still leaves @-mode while the new query has no hits yet (`v51-x62`).

### D-132 — A long paste without bracketed-paste markers is already read completely

`drain_and_process` keeps reading a keystroke run that has no `Event::Paste`, and `coalesce_live_keys` turns a multiline run into one paste. A burst longer than 1024 keys is drained whole, and the tail that arrives after that burst is kept (`long_unbracketed_paste_is_read_completely`). The pager reader keeps calling `read()` after crossterm fills its 1024-byte tty buffer (`v51-x29`).

### D-131 — Ctrl+Enter does not answer an open question

Bare Enter still submits the focused question. Ctrl+Enter and Shift+Enter do not (`ctrl_enter_does_not_answer_an_open_question`) (`v51-x19`).

### D-130 — Send-now does not turn on always-approve over a permission card

While a permission card has the keyboard, a key that is the send-now chord does not flip always-approve. On Apple Terminal that chord is Ctrl+O. Where Ctrl+O is only the always-approve shortcut, it still toggles (`send_now_does_not_enable_always_approve_on_a_permission_card`) (`v51-x14`).

### D-129 — A very large prompt is written to a file before it is sent

An oversized user turn, including one made by pasting, is written to `prompts/prompt_{n}.txt`. The model receives a bounded excerpt that names that file, not the full text (`write_offload_and_build_wires_offload_and_fallback`, `maybe_truncate_large_prompt_with_skills`) (`v51-x11`).

### D-128 — Tmux extended-keys keeps Shift+Enter and the Ctrl chords

On tmux 3.3 or newer, Kitty keyboard protocol stays on unless `extended-keys` is exactly `off`. Shift+Enter is not treated as a collapsed Enter, and Ctrl+. stays reliable. Ctrl+/, Ctrl+[, and Ctrl+] use that same protocol (`kitty_allowed_modern_tmux_extended_keys_non_off_values`, `ctrl_dot_reliable_on_iterm2_tmux_extended_keys_on`, `prefer_alt_enter_newline_false_on_local_windows_terminal_modern_tmux`) (`v51-f12`).

### D-127 — Modified digits do not answer permission or cancel cards

A bare `1`–`9` still selects a permission option, and a bare `1`–`4` still selects a cancel-card option. Ctrl, Alt, or Shift on that digit does not, and neither does Ctrl+\. The usage modal's digit keys are unchanged (`modified_digits_and_ctrl_backslash_do_not_select_card_options`) (`v50-x36`).

### D-126 — A hidden dock gives the queue back to the queue pane

Ctrl+G hides the dock but leaves it enabled. The queued prompts then show in the queue pane, and Ctrl+; toggles that pane. An enabled dock that is not hidden still owns the queue: Ctrl+; expands its Queued section, and an empty dock does not open the pane (`queue_pane_works_when_ctrl_g_hides_the_dock`, `toggle_queue_does_not_open_hidden_pane_when_dock_on_but_empty`) (`v50-x06`).

### D-125 — Command palette and model picker use the settings modal width

Ctrl+P and the model picker (`/model` and `/m`) open at the settings modal's width, 70% of the terminal up to 110 columns. Other arg pickers, including the theme picker, stay on the narrower picker width (`command_palette_and_model_picker_match_settings_width`) (`v50-f09`).

### D-124 — Compact mode hides the dock the same way Ctrl+G does

While compact mode is on, a painted dock uses the same sticky `dock_hidden` flag Ctrl+G sets, and an open tasks pane is closed. Ctrl+G shows that surface again, and later frames leave it shown. Turning compact off keeps whatever Ctrl+G last did. Turning it back on hides again. Minimal mode does not hide the dock, because Ctrl+G there opens the external editor (`compact_mode_hides_the_dock_like_ctrl_g`, `compact_mode_hides_the_tasks_pane_like_ctrl_g`, `compact_mode_hides_nothing_in_minimal_when_ctrl_g_is_the_editor`) (`v50-f05`).

### D-123 — `/resume` rows fold like rows inside a session

`/resume` uses the session transcript fold keys. `h` and Left collapse the selected row, `l` and Right expand it, `e` toggles that row, and `E` expands every row when any is collapsed and collapses every row when all are open. `h` and `l` do not start a search (`resume_rows_fold_with_the_session_keys`, `resume_list_folds_like_a_session_row`) (`v77-x05`).

### D-122 — `grok --resume <id>` opens the recorded folder

`materialize_startup_for_cwd` resolves an explicit resume id that is not under the launch directory through `resolve_local_session_any_cwd` and returns that recorded folder as `original_cwd`. Interactive startup loads the session there, and headless open uses the same folder. The launch directory does not refuse the resume (`resume_id_from_another_directory_opens_the_recorded_folder`) (`v75-x04`).

### D-121 — An unrecognized effort or unreadable history still resumes

A stored `reasoning_effort` that is not a known level does not fail `summary.json`. The session loads with that effort unset, so restore keeps the model's default, and the client gets one message: unrecognized effort, using the model's default. A later unknown effort in the same history does not add another sentence. Lines that are not valid UTF-8 are left out of the chat transcript and of `updates.jsonl`. A readable history line that names an unknown effort stays, with that field cleared (`unrecognized_effort_or_unreadable_history_still_loads`, `unrecognized_effort_notice_is_one_session_message`) (`v74-x23`).

### D-120 — A failed resume names the load error, and JSON prints it once

`grok -p --resume` (and continue or fork) reports the session/load error, and uses "Session does not exist" only when that error is empty. With `--output-format json`, a failure before the session opens writes one `{"type":"error","message":...}` object and the process does not print that failure again (`resume_load_failure_reports_the_reason_as_one_json_error`) (`v74-x22`).

### D-119 — A resumed background command finishes in the turn that ran it

Replayed `task_completed` uses the snapshot's start and end, and the completion row is inserted at the end of the turn that contains the started row. A live completion still appends where it arrives (`replayed_completion_stays_in_the_turn_that_ran_it`) (`v74-x04`).

### D-118 — Start in multiline is a saved default for new composers

`[ui] multiline_default` is the `/settings` row Start in multiline. It is off unless set. A new session and each opening of the dashboard start in that mode, so Enter inserts a newline there. The live Multiline toggle still changes only the composer that is open (`multiline_default_starts_session_and_dashboard_where_enter_inserts_newline`, `set_multiline_default_persists_and_rolls_back`) (`v73-f06`).

### D-117 — A folder pick updates the dispatch border before the process directory moves

`Ctrl+L` (Enter or a candidate click) and `/cd <path>` both dispatch `DashboardChangeLocation`. `dispatch_dashboard_change_location` assigns `dashboard.cwd` in the same step as `app.cwd`, then returns `Effect::SetWorkingDir`. The dispatch top border paints `location_parts(&state.cwd)` on the next frame, so the new folder is visible even when `set_current_dir` has not run (`dashboard_change_location_valid_updates_cwd_and_closes_modal`, `dispatch_top_border_shows_branch_and_folder`) (`v72-x04`).

### D-116 — The dashboard location sits on the dispatch box top border

The branch and folder are painted on the dispatch box top border, and that label is the location click target. The header row keeps the state chips and no longer shows the folder (`dispatch_top_border_shows_branch_and_folder`, `render_header_does_not_paint_the_location`) (`v69-f02`).

### D-115 — Directory grouping shows the folder path and agent count

With directory grouping, each folder's agents sit under a header of that folder's path and how many agents are in it. A pinned agent stays in the pinned block and is not counted again in the folder (`directory_grouping_header_shows_folder_path_and_agent_count`) (`v69-f01`).

### D-114 — Update cleanup keeps a binary a live session is executing

Download cleanup removes old versioned binaries but skips one a running process is still executing, including a hard link to that inode. A running session keeps its binary when a newer install is cleaned up (`cleanup_keeps_an_older_binary_marked_in_use`, `executable_is_in_use_detects_this_test_process`, `executable_is_in_use_matches_hardlink`) (`v68-x02`).

### D-113 — `/theme` restores the previous theme unless Enter confirms

Highlighting a theme previews it. Esc, Ctrl+U, Tab then Esc, opening Settings, and opening the dashboard put the previous theme back. Enter keeps the preview (`theme_picker_esc_restores_the_previous_theme`, `theme_picker_ctrl_u_restores_the_previous_theme`, `theme_picker_tab_then_esc_restores_the_previous_theme`, `theme_picker_enter_keeps_the_preview`, `theme_picker_settings_restores_the_previous_theme`, `theme_picker_dashboard_restores_the_previous_theme`) (`v66-x01`).

### D-112 — `/resume` search includes other folders, one-edit titles, and session text

A `/resume` query keeps a matching session from another folder and sorts the current folder first. A word of at least four characters may miss a title word by one edit. Shorter words stay prefixes, so `log` does not match `Blog`. The search index includes shell commands, assistant replies, and tool file paths (`resume_search_tolerates_one_edit`, `resume_search_keeps_a_typo_match_from_another_folder`, `resume_search_indexes_commands_paths_and_replies`) (`v65-f01`).

### D-111 — `/resume` loads the next page at the last row

Reaching the last loaded `/resume` row requests the next `x.ai/session/list` page with the stored `nextCursor`. That page is appended, and the picker shows how many sessions are loaded. An empty continuation ends the list (`resume_older_sessions_load_at_the_last_row`, `resume_older_sessions_fetch_keeps_next_cursor`, `resume_older_sessions_label_is_painted`) (`v64-f03`).

### D-110 — A cold `/resume` keeps the dashboard overlay

A `/resume` that loads a session while a dashboard overlay is open moves that overlay onto the loaded session. Left and Ctrl+\ still back out. A load that did not start on the overlay does not attach (`cold_resume_from_the_dashboard_overlay_stays_attached`) (`v62-x02`).

### D-109 — Dashboard peek transcript drag copies on release

Dragging across the dashboard peek transcript selects that span and copies it when the button is released. A click without a drag does not copy. A drag that starts on the reply row stays with the reply box (`peek_text_select_drag_copies_on_release`, `peek_text_select_click_does_not_copy`) (`v61-x01`).

### D-108 — A unique `/resume` match opens that session

`/resume <id or title>` loads the session when exactly one id or separator-insensitive title matches. Two exact titles, a word prefix, and a bare `/resume` still open the picker (`resume_unique_title_opens_the_session`, `resume_unique_id_opens_the_session`, `resume_ambiguous_or_empty_query_opens_the_picker`) (`v61-f02`).

### D-107 — Esc on the first dashboard question parks on the scrollback

Esc on the first question of a session opened from the dashboard moves focus to the scrollback and leaves the question pending, the same as a standalone session. The next Esc from that scrollback still leaves the overlay (`esc_on_the_first_dashboard_question_focuses_the_scrollback`, `overlay_esc_exits_when_question_nav_unselected`) (`v60-x02`).

### D-106 — Bare dashboard `/loop` shows usage

A `/loop` with no prompt on the dashboard shows the usage text and does not start a session. A `/loop` that includes a prompt still starts one (`dashboard_loop_without_a_prompt_shows_usage`) (`v59-f01`).

### D-105 — Closing a dashboard session removes it from Inactive

Closing a loaded session drops it from the on-disk and leader rosters. A later refresh does not put that session back under Inactive, and other dormant sessions stay listed (`closing_a_dashboard_session_drops_it_from_inactive`) (`v51-x108`).

### D-104 — The dashboard slash menu includes home-session skills

Opening the dashboard from Welcome lists skills the hidden home session already advertised, and a dashboard that is already open picks them up on the next tick. Session-scoped commands stay hidden (`dashboard_slash_menu_shows_home_session_skills_when_opened_early`, `open_dashboard_slash_menu_gains_home_session_skills_on_tick`) (`v51-x97`).

### D-103 — A peek number pick stays on the row it was made on

A 1–9 pick is cleared when the peeked row changes, including ask questions that have no request id to compare. A refresh of the same row keeps the pick (`apply_fields_drops_a_number_pick_when_the_row_changes`, `peek_number_pick_stays_on_the_row_it_was_made_on`) (`v51-x54`).

### D-102 — Saved pins survive a layout write and an identity change

A grouping change keeps pins for sessions that are not open. A workspace row that becomes a live agent, or the reverse, keeps its pin and that pin still saves under the session id (`v1_grouping_toggle_keeps_pins_for_sessions_that_are_not_open`, `workspace_identity_rebind_keeps_a_pin_in_the_saved_list`, `saved_pins_for_unloaded_sessions_survive_a_layout_write`) (`v51-x49`).

### D-101 — An aborted subagent task is cancelled

A blocking subagent that the user aborts returns a cancelled tool error, not a failed call. The tool row that resume replays says cancelled, and a real crash still says failed (`cancelled_subagent_is_a_cancelled_tool_error`, `cancelled_subagent_task_says_cancelled`, `failed_subagent_returns_error`) (`v51-x36`).

### D-100 — The session picker footer lists each shortcut once

The welcome resume footer takes `d:delete` from the picker action key, so that hint is not also written into the base list. A delete confirmation lists `y` only as confirm, and does not add `y:copy` beside it (`session_picker_footer_lists_each_shortcut_once`) (`v51-x24`).

### D-099 — The dashboard cursor and overlay counter use the grouping on screen

A workspace directory view keeps a selected row even when the saved classic grouping would hide that row behind a collapsed state header (`reanchor_keeps_a_row_cursor_under_the_workspace_directory_view`). The `‹ i/n ›` counter and the prev/next cycle both use that same visible order (`overlay_counter_and_cycle_follow_directory_grouping`, `workspace_overlay_counter_follows_the_workspace_directory_view`) (`v51-x22`).

### D-098 — A resumed foreground subagent shows its activity

When a session load finishes, each still-running foreground subagent reads its on-disk transcript and the parent row shows that activity, such as `Running: Read foo`. A background subagent stays unread until it is opened (`v51-x10`, `resumed_foreground_subagent_shows_its_activity`).

### D-097 — `/exit` in dashboard details closes that session

`/exit`, `/quit`, and the bare exit aliases typed in a dashboard details view close that session and return to the dashboard. The same text on the dashboard list, or in a normal agent, still quits Grok (`v51-f17`, `dashboard_details_exit_closes_only_that_session`).

### D-096 — Pinned sessions stay in pin order and reorder order

Pinning appends the row to the dashboard reorder list. Unpinning removes that slot. The pinned block sorts by that list, so activity, state, and session id do not reshuffle it (`v51-f11`, `pinned_rows_keep_the_order_they_were_pinned_in`). On the workspace dashboard a new pin is stored after the current highest `pin_rank`, an existing pin keeps its rank, and pins without a manual order sort by that rank. A manual reorder still wins (`later_pin_keeps_the_earlier_pin_ahead`, `workspace_pin_rank_order_survives_activity_changes`).

### D-095 — Notes directly above a queued prompt stay on screen

Page-flip still selects the prompt. The viewport top is the first system note in the run immediately above it, so a model-switch result (`Switched to …`) and a `Worktree ready` line both stay on screen. A system note with another entry between it and the prompt still scrolls away (`v75-x01`, widens `v73-x08` / D-093, `queued_prompt_page_flip_keeps_the_model_switch_note_on_screen`).

### D-094 — Restore-code records the stash it just created

`--restore-code` puts a unique token in the stash message and reads that commit back from `git stash list`, so a newer stash from another worktree is not reported as this restore's. When `git checkout` exits non-zero but HEAD is already the target, a post-checkout hook failed after the switch: the checkout still counts and the stash stays (`v73-x13`, `stash_sha_from_list_finds_its_own_commit_when_a_later_stash_is_tip`, `checkout_session_commit_keeps_the_stash_when_the_post_checkout_hook_fails`).

### D-093 — A worktree-ready line stays above a queued prompt

Page-flip still selects the prompt. When the system lines directly above it include `Worktree ready:`, the viewport top is that line, so the note and the strategy line under it stay on screen. A system line that is not in that run still scrolls away (`v73-x08`, `queued_prompt_page_flip_keeps_the_worktree_creation_note_on_screen`).

### D-092 — Resume sits above New worktree on the Welcome menu

The signed-in Welcome rows are Import (when present), Resume session (`ctrl+r`), New worktree (`ctrl+w`, omitted when the sandbox cannot create one), Changelog, Quit. Clicks use that same row list (`v69-f04`, `welcome_menu_lists_resume_above_new_worktree`).

### D-091 — A failed tracked copy stops creation

Linked and standalone creates check the copy issues before `git reset`. A `could not copy` line for a tracked file, or a disk-full line on any copy, returns `worktree copy failed` and the partial directory is removed. A lost mode stays a warning. An ignored file that fails for another reason stays a warning (`v68-x01`, `tracked_copy_failure_stops_creation_and_a_lost_mode_does_not`, `disk_full_stops_creation_even_for_an_ignored_file`).

### D-090 — Create and fork list files the copy could not finish

A file that cannot be written is named with `could not copy <path>`. A file whose bytes landed but whose mode could not be kept is named with `mode change lost for <path>`, and the file stays. Create shows that list from `copiedChanges.warnings`. A fork shows the same list from `copyWarnings` on the resume response. Both are appended to the worktree note (`v68-f01`, `copy_parallel_lists_a_file_it_could_not_copy`, `mode_change_lost_quotes_the_chmod_error`, `resume_response_lists_copy_warnings_for_a_fork`).

### D-089 — Worktrees read the main checkout's saved answers

A worktree keeps its own permission file. On load, the main checkout's always-allow grants are added in memory unless `[features] worktree_inherits_main_approvals` is false. A value that is not a boolean fails closed, so those allows are not inherited. Never-allow grants from the main checkout are added either way. A save writes only the worktree's own grants. Another worktree's grants are not copied. The key is a normal feature: default on, `GROK_WORKTREE_INHERITS_MAIN_APPROVALS` outranks the config file, and a requirements pin outranks both (`v67-f01`, `worktree_inherits_main_checkout_always_allow`).

### D-088 — A typed worktree name is not given a numbered suffix

A name the user typed is claimed exactly. If that directory exists, or another live create already claimed it, create stops with `worktree name '<name>' is already taken`. Names grok chose still use `label-2` when they collide (D-063). Deleting the folder by hand drops the stale `.git/worktrees` registration on the next add, so that name can be used again (`v64-x06`, `typed_name_is_refused_while_taken_and_reusable_after_the_folder_is_gone`, `two_prepares_with_the_same_label_choose_different_directories`, `worktree_add_reuses_a_name_after_the_folder_was_deleted`).

### D-087 — Worktree choices stay hidden when the profile cannot create one

The same strict-profile refusal hides New worktree on the Welcome menu, the session-picker worktree hint, and the `/new` and `/fork` questions. Those commands stay in the current directory. An explicit worktree flag still reaches create, which reports the profile (`v64-x05`, `menu_action_hides_new_worktree_when_the_sandbox_refuses`).

### D-086 — A strict sandbox profile refuses worktree creation up front

`strict` can write `sessions/` and not `<grok home>/worktrees`. Create, fork, jj, and a subagent worktree now stop before making a directory and say `worktree creation is unavailable under sandbox profile 'strict'`. An unknown profile returns the sandbox's own not-found error. `workspace` and `read-only` can write the grok home, so they still create (`v64-x04`, `strict_profile_refuses_worktree_creation`).

### D-085 — Tracked ignored files stay, exclude-only files stay out

The worktree copy treated every `.gitignore` match as skippable, so a tracked file such as `secret.env` never arrived. It also copied untracked files whose only ignore rule was `.git/info/exclude` or `core.excludesFile`. The copy now applies those two sources, and a tracked path the walker skipped is copied afterwards. An untracked file that matches only one of those rules is left out (`v64-x01`, `create_keeps_tracked_gitignored_files_and_omits_exclude_only_files`).

### D-084 — Unicode worktree names stay, and a leading dash is refused

A name typed with Ctrl+W such as `café` was stored as `caf` because the directory name kept only ASCII letters. Unicode letters now stay. A name or ref that starts with `-` is refused before a directory is claimed, and `git checkout` / `git worktree add` refuse that ref before git runs. A hyphen later in the name is still allowed (`v64-f01`, `unicode_worktree_name_is_kept_and_a_leading_dash_is_refused`, `worktree_dialog_keeps_unicode_letters`, `worktree_dialog_refuses_a_name_that_starts_with_a_dash`, `checkout_ref_refuses_a_leading_dash`, `worktree_add_refuses_a_leading_dash`).

### D-083 — `-w` and Ctrl+W say that no worktree was created

Outside a git repository, `grok -w` and Ctrl+W already created nothing. The messages did not say so, and Welcome Ctrl+W was silent. They now say `No worktree was created: this directory is not a git repository`. The `-w` banner still adds the git-init guidance. Dashboard confirm uses the same sentence. `/fork` is unchanged (`v63-x03`, `new_worktree_session_rejects_non_git_cwd`, `dashboard_toggle_worktree_outside_git_repo_is_noop_with_toast`, `dashboard_confirm_worktree_without_git_repo_creates_nothing`, `welcome_ctrl_w_outside_git_repo_explains_nothing_was_created`).

### D-082 — List and show name a missing folder or a moved source

`grok worktree list` and `show` now say when the worktree directory is gone, or when the recorded source is no longer a directory. The repair line is `grok worktree rm <id>` for a missing folder, and the same command plus creating the worktree again from the new location when the source moved. A relative source such as `unknown` is not treated as moved (`v63-f02`, `list_and_show_mark_a_missing_folder_and_a_moved_source`).

### D-081 — `rm` suggests `-f` only when `-f` can remove

A git repository, a `.git` directory, and any other folder grok did not create are refused before the unsaved-work check, and those messages do not say `pass -f`. `-f` refuses them too. A dirty directory under `<grok home>/worktrees` still says `pass -f`, and `-f` removes it (`v59-x02`, `rm_suggests_force_only_when_force_can_remove`). Already present after `v52-x11`.

### D-080 — A worktree fork shows and runs in the worktree

The fork copied the source checkout into the prompt and left that path in the history, so a shell command edited the original checkout. A worktree fork now keeps the worktree as the session directory and rewrites copied paths onto it. The reminder names the source checkout and does not split the shown path from the shell path (`v54-x06`, `worktree_fork_runs_in_and_shows_the_worktree_path`).

### D-079 — A subfolder launch records the checkout root

Creating from `repo/crates/pager` stored that subfolder as `source_repo`. `list` and `show` print that field. Registration now stores the checkout root `find_worktree_root` already uses for the copy (`v53-x01`, `create_from_a_subfolder_records_the_repository_root`).

### D-078 — `-f` does not delete a folder grok did not create

`v50-x58` let `-f` remove an unmanaged path. `rm` now refuses that path even with `-f`: a git repository, a `.git` directory (including one under the managed root), and any other directory that is not registered and does not live under `<grok home>/worktrees`. A directory grok created can still be removed (`v52-x11`, `forced_rm_refuses_a_repo_a_git_dir_and_an_unmanaged_folder`).

### D-077 — An open session keeps its worktree

`rm` and `gc` already skipped a live creator and a process whose cwd was inside the worktree. A session can use the worktree while that process cwd is elsewhere. A live entry in `active_sessions.json` whose cwd is inside the worktree now keeps it. A dead pid does not. An unreadable registry refuses `rm` and skips age expiry (`v52-x06`, `open_session_keeps_a_worktree_rm_and_gc_would_delete`).

### D-076 — Empty untracked folders are not unsaved work

A folder that contains only other folders collapses into one untracked directory, so `rm` and `gc` kept the worktree. That directory holds nothing git can store. A file anywhere under it still keeps the worktree, and a read error still refuses the removal (`v51-x98`, `empty_untracked_folders_do_not_keep_the_worktree`).

### D-075 — Rebuild restores the worktree's directory name

A rebuilt registry row had no `metadata.label`, and its id is a path hash, so `show` and `rm` by the directory name missed it. The rebuild now stores that directory name as the label (`v51-x79`, `rebuild_restores_the_directory_name_for_lookup`).

### D-074 — `worktree list` includes an unfinished copy

`list_worktrees` only read the registry. An interrupted create leaves a directory under `<grok home>/worktrees/<repo>/<name>` that was never registered, sometimes before `.git` exists. The list now adds those directories from the on-disk scan and does not repeat a path the registry already has (`v51-x68`, `list_worktrees_shows_an_unfinished_copy`).

### D-073 — Session lists stay inside one git checkout

`/resume` and `grok sessions list` load worktree sessions through `candidate_worktree_cwds_for_same_repo`, which keyed every repo by `commondir().parent()`. Sibling submodules then shared `.git/modules`, and separate-git-dir checkouts shared the folder that holds their git dirs. The main root is now the checkout whose `.git` is that git dir, so each list only includes that checkout's worktrees. A linked worktree of a normal repo still resolves to the main checkout (`v51-x59`, `session_candidates_skip_sibling_submodule_and_separate_gitdir`).

### D-072 — `rm` and `gc` free a name whose folder was deleted by hand

Deleting the directory leaves `.git/worktrees/<name>`. The next `-w NAME` then fails. When the folder is already gone, `remove_worktree` and worktree gc drop that registration before forgetting the registry row (`v51-x56`, `rm_frees_a_name_after_the_folder_was_deleted`, `gc_frees_a_name_after_the_folder_was_deleted`). A directory that is still there keeps its registration.

### D-071 — A symlinked `GROK_HOME` still tracks and resumes the worktree

`$GROK_HOME` stays the env spelling. `current_dir()` is the physical path, so a raw prefix check missed the worktree and the session was opened on the link path. Lookups now compare the canonical directory, and `-w` opens the physical worktree path, which is the path resume reads back (`v51-x55`, `symlinked_grok_home_still_tracks_the_worktree`, `create_response_uses_the_physical_path_when_grok_home_is_a_symlink`).

### D-070 — `-w` opens the worktree root when the launch folder is absent

`parse_create_response` still prefers `<worktree>/<launch subfolder>` when that directory exists. When it does not, the session cwd is the worktree root and the strategy note says the folder is not in the new worktree. That note is the system line `-w` already shows for strategy summaries (`v51-x42`, `create_response_opens_the_root_when_the_launch_folder_is_missing`).

### D-069 — Worktree copy skips named pipes and sockets

The parallel copy used for worktree creation treated every non-directory as a file. Opening a FIFO waits for a writer, so a repo that contains one never finished. Those entries, and Unix sockets, are now skipped (`v51-x34`, `copy_parallel_skips_a_fifo_and_a_socket`). Regular files in the same tree are still copied.

### D-068 — `grok worktree` treats a `.jj` checkout as Jujutsu

Colocated repos were already sent to `jj workspace add` and `jj workspace forget`. A checkout libgit2 cannot open still has a `.jj` directory, and `checkout_is_jj` now accepts that too, which is what `grok worktree create` and resume consult (`v51-f26`, `checkout_is_jj_accepts_a_repo_without_git`). The created workspace is written into the worktree registry so `show` can find it by label (`jj_workspace_is_visible_to_worktree_show`).

### D-067 — Session lists include the same subfolder inside each worktree

`grok sessions list` and `/resume` collect sessions through `build_candidate_list`. A launch from `repo/crates/pager` stores the session under `<worktree>/crates/pager`, and the list previously looked only at the worktree root. Each worktree candidate now also includes that relative folder (`v51-f16`, `build_candidate_list_includes_the_same_subfolder_of_each_worktree`). A directory that is not inside the main repo does not gain a suffix.

### D-066 — Headless JSON names the worktree folder after the session starts

`--output-format json` adds `worktreePath` to the result object when `-w` opened a session. That path is the created worktree root, so a label collision still reports `…/label-2`. The same field is added to a JSON error only after that session exists. Errors before the session starts omit it (`v51-f13`, `json_result_reports_the_opened_worktree_folder`; `v51-f15`, `json_error_includes_the_worktree_folder_after_the_session_starts`).

### D-065 — `rm` by label refuses when live worktrees in different repos share it

`get_by_label` still returns the newest record. `resolve_worktree_by_id_or_path` now refuses a bare label when more than one alive record with that label has a different `source_repo`, including with `-f`, and tells the caller to pass the path (`v50-x62`, `rm_by_label_refuses_when_the_label_is_in_multiple_repos`). The same label inside one repo still removes the newest. A dead record does not count. An exact id still wins over a label of the same text.

### D-064 — `rm` without `-f` leaves a folder grok did not create

`resolve_worktree_by_id_or_path` no longer treats any existing directory as a worktree. Without `-f`, `remove_worktree` deletes a path only when the registry already has it or the directory is under `<grok home>/worktrees`. Anything else returns `refusing to remove …: it is not a grok worktree` and the folder stays (`v50-x58`, `unforced_rm_keeps_an_unrelated_folder_that_shares_the_name`). `-f` still removes an unmanaged path. `v52-x11` may later refuse git repos and `.git` folders as well; that row stays pending.

### D-001 — version identity
The package version stays `1.0.45`. Do not stamp this fork as 1.0.78. `crates/codegen/xai-grok-shell/CHANGELOG.md` stays the 1.0.45 history. `/release-notes` already prepends newer CDN notes when online. Adding 1.0.46–1.0.78 headings locally would claim this binary shipped them.

### D-002 — later note wins
When two notes describe the same control, implement the highest version only.

### D-003 — no binary reconstruction
Official 1.0.45 and 1.0.78 Linux binaries were inspected earlier. They are stripped, they have no cargo-auditable dependency list, and their `.gnu_debuglink` name `xai-grok-pager.debug` is not on the public CLI bucket. They are not an input to implementation.

### D-004 — unspecified releases
`v55-x01`, `v56-x01`, `v57-x01`, and `v58-x01` say only "Minor bug fixes." Status `skipped`. There is nothing to build.

### D-005 — do not invent services
If the note needs a server behavior this tree does not already call, mark `deferred`.

### D-006 — protected fork behavior
These stay, from the README section "What this fork adds":

- Copyable tool errors, including the expanded Edit reason and the searched text.
- Session turn index on plain user prompts (`Turn N`) and the composer prefix. Bash, cron, and interjection prompts stay unlabeled.
- Sticky Edit path while an expanded diff is taller than the window. Config remains `[scrollback.blocks.edit] sticky_header`.
- Subagent session ids in the child window and on the parent row, including `Ran N subagents` groups, with click or `c` to copy.
- Trusted plugin hooks register at session start, not only after a reload.
- `/release-notes` lists every shipped version, and CDN notes newer than the embedded file are prepended.
- `Ctrl+Shift+Y` / `F6` copies assistant markdown source. `[ui].copy_markdown_shortcut` still works.
- `Shift+Down` / `Shift+Up` step through tool runs as the README describes. Plain arrows, Left/Right, and Shift+Left/Right keep their current jobs.
- Native Windows proto codegen and the 8 MiB main-thread stack.

W16 re-checks this list after the last wave. A wave that touches scrollback, hooks, or subagent rows re-checks the overlapping items before the session ends.

### D-007 — subagent message layout
Skip the centered-row designs: `v71-f08`, `v71-f09`, `v73-f02`. Implement `v74-f01`: left-aligned rows under the bullet, naming sender and recipient. Keep the 1.0.71 behavior that consecutive messages fold into one row, unless that fold cannot be drawn on the left-aligned row. Record the result on `v74-f01`.

### D-008 — Rex status
Skip `v52-f01` (one OSC 7501 status for the whole process). Implement `v63-f01`: one record per open session and per running subagent, with `[ui.notifications.program_status] children = false` reporting only the main status.

### D-009 — vim settings
Final config is `[keys] vim` with `off`, `nav`, and `all` (`v68` and `v71`). `[ui] vim_mode = true` still means `nav`. Do not add a second independent boolean. Suggestion keys from 1.0.67 follow this setting.

### D-010 — memory config
User-facing memory is on or off (`v51` breaking). `rollout` and `file_writes_enabled` are removed as controls. `compact_index_enabled` is accepted and ignored (`v63` breaking). Old config files must still parse. The index is the concise `MEMORY.md` of titles and paths, and `/memory` sorts by how often a topic is read.

### D-011 — Ctrl+L
`v75` binds Ctrl+L in the scrollback to quoting the selection, and moves Extensions to `/plugins`. `v76` redraws after a terminal clear without flashing. `v77` makes that redraw work on more screens. Implement both when the context differs: a scrollback selection quotes; a clear or a screen with no selection redraws. If one handler cannot do both, redraw when nothing is selected and quote when something is. Record which binding won. Do not bring back Ctrl+L as "open extensions."

### D-012 — remove /share
`v51` breaking removes `/share` and the session-sharing command path. This tree still lists `share` and has `share_session` in `remote/client.rs`. Remove the command and the client call that users and the model can reach. Leave proxy types in place if deleting them breaks the crate, and record that.

### D-013 — timestamps
Today `show_timestamps` is a bool. The 1.0.50 setting is `off`, `minimal`, or `on`. Map old `false` to `off` and old `true` to `on`.

### D-014 — tests and commits
A behavior change needs a test in the crate that owns it, unless the existing tests already cover the final behavior. Then say so in the decision. Follow the cargo test filter rules in the user rules. Commit the tracker with the code.

### D-015 — Ctrl+L is not a fork shortcut
The fork's copy-markdown chord stays `Ctrl+Shift+Y` / `F6`. Do not move it onto Ctrl+L.

### D-016 — resume matching is one feature
1.0.54, 1.0.59, 1.0.60, 1.0.61, 1.0.65, and 1.0.69 all change `/resume`. Implement the final combination, and mark the earlier rows `done` in the same commit once that combination holds, each with a decision pointing at the row that landed the final behavior. Do not ship the intermediate matchers.

### D-017 — session size
One wave per session. W14 and W15 stop at a version boundary. Ambiguities covered here are not questions for the user.

### D-018 — new upstream notes
Versions published after 1.0.78 are appended. Completed rows are not rewritten.

### D-019 — run until completion
The user asked to run this plan until every catalog row is terminal. That suspends D-017's one-wave stop for this execution. Isolated worktrees may implement later waves in parallel. This file stays the only tracker. A row is `done` only after its change is in this checkout and its test passed. Checked 6 November 2026 and again on 7 November 2026: alpha is still 1.0.78, and `1.0.79.external.md` is 404, so no rows were appended.

### D-020 — v51-b01 deferred
Searched `rewind_files` (only `checkpoint.rs` `rewind_to`), `finish_rewound_cancel` (truncates the chat snapshot and file-state metadata, and does not write file bytes), pager `pending_cancel_resend` (re-sends `session/cancel` with `rewind_prompt_id: None`), and `handle_rewind` (file bytes change only for an explicit rewind in `RewindMode::All` or `FilesOnly`). Cancel and edit-resend do not restore workspace files in this tree. There is no failing path to fix. Status `deferred`.

### D-021 — v51-b03 share removal
Removed the pager `/share` slash command, the command-palette Share row, and the hidden `grok share` subcommand. `x.ai/share_session` stays registered and returns "Session sharing has been removed." without uploading. `BackendClient::share_session`, `ShareSessionRequest`, and `ShareSessionResponse` stay: nothing calls the client method, and the pager effect match still names the request types. `set_share_visible` stays so registry tests can insert their own command. The model reserved-name list no longer contains `share`.

### D-022 — v64-b01 untrusted hooks
An untrusted folder keeps hooks whose provenance is `SystemManaged`, `Requirements`, `SignedRequirements`, or `Managed`. `UserRequirements`, user config, and user hook files run only when `user_hooks_trusted` (headless via `startup_hints.non_interactive`, reload `attach_non_interactive`, or session meta `sessionKind=headless`). Project, plugin, and agent hooks stay off until the folder is trusted. Plugin hooks are not merged on spawn or on mid-session reload when the folder is untrusted. Trusted plugin hooks still register at session start (D-006).

### D-023 — v50-b01 and v51-x96 worktree rm
`refuse_unforced_removal` runs before dry-run. In use means a live `creator_pid` on the worktree record, or a live process whose cwd is inside the worktree. Unsaved means `KeepReason::Dirty` or `HiddenFromStatus`. `CheckFailed` and `GateTimedOut` refuse, which is v51-x96. `Unpushed` does not refuse. A missing path is not refused, so a stale registry row can still be removed. The CLI bails on the first removal error so the process exits non-zero.

### D-024 — W6 memory follow-through
`web_fetch` rejects a body from `Content-Length` before reading it, and stops the byte stream at the cap (`v50-x22`). `memory_get` uses the topic read limit and does not return a larger file (`v50-x23`). CJK queries that FTS5 unicode61 cannot match inside a longer token are found by a substring scan of chunk text (`v50-x25`). The main and subagent prompts include `<memory-status>` when memory is off, and the existing `<memory>` block when it is on, so a resumed head still reconciles on the on-block only (`v51-x100`). Search snippet lines keep the query match instead of a prefix cut (`v54-x08`). A symlinked note is skipped in `/memory` listing; a symlinked topics or inbox directory still fails the listing (`v54-x09`). `v73-x12` is Kitty image memory, not this cluster.

### D-026 — W3 permissions, sandbox, and config
The eleven `port:` commits from the W3 worktree are on `rebuild`. Already: symlink canonicalization (`v46-x04`), custom-model notices (`v48-x02`), skipping one bad managed or compact rule (`v50-x56`, `v50-x60`), unknown tables (`v51-f24`), always-approve before the web prompt (`v51-x04`), unmatched typing does not answer (`v51-x67`), prompts name the session (`v52-x10`), a non-boolean known feature fails closed (`v53-x22`), and make/cmake/just are routine prefixes (`v64-f04`). Deferred: no separate shell allow/ask/deny mismatch (`v50-x01`), no in-flight accidental always-approve (`v51-x31`), no separate delete tool (`v51-x69`, `v51-x88`), no allow path for a denied wildcard redirect (`v52-x30`), and no macOS window-server sandbox path (`v74-x21`).

### D-063 — Simultaneous same-label creates both get a directory

`resolve_label_collision` claims the name before the directory exists. A second create of the same label, in this process or another live one, gets `label-2` instead of both choosing `label` and one failing with "already exists". A claim whose process is gone does not keep the name, and the claim is released when create finishes so a deleted folder can be used again (`v50-x57`, `simultaneous_same_label_claims_distinct_names`, `two_prepares_with_the_same_label_choose_different_directories`).

### D-062 — A failed worktree create is the home-screen banner

The welcome screen shows one warning, the first `Warning` in `startup_warnings`. `handle_worktree_session_failed` now inserts `Cannot create worktree: …` at the front, the same slot a failed session create uses, so an older probe warning does not cover it. The queued prompt goes back to the welcome composer (`v50-x53`, `worktree_create_failure_restores_queued_prompt_to_welcome`).

### D-061 — Worktree create errors already share one disk-full message

`WorktreeBuilder::create` runs every strategy through `execute_plan` and `annotate_disk_full`. A full disk, whether it is `ErrorKind::StorageFull` or git's `No space left on device` text, displays as `not enough free disk space` (`annotate_disk_full_promotes_reason_to_top_context`, `is_out_of_disk_detects_message_text`). Grove `StorageFull` uses that same string. The pager then shows `No space left on device` (`sanitize_user_error_collapses_disk_full`). Other failures keep their own text. `v50-x52` is `already`.

### D-060 — `--worktree-ref` checks out the recorded submodule and LFS bytes

A non-HEAD ref checkout runs with `GIT_LFS_SKIP_SMUDGE` and does not move submodule directories, so the new worktree kept the source submodule commit and the LFS pointer text. `materialize_ref_checkout` checks each gitlink out of the superproject's module store and replaces a pointer whose object is already local (`v50-x51`, `test_worktree_ref_checks_out_recorded_submodule_and_lfs_bytes`). A ref of `HEAD` is unchanged.

### D-059 — Git-mode `-w` keeps uncommitted changes

`CreationMode::GitCheckout` runs `git worktree add`, which checks out the commit and drops the source working tree. When the mode is `PreserveWorkingTree` and the ref is `HEAD`, the create path then copies that dirty state with `WorktreeSync::sync_dirty_state` (`v50-x50`, `test_git_checkout_preserves_uncommitted_changes`). A named `--ref` stays a clean checkout of that ref. `CleanAll` still drops the changes.

### D-058 — Fork worktree image and log paths stay real

`PathRewriter::rewrite` still maps a project file from the worktree onto the display path. It no longer rewrites the URL-encoded worktree cwd. Session images and terminal logs live under `sessions/<encoded real cwd>/`, and replacing that component reported a directory that was never written (`v50-x30`, `test_rewrite_handles_url_encoded_paths`, `test_rewrite_json_handles_url_encoded_paths`).

### D-057 — Dashboard worktree column, model badge, and folder-picker toggle

A session row's subtitle names the worktree label, the branch, and a `worktree` marker (`subtitle_worktree_shows_label_branch_and_marker`). The new-agent box paints `pending_model`, or the current model name when nothing is staged (`paint_dispatch_config_badge`). `-m` is `default_model_override`, which becomes that current model, and opening the dashboard copies `app.models` onto the box. The folder picker paints `[worktree:on]` / `[worktree:off]` on a git target and a click flips `worktree_mode` (`render_location_picker_shows_worktree_toggle_in_repo`). `v50-f11` is `already`.

### D-056 — Hidden Kitty images are already deleted

`clear_kitty_image` sends `a=d,d=i`, which deletes the image data in the terminal. `AgentView::draw` emits that delete for an inline id placed last frame and not placed this frame, then drops the id (`render.rs`). A modal or viewer covering the transcript deletes every known inline id the same way. A missing prompt preview calls `overlay::clear()`, which deletes placement id 1. Fullscreen takeover and a closed child view drain through `take_inline_media_clear_escapes` (`take_inline_media_clear_escapes_drains_placements`, `subagent_fullscreen_draw_clears_parent_inline_media`, `draw_after_subagent_close_clears_child_inline_media`, `active_modal_returns_clear_without_committing_discarded_state`, `low_level_overlay_deletes_then_transmits`). The 64 MiB CPU cache eviction keeps a still-placed id, because that image is on screen. `v73-x12` is `already`.

### D-055 — Dashboard rows stay Working for background work
A running background subagent, or an active workflow run, keeps the dashboard row in Working after the parent turn is idle. A foreground subagent does not. Stopping that row cancels the background subagent and sends `/workflow stop` for each active run (`v75-x16`, `background_subagent_or_active_workflow_keeps_the_row_working`, `dashboard_stop_ends_background_subagents_and_workflows`).

### D-054 — Hover on question submit, popup close, and workflow rows
The question card's Enter button uses `enter_button_styles`: under the pointer the label is bold `text_primary` on `bg_hover` (`enter_submit_button_highlights_under_the_pointer`). The dashboard session popup's `[✗]` uses `popup_close_button_style`, and `sync_popup_close_hover` tracks the pointer (`popup_close_highlights_under_the_pointer`). A collapsed workflow run row passes that hover into `render_picker_row` (`collapsed_workflow_row_highlights_under_the_pointer`, `mouse_over_a_collapsed_workflow_row_sets_hover`). `v75-x11`.

### D-053 — Running color on workflow marks and starting MCP servers
An active workflow run, a running agent, and a phase that still has running agents use `theme.running`. An MCP server that is still initializing already uses that same color (`v74-x31`, `running_markers_use_the_theme_running_color`).

### D-052 — Workflow result, `/tasks` time, unknown task row
A finished workflow transcript line ends with `result_summary` (`deep-research done in 1m30s: shipped the port`). An empty objective and an empty result drop the colon (`v74-x19`, `done_line_ends_with_the_result_instead_of_a_bare_colon`). `/tasks` adds the scheduled row's next-fire time, the same suffix as the tasks pane (`subagent_shutdown_drops_its_loop_from_the_rendered_task_list` expects ` (due now)`). Polling unknown task ids keeps one result row per id, and that row's output is `Task {id} not found.` (`multi_task_ids_poll_returns_multi_result_mode_poll`).

### D-051 — Inline tags and live workflow stop
An inline tag such as `<decl>` stays on the same wrapped line as the surrounding sentence. The soft break after the tag becomes a space (`v52-x23`, `test_soft_break_around_inline_html_decl_tag`, `test_soft_break_original_bug_repro`). `/workflow stop` already prefers the live numbered sibling over an ended exact name (`stop_prefers_live_sibling_over_ended_exact_name`, D-044).

### D-050 — No pause line after a headless goal completes
`record_headless_goal_update` prints a success status (`complete`, `completed`, `done`) and then ignores later updates for that goal id. A following `paused` status would otherwise be the plain line `Goal paused.` A stale `active` does not go back into the exit set, so exit does not send `/goal pause` (`headless_exit_pauses_goal`). A goal that never completed still prints a pause. The memory flush keeps the same finished-goal set (`v51-x92`, `headless_goal_completion_does_not_print_a_later_pause`).

### D-049 — Quit confirms when a workflow is running
The first quit while any session has an active workflow arms "stop the running workflow and quit". The second press of the same key quits. A finished workflow keeps the plain "quit" label (`v53-f05`, `quit_with_a_running_workflow_warns_and_confirms`).

### D-048 — Reopening keeps an active goal running
`GoalTracker::from_snapshot` leaves an `Active` goal active and starts its elapsed clock again. In-flight Planning or Executing still returns to Idle, because those subagents are gone. An explicit pause stays paused (`v51-f30`, `from_snapshot_keeps_an_active_goal_running`). The resume reminder says to continue an active goal. A paused goal still says it can be resumed (`active_goal_on_resume_says_to_continue`).

### D-047 — Images on a skill command
A pasted image on a skill command such as `/pr-workflow` stays on the queued skill row and is sent as an image block with the slash line (`v51-f27`, `skill_prompt_with_images_sends_them`). Expanded wire payloads (`/imagine`, `/loop`) and command rows (`/compact`) still drop images and say so.

### D-046 — Goal cancel, disabled `/goal`, and the bundle cache
Ctrl+C cancels the turn through `SessionCommand::Cancel`, and that handler pauses an active goal with `GoalPauseReason::User` (`v51-f28`, `run_loop.rs`, `auto_pause_goal_if_active`). With the goal gate off, `resolve_human_intent` returns the `/goal` line as a normal prompt. With the gate on, the same line is `GoalSet` (`v51-x110`, `disabled_goal_line_passes_through_as_a_prompt`). A missing or unparseable bundled-skills manifest is not fresh, so the next sync refreshes skills, agents, and workflows (`v74-x01`, `bundle_cache_is_fresh`, `bundle_cache_is_fresh_false_for_corrupted_manifest`, `maybe_sync_runs_when_no_manifest_exists`).

### D-045 — Workflow run roster
Status lines already say how many agents are running. `activity_label` counts roster rows in `running`, and ingest ignores a stale `active_agents` value (`v75-f08`, `workflow_suffix_counts_only_running_roster_rows`, `workflow_snapshot_derives_active_count_from_roster`). A running workflow in the dock already spins (`v51-x02`, `dock_workflow_rows` sets `spinning` when the run is active, `running_workflow_is_a_dock_row_above_watchers`).

Agents on a phase that was not declared are added to the rail, and agents with no phase are listed under Other. The done numerator counts only `state == "done"` (`v53-x10`). Wheeling down the roster drops the previous top-agent anchor, so the window moves toward newer agents instead of snapping back (`v61-x02`). A roster narrower than 48 columns hides live status text and gives that width to the agent name (`v63-x06`). Right, or a click on a phase or an agent, focuses that phase's agent list. Up and Down then pick an agent, Enter opens it, and Left returns to the phases (`v72-f05`). Workflow row marks use `pause_mark` and `idle_mark`. Todo rows already use `play_mark`, and list rows already use `play_mark`. On a legacy console those helpers draw `>`, `=`, and `o` (`v75-x05`, `legacy_row_marks_are_one_column_and_drawable`).

### D-044 — Workflow list, stop, and the tasks pane
`/workflow`, `/workflow runs`, `/workflow stop`, and `/workflow resume` are local builtins. They list or control runs and do not send the line to the model (`v51-f21`, `manage_workflow_run`, `workflow_manage_parses_both_orders_and_optional_id`). Background runs are rows in the tasks pane. A run that `can_stop` shows the stop button, including a paused run (`v51-f22`). Stop and pause require an exact name or id. An ended exact name still reaches its live numbered sibling. A loose prefix does not pick a run. Headless prints each refused approval request before it cancels it (`v53-x09`).

### D-043 — Headless waits for a background goal
`grok -p` keeps a goal in the background set while its status is `active`, and prints the outcome when that status changes (`v51-f02`). `--background-wait-timeout` then pauses the goal with `/goal pause` and exits with an error (`v51-f19`). A finished background task that starts a follow-up turn stays in that wait until the follow-up's turn completes, and the same timeout still exits with an error (`v62-x01`).

### D-042 — Goal chip with workflow runs
Clicking the goal status chip opens the goal panel when a goal is active, including while workflow runs exist. It no longer toggles the workflow overlay instead (`v47-x02`).

### D-041 — Remaining W4 hook notes
`[[ui.notifications.hooks]]` commands run from `NotificationService::notify` when the hook's event list matches. An empty list matches every kind. `only_unfocused` waits until the terminal loses focus (`v50-x18`). `/hooks` lists `load_errors` and the expanded row keeps the full message (`v51-f25`). Plugin inline hooks and the main agent's inline hooks are included in that list (`v53-f02`). Tool hooks for one session take a turnstile in `run_hook`, so parallel tool calls do not overlap. Cancel and exit still kill the hook process group (`v51-x63`, `command_hook_session_close_reaps_whole_group`). `TaskCompleted` fires a `task_complete` Notification hook, and `send_xai_notification` awaits that dispatch before it returns (`v51-x91`). A PowerShell command that reads `$input` runs, with a warning, instead of being refused as a missing environment variable (`v59-x03`). A spawn failure names the program, including `powershell.exe` or Git Bash (`v61-x03`).

Already: a hook ask is the first line of every permission card, including web search and a shell delete (`v51-f23`, `permission_description_lines`). MCP calls use that same request, and a hook ask forces the prompt (`v51-x66`). Hook notes and tool outcomes are different session events (`v51-x101`, `child_hook_note_shows_in_child_view`).

Deferred: no code path emits "hook state lost". Tool preparation is already one call at a time (`v51-x37`). Compaction in `xai-chat-state` and `xai-grok-compaction` does not treat PostToolUse output differently from other conversation text (`v52-x17`).

### D-040 — Hook prompts and detached children
A hook `ask` forces a permission prompt even in always-approve mode (`v49-x01`, `pre_tool_use_ask_hook_forces_prompt_under_yolo_and_runs_on_approve`). Hook children cannot open `/dev/tty` after `setsid` (`v51-x105`, `hook_child_cannot_open_dev_tty`). Tool commands started from the TUI use the same session detach in `streaming_local_terminal`.

### D-039 — Quiet hook events
`SubagentStart` and `Notification` hooks still run. Their start and completion are not sent to the UI (`v51-x115`).

### D-038 — Managed hook policy on the next session
Each session reads managed settings from disk via `load_managed_settings`, so `allow_managed_hooks_only` applies to the next session without restarting the process (`v51-x58`). A blocked prompt does not send the content chunk that titles the session (`v51-x80`, `turn.rs`). A shell PreToolUse hook receives the model's raw arguments, including `block_until_ms` (`v51-x65`).

### D-037 — Permission block keeps PreToolUse context
When a permission rule blocks a tool, the context returned by its PreToolUse hooks is still queued for the model (`v52-x19`). The deny path uses `pre_tool_context_for_model`, and that helper is unit tested.

### D-036 — Subfolder project hooks
Launching inside a repository subdirectory also loads that directory's `.grok/hooks`, in addition to the git root (`v52-f03`).

### D-035 — Quit runs Stop and SessionEnd together
On exit, `SessionEnd` hooks and the session-end `Stop` hook run at the same time. `Stop` is capped at 1.5 seconds (`v67-x03`).

### D-034 — Project hook disable is per directory
`/hooks` writes `source_dir|name` into the disabled-hooks file. A hook with the same name loaded from another directory stays enabled. A legacy line that is only the name still disables every copy (`v75-x18`).

### D-033 — Localhost HTTP hooks and web-search rewrites
`http://127.0.0.1` and `http://localhost` are allowed. Any other host still requires `https`. A URL that does not parse, or uses the wrong scheme, is a load error (`v52-f04`). A web-search rewrite drops `allowed_domains` and `excluded_domains` before the schema check (`v51-x89`). `WebSearch` matches `web_search` and `Glob` matches `list_dir`; the hook payload is the tool's raw input, which carries `query` or the directory (`v51-x44`, `v51-x46`). Invalid rewrites were already denied by `validate_hook_rewrite` (`v51-x40`).

### D-032 — One hook run, and continue false stops the turn
A hook with the same command under two matchers runs once for a tool call that matches both (`v51-x60`). `continue: false` on PreToolUse denies the tool and ends the turn. On UserPromptSubmit it blocks the prompt. On PostToolUse it becomes a block with the same prefix, and that also ends the turn. A plain deny still lets the turn continue (`v59-x04`).

### D-031 — First hooks slice
Tested in `xai-grok-hooks`: a bare command missing beside the hook file is launched from `PATH` (`v51-f14`); stdin ends with a newline (`v51-x57`); an unreadable disabled-hooks file keeps non-managed hooks off and still runs system policy hooks (`v53-x15`); `args` is stored and `failClosed` parses (`v63-f03`, `v71-f04`); a missing `failClosed` PreToolUse command is denied. A matcher with a comma or a space was already a regex, not a name list (`v52-x33`). PostToolUse already sends `duration_ms` from `Duration::as_millis` (`v51-x64`, `tool_calls.rs`).

### D-030 — W2 is complete, plus tested CLI rows
Pager tests passed for rewind leaving the caret at the end of the restored prompt (`v50-x09`), ghost suggestions that do not cover text after the cursor (`v51-x01`), editable `@` file chips (`v74-f10`), and interactive `--tools` / `--disallowed-tools` (`v53-f03`). Also tested: narrow home and login wrapping (`v47-x01`), plugin suggestions hidden when plugins are disabled (`v64-f06`), a case-insensitive single title match (`v59-f02`), a local title miss that does not start a remote restore (`v60-x01`), and `--allowed-tools` as an alias (`v51-f34`). `--add-dir` refuses a missing or untrusted directory; that behavior is tested and has no separate catalog row.

### D-029 — Tested dashboard slice
On `rebuild`, with pager tests: closed stdout is a clean stop (`v62-x04`); Left on an empty focused prompt opens the dashboard (`v75-f06`); the folder picker keeps 50 recent folders (`v65-f03`); closing the peek cancels a waiting reply (`v59-x01`); the path field starts unfocused (`v68-f05`); the peek says Responding and the footer says new agent (`v74-x29`); `/resume` filters by id or title (`v54-f01`); `grok --resume <title>` orders matches and names similar titles (`v60-f01`); words match in any order at word starts (`v61-f01`, `v65-x01`); the in-session picker follows the grouped setting (`v52-x31`); a model pick keeps its context window (`v68-x03`). Not in this slice: direct open on one `/resume` match (`v61-f02`), and typo or transcript search (`v65-f01`).

### D-028 — W8 shell resume slice
`v69-f03` matches an exact id, then a separator-insensitive title, then fuzzy word prefixes, includes other folders, and sorts the current folder and its checkouts first. `v53-x13` skips an unreadable session directory. `v75-x15` retries a delete that hits a non-empty directory. The shell tests for those three passed before the commits were cherry-picked (140 passed, including the new resume, relocation, and jsonl checks). Dashboard rows are not in this slice.

### D-027 — Cherry-picked workflow, image, MCP, and CLI commits
Unit tests in this checkout passed for `v50-x12`, `v50-x27`, `v50-x28`, `v50-x29`, `v50-x32`, `v50-x33`, `v51-f01`, `v51-x86`, `v51-x117`, `v52-x08`, `v53-f04`, `v53-x07`, `v53-x08`, `v53-x19`, `v54-x01`, `v64-f05`, `v66-x02`, `v72-x09`, and `v74-x24`. `v54-x01` covers the stray markdown `!`, currency amounts, and Windows pastes: `\r\n` and bare `\r` become newlines in the composer.

### D-025 — W15 classifications
`v54-p01` is already the slow welcome tick (`view_tick_demand` returns `TickDemand::Slow`, 83 ms). `v54-p04` is already `evict_offscreen_render_caches`, which drops off-screen render caches and keeps heights. `v69-p01` is already `run_and_shutdown`: `shutdown_timeout` is a ceiling, and its test checks that a clean exit returns before the grace. `v73-p01` is deferred: auth startup, `read_auth_json`, managed policy, and the config watcher have no ~100 ms wait on a missing sign-in file. The other 20 performance rows still need code. `v74-p01` is the later markdown-layout release and stays pending even though `v54-p04` already drops render caches.

## Skip list

These rows are already `skipped` in the catalog. Do not implement them.

| Id | Why | Implement instead |
|---|---|---|
| `v52-f01` | 1.0.52 Rex reports a single process status. 1.0.63 replaces that shape. | `v63-f01` |
| `v55-x01`, `v56-x01`, `v57-x01`, `v58-x01` | The note is "Minor bug fixes." with no behavior. | nothing |
| `v71-f08`, `v71-f09`, `v73-f02` | Centered inter-agent rows. 1.0.74 replaces that layout. Folding is kept inside `v74-f01` per D-007. | `v74-f01` |
| `v82-f03` | 1.0.82 shows the API-key model note on the first open of any model list, never again. 1.0.84 shows it only in the first list the user actually sees, and not under a modal. | `v84-x03` |

## Protected fork check (W16)

Status: `done`. Re-checked after W15; each behavior below is still present.

- [x] `w16-copyable-errors` Copyable collapsed and expanded tool errors.
- [x] `w16-turn-index` Turn index on plain user prompts only.
- [x] `w16-sticky-edit` Sticky Edit path and its config flag.
- [x] `w16-subagent-id` Subagent session id display and copy.
- [x] `w16-hooks-at-start` Trusted plugin hooks register at session start.
- [x] `w16-release-notes` Full `/release-notes` plus CDN prepend. Changelog file not rewritten as 1.0.78.
- [x] `w16-copy-markdown` Ctrl+Shift+Y / F6 markdown copy.
- [x] `w16-tool-step` Shift+Up / Shift+Down tool stepping, other chords unchanged.
- [x] `w16-windows-link` Windows proto and stack changes still present in the build files.

## Summary

Refresh these numbers at the end of a session.

| Wave | Name | Pending | Skipped | Done | Already | Deferred |
|---|---|---:|---:|---:|---:|---:|
| W1 | Breaking changes | 0 | 0 | 6 | 0 | 2 |
| W2 | CLI surface | 0 | 0 | 61 | 22 | 28 |
| W3 | Permissions, sandbox, and config | 0 | 0 | 54 | 18 | 21 |
| W6 | Memory | 0 | 0 | 6 | 1 | 1 |
| W4 | Hooks | 0 | 0 | 34 | 10 | 4 |
| W5 | Workflows and goals | 0 | 0 | 38 | 7 | 0 |
| W7 | Worktrees | 0 | 0 | 43 | 4 | 0 |
| W8 | Sessions, resume, and dashboard | 0 | 0 | 103 | 17 | 14 |
| W9 | Prompt, mentions, and keyboard | 0 | 0 | 74 | 10 | 5 |
| W10 | Transcript, density, and copy | 0 | 0 | 82 | 5 | 1 |
| W11 | Headless mode and tools | 0 | 0 | 57 | 9 | 1 |
| W12 | MCP, web, images, and browser | 0 | 0 | 72 | 14 | 15 |
| W13 | Update, install, and sign-in | 0 | 0 | 66 | 15 | 15 |
| W14 | Pager and remaining bug fixes | 0 | 1 | 251 | 26 | 45 |
| SKIP | Not implemented | 0 | 9 | 0 | 0 | 0 |
| W15 | Performance | 0 | 0 | 28 | 8 | 8 |
| W16 | Fork regression | 0 | 0 | 9 | 0 | 0 |

Catalog rows: 1311. Pending: 0. Skipped: 10. Done: 975. Already: 166. Deferred: 160.

**Next:** no pending rows.

## Waves

### W1 — Breaking changes

Pending: 0. Done: 6. Deferred: 2 (`v108-b01`; `v51-b01`, D-020). Look first: Share: `crates/codegen/xai-grok-shell/src/session/slash_commands.rs` (`"share"`) and `src/remote/client.rs` (`share_session`). Memory knobs: `crates/codegen/xai-grok-config-types/src/memory.rs` (`rollout`, `file_writes_enabled`, `compact_index_enabled`). Worktree remove: `xai-fast-worktree`. Folder trust: `xai-grok-shell/src/agent/folder_trust.rs` and `xai-grok-workspace/src/folder_trust.rs`. The fork already registers trusted plugin hooks at session start; keep that, and add the untrusted-folder wait on top.

### W2 — CLI surface

Pending: 0. Done: 61 (`v118-x01`; `v113-x19`, D-585; `v113-x15`, D-584; `v113-x13`, D-583; `v113-f01`, D-582; `v111-x08`; `v109-x23`; `v109-x20`, D-508; `v109-x14`, D-507; `v109-x12`, D-506; `v108-x28`, D-485; `v108-x20`, D-483; `v108-x19`, D-482; `v108-x16`, D-481; `v108-x13`, D-480; `v108-x12`, D-479; `v108-x11`, D-478; `v108-x10`, D-477; `v107-x09`; `v106-f01`, D-459; `v104-x09`, D-447; `v104-x04`, D-444; `v104-f01`, D-443; `v103-x12`; `v103-x10`; `v103-x03`; `v102-x14`, D-432; `v102-x11`, D-430; `v102-x07`, D-428; `v102-x03`, D-425; `v102-x02`, D-424; `v101-x04`, D-416; `v101-x02`, D-415; `v101-x01`, D-414; `v100-x02`, D-403; `v99-f07`, D-387; `v99-f05`, D-386; `v99-f03`, D-384; `v92-f01`; `v91-f04`; `v91-f03`; `v89-f02`). Already: 22 (`v112-x18`, D-565; `v112-x16`, D-563; `v111-x19`, D-549; `v111-x11`, D-548; `v111-x05`, D-547; `v107-x13`, D-469; `v107-x12`, D-468; `v106-x13`, D-464; `v106-x12`, D-463; `v106-x11`, D-462; `v106-x10`, D-461; `v106-x08`, D-460; `v104-x11`, D-449; `v104-x10`, D-448; `v103-x09`, D-438; `v103-x07`, D-437; `v102-x08`, D-429; `v100-x06`, D-406; `v100-x05`, D-405; `v100-x03`, D-404; `v99-f08`, D-388; `v89-x07`, D-335). Deferred: 28 (`v120-f02`, `v120-f04`, `v120-f05`, `v120-x02`, D-619; `v115-x02`, D-608; `v112-x17`, D-564; `v110-x17`, D-526; `v109-x21`, D-509; `v108-x27`, D-484; `v104-x08`, D-446; `v104-x06`, D-445; `v103-x11`, D-439; `v103-x05`, D-436; `v103-x04`, D-435; `v102-x12`, D-431; `v102-x06`, D-427; `v102-x04`, D-426; `v101-x08`, D-417; `v99-f04`, D-385; `v99-x08`; `v99-x14`; `v109-f05`; `v110-f02`; `v111-f02`; `v111-x15`; `v112-x06`; `v112-x15`; `v86-x21`, D-265). Look first: Clap structs in `crates/codegen/xai-grok-pager-bin/src/main.rs`. `grok -p --resume` with another flag names that flag (`v86-x32`, D-266). Cursor worker already exists: `xai-grok-shell/src/agent/cursor_worker_config.rs` and the leader's `CursorWorkerStartArgs`. `grok usage` today prints session tokens. A plan-limit query that needs a background service not present in this tree is deferred, not invented. Bundled MinGit selects schannel in its system gitconfig when a child is given that git, and when the installer publishes the tree. A global or repo backend still wins. Windows was not run (`v83-x03`, D-239).

### W3 — Permissions, sandbox, and config

Pending: 0. Done: 54 (`v113-x07`, D-587; `v112-x23`, D-571; `v112-x19`, D-569; `v112-x14`, D-568; `v111-x17`, D-552; `v110-x19`, D-533; `v110-x15`, D-532; `v110-x04`, D-530; `v110-x01`, D-527; `v109-x13`, D-513; `v109-x09`, D-512; `v109-x07`, D-511; `v109-x06`; `v109-x03`, D-510; `v109-x01`; `v108-x25`, D-489; `v108-x22`, D-488; `v108-x03`, D-487; `v108-x02`, D-486; `v106-x04`; `v95-x04`; `v95-x03`; `v95-x02`; `v95-x01`; `v94-x06`; `v94-x05`; `v92-x01`; `v90-x17`; `v90-x16`; `v90-x09`; `v90-x06`; `v89-x10`; `v89-x02`; `v88-x12`, `v88-x19`, `v88-x30`, `v88-x35`, `v88-x55`, `v88-x56`). Already: 18 (`v111-x14`, D-551; `v111-x03`, D-550; `v110-x14`, D-531; `v110-x02`, D-528; `v99-x02`, D-389; `v94-f02`, D-357). Deferred: 21 (`v119-x03`; `v113-x01`, D-586; `v112-x21`, D-570; `v112-x04`, D-567; `v112-f02`, D-566; `v110-x25`, D-535; `v110-x21`, D-534; `v110-x03`, D-529; `v99-x10`; `v112-x03`; `v112-x08`; `v112-x12`; `v94-x01`, D-357; D-026, D-224, D-245). A bottom click on a question scrollbar, with the freeform row showing, stops on the last option. The click uses the same options-only total as the painted bar (`bottom_scrollbar_click_keeps_the_last_option_when_freeform_is_shown`). Look first: `xai-grok-permission-rules`, `xai-grok-workspace/src/permission`, and config types under `xai-grok-config` / `xai-grok-config-types`. Auto-review is the name this tree already uses for auto mode. Rejecting or cancelling a permission prompt leaves queued follow-ups in the queue for the next turn (`v84-x08`).

### W6 — Memory

Pending: 0. Done: 6. Already: 1 (`v73-x12`, D-056). Deferred: 1 (`v119-x02`). Look first: Do this after W1. Implementation lives in `xai-grok-memory` and the `/memory` pager view. Final behavior is an on/off switch plus the concise `MEMORY.md` index sorted by read count. A hidden Kitty image is already deleted with `a=d,d=i`.

### W4 — Hooks

Pending: 0. Done: 34 (`v113-f02`, D-588; `v112-f03`, D-572; `v110-x06`, D-536; `v108-x24`, D-491; `v108-x23`, D-490; `v100-x09`, D-407; `v92-x04`; `v91-x02`; `v89-f03`; `v88-x21`). Already: 10. Deferred: 4 (`v111-x22`, D-553; `v51-x37`, `v52-x17`, D-041; `v82-x02`, D-232). Look first: Search `xai-grok-hooks` and the shell hook loader. `fail_closed` already exists for managed requirements; hook JSON `failClosed` is a different flag until you find it in the hook schema. Nothing names Grok's own Node settings, and a batch start still shares its outcome identity on purpose (`v82-x02`, D-232).

### W5 — Workflows and goals

Pending: 0. Done: 38 (`v108-x14`, D-492; `v107-x08`, D-470; `v90-x07`; `v89-x12`; `v89-f05`; `v88-x14`, `v88-x28`). A goal that enters pause drops the spinner phase clock, and the next phase starts at zero instead of the pre-pause instant (`goal_pause_restarts_phase_timer_at_zero`). Already: 7 (`v99-f01`, D-390). Look first: `xai-workflow` and the `/workflow` slash command. `/goal` already exists; the three-continuation pause is the new behavior. The goal chip opens the goal panel while workflow runs exist (`v47-x02`, D-042). The run roster lists agents outside a declared phase, counts only finished agents as done, and focuses an agent with Right or a click (`v53-x10`, `v72-f05`, D-045). Ctrl+C pauses an active goal, a disabled `/goal` line is a normal prompt, and a corrupt bundle manifest is refreshed (`v51-f28`, `v51-x110`, `v74-x01`, D-046). A pasted image on `/pr-workflow` is sent with the skill line (`v51-f27`, D-047). Reopening a chat keeps an active goal running (`v51-f30`, D-048). Quit names a running workflow and confirms with a second press (`v53-f05`, D-049). A headless goal that already completed does not print a later `Goal paused.` line (`v51-x92`, D-050). Inline tags stay on the sentence line, and `/workflow stop` prefers the live run (`v52-x23`, D-051). A finished workflow line ends with the run's result, `/tasks` shows the scheduled time, and an unknown task poll keeps an error row (`v74-x19`, D-052). Workflow running marks and a starting MCP server use `theme.running` (`v74-x31`, D-053). The question Enter button, the session popup `[✗]`, and a collapsed workflow row highlight under the pointer (`v75-x11`, D-054). A background subagent or an active workflow keeps the dashboard row Working, and stopping the row ends that work (`v75-x16`, D-055). Phase numbers and tool-search rows share a column once the list reaches 10, and a copied description lines up under the action (`v80-x06`). Plan review buttons wrap onto extra footer rows on a narrow terminal and stay clickable, including a label clipped to the popup (`v80-x11`). Focusing the agent list keeps the roster window still, and a blank status message stays in the same column as the other agents' messages (`v81-x18`). Goal budget meters keep both brackets and the percentage on a narrow terminal (`v81-x27`).

### W7 — Worktrees

Pending: 0. Done: 43 (`v113-x02`, D-589; `v111-x07`, D-554; `v110-x20`, D-537; `v108-x01`, D-493; `v90-x13`; `v51-x96`, with `v50-b01`, D-023; `v50-x30`, D-058; `v50-x50`, D-059; `v50-x51`, D-060; `v50-x53`, D-062; `v50-x57`, D-063; `v50-x58`, D-064; `v50-x62`, D-065; `v51-f13` and `v51-f15`, D-066; `v51-f16`, D-067; `v51-f26`, D-068; `v51-x34`, D-069; `v51-x42`, D-070; `v51-x55`, D-071; `v51-x56`, D-072; `v51-x59`, D-073; `v51-x68`, D-074; `v51-x79`, D-075; `v51-x98`, D-076; `v52-x06`, D-077; `v52-x11`, D-078; `v53-x01`, D-079; `v54-x06`, D-080; `v63-f02`, D-082; `v63-x03`, D-083; `v64-f01`, D-084; `v64-x01`, D-085; `v64-x04`, D-086; `v64-x05`, D-087; `v64-x06`, D-088; `v67-f01`, D-089; `v68-f01`, D-090; `v68-x01`, D-091; `v69-f04`, D-092; `v73-x08`, D-093; `v73-x13`, D-094; `v75-x01`, D-095). Already: 4 (`v101-x05`, D-418; `v50-f11`, D-057; `v50-x52`, D-061; `v59-x02`, D-081). Look first: Subcommands such as `detach` and `salvage` already exist. This wave is safety, Jujutsu, missing-folder reporting, and copy behavior, not a new command tree.

### W8 — Sessions, resume, and dashboard

Pending: 0. Done: 103 (`v118-x03`; `v118-f02`; `v111-x06`; `v110-x07`, D-538; `v109-x04`, D-514; `v108-x17`, D-495; `v108-x04`, D-494; `v107-x07`, D-471; `v105-x01`, D-456; `v104-x07`; `v102-x09`; `v101-x10`; `v99-f06`, D-391; `v95-x07`; `v95-x05`; `v91-x05`; `v91-f05`; `v91-f02`; `v90-x18`; `v90-x15`; `v90-x14`; `v90-x12`; `v90-x10`; `v90-x05`; `v90-f04`; `v90-f03`; `v89-f01`; `v88-x58`; `v88-x54`; `v88-x53`; `v88-x52`; `v88-x51`; `v88-x45`; `v88-x43`; `v88-x41`; `v88-x39`; `v88-x38`; `v88-x25`; `v88-x15`; `v88-x07`; `v88-x05`; `v88-x01`; `v88-f01`; `v87-x19`; `v87-x10`, D-308; `v86-x46`, D-273; `v86-x29`, D-271; `v86-x28`, D-270; `v86-x18`; `v86-x03`; `v86-x02`, D-268; `v51-f11`, D-096; `v51-f17`, D-097; `v51-x10`, D-098; `v51-x22`, D-099; `v51-x24`, D-100; `v51-x36`, D-101; `v51-x49`, D-102; `v51-x54`, D-103; `v51-x97`, D-104; `v51-x108`, D-105; `v59-f01`, D-106; `v60-x02`, D-107; `v61-f02`, D-108; `v61-x01`, D-109; `v62-x02`, D-110; `v64-f03`, D-111; `v65-f01`, D-112; `v66-x01`, D-113; `v69-f01`, D-115; `v69-f02`, D-116; `v73-f06`, D-118; `v74-x04`, D-119; `v74-x22`, D-120; `v74-x23`, D-121; `v75-x04`, D-122; `v77-x05`, D-123). Already: 17 (`v104-x03`, D-450; `v89-x04`, D-336; `v86-x45`, D-272; `v68-x02`, D-114; `v72-x04`, D-117; `v85-f02`, `v85-x08`, D-245). Deferred: 14 (`v120-f01`, `v120-f03`, `v120-f07`, `v120-x01`, D-619; `v118-f03`, `v118-f04`; `v111-x02`, D-555; `v115-f01`; `v116-f01`; `v92-x03`, D-346; `v89-x15`, D-332; `v87-x15`, D-309; `v86-x26`, D-269; `v81-x19`, D-228). Look first: `/resume`, dashboard, and session list in `xai-grok-pager` and `xai-grok-shell` session storage. Title matching grows across 1.0.59, 1.0.60, 1.0.61, 1.0.65, and 1.0.69. Implement the latest rule: exact id, then separator-insensitive title, then fuzzy words, other folders included, current folder first. The usage credit bar shortens so the percentage stays on the row, and a billing URL wraps instead of being cut off (`v80-x05`). Resume-picker errors already use a few sentence shapes, and the note does not name the wording to converge on (`v81-x19`, D-228). An empty session list says "No sessions in this directory", an empty directory listing says "No subfolders", and that line is clipped to the content width (`v81-x25`).

### W9 — Prompt, mentions, and keyboard

Pending: 0. Done: 74 (`v119-x01`; `v118-f05`; `v116-x05`; `v113-f03`, D-590; `v111-f01`, D-556; `v106-x01`; `v101-x09`; `v99-f02`, D-392; `v95-x08`; `v94-x03`; `v93-x06`; `v91-x03`; `v91-f01`; `v90-x08`; `v90-x01`; `v89-x03`; `v88-x42`; `v88-x24`; `v88-x20`; `v88-x16`; `v88-x02`; `v87-x14`; `v87-x08`, D-312; `v87-x06`, D-311; `v86-x37`, D-276; `v86-x34`, D-275; `v86-x23`, D-274; `v50-f05`, D-124; `v50-f09`, D-125; `v50-x06`, D-126; `v50-x36`, D-127; `v51-x14`, D-130; `v51-x19`, D-131; `v51-x62`, D-133; `v51-x78`, D-134; `v52-f02`, D-135; `v54-x14`, D-136; `v63-x01`, D-137; `v63-f01`, D-138; `v67-f02`, D-139; `v68-f02`, D-140; `v71-f01`, D-141; `v71-f05`, D-142; `v71-f10`, D-143; `v71-f11`, D-144; `v73-x05`, D-145; `v74-f02`, D-146; `v74-f05`, D-147; `v74-x02`, D-148; `v74-x27`, D-149; `v75-f02`, D-150; `v75-f03`, D-151; `v75-f09`, D-152; `v75-x10`; `v75-x14`; `v76-f01`, D-153; `v77-f01`, D-154; `v77-x03`, D-155; `v78-f01`, D-156; `v78-f03`, D-157; `v79-f03`; `v79-f04`; `v79-f06`; `v79-x06`; `v79-x14`; `v79-x15`; `v82-f05`, D-233; `v82-x10`; `v84-x05`). Already: 10 (`v112-x25`, D-573; `v106-x02`, D-465; `v103-x06`, D-440; `v51-f12`, D-128; `v51-x11`, D-129; `v51-x29`, D-132; `v85-x12`, D-246). Deferred: 5 (`v120-f06`, D-619; `v113-x06`, D-591; `v100-x01`, D-408; `v99-x12`; `v87-x01`, D-310). Look first: `[ui].vim_mode` and `/vim-mode` already exist (`xai-grok-shared/src/ui_config.rs`, `xai-grok-pager-render/src/appearance/cache.rs`). Kitty protocol code is `xai-grok-pager-render/src/terminal/kitty_keyboard.rs`. Final vim setting is `[keys] vim = "off" | "nav" | "all"`, and the old boolean still loads. `@` picking lives in the pager prompt. `v63-f01` is the Rex OSC 7501 status (D-008); do not also build the skipped single-status `v52-f01`. Ctrl+O copies the latest assistant reply, the markdown `/copy` writes for the newest message, including when an older assistant message is selected. Send-now, the minimal transcript opener, and a pinned upgrade prompt still take that key. Ctrl+Shift+Y and F6 stay the markdown-source copy. Session always-approve is Shift+Tab and `/always-approve`. Dashboard Ctrl+O still toggles the selected row (`v82-f05`, D-233). Up on the top line of a question's text answer moves to the previous option, and a lower line still moves the caret (`v82-x10`). Shift+Enter or Alt+Enter in multiline mode sends a line that ends with a backslash, and that character stays in the text, while bare Enter outside multiline mode still turns it into a newline (`v84-x05`). A bare Enter on a queued follow-up sends that row immediately, including a key repeat, and the next Enter sends the following row with no wait (`v94-x03`, `empty_enter_sends_the_queued_follow_up_immediately`). `v93-x06` stays done. The send-now chord still sends.

### W10 — Transcript, density, and copy

Pending: 0. Done: 82 (`v113-x08`, D-592; `v103-x08`; `v103-x02`, D-441; `v102-x16`; `v102-x10`; `v101-x06`, D-419; `v99-x04`, D-393; `v94-x02`; `v93-x01`, D-352; `v92-f03`; `v90-x02`; `v90-f05`; `v89-x11`; `v89-x08`; `v89-x05`; `v89-f06`; `v88-x22`; `v88-x18`; `v88-x13`; `v88-x11`; `v88-x08`; `v88-f03`; `v87-x18`, D-315; `v87-x09`, D-314; `v87-x05`, D-313; `v86-x42`, D-282; `v86-x41`, D-281; `v86-x40`, D-280; `v86-x39`, D-279; `v86-x33`, D-278; `v86-f01`, D-277; `v50-f01`, D-158; `v50-f06`, D-159; `v50-f10`, D-160; `v50-x04`, D-161; `v50-x24`, D-162; `v51-f04`, D-163; `v51-f18`, D-164; `v51-x28`, D-166; `v51-x35`, D-167; `v51-x43`, D-168; `v51-x93`, D-170; `v51-x104`, D-171; `v52-x05`, D-172; `v52-x14`, D-173; `v53-f01`, D-174; `v59-f03`, D-175; `v59-x06`, D-176; `v60-f02`, D-177; `v67-x01`, D-178; `v67-x02`, D-179; `v68-f03`, D-180; `v70-f01`, D-181; `v72-f02`, D-182; `v72-f04`, D-183; `v73-f03`, D-184; `v73-f05`, D-185; `v73-x02`; `v73-x03`; `v73-x07`; `v73-x10`; `v73-x11`; `v74-f01`, D-186; `v74-f04`; `v74-f07`; `v74-f08`; `v74-x06`; `v74-x07`; `v75-f04`; `v75-f07`; `v75-x17`; `v75-x20`; `v77-x01`; `v78-f02`; `v79-x01`; `v82-f02`; `v82-x12`; `v85-x25`, D-247; `v85-x26`, D-248; `v85-x27`, D-249). Already: 5 (`v118-x02`; `v51-x03`, D-165; `v51-x81`, D-169). Deferred: 1 (`v118-f01`). Subagent rows: a delivered message between subagents is a left-aligned bullet row naming both sides. Same-pair deliveries fold into that row; a different pair stays separate (D-186). Do not build the centered rows skipped under D-007. Compact mode collapses recaps and keeps user-prompt padding and the prompt gap on a tall terminal (`v50-f01`, D-158). Shift+drag beside the scrollbar copies the row text; the thumb is a space, so the selection does not keep a block glyph (`v80-x12`). Enter and Ctrl+F expand or collapse a long user message in the transcript (`v82-f02`). Copied text from a table, a question card, and the fullscreen viewer keeps backticks around inline code (`v82-x12`). A collapsed shell command paints the header only. Opening the command paints the output, and a link there is copied or opened from that text (`v103-x02`, D-441, `collapsed_row_hides_output_links_until_the_command_is_open`). `v93-x01` stays done (D-352). `x` on a queued upgrade retry removes that row's Retrying line (`v103-x08`, `deleting_the_queued_upgrade_retry_with_x_drops_the_retrying_line`). Canceling the row stays `v102-x10`.

### W11 — Headless mode and tools

Pending: 0. Deferred: 1 (`v112-x24`). Done: 57 (`v118-x04`; `v114-x01`; `v108-x09`, D-496; `v104-x05`, D-452; `v100-f01`, D-409; `v94-f01`; `v92-x02`; `v91-x01`; `v90-x11`; `v89-x17`, D-337; `v86-x09`, D-283; `v46-x05`, `v48-x03`, `v48-x05`, `v50-f07`, `v50-x02`, `v50-x16`, `v50-x41`, `v50-x42`, `v50-x43`, `v50-x44`, `v50-x48`, `v50-x49`, `v50-x63`, `v51-x23`, `v51-x71`, `v51-x95`, `v51-x103`, `v51-x109`, `v52-x09`, `v52-x12`, `v52-x18`, `v52-x22`, `v52-x24`, `v52-x27`, `v53-x20`, `v54-x05`, `v62-x01`, `v64-f02`, `v64-x11`, `v74-x20`, `v74-x33`, `v76-x01`; `v82-x06`; `v82-x11`; `v85-x07`, D-250; `v85-x09`, D-251; `v85-x14`, D-252; `v85-x19`, D-253; `v85-x20`, D-254). Already: 9 (`v94-x08`, D-358; `v49-x03`, D-188; `v49-x04`, D-189; `v51-f32`; `v51-x111`; `v52-x01`; `v52-x04`). Look first: Headless entry points in `xai-grok-shell` and `grok agent stdio`. Tool implementations in `xai-grok-tools`. `--allowed-tools` is an alias to add next to the existing `--allowedTools` compat. Cancelling one shell tool call stops that command and leaves the other parallel commands running (D-187). Allow once allows the command on the card and does not remember it for the session (D-188). A self-matching `pkill -f` or `pgrep -f` is refused before the shell starts (D-189). A cancelled turn marks tool calls that never finished as cancelled, so a shell label says Cancelled instead of Ran (`v50-x02`). A prompt piped to stdin runs headless instead of opening the UI (`v50-x16`). Slash commands run regardless of case, so `/COMPACT` and `/compact` are the same command (`v50-x41`). `/context` shows an auto-compact line only when the session reports a threshold (`v50-x42`). A tool call finishes the agent sentence it interrupts, so that text stops asking for redraws (`v50-x43`). A shell tool call still runs when the workspace directory is gone, and a huge output burst stays within a memory ceiling (`v50-x44`). The shell tool description states the output limit the command uses, and a grep glob that contains / is relative to the session directory (`v50-x48`). A compaction line appended after the turn scrolls into view (`v50-x49`). A Read deny written with a leading `./` excludes that path from grep (`v50-x63`). Agent stdio already lists sessions with `session/list` when initialize advertises that capability, and `x.ai/session/list` answers in the `{ result, error }` envelope (`v51-f32`). At the turn limit, headless JSON reports `max_turn_requests`, and an error record does not repeat an `Error:` prefix (`v51-x23`). `grok -p -s` with a session id that already exists prints `Error: Session ID … is already in use.` and does not return a JSON-RPC error (`v51-x71`). A background shell command fails immediately when its working directory does not exist, while a foreground command still runs in a directory that does (`v51-x95`). A malformed agent-stdio request names the method and the reason once, and `x.ai/recap` answers in the `{ result, error }` envelope when the session is missing (`v51-x103`). Compacting a session keeps the context window it already reported, including `/compact` before any message (`v51-x109`). A finished background command stays finished when later output arrives: the stdout route updates the buffer and leaves the task status alone, and a finished shell row stays Ran (`v51-x111`). A grep that times out or cannot run names that failure; a search with no hits still says no matches were found (`v52-x01`). Quitting, and a signal that exits, both call `ProcessScope::kill_all` on the children a shell command enrolled, so a detached command does not keep running (`v52-x04`, `background_child_is_reaped_via_process_scope`). On `grok -p`, an unknown `--effort` level is an error, and a model that does not support reasoning effort prints a warning while the run continues (`v52-x09`). A grep search root or a list_dir directory that cannot be read reports that error instead of an empty result (`v52-x12`). A headless prompt that starts with a UTF-8 byte-order mark is read without that mark, so the mark is not sent and a JSON prompt file still parses (`v52-x18`). A context overflow error compacts and continues the turn: a reported window still compacts only when the estimate exceeds it, and an overflow with no reported window compacts too (`v52-x22`). Three automatic compactions that leave the context over the threshold stop further auto-compacts for the rest of that turn (`v52-x24`). Compact `deny`, `allow`, and `ask` lists in `[permission]` load together with `[[permission.rules]]` in the same section (`v52-x27`). Editing a queued command such as `/compact` is refused, the queued command stays, and the text you typed remains in the prompt (`v53-x20`). A URL in a shell command description stays one link to the full address on every wrapped row (`v54-x05`). `grok -p` waits for the follow-up turn a finished background task starts, and `--background-wait-timeout` exits with an error (`v62-x01`). Auto mode runs a shell command without review only when every command is on the built-in allowlist. Permission rules match the words bash passes to the program (`v64-f02`, D-190). A zsh startup file that aliases `grep` or replaces `run-help` does not drop the rest of the shell snapshot, so the command still runs (`v64-x11`). A headless run stopped by Ctrl-C or SIGTERM still writes the closing JSON record, with `stopReason` `cancelled` and the text gathered so far (`v74-x20`). A larger context window from `/context-window` or a model table stays in effect after idle and after a rate limit, so compaction does not start early (`v74-x33`). A startup function whose body contains an extglob pattern, `!`, or a raw control byte is still defined for the next shell command, and the user's extglob and history-expansion settings are put back after the function is parsed (`v76-x01`). A grep match line draws a tab as spaces, so the text after it stays in the same column on every row (`v80-x02`). Headless `--resume` refuses a blank session id before lookup. Interactive `--resume` with no value still opens the most recent session, and `-c` remains the headless most-recent path (`v82-x06`). A headless session does not make a turn-summary model call. An interactive session still does, including when `grok -p` resumes it (`v82-x11`). Ctrl+C during a running turn drops a queued `/compact` and leaves other queued prompts and commands; that compact does not start when the turn ends (`v85-x14`, D-252). A skill body expands `${ARGUMENTS}` and `${ARGUMENTS[N]}` the same way as the unbraced tokens, and a braced token still suppresses the arguments suffix (`v85-x19`, D-253). Headless plain and json output start a new paragraph after a tool call, and streaming chunks with no tool between them stay joined (`v85-x20`, D-254).

### W12 — MCP, web, images, and browser

Pending: 0. Done: 72 (`v114-x03`; `v108-x21`, D-500; `v108-x06`, D-498; `v108-x05`, D-497; `v104-x02`, D-453; `v102-x05`; `v100-x08`, D-410; `v99-x01`, D-394; `v94-f04`; `v94-f03`; `v92-x05`; `v92-f02`; `v91-x04`; `v90-f02`; `v90-f01`; `v89-x06`; `v89-f04`; `v88-x49`; `v88-x46`; `v88-x23`; `v88-x17`; `v87-x04`, D-317; `v87-x03`, D-316; `v86-x13`; `v46-x02`, `v46-x06`, `v46-x07`, `v48-x04`, `v50-x20`, `v50-x21`, `v51-f03`, `v51-x41`, `v51-x116`, `v52-x15`, `v52-x21`, `v52-x32`, `v53-x02`, `v53-x11`, `v53-x23`, `v54-x11`, `v63-x05`, `v64-x03`, `v64-x10`, `v64-x12`, `v68-f06`, `v68-x04`, `v68-x05`, `v71-f02`, `v71-f03`, `v71-x01`, `v73-x06`, `v75-x06`, `v75-x09`, `v78-x02`, `v79-x07`, `v79-x08`, `v80-x01`, `v80-x07`). Already: 14 (`v108-x18`, D-499; `v49-x02`, `v51-f05`, `v51-x16`, `v51-x18`, `v51-x25`, `v51-x45`, `v51-x50`, `v51-x102`, `v51-x107`, `v71-x02`, `v72-x07`, `v77-x02`). Deferred: 15 (`v113-x09`, D-593; `v112-x29`, D-574; `v110-x24`, D-539; `v94-x10`, D-357; `v93-x03`, D-353; `v88-f02`, D-328; `v51-f08`, `v51-f09`, `v51-f31`, `v51-x17`, `v51-x48`, `v51-x90`, `v51-x113`, `v71-f06`, `v79-f02`). Look first: MCP crate `xai-grok-mcp`. A headless MCP result that carried an image puts that image on the client tool update, in streaming-json and streaming-messages-json, and on the json `images` array when one is present. An interactive session leaves the image off that update (`v92-f02`, `handle_bridge_tool_success_headless_mcp_image_reaches_client`, `headless_mcp_image_results_reach_streaming_and_json`). A tmux-wrapped host-image request is answered by the outermost `grok wrap`. A wrap started with the OSC 52 sink already set forwards that request, bare or tmux-wrapped, and still consumes OSC 52 (`v92-x05`, `wrap_image_request_inside_tmux_runs_handler`, `nested_wrap_forwards_image_request`). There is no shared off switch for both wrap image-paste routes, and nothing on that path reads wrap requirements (`v93-x03`, D-353). Web and image tools in `xai-grok-tools`. Browser/Chrome state in the workspace server. `/imagine` is already a reserved slash name; the new behavior is the bundled-skill fallback when the tool is missing. A folded run of tool searches says `Ran N tool searches`. The count is the searches, not the MCP tools they returned (`v46-x02`). Enter on a video card starts inline playback only when the terminal can show images and ffmpeg is available (`v46-x06`). Otherwise Enter opens the file in the default player, and a missing ffmpeg does not spawn a poster extract (`v46-x07`). An ask rule for a web search, or for a web fetch whose host is already allowed, prompts instead of running on its own (`v48-x04`). A web search still runs under `dontAsk`. An allowlisted fetch does too. A fetch that is not allowed, and image generation, follow `prompt_policy` and matching allow or deny rules before a prompt (`v49-x02`). Searching for a tool name that several MCP servers expose returns every server's copy (`v50-x20`). A settings save re-reads `config.toml` under the config-init lock, so MCP servers and permission rules written by another window stay in the file (`v50-x21`). `/imagine` runs the bundled skill of the same name when `image_gen` is not in the session tool list, and the builtin returns when the tool is (`v51-f03`). A web-fetch approval card already offers always-allow and never-allow for the prompted domain, and the choice is saved in the folder's permission state (`v51-f05`). Chrome profile directories are not in this tree: workspace browser hooks are empty stubs, `xai-grok-tools` has no `browser` feature, and there is no `xai-grok-browser-tools` crate (`v51-f08`). The same stubs are the only session browser path, so there is no shared Chrome process for cookies or storage (`v51-f09`). There is no tab list to restore: `browser_tab_chrome_e2e.rs` is a comment, and nothing resumes browser tabs (`v51-f31`). A bad image from a tool is withheld on the current turn: `read_file` uses `inline_attach_verdict`, and base64 images pulled out of tool text go through `normalize_images`, which drops invalid bytes instead of attaching them. On history load and on compaction replay, `strip_invalid_images` removes invalid tool-result images and replaces an invalid user image part with a text placeholder (`v51-x16`). Nothing in this tree saves a browser-tool screenshot to disk: `xai-grok-browser-tools` is absent, workspace browser hooks are empty stubs, and `browser_screenshot` appears only as an MCP fixture name. Web-fetch image saves are a different tool (`v51-x17`). A rate-limit error shows the server detail, or the plan or team fallback, through `format_rate_limited_user_message`. An image below the vision floor is dropped by `normalize_images_in` before it is decoded (`v51-x18`). A file-manager drop that a terminal pastes as a path is attached by `try_read_dropped_paths` on `Event::Paste`, including a quoted path, a shell-escaped space or parenthesis, and a percent-encoded `file://` URL (`v51-x25`). Ctrl+C while `/mcps` or the block viewer is open still cancels a running turn and closes that overlay (`v51-x41`). A run of screenshots is evicted by `apply_image_budget` before the request crosses the proxy size limit, and a payload-too-large response strips images and retries. An oversized tool result, including a large write, is truncated in place so the turn stays in the history (`v51-x45`). There is no `FetchMcpResource` download tool in the registry. `read_resource` returns the resource bytes in memory and does not write a download path or consult plan mode (`v51-x48`). Slash lookup folds case, so `/IMAGINE` runs the bundled skill while `image_gen` is missing and the builtin once the tool is back (`v51-x50`). The workspace server does not start Chrome: `finalize_session_setup` does not seed a browser, and there is no per-session private profile (`v51-x90`). An MCP name with an extra `__` does not get a server-scope row, and argument lines stay above the real options so a click on them is not a choice (`v51-x102`). Web search and image approval cards offer always-approve mode only to TUI, Pager, and Desktop. Other clients keep their existing rows, and an image card has no separate always-allow choice (`v51-x107`). There is no browser-tab manager to restore or close: `xai-grok-tools` has no `browser` feature, `shutdown_browser_service` is empty, `finalize_session_setup` does not seed a browser, and `browser_tab_chrome_e2e.rs` is only a comment (`v51-x113`). A voice error that already ends with a period or other sentence mark keeps that punctuation when its hint is added to the scrollback. A message without one still gets a single period before the hint (`v51-x116`). An `@` mention covered by a Read deny rule stays in the query, and that file's body is left out of the prompt. An image placeholder for a denied path is removed, and an attached image for that path is dropped (`v52-x15`). A stdio MCP tool reply that contains a raw control character or invalid UTF-8 is repaired and delivered, so the call is not left waiting until it times out (`v52-x21`). A JSON-RPC error from an HTTP MCP tool is that call's result, so `tools/call` is not posted again. A dead session or a protocol-upgrade rejection still reconnects, because the tool did not run (`v52-x32`). `/feedback` stays open, and typing still goes into its draft, when a permission request, a question, or an MCP prompt arrives. Those cards wait until the form closes. A plan approval, a turn-cancel prompt, and a hook block still close the form (`v53-x02`). Parallel MCP prompts stay queued behind the card that is already open. Each one opens with its own message when the card in front closes, and the open request is not cancelled to make room (`v53-x11`). Ctrl+Enter does not choose a row on the stop-subagents panel and does not accept an MCP prompt. Bare Enter still does both (`v53-x23`). A failed MCP tool row keeps each line of the error, and wraps those lines to the width of the row (`v54-x11`). A custom model on a Chat Completions host outside xAI is sent the inline `use_tool` schema, without the file-form `oneOf`, so connecting an MCP server does not fail the turn. xAI chat hosts and the Responses API still advertise the file forms (`v63-x05`). Web search mints the search model's external auth token before the session and a subagent snapshot their config, so the first turn and a child can search when that cache was cold (`v64-x03`). A custom Responses host that starts a web search call before it has an action still delivers the rest of the turn. A missing action is read as a blank search, and a query that arrives later stays (`v64-x10`). A blank prompt grows with the voice preview as the words wrap, up to the box cap. A preview taller than the box keeps the newest rows, and a ghost that does not fit the caret row keeps its newest letters (`v64-x12`). A sent image placeholder in the transcript is green. A placeholder that was only typed, or whose bytes were not sent, is struck through (`v68-f06`). Send Now marks an image that went out and keeps it on that prompt. Rewinding the turn puts the chip back in the composer (`v68-x04`). Resuming a session paints the same marks from the saved prompt and the image chunks that were sent with it (`v68-x05`). An image chip in the prompt uses that same green (`v71-f02`). Hovering an image placeholder in the transcript shows the image that was sent, or why it was not (`v71-f03`). Noctty is not a known terminal. On Windows every brand gets no graphics protocol, and the only image protocols in this tree are Kitty and iTerm2 (`v71-f06`). An image chip in a message stays on one row when the message wraps (`v71-x01`). A single image the server rejects is removed from the stored conversation after that request finishes or fails, and the omit notice is one system line (`v71-x02`, `server_rejected_strip_persists_only_after_completed`). An MCP result whose text already contains the structured JSON is sent once. FastMCP and the official SDK put that JSON in a text block and in `structuredContent`; the second copy is left out (`v72-x07`, `structured_content_inlined_as_text_is_not_duplicated`). A queued image shows as a green chip in the queue pane, on the same paste background as in the prompt (`v73-x06`, `queued_image_chip_uses_the_prompt_green`). A generated image or video path is measured in display columns, so a Chinese, Japanese, or emoji file name fits the row and stays whole. A Windows path keeps that file name too (`v75-x06`, `generated_media_path_fits_the_row_and_keeps_the_file_name`). Cut-off Fetch, Web Search, and MCP output ends with `… +N lines · Enter to view all`, and one hidden line reads `+1 line` (`v75-x09`, `truncated_caps_inline`). An unchanged MCP server stays connected when the session reloads or the server list is updated. Only a server that was added, removed, or edited is restarted (`v77-x02`, `test_update_configs_diff_no_change`). A dropped image is reported as its own session notice. The reason is not written into the user's message, so transcripts and history keep the user's words (`v78-x02`, `dropped_image_notice_stays_out_of_the_user_text`). There is no link-card surface. A link the browser cannot open already becomes a system line and a toast, and an MCP URL elicitation already paints a consent card. The note does not say what a link card draws or which default it flips (`v79-f02`, D-225). macOS screenshot paste is documented as `Ctrl+V` in the tutorial and the image-paste table. Linux stays `Ctrl+V` and Windows stays `Alt+V` (`v79-x07`). A flowchart or state node box breaks on a literal `\n` and on `<br>`, `<br/>`, and `<br />`. An escaped `&lt;br&gt;` stays the text `<br>`. An edge label, a subgraph title, and a sequence header stay on one row, with the break shown as a space (`v79-x08`). Expanding a failed web fetch shows the full reason: a blocked domain, a cross-host redirect, or the fetch error. The collapsed row keeps a short suffix of that same reason (`v80-x01`). A Read header on a narrow row keeps the file name, counting a CJK name in display columns, and cuts the rest with an ellipsis. A video overlay title does the same, and the playback clock stays when the popup is short on width (`v80-x07`). Marketplace component labels say "MCP servers" and "LSP servers". The web-fetch copy hint says "copy URL", and the sign-in copy button says "[copy the URL]" (`v81-x02`). An elicitation card title and its scrollback notice say "MCP server", then the server name (`v81-x22`). A card drawn into a one-row, narrow, or overhanging rect paints only the rows that fit (`v81-x26`). HTTP MCP servers already take static `headers` and `bearer_token_file`. Nothing names `headers_helper` or the command's stdout, so a dynamic header command is not invented (`v88-f02`, D-328). Minimal mode keeps the generated image or video path and leaves out `[Open Image]` and `[Open Video]`, because that mode cannot click. A terminal that can click still shows the button (`v88-x17`, `minimal_mode_media_rows_omit_the_open_button`). A pasted image on the dashboard attaches to the field that received it. A send on the dispatch input does not wait for a peek-reply probe, and a peek reply does not wait for a dispatch probe (`v88-x23`, `pasted_image_attaches_to_its_dashboard_field_without_waiting`). A narrow MCP form card keeps each field name and its value inside the width it draws (`v88-x46`, `narrow_form_keeps_every_field_inside_the_card`). A rejected URL stays on the card when its reason wraps to two rows, and minimal mode sizes that card with the width the text actually wraps at (`v88-x49`, `rejected_url_stays_visible_when_the_reason_wraps`). On `/mcps`, `i` on a hosted connector asks to re-authenticate and choose fresh permissions, and `y` confirms the connector that was selected when the prompt opened (`v90-f02`, `mcp_reauth_hosted_i_then_y_chooses_fresh_permissions`).

### W13 — Update, install, and sign-in

Pending: 0. Done: 66 (`v113-x18`, D-598; `v113-x12`, D-597; `v113-x11`, D-596; `v113-x04`, D-595; `v110-x08`, D-542; `v110-x05`, D-541; `v110-f03`, D-540; `v109-x22`, D-515; `v108-x26`, D-502; `v108-x08`, D-501; `v107-x10`, D-475; `v107-x06`, D-474; `v107-x04`, D-473; `v107-x02`, D-472; `v106-x07`; `v106-x05`; `v106-x03`; `v102-x01`; `v94-x09`; `v94-x04`; `v90-x04`; `v90-x03`; `v89-x16`; `v89-x13`; `v88-x36`; `v88-x34`; `v88-x33`; `v88-x32`; `v88-x29`; `v86-x38`). Already: 15 (`v113-x03`, D-594; `v112-x13`, D-576; `v110-x22`, D-544; `v94-x07`, D-359). Deferred: 15 (`v115-x01`; `v119-x04`; `v112-x02`, D-575; `v110-x11`, D-543; `v107-x01`; `v107-x03`; `v109-f01`; `v109-f02`; `v109-f04`; `v111-x04`; `v112-x01`; `v112-x11`; `v112-x26`; `v112-x30`; `v93-x04`, D-354). There is no pasted-key request that treats a transient timeout as terminal. A failed sign-in in minimal mode paints only the error message, in red (`v88-x29`, `failed_sign_in_shows_only_the_error_in_red`). Device sign-in shows the code on its own row and "Make sure your browser shows this code." on the next row (`v88-x32`, `device_sign_in_shows_the_code_then_its_caption`). Before the flow type is known, minimal sign-in says Connecting… and does not claim a browser is opening (`v88-x33`, `sign_in_start_says_connecting_until_the_flow_is_known`). Sign-in sentences wrap on word boundaries, and a word wider than the row breaks on display columns (`v88-x34`, `sign_in_text_wraps_on_a_narrow_terminal`). When a terminal that confirms the Kitty keyboard protocol did not enable it this session, `/doctor` says the protocol is not in use (`v88-x36`, `confirmed_keyboard_protocol_not_in_use_is_reported`). Look first: `xai-grok-update` and login in `xai-grok-auth`. Installer scripts under `crates/codegen/xai-grok-pager/scripts/`. Do not replace a good local binary with an empty or failed download. `grok inspect` and the MCP doctor name the file that declares each MCP server. A project `config.toml`, a parent `.mcp.json`, and a Cursor project file keep that path (`v46-x01`, `project_definitions_keep_their_declaring_file`). After login, a refused prompt returns to an empty composer and is not sent. A draft already in the composer stays (`v48-x06`, `auth_complete_restores_refused_prompt_for_manual_resend`). `grok doctor` names the config file or setting that stops startup, instead of reporting 0 issues (`v50-x38`, `a_config_file_that_blocks_startup_is_an_issue`). `/doctor fix` opens its confirmation card on Cancel, so Enter does not edit shell or tmux config (`v50-x40`, `doctor_fix_confirmation_opens_on_cancel`). `grok -p` sends the external-provider login when no login is stored, so the shell runs `auth_provider_command`. A browser login is still refused (`v51-f29`, `headless_sends_provider_login_when_no_login_is_stored`). A sign-in failure is one plain sentence that names the next step. A token-exchange dump, a URL, and an HTTP body are not shown (`v51-x12`, `authenticate_failure_is_plain_english_with_a_next_step`). A directory left by an interrupted `git clone` is removed before the next clone, so `grok plugin install` can retry (`v53-x14`, `clone_replaces_a_partial_directory_left_by_an_interrupted_clone`). A failed `println!` or `eprintln!`, including a closed pipe, a permission error, or a full disk, ends `grok update` and `grok login` instead of aborting (`v62-x05`, `closed_or_unwritable_print_panics_are_stdio_failures`). `grok doctor` and `/doctor` name a leftover `[ui] vim_mode` and a retired `[ui] simple_mode`, with the file that still sets them (`v69-x02`, `leftover_vim_mode_and_retired_simple_mode_are_named`). An automatic update that fails to start is not downloaded again until a newer version is published, and each launch says to run `grok update` (`v73-f04`, `the_same_failed_version_is_not_retried`). On `/mcps`, `c` copies the sign-in URL shown with `[copy the url]` (`v74-f03`, `managed_connectors_wait_c_copies_the_sign_in_url`). `!` mode Tab completion offers a command that is a symlink to an executable, and skips a symlink to a directory or to a non-executable file (`v74-f06`, `scan_includes_executable_symlinks`). `grok update` does not enter a configured sandbox unless this process is already confined (`v74-x05`, `update_skips_sandbox_unless_already_confined`, D-194). `grok logout` waits out another process's refresh and deletes the saved sign-in, and a refresh does not write that sign-in back (`v74-x08`, `logout_deletes_auth_after_a_held_refresh_lock`). A process already inside the sandbox does not start an update, and says to run `grok update` outside it (`v74-x12`, `sandbox_blocks_auto_update`, D-195). Ctrl+U on the welcome screen still arms the usual exit deadline, so teardown cannot hang after the update (`v74-x13`, `quit_for_update_still_arms_the_exit_deadline`). A same-version reinstall downloads beside the live binary and deletes only that copy when the check fails (`v74-x14`, `failed_same_version_reinstall_keeps_the_live_binary`). The downloaded build is smoke-tested before `grok` and `agent` are replaced (`v74-x15`, D-196). An empty download is not promoted onto the installed `grok` and is not reported as success (`v74-x17`, D-197). Minimal mode paints "Sign-in failed" in the error color (`v74-x32`, `failed_sign_in_wraps_on_a_narrow_row`, D-198). `grok update --channel` refuses an npm install of `bin/grok` and prints the `npm i -g` command for that channel (`v78-x03`, `npm_channel_switch_explains_the_npm_steps`). A Homebrew `grok-build` cask updates with `brew upgrade --cask grok-build`. A channel switch names `brew uninstall --cask grok-build` and the installer for that channel (`v78-x04`, `homebrew_cask_update_and_channel_switch_show_brew_commands`). CLI success lines drop a trailing period, including enable and disable, memory cleared, a trace upload, applied managed configuration, a channel switch, and already up to date (`v81-x17`). CLI tables cut wide text on display columns and end that cut with `…`, and progress lines use the same mark (`v81-x23`, `session_summary_stays_within_display_columns_and_uses_one_ellipsis`, `wide_names_stay_in_the_column_and_end_with_ellipsis`, `source_path_column_keeps_wide_text_from_pushing_status`). `grok update` from another copy runs the self-updating build in `$GROK_HOME/bin` when that build is a non-empty executable. Homebrew and WinGet stay on their own commands (`v82-f01`, D-235). A follow-up click after trusting a folder or accepting consent does nothing until the next welcome frame, because that frame is what the click was aimed at (`v83-x02`, D-240). When `grok update` starts from a different copy, it names that copy, continues with the installed build, and says to run that build next (`v84-x02`). `grok inspect` counts inline plugin hooks and the MCP servers in that manifest, and skips an inline server that does not parse (`v85-f05`, D-255). `grok update` stops waiting on cleanup when the process scan does not finish within two seconds (`v85-x15`, D-256). `grok inspect` leaves out plugin hooks from an untrusted project plugin and repo-local LSP servers, and still lists a trusted plugin (`v85-x28`, D-257). A terms notice armed before the account is known clears once that account arrives and its stored answer matches (`v90-x03`, `terms_notice_disappears_once_the_matching_account_is_known`). Account, tier, and access gate from a sign-in that finishes after the first frame are still applied (`v90-x04`, `slow_sign_in_applies_account_tier_and_gate_after_the_first_frame`). A rejected login is not refreshed again when the wall clock jumped ahead after this process first saw that issuance and the adjusted mint age is still inside two minutes (`v106-x03`, `fresh_mint_guard_skips_idp_when_clock_jumped_ahead`). A clock stepped far back, and a mint that is old on both clocks, still refresh once. A sign-in still waiting on the browser finishes when another process writes a compatible non-expired login (`v106-x05`, `sign_in_finishes_when_another_process_writes_a_fresh_login`, `unsigned_sign_in_finishes_from_a_sibling_login`). The login already held, an expired token, and a legacy web login stay on the browser path. A held login is dropped when another terminal removes `auth.json`, and it is not served after the clock steps back more than two minutes (`v106-x07`, `reloader_clears_held_login_when_auth_file_is_removed`, `held_login_is_not_served_after_the_clock_steps_back`). A jump ahead still keeps that login.

### W14 — Pager and remaining bug fixes

Pending: 0. Done: 251 (`v116-x04`; `v116-x03`; `v116-x02`; `v114-x04`; `v114-x02`; `v113-x17`; `v113-x16`, D-601; `v113-x14`; `v113-x10`; `v113-f04`, D-599; `v112-x28`, D-578; `v111-x09`; `v111-x01`, D-557; `v110-x13`; `v110-x10`; `v110-x09`; `v110-f01`; `v109-x24`, D-523; `v109-x19`; `v109-x16`, D-521; `v109-x10`, D-520; `v109-x08`, D-519; `v109-x05`, D-518; `v109-x02`, D-517; `v109-f03`, D-516; `v108-x15`, D-504; `v108-x07`, D-503; `v107-x11`; `v107-x05`; `v106-x09`; `v106-x06`; `v104-x01`, D-454; `v103-x01`; `v102-x17`; `v102-x15`; `v102-f01`; `v101-x07`, D-422; `v101-x03`, D-421; `v101-f01`, D-420; `v100-x07`, D-412; `v100-x04`, D-411; `v99-x13`, D-399; `v99-x09`, D-398; `v99-x07`, D-397; `v96-x01`; `v95-x06`; `v90-x19`; `v89-x14`; `v89-x01`; `v89-x09`; `v88-x48`; `v88-x47`; `v88-x44`; `v88-x40`; `v88-x31`; `v88-x27`; `v88-x26`; `v88-x10`; `v88-x09`; `v88-x06`; `v88-x04`; `v88-x03`; `v87-x17`, D-324; `v87-x16`, D-323; `v87-x13`, D-322; `v87-x12`, D-321; `v87-x07`, D-319; `v87-x02`, D-318; `v86-x44`, D-304; `v86-x43`, D-303; `v86-x36`, D-302; `v86-x35`, D-301; `v86-x30`, D-300; `v86-x27`, D-299; `v86-x25`, D-298; `v86-x24`, D-297; `v86-x20`, D-296; `v86-x19`, D-295; `v86-x17`, D-294; `v86-x16`, D-293; `v86-x15`, D-292; `v86-x14`, D-291; `v86-x12`, D-290). Already: 26 (`v113-x05`, D-600; `v105-x02`, D-457; `v99-x05`, D-396; `v93-x02`, D-355; `v88-x50`, D-330; `v87-x11`, D-320; `v54-x03`, D-214; `v52-f05`, D-213; `v51-x114`, D-212; `v51-x94`, D-211; `v51-x39`, D-210; `v51-x33`, D-209; `v51-x09`, D-208; `v51-x08`, D-207; `v51-f20`, D-206; `v51-f06`, D-204; `v50-x17`, D-203; `v50-x07`, D-202; `v50-x05`, D-201; `v50-f04`, D-199). Deferred: 45 (`v115-x04`; `v115-x03`, D-610; `v112-x07`, D-577; `v111-x23`, D-559; `v111-x10`, D-558; `v109-x25`, D-524; `v109-x18`, D-522; `v102-x13`, D-433; `v99-x15`, D-400; `v99-x03`, D-395; `v99-x06`; `v99-x11`; `v109-x11`; `v109-x15`; `v109-x17`; `v110-x12`; `v110-x16`; `v110-x18`; `v110-x23`; `v111-f03`; `v111-f04`; `v111-x12`; `v111-x13`; `v111-x16`; `v111-x18`; `v111-x20`; `v111-x21`; `v112-f01`; `v112-f04`; `v112-x05`; `v112-x09`; `v112-x10`; `v112-x20`; `v112-x22`; `v112-x27`; `v116-x01`; `v117-x01`; `v93-x05`, D-348; `v88-x57`, D-331; `v88-x37`, D-329; `v70-f02`, D-217; `v51-f07`, D-205; `v50-f08`, D-200; `v81-x29`, D-230; `v84-x03`, D-243). Skipped: 1 (`v82-f03`, D-224). A subagent transcript keeps one "Worked for" line for the turn that just finished, and the subagent row still shows the Session ID (`v93-x02`, D-355). A limit-hit model switch has no label to show, because that switch is not in this tree (`v88-x57`, D-331). A click on the tasks search or filter row does not select a hidden task (`v88-x50`, D-330, `status_row_click_does_not_select_a_hidden_task`). A filter stays up when the task list changes without changing length, and rows that no longer match disappear (`v88-x48`, `filter_update_keeps_the_bar_and_drops_stale_rows`). A click in a scrolled Tasks pane selects the task painted on that row, and the up arrow does not (`v88-x47`, `scrolled_tasks_click_selects_the_row_under_the_pointer`). Keys in a filtered Tasks pane act on the highlighted row (`v88-x44`, `filtered_tasks_keys_follow_the_highlighted_row`). Filtering the Tasks pane keeps each matching row's icon, elapsed time, and buttons on that row (`v88-x40`, `filtered_tasks_row_keeps_its_icon_time_and_buttons`). A limit-box model switch has no settings payload to apply (`v88-x37`, D-329). A clipped minimal status or info row ends with an ellipsis, and transcript progress says Rendering (`v88-x31`, `narrow_status_and_info_rows_end_with_an_ellipsis`). Welcome rows on a light theme use a lighter selection band and a lighter hover band (`v88-x27`, `light_welcome_rows_use_lighter_selection_and_hover`). When Windows blocks the microphone, voice dictation says to turn access on under Settings → Privacy & security → Microphone (`v88-x26`, `windows_blocked_microphone_names_the_settings_page`). Persona badges use a different color per scope, and an agent with no tools or prompt extension says (empty) (`v88-x10`, `persona_badges_follow_scope_and_empty_fields_say_empty`). A narrow tasks row keeps the status icon clear of buttons and the timer (`v88-x09`, `narrow_tasks_row_keeps_buttons_and_timer_off_the_status_icon`). A narrow welcome bar shortens the branch before the current folder (`v88-x06`, `narrow_welcome_bar_shortens_the_branch_before_the_folder`). Selecting a multi-line persona field highlights every row, and the collapsed instructions hint counts the lines that were not shown (`v88-x04`, `selected_multiline_field_highlights_every_row_and_counts_hidden_lines`). Tokyo Night's unfocused input border is `#323E64`, dimmer than the focused border (`v88-x03`, `tokyonight_unfocused_input_border_is_dimmer_than_the_focused_border`). Look first: `/plugins` counts only skills that stay inside the plugin and says how many were skipped because they link outside (`v70-x01`, `skill_counts_skip_a_symlink_that_leaves_the_plugin`, `plugin_fields_name_skills_skipped_for_outside_links`, D-218). There is no `[[experiments]]` table or `GROK_DISABLE_EXPERIMENTS` switch in this tree (`v70-f02`, D-217). `[ui] simple_mode` does not change input mode or focus. A new session opens on the prompt (`v69-x01`, `new_agent_ignores_simple_mode_and_opens_on_the_prompt`, D-216). The Shift+Tab mode banner paints Agent in the primary text color, Plan in the plan accent, and Ask in the success accent. Other names stay in the secondary color (`v68-f04`, `mode_switch_banner_paints_agent_plan_and_ask_in_their_own_colors`, D-215). `DISABLE_TELEMETRY` and `DISABLE_ERROR_REPORTING` turn telemetry and crash reports off for any non-empty value, including `0` and `false`. A `GROK_TELEMETRY_ENABLED` or `GROK_ERROR_REPORTING` value that cannot be read also counts as off. A requirements pin still wins (`v65-x02`, `non_empty_disable_env_and_unreadable_opt_in_turn_reports_off`). `grok --help` lists each command and option with a one-line summary, and `grok help -h` or `grok help --help` prints the help command's own help (`v65-f04`, `help_gives_each_command_and_option_a_one_line_summary`, `help_command_dash_h_and_dash_dash_help_print_its_own_help`). On macOS, the first modifier-key check skips CoreGraphics when there is no GUI session, such as over SSH (`v64-x09`, `modifier_check_without_a_gui_session_does_not_read_flags`). A `[model.*]` table with no context window takes the window and API of another table that sends the same model, instead of the 200,000-token fallback (`v64-x08`, `model_table_without_a_context_window_uses_the_sibling_window_and_api`). External OpenTelemetry export keeps sending logs and metrics when `OTEL_EXPORTER_OTLP_COMPRESSION` is `gzip` or `zstd` (`v64-x07`, `http_exporters_build_when_otlp_compression_is_gzip_or_zstd`, `grpc_exporters_build_when_otlp_compression_is_gzip_or_zstd`). A new session that fails to start puts what you typed back in the prompt you return to (`v64-x02`, `failed_new_session_puts_typed_text_on_the_agent_you_return_to`, `failed_worktree_session_puts_typed_text_on_the_agent_you_return_to`). `/fork` keeps the parent session's model and effort when Grok was started with `-m` or `--effort` (`v63-x04`, `fork_keeps_the_parent_model_and_effort_when_started_with_cli_flags`). A plan review at the end of a turn waits until an open `/feedback` dialog, question, tool prompt, or queued-prompt edit closes (`v63-x02`, `post_turn_plan_review_waits_until_the_open_surface_closes`, `closing_a_tool_prompt_opens_the_waiting_plan_review`). Enter on a highlighted slash command with optional arguments runs that command, and Tab still leaves the argument separator (`v62-x03`, `enter_on_a_highlighted_optional_arg_command_runs_it`, `tab_on_a_highlighted_optional_arg_command_keeps_the_trailing_space`, `enter_on_a_highlighted_required_arg_command_keeps_the_trailing_space`). Copying a code block or a whole reply keeps its original tabs, and the painted lines still show those tabs as spaces (`v59-x07`, `copying_a_code_block_or_reply_keeps_original_tabs`). An invalid `SENTRY_DSN` leaves crash reporting off and does not stop startup (`v59-x05`, `invalid_sentry_dsn_does_not_crash_startup`). A failed file read opens and shows the rest of the failure (`v54-x13`, `failed_file_read_expands_to_show_why`). `[skills].ignore` hides a symlinked `SKILL.md` by the folder that holds the link (`v54-x12`, `filter_skills_ignores_a_symlinked_skill_md_by_the_folder_that_holds_it`). Startup does not wait on a tmux server named by `TMUX` after that server has stopped (`v54-x10`, `stopped_tmux_server_skips_server_queries_and_keeps_version`). Links in a herdr pane are OSC 8 hyperlinks, so the pane can open them (`v54-x07`, `herdr_pane_reports_native_osc8_so_links_are_clickable`, `herdr_pane_emits_clickable_links`). A corrupt active-sessions registry is backed up, readable session rows are kept, and a new session still registers (`v54-x04`, `corrupt_registry_keeps_a_backup_salvages_rows_and_still_registers`). A prompt sent while a session is resuming at startup leaves the composer, waits, and is sent once the session loads (`v54-x03`, `prompt_sent_while_startup_resume_loads_is_queued_then_sent`, D-214). A write approval shows `unreadable` for a binary file or a file that cannot be read (`v54-x02`, `write_approval_old_text_says_unreadable_for_binary_and_unreadable_files`). Typing an exact guide title or picker name is the only `/docs` suggestion, and that choice opens it (`v53-x21`, `typed_docs_target_is_the_exact_guide_or_picker`). A failed directory listing opens and shows the rest of the failure (`v53-x18`, `failed_directory_listing_expands_to_show_why`). Two windows writing the same session each keep every usage turn (`v53-x17`, `two_windows_keep_every_usage_turn`). When color is off, an edit diff marks a removed line with `-` and an added line with `+` (`v53-x16`, `colorless_edit_diff_marks_removed_and_added_lines`). `/feedback` Drafts still lists a valid draft when another saved draft cannot be read, and that file is left unchanged (`v53-x12`, `list_keeps_valid_drafts_when_one_saved_draft_is_invalid`). A wrapped URL in a tool header links to the full address on every row (`v53-x06`, `wrapped_url_in_a_tool_header_links_the_full_address_on_every_row`). `grok --help` and `grok --version` read the channel cache without creating a `.grok` folder (`v53-x05`, `cached_stable_version_does_not_create_a_missing_grok_folder`). `/fork` is refused while an approval request is open, and that request stays unanswered (`v53-x04`, `fork_while_an_approval_is_open_is_refused`). A persistent shell still runs the command when restoring its saved state fails (`v53-x03`, `failed_state_restore_still_runs_the_command`). A multi-file edit names how many other files changed. A repeated path counts once (`v53-f06`, `multi_file_edit_shows_how_many_other_files_changed`). An approval card closes the block viewer so the card is on screen (`v52-x29`, `approval_card_closes_the_block_viewer`). A project rules file that resolves outside the git root, or outside the workspace when there is no git root, is skipped. An inside rule still loads (`v52-x26`, `project_rule_that_resolves_outside_the_root_or_workspace_is_skipped`, `check_path_skips_a_rule_that_resolves_outside_the_git_root`). A leader reconnect registers the model a successful switch kept, not the model from process start (`v52-x16`, `reconnect_registers_the_model_a_successful_switch_kept`). A cancelled terminal command keeps the command on the collapsed row, including when a description is the title (`v52-x13`, `cancelled_collapsed_row_shows_the_stopped_command`). `grok inspect` stays quiet for a boolean pin that only `requirements.toml` accepts (`fail_closed`, `features.image_edit`, `ui.disable_bypass_permissions_mode`) when that key is absent from the other layers. The same key in a user, managed, or system-managed file still warns, and a non-boolean value still warns (`v52-x07`, `requirements_only_pins_do_not_warn_when_the_user_file_omits_them`). Everything that did not match a feature wave. `/export` and `/copy` to a path that is already a file refuse and leave that file unchanged (`v52-x03`, `export_and_copy_refuse_to_overwrite_an_existing_file`). A `/model` switch in a live session leaves the footer and the saved default until the switch succeeds (`v52-x02`, `failed_model_switch_leaves_the_footer_and_saved_default`). A command status-line script receives the prompt id and `turn.started_at_ms` on stdin only while that turn is running (`v52-f05`, `command_payload_has_the_prompt_id_and_start_only_while_the_turn_runs`, D-213). A project skill under a nested directory is labeled with that directory, such as `packages/app/.grok/skills`, on the skills row and in the slash menu. A skill at the worktree root stays `repo`, and a skill in the start folder stays `local` (`v51-x118`, `nested_project_skill_label_names_the_package`, `nested_project_skill_row_names_the_package`, `nested_project_skill_badge_names_the_package`). A fast model name in the footer is the catalog or served name. The only parentheses are the reasoning effort, so `Fast` is not wrapped into `(Fast)` a second time (`v51-x114`, `fast_model_footer_does_not_wrap_fast_in_parentheses`, D-212). Only a slash command at the start of a message triggers a skill. A later `/name` stays ordinary text (`v51-x112`, `only_a_leading_slash_command_triggers_a_skill`). An `rm` or `rmdir` matches a `Bash(rm …)` ask or deny rule after `..` is collapsed and after a symlinked working directory is resolved (`v51-x106`, `rm_rules_match_dotdot_and_symlinked_cwd`). Editing a queued prompt takes a removal version from the reconciled queue mirror. A pane that still lists a row the mirror dropped does not delete it, and a builtin save uses the mirror version instead of the stale pane version (`v51-x99`, `stale_pane_builtin_edit_does_not_remove_missing_mirror_row`, `stale_pane_delete_while_editing_does_not_guess_version_zero`, `edited_builtin_removal_uses_mirror_version_not_stale_pane`). A short terminal keeps dialogs such as /feedback on screen by giving back vertical margin until the box is tall enough to draw (`v51-x87`, `short_terminal_still_shows_the_feedback_dialog`, `short_terminal_keeps_a_dialog_tall_enough_to_draw`). A narrow /feedback dialog wraps a draft row so the full title stays visible, and wraps discard and delete questions so the prompt and the y/n answers stay readable (`v51-x85`, `narrow_feedback_dialog_shows_the_full_draft_title`, `narrow_feedback_dialog_wraps_confirm_prompts`). An invalid `[model_providers.<id>]` table fails startup and names that table instead of skipping it (`v51-x84`, `invalid_model_provider_table_fails_startup`). A stalled model connection says `Connection stalled` and tells you to check the network (`v51-x83`, `formats_idle_timeout_without_status`). A per-session system prompt override uses only that session's rules, not rules left on the process by another session (`v51-x82`, `session_prompt_override_uses_only_that_sessions_rules`). A slash-command notice typed while an agent reply is still streaming is added below that reply and does not page-flip over it (`v51-x77`, `slash_notice_during_a_streaming_reply_does_not_page_flip`). Number keys on a multi-select question toggle answers and leave the card open until Enter submits (`v51-x76`, `number_keys_toggle_multi_select_without_submitting`). `--system-prompt` replaces the agent prompt and still appends the rules from `--append-system-prompt` (`v51-x74`, `system_prompt_override_keeps_append_rules`). A collapsed Search, List, Fetch, or MCP row keeps the Windows file name and shows the failure or cancel on that row (`v51-x73`, `collapsed_rows_keep_the_file_name_and_the_failure`, `shorten_path_keeps_the_windows_file_name`). List, Read, and Open of memory state keep one SQLite snapshot across a concurrent v2 hardening migration, so a commit between statements no longer fails those reads (`v51-x70`, `list_and_exclusion_reads_survive_concurrent_hardening_migration`). Enter on a hidden command such as `/cd` runs that command instead of accepting a near-match skill (`v51-x61`, `hidden_cd_enter_runs_the_command_instead_of_a_near_skill`). A failed `/feedback` status wraps inside the dialog, so the full message stays inside the border (`v51-x53`, `failed_feedback_status_wraps_inside_the_dialog`). `/delete` with extra text shows an error and does not delete the session (`v51-x52`, `delete_with_extra_text_is_an_error`). Turning bypass off without naming a session clears always-approve on every open session and tells the shell, so those sessions prompt again (`v51-x51`, `turning_bypass_off_without_a_session_restores_prompts_on_every_open_session`). `/find` scrolls to the wrapped row that holds the current match, so a hit on a later wrap of the same line is not left at the start of that line (`v51-x47`, `reveal_scrolls_to_the_wrapped_row_of_the_current_match`). A markdown file under `commands/` is advertised under its own file name, so completion shows `/deploy` rather than `/commands` (`v51-x39`, `command_file_name_derivation_with_and_without_frontmatter`, D-210). A write approval diff includes the file already on disk, so the card shows what the write will replace (`v51-x38`, `write_approval_old_text_keeps_the_file_that_will_be_replaced`). A skill in the directory grok was started in is local, including inside a git repo, and a skill at the repo root stays repo (`v51-x33`, `skill_in_the_start_folder_is_local_inside_a_repo`, D-209). A legacy WebLogin failure keeps the `grok update`, `grok logout`, and `grok login` guidance in full, and that banner replaces the shortened turn line (`v51-x32`, `format_acp_error_keeps_legacy_auth_hint_in_full`). A feedback send shows `Sending feedback…` before the POST returns, and a failed send says `Couldn't send feedback` once (`v51-x30`, `feedback_send_shows_sending_before_the_result`). Comments added while a plan revision runs stay on the next review and are sent with the approval (`v51-x26`, `exit_plan_mode_keeps_comments_added_while_a_revision_runs`). A clear-screen code in command output leaves the lines already printed (`v51-x21`, `clear_screen_keeps_the_command_output`). Opening the queue with Up scrolls the selected follow-up into the three-row pane (`v51-x20`, `up_scrolls_the_selected_follow_up_into_view`). An open `/find` recounts matches as a reply or command output streams in, and the current hit stays put (`v51-x15`, `refresh_content_counts_new_matches_and_keeps_the_current_hit`). Logging out cancels the running turn on each local session and leaves the session open (`v51-x13`, `logout_cancels_running_turns_on_resident_sessions`). A model-call retry shows `Retrying (attempt N)...` on the status row, with the failure headline when there is one, instead of `Waiting…` (`v51-x09`, `retry_activity_label_uses_request_failure_headline`, D-208). A background wake keeps the session mode, and a plan or mode change that turn requests still applies (`v51-x08`, `a_synthetic_turn_inherits_plan_mode_instead_of_ending_it`, D-207). A session opened with an empty model list uses the public Auto id `auto` for the current model and the sampling request, for both session and API-key accounts (`v51-x07`, `session_without_a_model_list_uses_the_public_auto_id`, `session_without_a_model_list_reports_the_public_auto_id`). A failed search keeps the pattern from its title or its output instead of showing an empty `Search ""` (`v51-x06`, `failed_search_keeps_the_original_pattern`). The follow indicator stays hidden when only the trailing gap and pin-reserve pad sit below the viewport (`v51-x05`, `follow_indicator_hides_when_only_padding_is_below`). A message typed on an approval is a follow-up in the text the model reads (`v51-f33`, `followup_message_tells_the_model_it_is_a_follow_up`). An interactive session prompt names `~/.grok/docs/user-guide/` so the agent can read it for usage questions (`v51-f20`, `interactive_renders_shell_prefix_tip_and_user_guide`, D-206). Home and End on the `/feedback` Drafts tab jump to the first and last draft (`v51-f10`, `home_and_end_jump_to_the_first_and_last_draft`). A request form that types a password or a card number into a page is not in this tree (`v51-f07`, D-205). Slash completion updates while the menu is open when a skill is added or its text changes (`v51-f06`, `sync_acp_commands_updates_registry_and_refreshes`, D-204). A Chat Completions stream that closes after partial text without a finish reason fails as a retry instead of completing that partial answer (`v50-x61`, `stream_without_a_finish_reason_is_retried_instead_of_partial_output`). Discarding a selected file uses a literal path, so a similar name is not reverted or deleted (`v50-x59`, `discard_selected_file_leaves_a_similar_name`). Starting a session with durable rewind checkpoints on does not panic when that startup runs on a local task set (`v50-x55`, `new_session_rehydrate_does_not_panic_on_a_local_set`). A merge or rebase conflict stays in the changes list (`v50-x54`, `merge_and_rebase_conflicts_stay_in_the_changes_list`). `grok -w` creates a worktree from a repository whose git directory lives outside the checkout, including from a subdirectory, and refuses a directory that is not a repository or a repository with no commits before creating anything (`v50-x47`, `separate_git_dir_worktree_creates_and_empty_or_nongit_sources_are_refused`). A prompt is refused when the session directory is gone, and that directory is not recreated (`v50-x46`, `send_prompt_fails_immediately_when_the_working_directory_is_gone`). A log line is colored only on a terminal when `NO_COLOR` is unset, so a file and `NO_COLOR` stay plain text (`v50-x45`, `log_lines_stay_plain_for_a_file_and_under_no_color`). A recap under a pinned prompt scrolls into view (`v50-x39`, `recap_below_a_pinned_prompt_scrolls_into_view`). A feedback send thanks only after the report is accepted, and a failure names the reason once (`v50-x37`, `feedback_failure_notice_keeps_one_send_prefix`). A bare `/model` switch keeps the current effort when the new model offers it (`v50-x35`, `bare_model_switch_keeps_the_current_effort`). A small configured `max_request_bytes` stays the request ceiling, so the body does not grow up to the 12 MiB floor (`v50-x34`, `small_request_cap_keeps_the_body_under_the_limit`). Tab characters in a command's output stay in the text shown to the model (`v50-x31`, `command_output_keeps_tabs_for_the_model`). A model draft in `/feedback` lists its stored title, so the row is not the details heading (`v50-x26`, `model_draft_row_shows_the_stored_title`). An admin `[cli] use_leader = false` keeps `--leader` from starting a leader (`v50-x19`, `admin_pin_false_blocks_the_leader_flag`). An admin `[features] title_refresh = false` stays off when `GROK_TITLE_REFRESH` is set (`v50-x17`, `apply_requirements_pins_title_refresh_over_the_environment`, D-203). The terminal title shows "Action Required" when any session, including one that is not on screen, is waiting on approval (`v50-x15`, `background_session_waiting_on_approval_sets_the_title`). `grok --cwd a` anchors that relative directory to the launch directory before changing into it, so the session does not open inside `a/a` (`v50-x14`, `relative_cwd_is_the_launch_child_not_a_nested_copy`). Closing a busy tab clears prompts waiting behind the turn, so they are not sent when that turn ends (`v50-x13`, `closing_a_busy_tab_clears_queued_prompts_instead_of_sending_them`). `/loop` and `scheduler_create` accept a minute interval written as `5分` instead of crashing on that character (`v50-x11`, `non_ascii_minute_interval_parses`, `run_with_cjk_minute_interval_shows_minutes`). A failed file write leaves the previous contents; the new bytes replace the file only after they are written (`v50-x10`, `preserving_file_write_leaves_previous_contents_when_the_write_fails`). A session line larger than 4 MiB is delivered; the reader allows 64 MiB (`v50-x07`, `a_line_past_four_mib_stays_connected`, D-202). A stalled model call retries before the turn fails, and fails once that budget is spent (`v50-x05`, `idle_timeout_first_failure_requests_resubmit`, D-201). Long errors in `/usage` and `/session-info` wrap to the modal width (`v50-x03`, `long_errors_wrap_in_usage_and_session_info`). Live preview pins that record an app behind a URL are not in this tree (`v50-f08`, D-200). A cancel names one in-flight response and leaves the others running (`v50-f04`, `cancel_one_request_leaves_the_other`, D-199). A long branch on a narrow header abbreviates with an ellipsis and a click still copies the full name (`v50-f03`, `long_branch_names_abbreviate_on_a_narrow_header`). Clicking the git branch in the header copies the full name, including the part the row clips (`v50-f02`, `clicking_the_git_branch_copies_the_full_name`). `/rewind` lists the prompts you typed and skips automatic runtime turns (`v48-x01`, `rewind_points_list_only_prompts_the_user_typed`). A model-switch response refreshes the displayed model list and sets the context window from that response (`v47-f01`, `reported_model_state_updates_the_displayed_list_and_window`). Client rules from session start stay in the rebuilt system prompt (`v46-x03`, `rebuilt_prompt_keeps_client_rules_from_session_start`). A cancel-turn prompt on a very short terminal, or after a shrink, draws only the rows that fit and does not write past the panel (`v79-x16`). A pending todo draws `□` through `pending_mark`. On a legacy Windows console that helper draws `-`, a character the raster font has (`v80-x04`, `pending_todo_prefix_uses_the_pending_mark`, `legacy_row_marks_are_one_column_and_drawable`). Search status on the list-pane bottom bar, including the tasks pane, sits on the right edge by display columns, and a scheduled-task prompt preview stays within 60 display columns and ends with `…` (`v81-x01`, `search_status_with_wide_query_sits_on_the_right_edge`, `scheduled_unicode_prompt_safe_no_panic`). An open foldable row in a modal draws a down chevron, so an expanded group is not the same diamond as a leaf row (`v81-x03`, `open_foldable_row_shows_a_down_chevron_and_a_leaf_keeps_the_diamond`). Send-now and interjection failure toasts name the error and then the requeue, and fork refusals share one wording (`v81-x04`, `failed_send_now_requeues_payload_and_retires_echo`, `failed_flush_drops_trailing_echoes_before_requeue`, `dispatch_fork_resolved_without_session_id_uses_the_same_refusal`). One-sentence session notices for a finished turn, a hook block, compaction, and a completed goal no longer end with a period (`v81-x05`, `one_sentence_notices_do_not_end_with_a_period`, `cancelled_turn_event_names_passive_causes`). Modal footers for agents, personas, persona detail, settings, and feedback drafts advertise arrow keys instead of j/k (`v81-x06`, `modal_footers_advertise_arrow_keys`, `tab_footers_advertise_arrow_nav`, `browse_footer_advertises_arrow_nav`, `drafts_footer_advertises_arrow_keys`). One-sentence plan approval and revision notices no longer end with a period (`v81-x07`, `plan_notices_do_not_end_with_a_period`, `plan_build_notices_do_not_end_with_a_period`, `empty_plan_scrollback_uses_notice_not_silence`). Key hints spell Ctrl+ with a title-case letter when a modifier is held, and named keys read Esc, Enter, Space, and Tab (`v81-x08`, `display_formatting`, `shortcut_display`, `undo_tip_chord_is_ctrl_z`, `welcome_menu_lists_resume_above_new_worktree`). Collapsible settings rows, task-group headers, persona rows, and modal list rows share the disclosure glyphs, which draw `v` and `>` on a legacy console. Foldable modal rows stay on the chevron pair (`v81-x09`, `legacy_row_marks_are_one_column_and_drawable`, `narrow_width_clips_name_and_skips_tags_that_do_not_fit`, `sync_inserts_group_headers_with_counts`, `render_setting_row_shows_full_label_when_one_line_fits`). The SSH wrap, word-select, and context-usage tips drop the trailing period and the "Tip:" label. Word select uses the same middle dot and "to enable" shape as the other tips (`v81-x10`, `ssh_wrap_tip_points_to_doctor`, `word_select_tip_advertises_settings_and_accept_chord`, `build_lines_includes_compaction_tip_in_warning_band`). A long paste preview cuts a line, and the omitted-lines mark, with `...`, one column per dot on a CJK terminal and on a legacy console (`v81-x11`, `preview_ellipsis_is_ascii_even_when_the_row_is_narrow`, `long_paste_line_keeps_ascii_ellipsis_inside_the_border`). A selected feedback draft uses the same highlight band as other modal lists, including a wrapped second line, and the title stays primary and bold while the type and task stay secondary (`v81-x12`, `selected_draft_row_uses_the_list_highlight_band`, `selected_draft_row_reverses_when_the_theme_has_no_band`). Plan approval status reads "Waiting for plan approval", and an empty command-pattern field starts in sentence case (`v81-x13`, `plan_approval_status_label_distinguishes_empty`, `empty_command_pattern_hint_uses_sentence_case`). One-sentence slash errors and modal messages drop a trailing period, and a second period keeps the line punctuated (`v81-x14`, `one_sentence_lines_drop_only_a_trailing_period`, `one_sentence_info_overlay_drops_the_trailing_period`, `one_sentence_status_drops_its_period_when_painted`). Settings section headers, goal-detail labels, and command-palette titles use sentence case, and the matching modal titles say "Keyboard shortcuts", "How-to guides", and "MCP servers" (`v81-x15`, `category_headers_use_sentence_case`, `palette_labels_use_sentence_case`, `modal_title_blank_objective_falls_back_to_active_goal`). Terminal window titles truncate on display columns, so CJK and emoji stay inside the budget, and a Windows path keeps its file name (`v81-x16`, `terminal_title_fits_cjk_emoji_and_windows_paths`, `wide_session_name_stays_within_its_column_budget`, `windows_cwd_uses_the_last_component`). A count of one says "1 page" on a PDF read, "1 hook" on a plugin row, and the same singular for a skill, an agent, an MCP server, and one MCP tool (`v81-x20`, `pdf_header_says_one_page_and_many_pages`, `plugin_fields_use_the_singular_for_one`, `tool_count_summary_uses_the_singular_for_one`, `pdf_page_images_to_prompt_format_single_page`, `parse_page_range_one_page_document_says_page`, `one_rendered_page_is_singular`, `plugin_list_components_use_the_singular_for_one`). An empty tasks pane says press h to show done, the words that key's hint already uses, and the tool-usage pane is not drawn so it has no title (`v81-x21`, `empty_tasks_pane_says_show_done`, D-229). Rose Pine Moon and Oscura paint the focused prompt border brighter than a selected scrollback entry (`v81-x24`, `focused_prompt_border_is_brighter_than_selection_in_rose_pine_and_oscura`). The three reconnect status lines no longer end with a period (`v81-x28`, `reconnect_status_notices_do_not_end_with_a_period`). Settings has no density preview to show at a narrower width (`v81-x29`, D-230). Work in version order. Many items are one behavior in `xai-grok-pager`. If an item clearly belongs in an earlier wave, move its wave field, record a decision, and leave it pending for that wave if the wave is already finished; otherwise do it now. A left click on the welcome screen does nothing when the screen that painted the targets is no longer the screen that would handle the click, until the next welcome frame. A key or a pointer move is not held back (`v82-x15`, D-236). A one- or two-row welcome screen keeps a status line and an action on the rows that exist, and a welcome narrower than eight columns clips its shortcut onto the row (`v83-x01`, D-241). An open `/model` or `/context-window` dropdown rebuilds its rows and current or active markers when the session model list changes (`v84-f01`). No model list paints an API-key note. `grok models` prints `You are using XAI_API_KEY.` on every run, and that command has no modal (`v84-x03`, D-243). A question, an MCP input card, and a plan-approval card fire the same `ApprovalRequired` terminal notification as a permission request (`v85-f01`, D-258). `/skills` with a name opens the Skills tab with that name in the search (`v85-f03`, D-259). The stop panel closes when the turn it belongs to finishes, including a viewer or a subagent turn that ends on `TurnCompleted` (`v85-x13`, D-260). Space on a Skills group header folds that group, and the status filter keeps the whole word beside a long search (`v85-x24`, D-261). A tmux resize burst, including one that ends at the same size, clears and repaints the pane once the size settles (`v85-x29`, D-262). A stopped shell with no recorded end does not show a duration made from the time since it started (`v90-x19`, `stopped_shell_without_an_end_does_not_show_an_invented_duration`). Right on a folded `/btw`, and `e` when vim keys are on, puts the opened answer at the top of the viewport after scrolling (`v103-x01`, `right_or_e_on_a_folded_btw_after_scroll_brings_the_answer_into_view`). A drag that starts off the glyphs and only touches the padding beside one line does not copy that line's nearest letter. A drag that starts on a glyph and ends beside the line still copies through that letter (`v106-x06`, `drag_beside_one_line_does_not_copy_its_nearest_letter`, `drag_from_a_glyph_past_the_line_copies_through_the_last_letter`). Opening a session whose imported summary has no date still returns that session from content search, and the missing date stays off disk (`v106-x09`, `search_still_finds_a_session_opened_without_a_date`). A pasted image closes the @ picker. Tab during that paste's clipboard check does not insert the highlighted file, and a query started in that window is dropped when the check finishes (`v107-x11`, `pasted_image_from_the_clipboard_check_closes_the_at_picker`, `paste_clipboard_check_ignores_a_file_accept_and_a_query_started_during_it`).

### W15 — Performance

Pending: 0. Done: 28 (`v114-p01`; `v111-p01`, D-560; `v110-p01`; `v95-p01`; `v88-p02`; `v88-p01`; `v86-p01`, D-305). Already: 8 (`v112-p01`, D-579; `v106-p01`, D-466; `v54-p01`; `v54-p04`; `v69-p01`; `v74-p04`, D-221; `v74-p05`, D-222). Deferred: 8 (`v120-p01`, D-619; `v119-x05`; `v114-p02`, D-604; `v99-p01`, D-401; `v99-p02`; `v92-p01`, D-347; `v73-p01`, D-025; `v82-x08`, D-237). Inline and minimal startup ask the cursor position with a 50ms budget and anchor on the bottom row when the report is late, instead of crossterm's two-second poll (`v88-p02`, `startup_cursor_budget_does_not_wait_out_a_slow_reply`, `inline_startup_places_from_the_given_cursor`). Terminal protocol queries run beside the agent connection, so the first frame waits for the slower of the two (`v88-p01`, `terminal_queries_overlap_the_agent_connection`). Look first: Performance notes. Confirm the cost with the existing code before adding caches. Skip a note whose hot path cannot be found and record that. Linux startup does not wait on the system-bus Hello handshake. A missing socket still skips the power listener. When the socket is present, that handshake runs on the power-listener thread (`v80-p02`, `open_listener_returns_while_the_bus_handshake_is_blocked`). A Kitty keyboard query that never answers stops at 500ms (`v80-p03`, `unanswered_keyboard_query_is_under_two_seconds`). `/debug` has no tokens-per-second toggle. The scroll HUD, the FPS overlay, and the scroll log are the only debug overlays, so there is no rate that can leave out model retry and auto-compaction waits (`v82-x08`, D-237). A repeated content search reads an unopened session's transcript once into the search index, and a later search in that process queries the index (`v106-p01`, D-466).

## Catalog

One row per release-note bullet. Edit the status word in place. `flag` is empty unless the row is a skip. `covered` points at the row to implement instead.

```
id | status | wave | kind | flag | covered | note
```

- v50-b01 | done | W1 | Breaking Changes |  |  | **grok worktree rm** without -f now refuses to delete worktrees that are in use or contain unsaved changes and exits with an error.
- v51-b01 | deferred | W1 | Breaking Changes |  |  | Cancel and edit-resend on long sessions no longer unexpectedly revert workspace files.
- v51-b02 | done | W1 | Breaking Changes |  |  | **Memory settings** simplified: rollout and file_writes_enabled options removed; memory is on or off.
- v51-b03 | done | W1 | Breaking Changes |  |  | **Removed the `/share` command** and related session sharing features from the CLI and SDK.
- v63-b01 | done | W1 | Breaking Changes |  |  | **Memory** always uses the concise `MEMORY.md` index of topic titles and paths, and `/memory` lists topics by how often Grok reads them. The `[memory_v2] compact_index_enabled` setting no longer has an effect.
- v64-b01 | done | W1 | Breaking Changes |  |  | **Untrusted folders** run only your organization's managed hooks. User, project, plugin, and agent hooks wait until you trust the folder. Headless sessions treat user hooks as trusted.
- v97-b01 | done | W1 | Breaking Changes |  |  | **`--system-prompt`** now accepts a file path and uses its contents as the prompt.
- v108-b01 | deferred | W1 | Breaking Changes |  |  | **Remote Control** no longer lets this computer control other computers. You can still steer a session on this computer from another device.
- v50-x09 | done | W2 | Bug Fixes |  |  | **/rewind** now places the cursor at the end of the restored prompt.
- v50-x12 | done | W2 | Bug Fixes |  |  | **Fixed --disallowed-tools** when only one scheduler tool is named; the other two no longer cause startup failure.
- v51-f01 | done | W2 | Features |  |  | **Inline viewports** can now be restored at a previously saved screen area without extra cursor queries.
- v51-x01 | done | W2 | Bug Fixes |  |  | Slash command suggestions no longer make the text after the cursor disappear while typing.
- v51-x117 | done | W2 | Bug Fixes |  |  | **disable_zdr_incompatible_tools** changes now apply to new turns without restarting the worker.
- v53-f03 | done | W2 | Features |  |  | **`--tools` and `--disallowed-tools`** also apply in the interactive TUI.
- v74-f10 | done | W2 | Features |  |  | **Picked `@` files in the prompt** can be edited in place: `Backspace` at the end of one reopens the picker on its path, and `Left` or `Right` puts the cursor inside it to change the path.
- v83-x03 | done | W2 | Bug Fixes |  |  | **Bundled MinGit on Windows** uses the schannel backend for HTTPS operations.
- v85-x01 | done | W2 | Bug Fixes |  |  | **`--fork-session` alone** now starts a new session instead of failing.
- v85-x21 | done | W2 | Bug Fixes |  |  | **`/rewind`** now cancels a compaction that is still summarizing.
- v46-x04 | already | W3 | Bug Fixes |  |  | **Permission rules** with relative paths now correctly apply even when the cwd contains symlinks.
- v48-x02 | already | W3 | Bug Fixes |  |  | Custom model tables in config.toml now preserve the original model's notice banner.
- v50-x01 | deferred | W3 | Bug Fixes |  |  | **Shell permission decisions** now correctly prompt or approve commands matching the permission manager.
- v50-x08 | done | W3 | Bug Fixes |  |  | **Permission rules** now accept native tool names such as `run_terminal_command` and `Shell`.
- v50-x56 | already | W3 | Bug Fixes |  |  | Managed permission files with one bad key no longer lose all their valid rules.
- v50-x60 | already | W3 | Bug Fixes |  |  | **Permission rules** with one bad entry no longer lose the other rules in the same section.
- v51-f24 | already | W3 | Features |  |  | config.toml now accepts an [update] section without breaking other commands.
- v51-x04 | already | W3 | Bug Fixes |  |  | Always-approve mode now automatically approves web requests without extra prompts.
- v51-x27 | done | W3 | Bug Fixes |  |  | **Permission prompts** that fail now show a clearer message without blaming the interface.
- v51-x31 | deferred | W3 | Bug Fixes |  |  | Typing, arrows or Enter while an approval card appears no longer accidentally approve the action or enable always-approve mode.
- v51-x67 | already | W3 | Bug Fixes |  |  | **Typing while a permission or ask card is visible** no longer selects or answers the card.
- v51-x69 | deferred | W3 | Bug Fixes |  |  | **Auto mode** now asks before deleting files that the classifier has not already allowed.
- v51-x72 | done | W3 | Bug Fixes |  |  | **Settings saves** no longer re-insert the built-in default fork model into config.toml.
- v51-x75 | done | W3 | Bug Fixes |  |  | **/new** now inherits always-approve mode from the tab it was run from instead of another tab.
- v51-x88 | deferred | W3 | Bug Fixes |  |  | Delete operations now respect the same permission rules as shell rm commands.
- v52-x10 | already | W3 | Bug Fixes |  |  | Permission prompts now show which session needs approval.
- v52-x20 | done | W3 | Bug Fixes |  |  | An invalid shell_environment_policy table in config.toml now causes grok to exit with a clear error instead of silently using the full environment.
- v52-x25 | done | W3 | Bug Fixes |  |  | **Minimal mode** now shows the permission prompt instead of a hidden plan or cancel panel when both are present.
- v52-x28 | done | W3 | Bug Fixes |  |  | **Unrecognized permission keys** or [permissions] sections now appear as skipped entries in grok inspect.
- v52-x30 | deferred | W3 | Bug Fixes |  |  | Shell redirects to wildcard or variable paths now correctly respect deny rules in Auto mode.
- v53-x22 | already | W3 | Bug Fixes |  |  | **`grok inspect`** warns when a known `[features]` key in config.toml has a non-boolean value.
- v64-f04 | already | W3 | Features |  |  | **Auto mode** runs `make --version`, `cmake --version`, and `just --version` without asking.
- v65-f02 | done | W3 | Features |  |  | **`--permission-mode plan`** starts the session in plan mode, as documented, instead of the default mode.
- v74-x21 | deferred | W3 | Bug Fixes |  |  | **macOS**: the TUI no longer freezes when it runs inside a sandbox that blocks the window server.
- v75-f01 | done | W3 | Features |  |  | **Permission rules that don't load**, such as a rule that doesn't parse or a `.claude/settings.json` that isn't valid JSON, show a warning when a session opens instead of being skipped silently.
- v75-x19 | done | W3 | Bug Fixes |  |  | **Turning a skill on or off** in the Skills tab saves only `[skills].disabled` to `config.toml`, so an organization's managed skill folders and ignore list keep applying.
- v78-x01 | done | W3 | Bug Fixes |  |  | **Always-approve help text** now correctly says the setting is saved to config.
- v79-f05 | done | W3 | Features |  |  | **`/doctor`** now warns when tmux holds Esc for more than 50 ms.
- v82-f04 | deferred | W3 | Features |  |  | **New `minimal` sandbox profile** and `workspace_write` option let custom profiles control launch-folder writes.
- v82-x03 | already | W3 | Bug Fixes |  |  | **Folder trust prompt** no longer accepts keystrokes typed before the question appears on screen.
- v82-x09 | already | W3 | Bug Fixes |  |  | **Windows** Git helpers now use the bundled MinGit binary.
- v84-x08 | done | W3 | Bug Fixes |  |  | Queued follow-ups are no longer lost when a permission prompt is rejected or cancelled.
- v85-x03 | deferred | W3 | Bug Fixes |  |  | **Network-restricted sandbox profiles** now start on a Mac when OrbStack is installed.
- v50-x22 | done | W6 | Bug Fixes |  |  | **web_fetch** no longer downloads huge files into memory before rejecting them.
- v50-x23 | done | W6 | Bug Fixes |  |  | **memory_get** no longer returns huge files that exceed the read limit.
- v50-x25 | done | W6 | Bug Fixes |  |  | **memory_search** now finds Japanese, Chinese, and Korean words inside longer notes.
- v51-x100 | done | W6 | Bug Fixes |  |  | The model is now told when memory is turned off or on for the session.
- v54-x08 | done | W6 | Bug Fixes |  |  | **Memory search** shows the matching part of a long line instead of cutting it off before the match.
- v54-x09 | done | W6 | Bug Fixes |  |  | **`/memory`** skips a symlinked note instead of failing the whole listing.
- v73-x12 | already | W6 | Bug Fixes |  |  | **Kitty graphics protocol**: images Grok hides are freed in the terminal, so they no longer use its memory.
- v119-x02 | deferred | W6 | Bug Fixes |  |  | **In Grok Build 2.0**, fixed an issue with memory files not being editable.
- v49-x01 | already | W4 | Bug Fixes |  |  | Hook permission prompts now appear regardless of approval mode.
- v50-x18 | done | W4 | Bug Fixes |  |  | Custom notification commands defined under [[ui.notifications.hooks]] now execute on matching events.
- v51-f14 | done | W4 | Features |  |  | Bare hook commands such as `my-guard` now run from PATH when not found next to the hook file.
- v51-f23 | already | W4 | Features |  |  | Hooks that ask about web searches or file deletes now show the hook name on the approval card.
- v51-f25 | done | W4 | Features |  |  | Hook load errors listed in /hooks can now be expanded to see the full message.
- v51-x37 | deferred | W4 | Bug Fixes |  |  | **Large parallel shell batches** no longer drop calls with "hook state lost" errors.
- v51-x40 | already | W4 | Bug Fixes |  |  | **PreToolUse hooks** now validate rewrites against the tool schema and deny invalid ones before running the tool.
- v51-x44 | done | W4 | Bug Fixes |  |  | Web search hooks now fire under the correct `web_search` name and carry `query`.
- v51-x46 | done | W4 | Bug Fixes |  |  | Glob tool hooks now match under `list_dir` and carry the correct directory.
- v51-x57 | done | W4 | Bug Fixes |  |  | Hook scripts that read stdin with `read` now receive a complete line.
- v51-x58 | done | W4 | Bug Fixes |  |  | A policy that disables non-managed hooks now applies to the next session instead of only after restart.
- v51-x60 | done | W4 | Bug Fixes |  |  | A hook listed under two different matchers now runs only once per tool call.
- v51-x63 | done | W4 | Bug Fixes |  |  | **Tool hooks** now run one at a time per session and stop promptly on cancel or exit.
- v51-x64 | already | W4 | Bug Fixes |  |  | **PostToolUse hooks** now receive a correct whole-millisecond duration.
- v51-x65 | already | W4 | Bug Fixes |  |  | **PreToolUse hooks** for shell commands now see the model's block_until_ms value.
- v51-x66 | already | W4 | Bug Fixes |  |  | **MCP tool calls** now show hook permission prompts and cards name the hook that asked.
- v51-x80 | already | W4 | Bug Fixes |  |  | A prompt blocked by a hook no longer titles the session.
- v51-x89 | done | W4 | Bug Fixes |  |  | Hooks can no longer rewrite a web-search call to restrict domains.
- v51-x91 | done | W4 | Bug Fixes |  |  | Notification hooks for permission prompts and task completion now run reliably before a headless session exits.
- v51-x101 | already | W4 | Bug Fixes |  |  | Hook results in the UI now correctly distinguish between notes and tool outcomes.
- v51-x105 | already | W4 | Bug Fixes |  |  | Hooks and tool commands started from the TUI can no longer read or write the interactive terminal.
- v51-x115 | done | W4 | Bug Fixes |  |  | SubagentStart and Notification hook activity is no longer reported to the UI.
- v52-f03 | done | W4 | Features |  |  | Project hooks placed in a repository subfolder are now loaded when you launch inside that folder.
- v52-f04 | done | W4 | Features |  |  | HTTP hooks to localhost now work, and bad hook URLs are reported at load time.
- v52-x17 | deferred | W4 | Bug Fixes |  |  | Long tool turns that include PostToolUse hook output now compact correctly instead of hitting the prompt length limit.
- v52-x19 | done | W4 | Bug Fixes |  |  | When a permission rule blocks a tool call, any context returned by a PreToolUse hook still reaches the model.
- v52-x33 | already | W4 | Bug Fixes |  |  | StopFailure hook matchers containing commas or spaces are now treated as regex patterns.
- v53-f02 | done | W4 | Features |  |  | **`/hooks`** lists load errors from the main agent's inline hooks and from plugins.
- v53-x15 | done | W4 | Bug Fixes |  |  | **Hooks you disabled** stay disabled when the disabled-hooks file cannot be read.
- v59-x03 | done | W4 | Bug Fixes |  |  | **Advanced PowerShell inline hooks** that read `$input` run with a warning instead of failing.
- v59-x04 | done | W4 | Bug Fixes |  |  | **Hooks** that return `continue: false` from PreToolUse, PostToolUse, or UserPromptSubmit stop the turn instead of being ignored.
- v61-x03 | done | W4 | Bug Fixes |  |  | **Hook spawn failures** on Windows name the program that failed to start, such as PowerShell or Git Bash, instead of blaming the hook's script.
- v63-f03 | done | W4 | Features |  |  | **Command hooks** accept an `args` list: Grok runs `command` as one program with those arguments and no shell, and fills hook variables such as `$GROK_SESSION_ID` in each argument.
- v67-x03 | done | W4 | Bug Fixes |  |  | **Quitting a session with hooks configured** is faster: the session-end `Stop` hook runs at the same time as the `SessionEnd` hooks and gets at most 1.5 seconds.
- v71-f04 | done | W4 | Features |  |  | **Hooks** accept `"failClosed": true`: when such a `PreToolUse` or `UserPromptSubmit` hook times out or crashes, the tool call is denied or the prompt is blocked instead of going ahead.
- v75-x18 | done | W4 | Bug Fixes |  |  | **Disabling a project's hook** in `/hooks` applies only to that repository, instead of also skipping hooks with the same name in other repositories.
- v82-x02 | deferred | W4 | Bug Fixes |  |  | **Hooks** no longer share an identity when Grok's own Node settings are present.
- v88-x21 | done | W4 | Bug Fixes |  |  | An empty or whitespace-only hook file now loads without error.
- v89-f03 | done | W4 | Features |  |  | **/hooks** rows now show the hook file name and list settings in readable fields instead of dumping raw commands.
- v91-x02 | done | W4 | Bug Fixes |  |  | **Hooks list** now shows each hook's timeout and command on collapsed rows.
- v92-x04 | done | W4 | Bug Fixes |  |  | **grok inspect** now shows the hooks a headless run would actually load, with a note for those that still need folder trust.
- v100-x09 | done | W4 | Bug Fixes |  |  | **A prompt blocked by a submit hook** is not sent to the model on the next turn.
- v108-x23 | done | W4 | Bug Fixes |  |  | **Hook disable commands** report when no hook is loaded instead of falsely succeeding.
- v108-x24 | done | W4 | Bug Fixes |  |  | **Hooks** run when you start Grok inside a subfolder of a trusted repository under a strict or minimal profile.
- v110-x06 | done | W4 | Bug Fixes |  |  | In Grok Build 2.0, user and plugin hooks run in a session you start in another folder, such as with `grok -w`.
- v111-x22 | deferred | W4 | Bug Fixes | no hook proxy endpoint |  | **Hooks under network profiles** now correctly use sandbox proxy settings instead of their own.
- v112-f03 | done | W4 | Features |  |  | **Hook load errors** are shown when starting a session or reloading hooks.
- v113-f02 | done | W4 | Features |  |  | **SubagentStart hooks** can add context to a subagent before its first request, and a non-zero exit never blocks the subagent.
- v47-x02 | done | W5 | Bug Fixes |  |  | **Clicking the Goal chip** now opens the goal panel even when workflow runs are present.
- v50-x28 | done | W5 | Bug Fixes |  |  | A workflow file that fails to parse now reports the exact file and parse error instead of 'unknown workflow'.
- v51-f02 | done | W5 | Features |  |  | Headless `grok -p` now waits for background goals to finish and reports their outcome.
- v51-f19 | done | W5 | Features |  |  | **--background-wait-timeout** now also stops an active headless goal after the timeout and exits with an error.
- v51-f21 | already | W5 | Features |  |  | **New `/workflow` commands** let you list, stop, and resume background workflow runs without sending them to the model.
- v51-f22 | done | W5 | Features |  |  | **Background workflow runs** now appear in the tasks pane with a stop button.
- v51-f27 | done | W5 | Features |  |  | Images pasted with skill commands like /pr-workflow are now sent to the model.
- v51-f28 | already | W5 | Features |  |  | Pressing Ctrl+C on a goal now pauses the goal instead of letting it continue.
- v51-f30 | done | W5 | Features |  |  | Reopening a chat with an active goal now continues the goal automatically.
- v51-x02 | already | W5 | Bug Fixes |  |  | Running workflows in the dock now show the same pulsing indicator as in the main scrollback.
- v51-x86 | done | W5 | Bug Fixes |  |  | **/workflow stop|resume <name>** now correctly targets the live run instead of an ended first run.
- v51-x92 | done | W5 | Bug Fixes |  |  | Headless goal runs no longer print a spurious "Goal paused" message after completion.
- v51-x110 | done | W5 | Bug Fixes |  |  | With goals disabled, a headless `/goal` line is now treated as a normal prompt instead of failing.
- v52-x23 | already | W5 | Bug Fixes |  |  | Inline tags in agent replies no longer break line layout, and /workflow stop now picks the correct live run.
- v53-f04 | done | W5 | Features |  |  | **`/goal`** pauses after three continuations in a row with no tool call; run `/goal resume` to continue.
- v53-f05 | done | W5 | Features |  |  | **Quitting** warns when it would stop a running workflow and asks you to confirm with a second quit.
- v53-x09 | done | W5 | Bug Fixes |  |  | **`/workflow stop`** and **`/workflow pause`** no longer pick a run from a loose fuzzy match, and headless `-p` runs print each refused approval request to stderr.
- v53-x10 | done | W5 | Bug Fixes |  |  | **Workflow run views** list agents outside a declared phase and count only finished agents as done.
- v61-x02 | done | W5 | Bug Fixes |  |  | **Workflow run views** scroll toward newer agents when you wheel down the agent roster, instead of snapping back.
- v63-x06 | done | W5 | Bug Fixes |  |  | **Workflow run views** hide each agent's live status text on narrower terminals, so agent names are no longer cut off.
- v72-f05 | done | W5 | Features |  |  | **`/workflow runs`** detail view: `→` or a click focuses a phase's agent list, `↑`/`↓` pick an agent, `Enter` opens it, and `←` returns to the phases.
- v74-x01 | already | W5 | Bug Fixes |  |  | **Built-in skills, agents and workflows** are refreshed when their local cache's manifest is missing or corrupt, instead of staying outdated or failing every sync.
- v74-x19 | done | W5 | Bug Fixes |  |  | **Workflow run lines** in the transcript end with what the run returned instead of a bare colon, `/tasks` shows the time it was taken, and polling an unknown task id leaves a row with its error.
- v74-x24 | done | W5 | Bug Fixes |  |  | **Windows**: on older consoles such as plain `cmd.exe` and Windows PowerShell windows, status marks and selection arrows in workflow views, the dashboard, and the feedback and extensions dialogs show as `>`, `•`, `√` or `x` instead of empty boxes.
- v74-x31 | done | W5 | Bug Fixes |  |  | **Running markers** in workflow views and MCP servers that are still starting use the theme's running color, like other progress indicators.
- v75-f08 | already | W5 | Features |  |  | **Workflow status lines** say how many agents are still running instead of how many exist.
- v75-x05 | done | W5 | Bug Fixes |  |  | **Windows**: on older consoles such as plain `cmd.exe` and Windows PowerShell windows, the `▶`, `⏸` and `◌` marks in todo, workflow and list rows show as characters the console can draw instead of empty boxes.
- v75-x11 | done | W5 | Bug Fixes |  |  | **A question card's `Enter:submit` button**, the dashboard session popup's `[✗]` and collapsed workflow rows highlight under the mouse pointer like other clickable controls.
- v75-x16 | done | W5 | Bug Fixes |  |  | **Dashboard rows** stay in Working while a session's background subagents or workflow runs are going, and stopping the row ends them.
- v80-x06 | done | W5 | Bug Fixes |  |  | **Numbered lists** in workflow phases and tool search now align correctly for 10+ items.
- v80-x11 | done | W5 | Bug Fixes |  |  | Plan review buttons remain visible and clickable on narrower terminals.
- v81-x18 | done | W5 | Bug Fixes |  |  | **Workflows view** no longer jitters when focus moves into the agent list and empty messages align correctly.
- v81-x27 | done | W5 | Bug Fixes |  |  | Goal budget meters now always show both brackets and the percentage even in narrow terminals.
- v85-x06 | done | W5 | Bug Fixes |  |  | **An unchanged plan-revision draft** is no longer shown again after it is sent.
- v50-f11 | already | W7 | Features |  |  | Dashboard now shows which worktree each session belongs to, displays the `-m` model in the new-agent box, and lets you toggle worktree mode in the folder picker.
- v50-x30 | done | W7 | Bug Fixes |  |  | **Image and log paths** reported after `/fork --worktree` now point to real files instead of missing locations.
- v50-x50 | done | W7 | Bug Fixes |  |  | **Git-mode worktrees created with -w** now preserve uncommitted changes instead of dropping them.
- v50-x51 | done | W7 | Bug Fixes |  |  | **Worktrees created with --worktree-ref** no longer contain wrong submodule contents or LFS pointer text.
- v50-x52 | already | W7 | Bug Fixes |  |  | Worktree creation now shows the same clear error messages on every code path.
- v50-x53 | done | W7 | Bug Fixes |  |  | Failed worktree creates now show a clear error on the home screen instead of being hidden.
- v50-x57 | done | W7 | Bug Fixes |  |  | Simultaneous worktree creates with the same label now succeed instead of one failing with "already exists".
- v50-x58 | done | W7 | Bug Fixes |  |  | `grok worktree rm` without `-f` no longer deletes arbitrary folders that happen to share a name with a removed worktree.
- v50-x62 | done | W7 | Bug Fixes |  |  | **grok worktree rm** by label now refuses when the label exists in multiple repos.
- v51-f13 | done | W7 | Features |  |  | **grok -p --output-format json** now reports the exact worktree folder used (useful after -w name collisions).
- v51-f15 | done | W7 | Features |  |  | Headless JSON error output now includes the worktree folder when a session was started.
- v51-f16 | done | W7 | Features |  |  | **grok sessions list** and /resume now show worktree sessions started from the same subfolder.
- v51-f26 | done | W7 | Features |  |  | `grok worktree` commands now work correctly inside Jujutsu repositories.
- v51-x34 | done | W7 | Bug Fixes |  |  | **Worktree creation** no longer hangs when the repo contains named pipes or sockets.
- v51-x42 | done | W7 | Bug Fixes |  |  | **grok -w** now opens the session at the worktree root (with a note) when the original launch folder does not exist in the new worktree.
- v51-x55 | done | W7 | Bug Fixes |  |  | **Worktrees created with -w** are now correctly tracked and resumable even when GROK_HOME is reached through a symlink.
- v51-x56 | done | W7 | Bug Fixes |  |  | `grok worktree rm` and `gc` now clean up names after manually deleting a worktree folder so `-w NAME` works again.
- v51-x59 | done | W7 | Bug Fixes |  |  | `/resume` and `grok sessions list` no longer show worktree sessions from a sibling submodule or separate-git-dir repo.
- v51-x68 | done | W7 | Bug Fixes |  |  | **grok worktree list** now shows unfinished copies left by an interrupted create.
- v51-x79 | done | W7 | Bug Fixes |  |  | **Worktree db rebuild** now restores names so `rm` and `show` by name work again.
- v51-x96 | done | W7 | Bug Fixes |  | v50-b01 | `grok worktree rm` without `-f` now safely keeps worktrees when the unsaved-work check fails or times out.
- v51-x98 | done | W7 | Bug Fixes |  |  | `grok worktree rm` and `gc` now correctly remove worktrees whose only untracked content is empty folders.
- v52-x06 | done | W7 | Bug Fixes |  |  | `grok worktree rm` and `gc` no longer delete a worktree that an open session is using.
- v52-x11 | done | W7 | Bug Fixes |  |  | **grok worktree rm** now refuses to delete git repositories, .git folders, or any directory grok did not create.
- v53-x01 | done | W7 | Bug Fixes |  |  | **Worktrees created from a repository subfolder** report the repository root as their source in `grok worktree list` and `grok worktree show`.
- v54-x06 | done | W7 | Bug Fixes |  |  | **Worktree forks** (`grok -w -r` or `/fork` into a worktree) run in and show the worktree's path, so a shell command no longer edits the original checkout.
- v59-x02 | already | W7 | Bug Fixes |  |  | **`grok worktree rm`** no longer suggests `-f` for a worktree that `-f` would also refuse to remove.
- v63-f02 | done | W7 | Features |  |  | **`grok worktree list` and `grok worktree show`** mark a worktree whose folder is missing or whose source repository moved, with a hint on how to repair it.
- v63-x03 | done | W7 | Bug Fixes |  |  | **`grok -w` and `Ctrl+W`** explain that no worktree was made when you run them outside a git repository.
- v64-f01 | done | W7 | Features |  |  | **Worktree names** typed with `Ctrl+W` keep Unicode letters such as `café`, and a name or ref that starts with `-` is refused.
- v64-x01 | done | W7 | Bug Fixes |  |  | **New worktrees** keep tracked files that match `.gitignore`, and leave out files excluded only by `.git/info/exclude` or `core.excludesFile`.
- v64-x04 | done | W7 | Bug Fixes |  |  | **`grok -w`, `grok worktree create`, worktree forks, and subagent worktrees** refuse up front with the sandbox's message when the sandbox profile does not allow creating worktrees.
- v64-x05 | done | W7 | Bug Fixes |  |  | **Worktree options** are hidden in `/fork`, `/new`, and the Welcome screen when the sandbox profile does not allow creating worktrees.
- v64-x06 | done | W7 | Bug Fixes |  |  | **A worktree name you type** that is already taken is refused instead of getting a numbered suffix, and a name whose folder you deleted by hand can be used again.
- v67-f01 | done | W7 | Features |  |  | **Worktrees** also use their main checkout's saved "always allow" answers, so you are not asked again for a tool you already allowed there. Set `[features] worktree_inherits_main_approvals = false` to turn this off; the main checkout's "never allow" answers apply either way.
- v68-f01 | done | W7 | Features |  |  | **Worktree create and fork** now list files that could not be copied and any mode changes that were lost.
- v68-x01 | done | W7 | Bug Fixes |  |  | **Worktree create** now fails cleanly instead of falling back when it cannot copy tracked files or runs out of disk space.
- v69-f04 | done | W7 | Features |  |  | **Welcome menu** now lists Resume session (`Ctrl+R`) above New worktree (`Ctrl+W`).
- v73-x08 | done | W7 | Bug Fixes |  |  | **Worktree creation notes** stay on screen when a queued prompt starts.
- v73-x13 | done | W7 | Bug Fixes |  |  | **`--restore-code`** restores its own stash even when another worktree changes the stash list meanwhile, and keeps your changes stashed when a post-checkout hook fails after the checkout.
- v75-x01 | done | W7 | Bug Fixes |  |  | **Notes above a queued prompt**, such as a model switch result or a ready worktree, stay on screen when the prompt starts instead of scrolling out of view.
- v90-x13 | done | W7 | Bug Fixes |  |  | **Worktree forks** preserve the original session title even when the source is renamed during creation.
- v101-x05 | already | W7 | Bug Fixes |  |  | **A fork into a new worktree in Grok Build 2.0** keeps images, attached files, and code citations from the source prompts.
- v108-x01 | done | W7 | Bug Fixes |  |  | **Git commit and add** work inside git worktrees when using the workspace sandbox profile.
- v110-x20 | done | W7 | Bug Fixes |  |  | On Linux, `grok worktree rm` leaves a worktree in place when a sandbox profile is hiding a file in it.
- v111-x07 | done | W7 | Bug Fixes |  |  | **Worktree removal refusal** now prints the full path so the suggested recovery command succeeds.
- v113-x02 | done | W7 | Bug Fixes |  |  | **Creating a worktree** now fails early with a clear message when the git folder cannot be written.
- v51-f11 | done | W8 | Features |  |  | **Pinned sessions** on the dashboard now stay in the order you pinned or reordered them.
- v51-f17 | done | W8 | Features |  |  | **/exit** (and aliases) in a dashboard details view now closes only that session instead of quitting Grok.
- v51-x10 | done | W8 | Bug Fixes |  |  | Foreground subagent activity now appears correctly after resume.
- v51-x22 | done | W8 | Bug Fixes |  |  | **Dashboard cursor and overlay counter** now correctly track the active grouping view.
- v51-x24 | done | W8 | Bug Fixes |  |  | **Session picker footer** no longer lists the same shortcut twice.
- v51-x36 | done | W8 | Bug Fixes |  |  | **Resumed sessions** now correctly show aborted subagent tasks as cancelled instead of failed.
- v51-x49 | done | W8 | Bug Fixes |  |  | Pinned dashboard sessions now survive restarts and layout changes instead of disappearing from the saved list.
- v51-x54 | done | W8 | Bug Fixes |  |  | **Number-key picks in the dashboard peek** no longer leak to the wrong agent after Up/Down navigation.
- v51-x97 | done | W8 | Bug Fixes |  |  | The dashboard slash menu now shows skills from the home session even when opened early.
- v51-x108 | done | W8 | Bug Fixes |  |  | Closing a session in the dashboard no longer leaves it listed under Inactive.
- v52-x31 | done | W8 | Bug Fixes |  |  | The in-session resume picker now matches the ungrouped layout shown on the welcome screen when configured.
- v53-x13 | done | W8 | Bug Fixes |  |  | **`grok sessions list`** and `/resume` keep working when one session directory is unreadable.
- v54-f01 | done | W8 | Features |  |  | **`/resume`** takes an optional session id or title and opens the picker filtered to matching sessions.
- v59-f01 | done | W8 | Features |  |  | **Dashboard `/loop`** without a prompt shows its usage instead of starting a new session.
- v59-x01 | done | W8 | Bug Fixes |  |  | **Dashboard peek replies** waiting on a clipboard paste are canceled with a toast when you move the peek to another row or press Esc, instead of being sent later.
- v60-f01 | done | W8 | Features |  |  | **`grok --resume <title>`** lists matching sessions newest first with when each was last updated, and suggests similar titles when nothing matches.
- v60-x02 | done | W8 | Bug Fixes |  |  | **Esc** on the first question in a session opened from the dashboard moves focus to the scrollback, as it does in a standalone session, instead of returning to the dashboard.
- v61-f01 | done | W8 | Features |  |  | **Resume picker** finds sessions whose titles contain every word you type, in any order.
- v61-f02 | done | W8 | Features |  |  | **`/resume <id or name>`** opens the session directly when the ID or title matches exactly one session, instead of always opening the picker.
- v61-x01 | done | W8 | Bug Fixes |  |  | **Dashboard peek** text can be selected by dragging over it with the mouse, and the selection is copied to the clipboard when you release.
- v62-x02 | done | W8 | Bug Fixes |  |  | **Cold `/resume` from the dashboard overlay** keeps the overlay attached, so you can still back out with Left or `Ctrl+\`.
- v62-x04 | done | W8 | Bug Fixes |  |  | **CLI commands** such as `grok models`, `grok sessions` and `grok export` no longer crash when their output pipe closes early, such as when piped to `head`, or when the output device is full.
- v64-f03 | done | W8 | Features |  |  | **`/resume`** loads older sessions when you reach the last row, and shows how many sessions are loaded.
- v65-f01 | done | W8 | Features |  |  | **`/resume` search** finds sessions from other folders, tolerates typos, and also matches the commands, file paths, and replies in a session.
- v65-f03 | done | W8 | Features |  |  | **The dashboard's `Ctrl+L` folder picker** lists up to 50 recent folders instead of 10.
- v65-x01 | done | W8 | Bug Fixes |  |  | **`/resume` search** keeps a single typed character literal and matches each typed word at the start of a word, so `log fix` no longer matches "Blog prefix cleanup".
- v66-x01 | done | W8 | Bug Fixes |  |  | **`/theme`** restores your previous theme when you leave the picker any way other than `Enter`, such as `Esc`, `Ctrl+U`, `Tab` then `Esc`, or opening Settings or the dashboard.
- v68-f05 | done | W8 | Features |  |  | **Change-directory picker** (`Ctrl+L` on the dashboard) opens with the path field unfocused, like the `/resume` search.
- v68-x02 | already | W8 | Bug Fixes |  |  | **Running Grok sessions** are no longer broken when an update deletes their binary.
- v68-x03 | done | W8 | Bug Fixes |  |  | **Dashboard model picks** now keep their selected context window when spawning the next session.
- v69-f01 | done | W8 | Features |  |  | **Dashboard directory grouping** now shows a header with the folder path and agent count above each folder's agents.
- v69-f02 | done | W8 | Features |  |  | **Dashboard location** (branch and folder) now sits on the dispatch box's top border instead of its own header row.
- v69-f03 | done | W8 | Features |  |  | **`/resume` on the dashboard** now lists sessions from every folder, with the current folder and its checkouts first.
- v72-x04 | already | W8 | Bug Fixes |  |  | **Dashboard** shows the new folder on the dispatch box's top border right after a `Ctrl+L` or `/cd` pick.
- v73-f06 | done | W8 | Features |  |  | **Start in multiline** in `/settings` (`[ui] multiline_default`) starts new sessions and the dashboard in multiline mode, where `Enter` inserts a newline.
- v74-x04 | done | W8 | Bug Fixes |  |  | **Resumed sessions** show a background command's completion in the turn that ran it, with its real run time instead of about 0.0s.
- v74-x22 | done | W8 | Bug Fixes |  |  | **`grok -p --resume`** shows why a session couldn't load instead of always "Session does not exist", and with `--output-format json` a resume, continue or fork that fails before the session opens prints one JSON error.
- v74-x23 | done | W8 | Bug Fixes |  |  | **Sessions with an unrecognized reasoning effort or unreadable bytes in their history** resume instead of failing: the session runs at the model's default effort and says so once, and the unreadable lines are left out of the transcript.
- v74-x29 | done | W8 | Bug Fixes |  |  | **Dashboard**: the peek header reads `Responding` while a reply streams, and the `Esc` footer hint reads `new agent` like the other lowercase hints.
- v75-f06 | done | W8 | Features |  |  | **`Left` on an empty prompt** opens the dashboard from any session or the welcome screen, not only from a session you opened from the dashboard.
- v75-x04 | done | W8 | Bug Fixes |  |  | **`grok --resume <id>`** opens the session in the folder it was recorded in, wherever you launch Grok from, instead of refusing.
- v75-x15 | done | W8 | Bug Fixes |  |  | **`grok sessions delete`** no longer fails with "Directory not empty" when another process is still writing into the session's folder.
- v77-x05 | done | W8 | Bug Fixes |  |  | Rows in the `/resume` list now expand and collapse the same way they do inside a session.
- v79-f01 | already | W8 | Features |  |  | **`/rewind`** now works in place for paged sessions without reloading every turn.
- v79-f07 | already | W8 | Features |  |  | **End-of-turn marker** now shows how many background commands are still running.
- v79-x02 | already | W8 | Bug Fixes |  |  | **Deleted sessions** no longer appear in resume lists or title searches.
- v79-x03 | already | W8 | Bug Fixes |  |  | **Delete error messages** now show their full text instead of being cut off.
- v79-x12 | already | W8 | Bug Fixes |  |  | **Saved feedback drafts** now open correctly from the full session view.
- v80-x05 | done | W8 | Bug Fixes |  |  | **Usage modal** no longer clips the credit bar or billing URL on narrow terminals.
- v80-x08 | already | W8 | Bug Fixes |  |  | **Dashboard peek** now shows all options and keeps input visible on narrow terminals.
- v80-x10 | already | W8 | Bug Fixes |  |  | Dashboard now uses compact session rows on narrow terminals (40-43 columns).
- v81-x19 | deferred | W8 | Bug Fixes |  |  | **Resume picker** error messages now use consistent wording and punctuation.
- v81-x25 | done | W8 | Bug Fixes |  |  | Empty pickers now say what is empty ("No sessions in this directory", "No subfolders") and never overflow the border.
- v82-x04 | already | W8 | Bug Fixes |  |  | **Queued prompt edits** keep your composer draft when the queued row disappears under an open question.
- v84-x06 | already | W8 | Bug Fixes |  |  | **Send-now** and double-Enter no longer cancel a turn that the first press just started.
- v85-f02 | already | W8 | Features |  |  | **The /resume picker** now searches session contents as you type and lets you open a match.
- v85-x05 | done | W8 | Bug Fixes |  |  | **Dashboard dispatch box** now correctly labels what Enter does when a row is selected.
- v85-x08 | already | W8 | Bug Fixes |  |  | **Session titles** no longer show raw color codes or control characters.
- v85-x16 | done | W8 | Bug Fixes |  |  | **Home-screen session search** no longer sticks on Searching after the dashboard opens.
- v85-x17 | done | W8 | Bug Fixes |  |  | **Rename input and history previews** no longer show raw color codes.
- v85-x18 | done | W8 | Bug Fixes |  |  | **A prompt typed on a tab whose session failed to restore** is now refused instead of dropped.
- v85-x30 | done | W8 | Bug Fixes |  |  | **Session title generation** now finishes on models that count reasoning against the output limit.
- v50-f05 | done | W9 | Features |  |  | **Compact mode** now hides the dock (or tasks pane) the same way Ctrl+G does.
- v50-f09 | done | W9 | Features |  |  | **Command palette (Ctrl+P)** and model picker now open at the same width as the settings modal.
- v50-x06 | done | W9 | Bug Fixes |  |  | **Queue pane** and Ctrl+; now appear and work when the dock is hidden with Ctrl+G.
- v50-x36 | done | W9 | Bug Fixes |  |  | **Ctrl+\** and other modified digits no longer accidentally select options on permission or cancel cards.
- v51-f12 | already | W9 | Features |  |  | **Shift+Enter, Ctrl+., Ctrl+/ and Ctrl+[ / ]** now work inside tmux when extended-keys are enabled.
- v51-x11 | already | W9 | Bug Fixes |  |  | Very large pasted prompts are now offloaded to a file instead of being sent inline.
- v51-x14 | done | W9 | Bug Fixes |  |  | The send-now shortcut no longer accidentally enables always-approve mode while a permission card is open.
- v51-x19 | done | W9 | Bug Fixes |  |  | Send-now (Ctrl+Enter) no longer accidentally answers an open question card.
- v51-x29 | already | W9 | Bug Fixes |  |  | Long pastes without bracketed-paste markers are now read completely instead of stalling after ~1 KB.
- v51-x62 | done | W9 | Bug Fixes |  |  | **@-file completion** no longer accepts a match from an earlier query when you type quickly.
- v51-x78 | done | W9 | Bug Fixes |  |  | **@ file search** no longer accepts keys or moves the highlight while results are still updating.
- v52-f02 | done | W9 | Features |  |  | **Tool call density improvements**: expanded tool call groups now stay expanded as new calls join them, and Ctrl+E expands or collapses thinking faster in long transcripts.
- v54-x14 | done | W9 | Bug Fixes |  |  | **Send now (Ctrl+Enter)** on a slash command runs or queues it as a command instead of sending it as a prompt.
- v63-x01 | done | W9 | Bug Fixes |  |  | **Plan reviews** that open while you are typing keep your text in the review's notes, so a typed letter no longer triggers a plan shortcut such as approve.
- v63-f01 | done | W9 | Features |  |  | **Rex terminal support** reports each open session and each running subagent as its own record, so Rex shows what each one is doing. Set `children = false` under `[ui.notifications.program_status]` to report only the main status.
- v67-f02 | done | W9 | Features |  |  | **Prompt suggestions** follow vim mode: with `[ui].vim_mode` on, `Tab` moves focus to the scrollback instead of accepting the suggestion. `→` or `Ctrl+→` accepts a suggestion, and `Esc` dismisses it.
- v68-f02 | done | W9 | Features |  |  | **Vim navigation** is now one setting, `[keys] vim` (`off` or `nav`), also set with `/vim-mode`; the older `[ui] vim_mode` still works.
- v71-f01 | done | W9 | Features |  |  | **`ui.single_ctrl_c_quit = true`** lets a single `Ctrl+C` quit when no draft or unfinished work would be lost. It is also under Editor in `/settings`; the default still asks for a second press.
- v71-f05 | done | W9 | Features |  |  | **Vim editing in the prompt** (experimental): set `[keys] vim = "all"` in `config.toml` for Insert and Normal modes with vim motions, operators, counts and undo. The prompt's info line shows `NORMAL` or `INSERT`.
- v71-f10 | done | W9 | Features |  |  | **Prompt vim cursor** is a block in Normal mode and a bar in Insert mode; `ui.cursor_blink` sets whether they blink.
- v71-f11 | done | W9 | Features |  |  | **Minimal mode** starts its info row with the prompt's vim mode (`NORMAL` or `INSERT`), and `NORMAL` is shown in bold.
- v73-x05 | done | W9 | Bug Fixes |  |  | **Windows**: shortcuts typed with `Shift`-held symbols or AZERTY digit keys work.
- v74-f02 | done | W9 | Features |  |  | **Shift+Enter** inserts a newline in VS Code and other xterm.js-based terminals that use the Kitty keyboard protocol.
- v74-f05 | done | W9 | Features |  |  | **Shell approval cards** say when Auto-review blocked a command or couldn't review it, and `Ctrl+F` shows the reviewer's explanation.
- v74-x02 | done | W9 | Bug Fixes |  |  | **Ctrl+Y** on a question card no longer closes it without an answer; while you type an answer, it pastes back text cut with `Ctrl+K`.
- v74-x27 | done | W9 | Bug Fixes |  |  | **Dialog tab labels, shortcuts and settings rows** that don't fit end in `…` instead of being cut off.
- v75-f02 | done | W9 | Features |  |  | **`Cmd+Up`/`Cmd+Down` and `Ctrl+Home`/`Ctrl+End`** move the cursor to the start or end of the whole prompt, and with `Shift` they select to there.
- v75-f03 | done | W9 | Features |  |  | **Send now** shows as `Enter Enter` in the footer where `Ctrl+Enter` arrives as plain `Enter`, such as inside tmux with its default settings.
- v75-f09 | done | W9 | Features |  |  | **`Ctrl+L`** in the scrollback adds the selected message or highlighted text to the prompt as a quote; open Extensions with `/plugins` instead.
- v75-x10 | done | W9 | Bug Fixes |  |  | **16-color terminals** show the paste label and tool accents in the muted gray other secondary text uses, and the paste label's brackets no longer vanish on the light theme.
- v75-x14 | done | W9 | Bug Fixes |  |  | **Typing a digit or symbol** while the scrollback has focus, with vim keys off, moves focus to the prompt and types it there, as letters already do; `?` still opens the command palette.
- v76-f01 | done | W9 | Features |  |  | **Ctrl+L** redraws the screen after a terminal clear without flashing.
- v77-f01 | done | W9 | Features |  |  | **New [ui] kitty_keyboard = "query"** setting lets Shift+Enter insert newlines in unidentified terminals.
- v77-x03 | done | W9 | Bug Fixes |  |  | **Ctrl+L** now works on more screens and copy hints match what actually copies to the clipboard.
- v78-f01 | done | W9 | Features |  |  | **@ file chips** can now be edited in place; typed @~/ paths resolve to the home folder.
- v78-f03 | done | W9 | Features |  |  | **@ mentions** now support :N line suffixes and @!hidden files.
- v79-f03 | done | W9 | Features |  |  | **`/vim-mode all`** enables full Vim editing inside the agent prompt.
- v79-f04 | done | W9 | Features |  |  | **Auto-review mode** now tints the entire prompt bar blue, matching plan and ask modes.
- v79-f06 | done | W9 | Features |  |  | **Vim Normal mode** now appears as a section in the keyboard shortcuts cheatsheet when enabled.
- v79-x06 | done | W9 | Bug Fixes |  |  | **Ctrl+E** in minimal mode now moves the cursor to the end of line when editing a draft.
- v79-x11 | already | W9 | Bug Fixes |  |  | **Tab completion** now works immediately after startup even before skills load.
- v79-x14 | done | W9 | Bug Fixes |  |  | **Ctrl+Y** now toggles the prompt queue when running in WSL inside Windows Terminal.
- v79-x15 | done | W9 | Bug Fixes |  |  | **Editing a queued prompt** now shows an "editing" label and dims the row.
- v80-x03 | already | W9 | Bug Fixes |  |  | **Thinking blocks** stay expanded while streaming after pressing Ctrl+E to expand all.
- v82-f05 | done | W9 | Features |  |  | **`Ctrl+O`** now copies the latest assistant reply.
- v82-x10 | done | W9 | Bug Fixes |  |  | **Up arrow** in a question's text answer moves to the previous option when at the top line.
- v84-x05 | done | W9 | Bug Fixes |  |  | **Shift+Enter** (or Alt+Enter) in multiline mode now correctly sends a line that ends with a backslash.
- v84-x09 | already | W9 | Bug Fixes |  |  | **Double-tapping Ctrl+O** in minimal mode on Apple Terminal no longer cancels the just-sent prompt.
- v85-f04 | done | W9 | Features |  |  | **Slash command autocomplete** now shows each command's argument hint after the name.
- v85-x04 | done | W9 | Bug Fixes |  |  | **Typing a full skill name in the slash menu** now reliably selects the exact match.
- v85-x10 | done | W9 | Bug Fixes |  |  | **A second Ctrl+C** within one second now arms quit instead of cancelling the next queued prompt.
- v85-x11 | done | W9 | Bug Fixes |  |  | **Clicks** on a hidden question-card answer no longer move the caret.
- v85-x12 | already | W9 | Bug Fixes |  |  | **Dictation** no longer starts a new recording while the last clip is still processing.
- v85-x22 | done | W9 | Bug Fixes |  |  | **Unknown or disabled slash commands** now get a direct reply instead of being sent to the model.
- v50-f01 | done | W10 | Features |  |  | **Compact mode** now collapses recaps and keeps inner spacing on tall terminals.
- v50-f06 | done | W10 | Features |  |  | New **timestamps** setting offers off, minimal, and on modes in Settings and `/timestamps`.
- v50-f10 | done | W10 | Features |  |  | Tables rendered by grok now show copy buttons underneath that export clean TSV, CSV or Markdown suitable for spreadsheets.
- v50-x04 | done | W10 | Bug Fixes |  |  | **Em-dashes** no longer appear in status messages and subagent rows.
- v50-x24 | done | W10 | Bug Fixes |  |  | **Continue to run** no longer kills commands running inside background subagents.
- v51-f04 | done | W10 | Features |  |  | **New `/density` command** and Tool call density setting let you choose how much detail tool calls show in the transcript.
- v51-f18 | done | W10 | Features |  |  | **Editors offering file access** now receive a one-time transcript notice that the agent reads and writes disk files.
- v51-x03 | already | W10 | Bug Fixes |  |  | Mode switch tool calls now appear in the transcript with the target mode name.
- v51-x28 | done | W10 | Bug Fixes |  |  | **--disallowed-tools** now accepts the exact names shown to the model (run_terminal_command, spawn_subagent, etc.).
- v51-x35 | done | W10 | Bug Fixes |  |  | **--no-subagents** flag now works correctly in headless / -p sessions.
- v51-x43 | done | W10 | Bug Fixes |  |  | **`/cd`** and the location picker now accept quoted or escaped folder paths.
- v51-x81 | already | W10 | Bug Fixes |  |  | **Background subagents** now respect saved approvals and --always-approve after the parent turn finishes.
- v51-x93 | done | W10 | Bug Fixes |  |  | Legacy UI density settings now combine correctly across config tiers and produce expected folding.
- v51-x104 | done | W10 | Bug Fixes |  |  | Scroll logging and acceleration calculations no longer produce backwards timestamps under load.
- v52-x05 | done | W10 | Bug Fixes |  |  | Approval cards for background subagents no longer disappear when the parent turn ends.
- v52-x14 | done | W10 | Bug Fixes |  |  | **Wrapped URLs** in prompts and quotes now link to the complete address instead of being cut at the wrap.
- v53-f01 | done | W10 | Features |  |  | **Wrapped shell commands** in tool and background-task rows copy back as one line.
- v59-f03 | done | W10 | Features |  |  | **`[Copy]` buttons** appear under code blocks in finished replies, labeled with the code's language or file name.
- v59-x06 | done | W10 | Bug Fixes |  |  | **Copy rows** under code blocks, tables, and diagrams display correctly after switching between minimal and fullscreen modes.
- v60-f02 | done | W10 | Features |  |  | **Shift+Y** in the fullscreen markdown viewer copies the code block under the cursor.
- v67-x01 | done | W10 | Bug Fixes |  |  | **Headless `grok -p` runs** exit when their work is done instead of hanging when a background task or subagent finishes and its output is read in the same turn.
- v67-x02 | done | W10 | Bug Fixes |  |  | **The theme picker in Settings** restores your previous theme when you leave it any way other than `Enter`, as `/theme` already does.
- v68-f03 | done | W10 | Features |  |  | **Terminal theme** now draws a subtle band behind your prompts using the colors your terminal reports.
- v70-f01 | done | W10 | Features |  |  | **Answered questions** now have a blank line between them, except in compact mode (`/compact-mode`).
- v72-f02 | done | W10 | Features |  |  | **Subagent and background task ids** mentioned in the transcript open that subagent's view or the task's output on click.
- v72-f04 | done | W10 | Features |  |  | **Subagents named in a reply** show as the subagent's label instead of its raw id once the reply finishes, as a link that opens its transcript.
- v73-f03 | done | W10 | Features |  |  | **Drag-selecting text in a `/btw` answer** scrolls the answer while you hold the pointer on or past the panel's edge.
- v73-f05 | done | W10 | Features |  |  | **Gruvbox dark theme** (`gruvbox-dark-hard`), selectable with `/theme`.
- v73-x02 | done | W10 | Bug Fixes |  |  | **Mouse wheel** in a `/btw` answer reaches the last lines on short terminals.
- v73-x03 | done | W10 | Bug Fixes |  |  | **Several Send nows in a row** no longer label the turns they stop "Turn cancelled by user" or jump the transcript view.
- v73-x07 | done | W10 | Bug Fixes |  |  | **Typing while the transcript has focus** moves any character, including non-ASCII text, to the prompt, and leaves a pending card or plan approval as it is.
- v73-x10 | done | W10 | Bug Fixes |  |  | **Lines with `|` that are not a Markdown table** wrap like other text instead of being cut off at the terminal edge.
- v73-x11 | done | W10 | Bug Fixes |  |  | **Transcript selection** stays on the same row when a row above it is removed.
- v74-f01 | done | W10 | Features |  |  | **Messages between subagents** appear as left-aligned rows under the bullet that name the sender and recipient, replacing the centered rows.
- v74-f04 | done | W10 | Features |  |  | **`[Copy]` button** in a finished `/btw` panel and its folded transcript row copies the whole answer, even when only part of it is visible.
- v74-f07 | done | W10 | Features |  |  | **Quotes in replies** get a `[Copy]` button that copies the whole quote as Markdown without its `>` markers.
- v74-f08 | done | W10 | Features |  |  | **Named subagent links** open on a plain click, so they work over SSH from macOS where a modified click can't reach Grok.
- v74-x06 | done | W10 | Bug Fixes |  |  | **`/btw` on a very short terminal** no longer swallows arrow keys, Page Up/Down or clicks while its panel is too small to draw.
- v74-x07 | done | W10 | Bug Fixes |  |  | **A code block's `[Copy]`** in the transcript copies while a queued prompt is open for editing, instead of copying nothing or closing the edit.
- v75-f04 | done | W10 | Features |  |  | **`Esc` on a `/btw` side question that hasn't been answered yet** cancels it, instead of letting it run on and reopening the panel when the answer arrives.
- v75-f07 | done | W10 | Features |  |  | **The `/btw` question in the panel's title** can be selected with the mouse and is copied to the clipboard when you release, like the answer text.
- v75-x17 | done | W10 | Bug Fixes |  |  | **Code blocks inside quotes** render every line under the quote's bars, quote copies turn reference links into inline links, and lines after multi-line math are numbered correctly.
- v75-x20 | done | W10 | Bug Fixes |  |  | **`/btw`** starts a side question only when it begins the message; a `/btw` later in the text goes to the main conversation as typed.
- v77-x01 | done | W10 | Bug Fixes |  |  | **Quote copy** now preserves & in links and double-clicks no longer fold thoughts when missing text.
- v78-f02 | done | W10 | Features |  |  | **Dragging in the transcript** now selects and copies colored text across message blocks instead of whole blocks.
- v79-x01 | done | W10 | Bug Fixes |  |  | **Copy buttons** under code blocks remain clickable while slash or other menus are open.
- v79-x13 | already | W10 | Bug Fixes |  |  | **Markdown links** containing LaTeX now render correctly without entering math mode.
- v80-x12 | done | W10 | Bug Fixes |  |  | **Shift+drag selection** beside the scrollbar no longer copies an extra block character at the end of each row.
- v82-f02 | done | W10 | Features |  |  | **Enter** (or `Ctrl+F`) expands or collapses long user messages directly in the transcript.
- v82-x07 | already | W10 | Bug Fixes |  |  | **Drag selection** from transcript text now autoscrolls immediately at the pane edge.
- v82-x12 | done | W10 | Bug Fixes |  |  | **Copied text** from tables, question cards and the fullscreen viewer now includes backticks around inline code.
- v85-x02 | skipped | SKIP | Bug Fixes | skip-superseded | v86-x33 | **Double-clicking a thinking block** now selects text instead of folding or expanding it.
- v85-x23 | done | W10 | Bug Fixes |  |  | **Replies** now preserve single newlines as line breaks instead of joining them into one paragraph.
- v85-x25 | done | W10 | Bug Fixes |  |  | **Skill reads** now show the skill's advertised name instead of its folder name in the scrollback and shell titles.
- v85-x26 | done | W10 | Bug Fixes |  |  | **Tool search rows** now start with Search, matching file-search rows.
- v85-x27 | done | W10 | Bug Fixes |  |  | **Skill-read titles** keep the skill's advertised name after a reload.
- v46-x05 | done | W11 | Bug Fixes |  |  | **Context compacted** line now shows the correct token count immediately after compaction instead of at the end of a long turn.
- v48-x03 | done | W11 | Bug Fixes |  |  | `read_file`, `search_replace`, and `grep` now handle large files, special files, and binary content more reliably and surface better errors.
- v48-x05 | done | W11 | Bug Fixes |  |  | **Cancelling one tool call** no longer kills commands started by other parallel calls.
- v49-x03 | already | W11 | Bug Fixes |  |  | **Allow once** in permission cards now applies only to the next shell command instead of the whole session.
- v49-x04 | already | W11 | Bug Fixes |  |  | **pkill -f** and **pgrep -f** commands are now rejected earlier when the pattern would kill their own shell wrapper.
- v50-f07 | done | W11 | Features |  |  | **Shell command output** now shows "Running …" while executing and "Ran …" when finished.
- v50-x02 | done | W11 | Bug Fixes |  |  | **Cancelled turns** now correctly mark unanswered tool calls as cancelled instead of succeeded.
- v50-x16 | done | W11 | Bug Fixes |  |  | `grok` now accepts a prompt via piped stdin in headless mode instead of trying to open the UI.
- v50-x41 | done | W11 | Bug Fixes |  |  | **Slash commands** now run regardless of case (e.g. /COMPACT or /Compact).
- v50-x42 | done | W11 | Bug Fixes |  |  | **/context** no longer shows an invented auto-compact threshold when the agent does not report one.
- v50-x43 | done | W11 | Bug Fixes |  |  | **Agent text** no longer keeps the pager redrawing when a tool call interrupts the sentence.
- v50-x44 | done | W11 | Bug Fixes |  |  | **CLI tool calls** no longer fail or overflow when the workspace directory is deleted or output is huge.
- v50-x48 | done | W11 | Bug Fixes |  |  | **Shell tool descriptions** now correctly state the actual output truncation limit, and grep respects globs relative to the current session directory.
- v50-x49 | done | W11 | Bug Fixes |  |  | **Compaction messages** now scroll into view instead of appearing below the bottom of the screen after a turn finishes.
- v50-x63 | done | W11 | Bug Fixes |  |  | **Grep** now respects Read deny rules that use a leading `./`.
- v51-f32 | already | W11 | Features |  |  | `grok agent stdio` now supports listing sessions via ACP and returns consistent reply envelopes.
- v51-f34 | done | W11 | Features |  |  | **--allowed-tools** is now accepted as an alias for --allow in headless mode.
- v51-x23 | done | W11 | Bug Fixes |  |  | **Headless JSON output** now reports the correct stop reason when the turn limit is reached and removes duplicate error prefixes.
- v51-x71 | done | W11 | Bug Fixes |  |  | **grok -p -s** with a reused session id now shows the plain refusal message instead of JSON-RPC noise.
- v51-x95 | done | W11 | Bug Fixes |  |  | Background shell commands now fail immediately when the working directory does not exist.
- v51-x103 | done | W11 | Bug Fixes |  |  | The agent stdio mode now returns clearer errors for malformed client requests and consistent recap replies.
- v51-x109 | done | W11 | Bug Fixes |  |  | Running /compact on an empty session no longer resets the reported context window.
- v51-x111 | already | W11 | Bug Fixes |  |  | **Background shell commands** no longer flip back to running when late output arrives.
- v52-x01 | already | W11 | Bug Fixes |  |  | **Grep searches** that time out or fail now show an error instead of appearing as empty results.
- v52-x04 | already | W11 | Bug Fixes |  |  | **Shell commands** no longer keep running after you quit grok or it receives a signal.
- v52-x09 | done | W11 | Bug Fixes |  |  | `grok -p --effort` now prints a warning when the model ignores the flag and refuses invalid effort levels.
- v52-x12 | done | W11 | Bug Fixes |  |  | **Grep** and **list_dir** now report a clear error when the search root or directory cannot be read instead of silently returning no results.
- v52-x18 | done | W11 | Bug Fixes |  |  | Headless prompts that start with a byte-order mark no longer send the mark to the model or break JSON prompt files.
- v52-x22 | done | W11 | Bug Fixes |  |  | **Context overflow errors** now trigger automatic compaction instead of failing the turn.
- v52-x24 | done | W11 | Bug Fixes |  |  | **Auto-compaction** now stops after three context refills in a row instead of looping forever.
- v52-x27 | done | W11 | Bug Fixes |  |  | **[permission] rules** now load alongside compact deny/allow/ask lists in config.toml.
- v53-x07 | done | W11 | Bug Fixes |  |  | **search_replace** refuses an `old_string` that matches again at an overlapping position, so it no longer edits the wrong match.
- v53-x08 | done | W11 | Bug Fixes |  |  | **read_file** reports the correct line count for files that end with a newline and no longer returns an empty line past the end.
- v53-x20 | done | W11 | Bug Fixes |  |  | **Editing a queued command** such as `/compact` is refused with a message, so your new text is kept.
- v54-x05 | done | W11 | Bug Fixes |  |  | **Wrapped URLs** in shell command descriptions link to the full address on every row.
- v62-x01 | done | W11 | Bug Fixes |  |  | **Headless mode** (`grok -p`) waits for the follow-up turn that a finished background task starts before exiting, and a `--background-wait-timeout` that stops pending work exits with an error instead of success.
- v64-f02 | done | W11 | Features |  |  | **Auto mode** runs a shell command without review only when every command in it matches an allowlist entry; anything else asks first. Permission rules read each word the way bash passes it to the program.
- v64-x11 | done | W11 | Bug Fixes |  |  | **Shell commands** run correctly on zsh when your startup files alias `grep` or replace `run-help`.
- v74-x20 | done | W11 | Bug Fixes |  |  | **Headless runs stopped by Ctrl-C or SIGTERM** end their `json`, `streaming-json` or `streaming-messages-json` output with a closing record that keeps the run's outcome, instead of cutting off the stream.
- v74-x33 | done | W11 | Bug Fixes |  |  | **Context window**: a larger window picked with `/context-window` or set with `context_window` in a `[model."<id>"]` table stays in effect, so compaction no longer starts early after the session sits idle, after a failed request such as a rate limit, or until you restart.
- v76-x01 | done | W11 | Bug Fixes |  |  | **Shell commands** correctly handle startup functions containing special characters.
- v79-x10 | already | W11 | Bug Fixes |  |  | **Double-clicking** a view close no longer accidentally stops a background task or subagent.
- v80-x02 | done | W11 | Bug Fixes |  |  | **Grep results** now display tab characters as spaces so columns line up correctly.
- v82-x06 | done | W11 | Bug Fixes |  |  | **`grok -p --resume`** now requires a valid session ID and refuses empty values early.
- v82-x11 | done | W11 | Bug Fixes |  |  | **Headless runs** no longer trigger unnecessary turn-summary model calls.
- v85-x07 | done | W11 | Bug Fixes |  |  | **A subagent that hits its turn limit** now returns its work and wakes the parent.
- v85-x09 | done | W11 | Bug Fixes |  |  | **Follow-ups sent into a running turn** are no longer dropped when that turn stops at its cap or on repeated tool calls.
- v85-x14 | done | W11 | Bug Fixes |  |  | **Ctrl+C** now cancels a /compact that was queued while another turn was running.
- v85-x19 | done | W11 | Bug Fixes |  |  | **Skills** now expand `${ARGUMENTS}` and `${ARGUMENTS[N]}` in the skill body.
- v85-x20 | done | W11 | Bug Fixes |  |  | **Headless plain and json output** now start a new paragraph after tool calls.
- v46-x02 | done | W12 | Bug Fixes |  |  | **Tool search** activity now correctly folds as "Ran N tool searches" instead of claiming MCP tool results.
- v46-x06 | done | W12 | Bug Fixes |  |  | **Enter on video cards** no longer attempts playback in terminals that cannot show it or lack ffmpeg.
- v46-x07 | done | W12 | Bug Fixes |  |  | **Video cards** now open the file in the default player on Enter in terminals without inline playback support, and no longer get stuck trying to extract posters without ffmpeg.
- v48-x04 | done | W12 | Bug Fixes |  |  | **Ask rules for WebSearch and WebFetch** now correctly show a prompt instead of auto-running.
- v49-x02 | already | W12 | Bug Fixes |  |  | **Web searches, fetches, and image generation** now correctly respect the prompt_policy setting and rule decisions before prompting.
- v50-x20 | done | W12 | Bug Fixes |  |  | When multiple MCP servers expose a tool with the same name, `search_tool` now returns all of them.
- v50-x21 | done | W12 | Bug Fixes |  |  | Concurrent Grok windows editing settings no longer lose or corrupt config.toml entries such as MCP servers or permission rules.
- v50-x27 | done | W12 | Bug Fixes |  |  | Imagine replies that are not valid images are now rejected instead of being saved as .jpg files.
- v50-x29 | done | W12 | Bug Fixes |  |  | **Re-encoded images** are now oriented correctly using their EXIF tags instead of appearing sideways.
- v50-x32 | done | W12 | Bug Fixes |  |  | **Transparent images** are now kept as PNG when re-encoded instead of turning black.
- v51-f03 | done | W12 | Features |  |  | **`/imagine`** and similar commands now run the matching bundled skill when the required tools are unavailable.
- v51-f05 | already | W12 | Features |  |  | **Web fetch approval cards** now include "always allow" and "never allow" domain options that persist for the folder.
- v51-f08 | deferred | W12 | Features |  |  | **Chrome profiles** can now be persisted across restarts using durable state directories.
- v51-f09 | deferred | W12 | Features |  |  | Workspace server sessions now share one Chrome instance for cookies and storage.
- v51-f31 | deferred | W12 | Features |  |  | Browser tabs can now be restored on demand instead of all at once when a session resumes.
- v51-x16 | already | W12 | Bug Fixes |  |  | Images from tools are now validated so bad files no longer break the current turn or future replays.
- v51-x17 | deferred | W12 | Bug Fixes |  |  | Screenshots and other image artifacts saved by the browser tool are now stored as real image files.
- v51-x18 | already | W12 | Bug Fixes |  |  | Rate-limit errors now show the expected message; very small images are rejected early.
- v51-x25 | already | W12 | Bug Fixes |  |  | **Dragging images** from a file manager onto terminals like GNOME Terminal or xfce4-terminal now attaches them correctly.
- v51-x41 | done | W12 | Bug Fixes |  |  | **Ctrl+C during a turn** now cancels the turn even when a modal such as /mcps or the block viewer is open.
- v51-x45 | already | W12 | Bug Fixes |  |  | Large file writes or many screenshots no longer end the session.
- v51-x48 | deferred | W12 | Bug Fixes |  |  | Downloads via FetchMcpResource are now refused in plan mode and resolve paths consistently.
- v51-x50 | already | W12 | Bug Fixes |  |  | Slash commands like /imagine now work regardless of capitalization and correctly substitute skills when tools are missing.
- v51-x90 | deferred | W12 | Bug Fixes |  |  | Workspace server now starts with per-session private Chrome by default.
- v51-x102 | already | W12 | Bug Fixes |  |  | Permission cards for MCP tools can no longer be tricked into showing fake option rows.
- v51-x107 | already | W12 | Bug Fixes |  |  | **Web search and image approval cards** now only offer always-approve mode to clients that support it.
- v51-x113 | deferred | W12 | Bug Fixes |  |  | **Browser tabs** restore and close more reliably with fewer races.
- v51-x116 | done | W12 | Bug Fixes |  |  | **Voice error messages** now display with correct punctuation.
- v52-x08 | done | W12 | Bug Fixes |  |  | **Pasted images** that exceed the 50 MB send limit are now rejected with a clear message instead of silently dropped.
- v52-x15 | done | W12 | Bug Fixes |  |  | **@mentions and image placeholders** now respect Read deny rules and are omitted from the prompt.
- v52-x21 | done | W12 | Bug Fixes |  |  | MCP tool replies containing invalid characters no longer cause the call to time out.
- v52-x32 | done | W12 | Bug Fixes |  |  | HTTP MCP tools that return a JSON-RPC error are now executed only once.
- v53-x02 | done | W12 | Bug Fixes |  |  | **`/feedback`** stays open while you type when a permission request, question, or MCP prompt arrives.
- v53-x11 | done | W12 | Bug Fixes |  |  | **Parallel MCP tool calls** that ask for input each show their own prompt.
- v53-x19 | done | W12 | Bug Fixes |  |  | **Stdio MCP servers** expand a leading `~` in their command and arguments to your home directory.
- v53-x23 | done | W12 | Bug Fixes |  |  | **Send now (Ctrl+Enter)** no longer answers the stop-subagents panel or an MCP prompt card.
- v54-x01 | done | W12 | Bug Fixes |  |  | **Pasted Windows line endings** reach the model as newlines, markdown images no longer show a stray "!", and dollar amounts that are not math stay plain text.
- v54-x11 | done | W12 | Bug Fixes |  |  | **Failed MCP tool rows** wrap the error to the screen width and keep its line breaks.
- v63-x05 | done | W12 | Bug Fixes |  |  | **Custom models on Chat Completions endpoints outside xAI** no longer fail turns with a tool schema error when MCP servers are connected.
- v64-f05 | done | W12 | Features |  |  | **HTTP connections**, including remote MCP servers, accept gzip, brotli, zstd, and deflate compressed responses.
- v64-x03 | done | W12 | Bug Fixes |  |  | **Web search** works from a session's first turn, and in subagents, when the search model signs in through an external auth provider.
- v64-x10 | done | W12 | Bug Fixes |  |  | **Custom models on the Responses API** keep the turn going when a web search call starts without an action.
- v64-x12 | done | W12 | Bug Fixes |  |  | **Voice dictation preview** grows the prompt as you speak and keeps the newest words in view.
- v66-x02 | done | W12 | Bug Fixes |  |  | **Selected and highlighted rows** stay readable on every theme because reverse-video text is never dimmed. This fixes faint descriptions in selected menu rows on the `terminal` theme in terminals such as Kitty.
- v68-f06 | done | W12 | Features |  |  | **Image placeholders** in the transcript now show whether the actual image was sent or only the text was typed.
- v68-x04 | done | W12 | Bug Fixes |  |  | **Send Now prompts** and rewound turns now correctly restore and mark any images that were originally sent.
- v68-x05 | done | W12 | Bug Fixes |  |  | **Resumed sessions** now show the correct sent or struck-through state for image placeholders.
- v71-f02 | done | W12 | Features |  |  | **Image chips in the prompt** use the same green as sent images in the transcript.
- v71-f03 | done | W12 | Features |  |  | **Hovering an image chip** in the transcript shows the image that was sent, or why it was not attached.
- v71-f06 | deferred | W12 | Features |  |  | **Inline images** display in Noctty on Windows.
- v71-x01 | done | W12 | Bug Fixes |  |  | **Image chips** in your messages stay whole on one row when the message wraps.
- v71-x02 | already | W12 | Bug Fixes |  |  | **Images the server rejects** are removed from the conversation, so the notice that images were left out no longer repeats, and grows, on every later turn.
- v72-x07 | already | W12 | Bug Fixes |  |  | **MCP tools built with FastMCP or the official MCP SDK** send their result to the model once instead of twice, so each call uses about half the context.
- v72-x09 | done | W12 | Bug Fixes |  |  | **MCP servers over stdio** no longer lose part of a long reply line, such as a large tool list, when a read is interrupted.
- v73-x06 | done | W12 | Bug Fixes |  |  | **Queued images** show as green chips in the queue pane, as in the prompt.
- v75-x06 | done | W12 | Bug Fixes |  |  | **Generated image and video paths** with wide characters such as Chinese, Japanese or emoji fit their row and keep the file name, and Windows paths keep it too.
- v75-x09 | done | W12 | Bug Fixes |  |  | **Cut-off Fetch, Web Search and MCP tool output** ends with the same `… +N lines · <key> to view all` row as code cells, naming your viewer key, and one hidden line reads `+1 line`.
- v77-x02 | already | W12 | Bug Fixes |  |  | MCP server connections no longer restart unnecessarily on session reloads or updates.
- v78-x02 | done | W12 | Bug Fixes |  |  | **Dropped-image notice** no longer appears inside the user's own message in transcripts or history.
- v79-f02 | deferred | W12 | Features |  |  | **Link cards** now appear by default for links that cannot be opened.
- v79-x07 | done | W12 | Bug Fixes |  |  | **macOS** documentation now recommends `Ctrl+V` to paste screenshots.
- v79-x08 | done | W12 | Bug Fixes |  |  | **Mermaid diagrams** now correctly break lines on `\n` and `<br>` instead of printing the literal characters.
- v79-x09 | already | W12 | Bug Fixes |  |  | **MCP sign-in URL copy** feedback now correctly indicates verification status.
- v80-x01 | done | W12 | Bug Fixes |  |  | **Failed web fetches** now show the actual error reason when expanded.
- v80-x07 | done | W12 | Bug Fixes |  |  | **Read headers** and video overlays now handle narrow terminals and CJK text correctly.
- v81-x02 | done | W12 | Bug Fixes |  |  | Labels for MCP servers, LSP servers and URL copy hints now use consistent uppercase spelling throughout the UI.
- v81-x22 | done | W12 | Bug Fixes |  |  | **MCP elicitation** prompts now read "MCP server …" to match the rest of the UI.
- v81-x26 | done | W12 | Bug Fixes |  |  | MCP elicitation cards no longer crash when drawn in very narrow or short terminal areas.
- v46-x01 | done | W13 | Bug Fixes |  |  | **MCP server sources** are now correctly reported by `grok inspect` and the MCP doctor.
- v47-x01 | done | W13 | Bug Fixes |  |  | Error messages on the home and login screens now wrap properly in narrow terminals.
- v48-x06 | done | W13 | Bug Fixes |  |  | **Authentication recovery** no longer automatically retries refused prompts after login; the sign-in block now requires manual resend.
- v50-x33 | done | W13 | Bug Fixes |  |  | **The bundled ripgrep** is now available to terminal commands even on images that do not install it.
- v50-x38 | done | W13 | Bug Fixes |  |  | **grok doctor** now reports the exact config file or setting that prevents Grok from starting instead of saying zero issues.
- v50-x40 | done | W13 | Bug Fixes |  |  | **grok doctor fix** now opens its confirmation card on Cancel to prevent accidental edits to shell or tmux config.
- v51-f29 | done | W13 | Features |  |  | grok -p now runs auth_provider_command when no login is stored.
- v51-x12 | done | W13 | Bug Fixes |  |  | Sign-in failures now show a clear plain-English message with the next step instead of raw errors.
- v53-x14 | done | W13 | Bug Fixes |  |  | **`grok plugin install`** interrupted mid-clone on Linux no longer leaves a partial folder that blocks the retry.
- v59-f02 | done | W13 | Features |  |  | **`grok --resume <title>`** matches a title whatever separates its words, so `fix-login-bug` finds "Fix login bug".
- v60-x01 | done | W13 | Bug Fixes |  |  | **`grok --resume <title>`** with a title that matches no local session reports the miss right away instead of trying a remote restore and asking you to sign in.
- v62-x05 | done | W13 | Bug Fixes |  |  | **`grok update`** and **`grok login`** no longer crash when stdout or stderr is closed or unwritable.
- v64-f06 | done | W13 | Features |  |  | **Plugin install suggestions** above the prompt are off when `disable_plugins = true` is set.
- v69-x02 | done | W13 | Bug Fixes |  |  | **`grok doctor`** and `/doctor` now point out a leftover `[ui] vim_mode` key (now `[keys] vim`) or the retired `[ui] simple_mode` key in your config.
- v73-f04 | done | W13 | Features |  |  | **Automatic updates** stop retrying a new version that fails to start on this machine until a newer version is out, and each launch says to run `grok update` to see why.
- v74-f03 | done | W13 | Features |  |  | **`/mcps`**: when a browser can't open an MCP server's sign-in URL, the URL shows in a panel you can copy with `c` or the `[copy the url]` button.
- v74-f06 | done | W13 | Features |  |  | **`!` mode Tab completion** offers commands installed as symlinks, such as Homebrew, npm, rustup and Debian alternatives binaries.
- v74-x05 | already | W13 | Bug Fixes |  |  | **`grok update`** runs when `GROK_SANDBOX`, `--sandbox` or config sets a sandbox profile, unless Grok is already running confined.
- v74-x08 | done | W13 | Bug Fixes |  |  | **`grok logout`** stays signed out when another running Grok refreshes its sign-in, instead of signing you back in on the next launch.
- v74-x12 | already | W13 | Bug Fixes |  |  | **Grok running confined in a sandbox** never starts an update on its own and tells you to run `grok update` instead.
- v74-x13 | done | W13 | Bug Fixes |  |  | **Quitting to install an update** with `Ctrl+U` on the welcome screen exits within the usual exit deadline instead of sometimes hanging after "Update installed".
- v74-x14 | done | W13 | Bug Fixes |  |  | **`grok update --force-reinstall`**, or `grok update --version` with the installed version, keeps your working `grok` on Linux and macOS when the download fails its checks, instead of deleting it.
- v74-x15 | already | W13 | Bug Fixes |  |  | **Windows installers** check that the downloaded build runs before replacing `grok.exe` and `agent.exe`, and keep the existing install when it doesn't, such as when a proxy serves a blocked-download page.
- v74-x17 | already | W13 | Bug Fixes |  |  | **Installers** keep the installed `grok` when a proxy or cache returns an empty download, instead of replacing it with an empty file and reporting success.
- v74-x32 | already | W13 | Bug Fixes |  |  | **Minimal mode**: "Sign-in failed" shows in the error color instead of the warning color.
- v78-x03 | done | W13 | Bug Fixes |  |  | **grok update --channel** now gives a clear error and steps when bin/grok was installed by npm.
- v78-x04 | done | W13 | Bug Fixes |  |  | `grok update` and channel switches now work correctly for Homebrew cask installs and show the right commands.
- v79-x05 | already | W13 | Bug Fixes |  |  | **Authentication error messages** during sign-in no longer repeat the underlying cause.
- v81-x17 | done | W13 | Bug Fixes |  |  | **CLI success messages** now consistently omit trailing periods to match the rest of the tool.
- v81-x23 | done | W13 | Bug Fixes |  |  | **CLI tables** and progress messages now use the same ellipsis style and no longer overflow with wide text.
- v82-f01 | done | W13 | Features |  |  | **`grok update`** now delegates to the self-updating build in `~/.grok/bin` when needed.
- v82-x01 | already | W13 | Bug Fixes |  |  | **Sign-in screen** now renders correctly on the legacy Windows console.
- v82-x13 | already | W13 | Bug Fixes |  |  | **Browser sign-in** finishes against the login stored now, and is refused if another window removed that login.
- v82-x14 | already | W13 | Bug Fixes |  |  | **Sign-in screen** now starts fresh after logout or a cancelled login.
- v83-x02 | already | W13 | Bug Fixes |  |  | **A follow-up click** after you accept the consent notice or trust a folder no longer acts on the next screen before it is drawn.
- v84-x02 | done | W13 | Bug Fixes |  |  | **grok update** now explains when it ran from a different copy and what to do next.
- v84-x04 | already | W13 | Bug Fixes |  |  | **Fixed a bug** where pressing Ctrl+N on a mid-session sign-in screen could open an extra session after you later signed in.
- v85-f05 | done | W13 | Features |  |  | **`grok inspect`** now counts hooks and MCP servers from inline plugins.
- v85-x15 | done | W13 | Bug Fixes |  |  | **grok update** no longer hangs while cleaning up old downloads.
- v85-x28 | done | W13 | Bug Fixes |  |  | **`grok inspect`** hides plugin hooks and LSP servers in an untrusted folder, matching a session.
- v46-x03 | done | W14 | Bug Fixes |  |  | **Client rules** supplied at session start are now preserved when the system prompt is rebuilt later.
- v47-f01 | done | W14 | Features |  |  | **Model switch responses** from the agent now update the displayed model list and context window.
- v48-x01 | done | W14 | Bug Fixes |  |  | **`/rewind`** now only lists prompts you typed yourself and skips automatic runtime turns.
- v50-f02 | done | W14 | Features |  |  | **Clicking the git branch** in the header now copies the full branch name.
- v50-f03 | done | W14 | Features |  |  | **Long branch names** now abbreviate on narrow terminals while remaining copyable.
- v50-f04 | already | W14 | Features |  |  | **Targeted cancels** now stop only the specific response when requested by clients.
- v50-f08 | deferred | W14 | Features |  |  | **Live preview pins** now include whether an app was observed behind the URL.
- v50-x03 | done | W14 | Bug Fixes |  |  | **Long error messages** in the /usage and /session-info modals now wrap instead of being truncated.
- v50-x05 | already | W14 | Bug Fixes |  |  | **Stalled model calls** during turns now retry before failing the turn.
- v50-x07 | already | W14 | Bug Fixes |  |  | **Long sessions** no longer disconnect when the conversation exceeds 4 MiB.
- v50-x10 | done | W14 | Bug Fixes |  |  | **Failed file writes** now leave the previous contents instead of an empty file.
- v50-x11 | done | W14 | Bug Fixes |  |  | **Fixed /loop and scheduler_create** so non-ASCII intervals like 5分 no longer crash the session.
- v50-x13 | done | W14 | Bug Fixes |  |  | **Fixed closing a busy tab** so queued prompts are no longer sent to the model.
- v50-x14 | done | W14 | Bug Fixes |  |  | **Fixed relative --cwd** so `grok --cwd a` no longer ends up running inside `a/a`.
- v50-x15 | done | W14 | Bug Fixes |  |  | The terminal title now shows "Action Required" for any background session waiting on approval.
- v50-x17 | already | W14 | Bug Fixes |  |  | An admin-set `[features] title_refresh = false` in requirements.toml now correctly disables title refresh even when GROK_TITLE_REFRESH is set.
- v50-x19 | done | W14 | Bug Fixes |  |  | An admin pin of `[cli] use_leader = false` now correctly prevents `--leader` from starting a leader process.
- v50-x26 | done | W14 | Bug Fixes |  |  | Drafts saved by the model now appear under their actual titles in /feedback.
- v50-x31 | done | W14 | Bug Fixes |  |  | **Tab characters** in terminal command output are now preserved when shown to the model.
- v50-x34 | done | W14 | Bug Fixes |  |  | **Request bodies** now stay under a small configured `max_request_bytes` limit instead of growing past it.
- v50-x35 | done | W14 | Bug Fixes |  |  | **Effort level** now stays the same after a bare `/model` switch instead of jumping to the new model's default.
- v50-x37 | done | W14 | Bug Fixes |  |  | **Feedback submissions** now show accurate success or failure messages without premature thanks or duplicated prefixes.
- v50-x39 | done | W14 | Bug Fixes |  |  | **Recap summaries** now appear on screen automatically instead of requiring manual scrolling.
- v50-x45 | done | W14 | Bug Fixes |  |  | **Logs written to files or when NO_COLOR is set** are now plain text instead of containing color codes.
- v50-x46 | done | W14 | Bug Fixes |  |  | **Prompts now fail immediately** with a clear message if the session's working directory no longer exists instead of failing later or recreating it.
- v50-x47 | done | W14 | Bug Fixes |  |  | **grok -w** now works correctly with separate-git-dir repositories and shows clear errors when run outside a git repo or on an empty repo.
- v50-x54 | done | W14 | Bug Fixes |  |  | Merge and rebase conflicts now appear in the changes list instead of being hidden.
- v50-x55 | done | W14 | Bug Fixes |  |  | Fixed a crash when starting a new session with durable rewind checkpoints enabled.
- v50-x59 | done | W14 | Bug Fixes |  |  | Discard now affects only the exact files you select instead of also deleting or reverting similarly-named files.
- v50-x61 | done | W14 | Bug Fixes |  |  | **Chat Completions streams** that end without a finish reason are now retried instead of returning partial output.
- v51-f06 | already | W14 | Features |  |  | **Slash command completion** now updates live when skills are added or changed during a session.
- v51-f07 | deferred | W14 | Features |  |  | **Request form** now securely collects and fills sensitive details like passwords or card numbers without sending values to the model.
- v51-f10 | done | W14 | Features |  |  | **`/feedback` Drafts tab** now supports `G` / `Home` and `End` to jump to the first or last draft.
- v51-f20 | already | W14 | Features |  |  | **Interactive sessions** now include the Grok Build user guide location so the agent can answer usage questions.
- v51-f33 | done | W14 | Features |  |  | Answering an approval with a message now tells the model it is a follow-up.
- v51-x05 | done | W14 | Bug Fixes |  |  | **The follow indicator no longer appears** when only blank padding sits below the viewport.
- v51-x06 | done | W14 | Bug Fixes |  |  | **Search failures now keep the original pattern** instead of showing an empty Search "".
- v51-x07 | done | W14 | Bug Fixes |  |  | **Sessions that open without a model list now use the public Auto id** and succeed on every account.
- v51-x08 | already | W14 | Bug Fixes |  |  | Background wake turns that request plan changes or mode switches are now handled correctly.
- v51-x09 | already | W14 | Bug Fixes |  |  | Model-call retries now show progress status instead of a generic waiting message.
- v51-x13 | done | W14 | Bug Fixes |  |  | Logging out now stops any running turns on local sessions instead of leaving them active.
- v51-x15 | done | W14 | Bug Fixes |  |  | `/find` now keeps match counts and navigation accurate while replies or command output stream in.
- v51-x20 | done | W14 | Bug Fixes |  |  | Opening the queue with Up now scrolls so the selected follow-up is visible.
- v51-x21 | done | W14 | Bug Fixes |  |  | Command output that contains clear-screen codes is no longer discarded.
- v51-x26 | done | W14 | Bug Fixes |  |  | **Plan comments** added while a revision runs are now preserved and sent when the plan is approved.
- v51-x30 | done | W14 | Bug Fixes |  |  | A feedback send now shows "Sending feedback…" immediately; failed sends no longer repeat the lead phrase.
- v51-x32 | done | W14 | Bug Fixes |  |  | **Error hints** for legacy session import now appear in full instead of being cut off by the pager.
- v51-x33 | already | W14 | Bug Fixes |  |  | **Skills** in the folder where grok started now correctly show as (local).
- v51-x38 | done | W14 | Bug Fixes |  |  | **Write approval cards** now show the existing file contents that will be replaced.
- v51-x39 | already | W14 | Bug Fixes |  |  | **Slash command completion** now shows the correct name for files under commands/ instead of always showing /commands.
- v51-x47 | done | W14 | Bug Fixes |  |  | **`/find`** now scrolls to the exact wrapped row containing the current match.
- v51-x51 | done | W14 | Bug Fixes |  |  | Turning off bypass mode without naming a session now correctly restores prompts in all open sessions.
- v51-x52 | done | W14 | Bug Fixes |  |  | /delete with extra text now shows an error instead of deleting the current session.
- v51-x53 | done | W14 | Bug Fixes |  |  | **Failed /feedback** status messages now wrap inside the dialog instead of clipping at the border.
- v51-x61 | done | W14 | Bug Fixes |  |  | Typing a hidden command such as `/cd` in a session and pressing Enter now runs it instead of accepting a near-match skill.
- v51-x70 | done | W14 | Bug Fixes |  |  | List, Read, and Open keep one SQLite snapshot during a concurrent v2 hardening migration, so those calls no longer fail between statements.
- v51-x73 | done | W14 | Bug Fixes |  |  | Collapsed Search, List, Fetch, and MCP rows keep the Windows file name and show a failure or cancel on the header.
- v51-x74 | done | W14 | Bug Fixes |  |  | `--system-prompt` replaces the agent prompt and still appends the rules from `--append-system-prompt`.
- v51-x76 | done | W14 | Bug Fixes |  |  | Number keys on a multi-select question toggle answers and leave the card open until Enter submits.
- v51-x77 | done | W14 | Bug Fixes |  |  | A slash-command notice typed while a reply streams is added below that reply and does not page-flip over it.
- v51-x82 | done | W14 | Bug Fixes |  |  | A per-session system prompt override uses only that session's rules, not rules left on the process by another session.
- v51-x83 | done | W14 | Bug Fixes |  |  | A stalled model connection says `Connection stalled` and tells you to check the network.
- v51-x84 | done | W14 | Bug Fixes |  |  | An invalid `[model_providers.<id>]` table fails startup and names that table instead of being skipped.
- v51-x85 | done | W14 | Bug Fixes |  |  | **Narrow feedback dialog** now shows full draft titles and readable confirm prompts.
- v51-x87 | done | W14 | Bug Fixes |  |  | Dialogs like /feedback no longer disappear on very short terminal windows.
- v51-x94 | already | W14 | Bug Fixes |  |  | Approval answers sent after a turn ends no longer affect the turn.
- v51-x99 | done | W14 | Bug Fixes |  |  | Editing a queued prompt now prevents accidental removal with a stale client view.
- v51-x106 | done | W14 | Bug Fixes |  |  | Delete operations now correctly match `Bash(rm …)` ask/deny rules even when the path contains `..` or the cwd is a symlink.
- v51-x112 | done | W14 | Bug Fixes |  |  | Only slash commands at the start of a message trigger skills.
- v51-x114 | already | W14 | Bug Fixes |  |  | Fast model names in the footer no longer show double parentheses.
- v51-x118 | done | W14 | Bug Fixes |  |  | **Project skills** are now labeled correctly for nested projects.
- v52-f05 | already | W14 | Features |  |  | Command status-line scripts now see the current turn's prompt ID and start time while the turn is active.
- v52-x02 | done | W14 | Bug Fixes |  |  | **`/model` switches** that fail no longer change the footer or saved default model.
- v52-x03 | done | W14 | Bug Fixes |  |  | **Export and copy** commands no longer overwrite an existing file; they refuse with a clear message.
- v52-x07 | done | W14 | Bug Fixes |  |  | **grok inspect** no longer warns about valid pins that only requirements.toml accepts.
- v52-x13 | done | W14 | Bug Fixes |  |  | **Cancelled terminal commands** now show the actual command that was stopped.
- v52-x16 | done | W14 | Bug Fixes |  |  | **Restarting** after a model switch no longer reverts to the previous model.
- v52-x26 | done | W14 | Bug Fixes |  |  | **Project rules files** that resolve outside the git root or workspace folder are now skipped.
- v52-x29 | done | W14 | Bug Fixes |  |  | **Approval cards** now close the block viewer so the card is visible.
- v53-f06 | done | W14 | Features |  |  | **Multi-file edits** show how many other files the edit changed.
- v53-x03 | done | W14 | Bug Fixes |  |  | **Persistent shell** runs your command even when restoring its saved state fails.
- v53-x04 | done | W14 | Bug Fixes |  |  | **`/fork`** is refused while an approval request is open, so the approval keys keep answering that request.
- v53-x05 | done | W14 | Bug Fixes |  |  | **`grok --help`** and **`grok --version`** no longer create a `.grok` folder.
- v53-x06 | done | W14 | Bug Fixes |  |  | **Wrapped URLs** in tool headers link to the full address on every row.
- v53-x12 | done | W14 | Bug Fixes |  |  | **`/feedback` Drafts** load the valid drafts when one saved draft is invalid.
- v53-x16 | done | W14 | Bug Fixes |  |  | **Edit diffs** mark removed and added lines with `-` and `+` when color is off.
- v53-x17 | done | W14 | Bug Fixes |  |  | **Session usage** keeps every turn when two windows write to the same session.
- v53-x18 | done | W14 | Bug Fixes |  |  | **Failed directory listings** expand to show why they failed.
- v53-x21 | done | W14 | Bug Fixes |  |  | **`/docs`** opens the exact guide or picker you type.
- v54-x02 | done | W14 | Bug Fixes |  |  | **Write approval cards** show a binary or unreadable file as unreadable instead of garbled text.
- v54-x03 | already | W14 | Bug Fixes |  |  | **Prompts you send while a session is resuming at startup** are queued and sent once it loads instead of staying in the composer.
- v54-x04 | done | W14 | Bug Fixes |  |  | **A corrupt active-sessions registry** no longer stops new sessions from registering: grok keeps a backup, salvages the session rows it can read, and warns you.
- v54-x07 | done | W14 | Bug Fixes |  |  | **Links** are clickable in herdr panes.
- v54-x10 | done | W14 | Bug Fixes |  |  | **Startup** is faster when `TMUX` names a tmux server that has stopped.
- v54-x12 | done | W14 | Bug Fixes |  |  | **`[skills].ignore`** matches a symlinked SKILL.md by the folder that holds it.
- v54-x13 | done | W14 | Bug Fixes |  |  | **Failed file reads** expand to show why they failed.
- v59-x05 | done | W14 | Bug Fixes |  |  | **Grok** no longer crashes at startup when the `SENTRY_DSN` environment variable holds an invalid value.
- v59-x07 | done | W14 | Bug Fixes |  |  | **Copying** a code block or a whole reply keeps its original tabs instead of turning them into spaces.
- v62-x03 | done | W14 | Bug Fixes |  |  | **Enter on a highlighted slash command** with optional arguments runs the command instead of leaving a trailing space in the composer.
- v63-x02 | done | W14 | Bug Fixes |  |  | **Plan reviews** at the end of a turn wait until you close an open `/feedback` dialog, question, tool prompt, or queued prompt edit.
- v63-x04 | done | W14 | Bug Fixes |  |  | **`/fork`** keeps the parent session's model and effort when Grok was started with `-m` or `--effort`.
- v64-x02 | done | W14 | Bug Fixes |  |  | **A new session that fails to start** puts what you typed back in the prompt you return to, instead of losing it.
- v64-x07 | done | W14 | Bug Fixes |  |  | **External OpenTelemetry export** keeps sending logs and metrics when `OTEL_EXPORTER_OTLP_COMPRESSION` is set to `gzip` or `zstd`.
- v64-x08 | done | W14 | Bug Fixes |  |  | **`[model.*]` tables** without a context window take the window and API of another table that sends the same model, instead of the 200,000-token fallback.
- v64-x09 | done | W14 | Bug Fixes |  |  | **Grok on macOS without a GUI session**, such as over SSH, no longer hangs on its first modifier-key check.
- v65-f04 | done | W14 | Features |  |  | **`grok --help`** gives each command and option a one-line summary, and `grok help -h` and `grok help --help` print the help command's own help instead of an error.
- v65-x02 | done | W14 | Bug Fixes |  |  | **`DISABLE_TELEMETRY` and `DISABLE_ERROR_REPORTING`** turn telemetry and crash reports off for any non-empty value, including `0` and `false`. A `GROK_TELEMETRY_ENABLED` or `GROK_ERROR_REPORTING` value Grok can't read also counts as off.
- v68-f04 | done | W14 | Features |  |  | **Mode-switch toast** now shows the mode name (Agent, Plan, Ask) in the mode's own color.
- v69-x01 | done | W14 | Bug Fixes |  |  | **`[ui] simple_mode`** is retired and no longer has any effect; sessions always open with the prompt focused.
- v70-f02 | deferred | W14 | Features |  |  | **`GROK_DISABLE_EXPERIMENTS`** turns off every `[[experiments]]` entry in your configuration; `[experiments] enabled = false` in any configuration file does the same.
- v70-x01 | done | W14 | Bug Fixes |  |  | **`/plugins`** now counts only the plugin skills that load, and says how many were skipped because they link outside the plugin folder.
- v71-f07 | done | W14 | Features |  |  | **Answers to the agent's questions** show one row per question and answer, and end in `…` only when the text is cut.
- v71-x03 | done | W14 | Bug Fixes |  |  | **Feedback draft rows** show the draft's state: drafted, declined, cancelled or failed.
- v71-x04 | done | W14 | Bug Fixes |  |  | **A slash menu closed with `Esc`** no longer reopens by itself when the command list refreshes, such as right after startup.
- v71-x05 | done | W14 | Bug Fixes |  |  | **Turn failed rows** no longer repeat a generic "Request failed:" before the error.
- v72-f01 | done | W14 | Features |  |  | **Relative file paths** in the agent's output, such as `src/app/main.rs`, open on click when the file exists under the session's folder, as absolute paths already do.
- v72-f03 | done | W14 | Features |  |  | **Pull-request numbers** such as `#123` in the agent's replies open that pull request on the session repository's forge.
- v72-f06 | done | W14 | Features |  |  | **Feedback draft rows** show on their own instead of inside a group of tool rows, and opening one shows the `/feedback` Drafts tab with that draft selected.
- v72-x01 | done | W14 | Bug Fixes |  |  | **Warp**: clicking a URL that wraps across rows opens the whole URL instead of only its first row.
- v72-x02 | done | W14 | Bug Fixes |  |  | **`/delete`** confirmation starts on Cancel, so pressing `Enter` no longer deletes the session; press `1` to delete.
- v72-x03 | done | W14 | Bug Fixes |  |  | **Max thoughts width** (`/settings`, `[ui].max_thoughts_width`) sets how wide thinking blocks wrap; it previously had no effect.
- v72-x05 | done | W14 | Bug Fixes |  |  | **Custom models on the Responses API** with a non-xAI `base_url` no longer fail every turn with an HTTP 400 schema error for `use_tool`.
- v72-x06 | done | W14 | Bug Fixes |  |  | **`/feedback` Drafts tab** keeps the selected draft when the list reloads, such as after leaving Drafts and coming back.
- v72-x08 | done | W14 | Bug Fixes |  |  | **Plan review notes** accept every key, so a note that starts with `a` no longer approves the plan.
- v73-f01 | done | W14 | Features |  |  | **`Page Up`/`Page Down`, `Home` and `End`** move the selection in `/skills` and other pickers.
- v73-x01 | done | W14 | Bug Fixes |  |  | **Windows**: quitting Grok ends `grok.exe` once the terminal is restored, so the shell no longer sometimes waits with no prompt.
- v73-x04 | done | W14 | Bug Fixes |  |  | **`--restore-code`**: when the code restore fails, your uncommitted and untracked files stay in the working tree instead of in a stash.
- v73-x09 | done | W14 | Bug Fixes |  |  | **Session load errors** show the whole reason instead of cutting out the middle of a long message.
- v74-f09 | done | W14 | Features |  |  | **`@` paths outside the workspace**: an `@` path that starts with `/`, `~/` or `../` lists files from that folder; set `[ui] at_picker_outside_workspace = false` to turn it off.
- v74-x03 | done | W14 | Bug Fixes |  |  | **`/new` tabs** show the context window you just switched to before the new session replies.
- v74-x09 | done | W14 | Bug Fixes |  |  | **Opening links and files** from the TUI no longer leaves a zombie process behind for each click.
- v74-x10 | done | W14 | Bug Fixes |  |  | **A failed session delete** shows the "Couldn't delete session" prefix once, so the reason is no longer cut off.
- v74-x11 | done | W14 | Bug Fixes |  |  | **Windows**: Grok exits fully after a startup error, a `/minimal` or `/fullscreen` switch, or a signal, instead of sometimes hanging.
- v74-x16 | done | W14 | Bug Fixes |  |  | **Command-line arguments that aren't valid UTF-8** no longer crash `grok` at startup: paths such as `--cwd` accept them, and text such as `-p` gets a usage error.
- v74-x18 | done | W14 | Bug Fixes |  |  | **Environment variables with non-UTF-8 bytes** no longer stop Grok from starting.
- v74-x25 | done | W14 | Bug Fixes |  |  | **File paths with spaces** in inline code, such as `~/Library/Application Support/...`, link to the whole path when it exists instead of stopping at the first space.
- v74-x26 | done | W14 | Bug Fixes |  |  | **Feedback that can't be sent** leads with the outcome, such as "Couldn't send feedback. Saved to Drafts.", then gives the reason and says to retry from `/feedback`.
- v74-x28 | done | W14 | Bug Fixes |  |  | **Prompt history search** highlights matched letters in the same color as other fuzzy lists, and the counts on the `/` and `@` menu borders are dimmed like other border captions.
- v74-x30 | done | W14 | Bug Fixes |  |  | **Custom agent files** saved with a UTF-8 byte order mark, as some Windows editors write them, load instead of being skipped.
- v75-f05 | done | W14 | Features |  |  | **Clicking a link or file that can't open**, such as over SSH with no display, shows why, for example "Can't open links over SSH".
- v75-x02 | done | W14 | Bug Fixes |  |  | **Stop buttons in the dock** stop a background run while its approval card is open, instead of doing nothing until you answer the card.
- v75-x03 | done | W14 | Bug Fixes |  |  | **Rejecting a change** keeps edits you saved to the file yourself, even when Grok missed the save, instead of overwriting them.
- v75-x07 | done | W14 | Bug Fixes |  |  | **The rewind confirmation** no longer crashes Grok on a short terminal or when you shrink the window while it's open.
- v75-x08 | done | W14 | Bug Fixes |  |  | **Footer and status bars** in narrow terminals drop or shorten the items that don't fit, instead of painting them over each other or cutting buttons off.
- v75-x12 | done | W14 | Bug Fixes |  |  | **Emoji and keycap symbols** such as `⚠️` or `#️⃣` are measured at the width the terminal draws them, so rows no longer run past their box or lose their `…`.
- v75-x13 | done | W14 | Bug Fixes |  |  | **`/export` to a named pipe** that nothing is reading fails right away instead of freezing Grok until it is killed.
- v77-x04 | done | W14 | Bug Fixes |  |  | Context usage shown in the footer no longer drops to zero or shows stale values after a rewind.
- v79-x04 | already | W14 | Bug Fixes |  |  | **Text** remains visible when running through an 8-colour tmux session.
- v79-x16 | done | W14 | Bug Fixes |  |  | **Cancel-turn prompt** no longer crashes the TUI on very short terminals.
- v80-x04 | done | W14 | Bug Fixes |  |  | **Pending todos** now render correctly on legacy Windows consoles.
- v80-x09 | already | W14 | Bug Fixes |  |  | **Scrollback** glyphs now render correctly on legacy Windows consoles.
- v81-x01 | done | W14 | Bug Fixes |  |  | **Tasks pane** and list panes now correctly align search status and truncate scheduled-task previews when prompts contain wide Unicode characters.
- v81-x03 | done | W14 | Bug Fixes |  |  | Foldable rows in modals now show a down chevron when open, making expanded groups easier to distinguish from leaf rows.
- v81-x04 | done | W14 | Bug Fixes |  |  | Send-now and interjection failure toasts now clearly state the original error before noting the requeue; fork refusals use consistent wording.
- v81-x05 | done | W14 | Bug Fixes |  |  | Several one-sentence system notices no longer end with a period, matching the rest of the toast messages.
- v81-x06 | done | W14 | Bug Fixes |  |  | Navigation hints in several modal footers now consistently use arrow keys instead of j/k.
- v81-x07 | done | W14 | Bug Fixes |  |  | Plan approval and revision notices are now single-sentence without trailing periods.
- v81-x08 | done | W14 | Bug Fixes |  |  | Key hints throughout the UI now use consistent Ctrl+ notation and Title-case key names.
- v81-x09 | done | W14 | Bug Fixes |  |  | Collapsible rows now use the same disclosure glyphs everywhere and fall back correctly on legacy consoles.
- v81-x10 | done | W14 | Bug Fixes |  |  | Contextual tips for SSH wrap, word selection and context usage now match the style of other tips.
- v81-x11 | done | W14 | Bug Fixes |  |  | Long pasted content previews now show an ellipsis that renders correctly on all terminals.
- v81-x12 | done | W14 | Bug Fixes |  |  | Selected rows in the feedback Drafts list now show the same highlight band used elsewhere; other text colors are consistent.
- v81-x13 | done | W14 | Bug Fixes |  |  | Plan approval status now reads "Waiting for plan approval" and the empty command-pattern field uses sentence case.
- v81-x14 | done | W14 | Bug Fixes |  |  | One-sentence slash errors and modal messages no longer end with periods.
- v81-x15 | done | W14 | Bug Fixes |  |  | Various labels throughout settings, goal details and titles now use consistent sentence case.
- v81-x16 | done | W14 | Bug Fixes |  |  | **Terminal window titles** now correctly truncate CJK, emoji, and Windows paths instead of overflowing.
- v81-x20 | done | W14 | Bug Fixes |  |  | **UI labels** now correctly say "1 page", "1 hook", etc. instead of always using the plural.
- v81-x21 | done | W14 | Bug Fixes |  |  | **Tasks pane** empty state and tool-usage pane title now match surrounding UI wording.
- v81-x24 | done | W14 | Bug Fixes |  |  | Focused prompt border is now visibly brighter than a selected scrollback entry in Rose Pine Moon and Oscura themes.
- v81-x28 | done | W14 | Bug Fixes |  |  | Three one-line notices no longer end with a period, matching the style of other status messages.
- v81-x29 | deferred | W14 | Bug Fixes |  |  | The density preview in Settings now appears at the same narrow widths as the other preview in the same modal.
- v82-f03 | skipped | W14 | Features | skip-superseded | v84-x03 | **The note about models coming from XAI_API_KEY** now appears only the first time you open any model list and never again.
- v82-x05 | already | W14 | Bug Fixes |  |  | **Caret** no longer flickers when resizing the window in minimal mode or opening the sign-in chooser.
- v82-x15 | done | W14 | Bug Fixes |  |  | **Clicks** on the welcome screen no longer fire the wrong action when the UI changes before the next frame.
- v83-x01 | done | W14 | Bug Fixes |  |  | **Welcome screens** display correctly on terminals with one or two rows or fewer than eight columns.
- v84-f01 | done | W14 | Features |  |  | **Open /model and /context-window dropdowns** now update their rows and markers immediately when the session's model list changes.
- v84-f02 | already | W14 | Features |  |  | **Model picker** now updates its list live when your account models change or another client switches the model.
- v84-x01 | already | W14 | Bug Fixes |  |  | **Fixed setting save ordering** so a newer pick is not overwritten by a delayed older write.
- v84-x03 | deferred | W14 | Bug Fixes |  |  | **API-key model note** now appears only in the first list the user actually sees and does not reappear under modals.
- v84-x07 | already | W14 | Bug Fixes |  |  | Fixed a crash when typing long answers on short terminals.
- v85-f01 | done | W14 | Features |  |  | **Question, MCP input, and plan-approval cards** now send the same terminal notification as permission requests.
- v85-f03 | done | W14 | Features |  |  | **`/skills` with a name** now opens the Skills tab filtered to that name.
- v85-x13 | done | W14 | Bug Fixes |  |  | **The stop panel** now closes when the turn it belongs to finishes.
- v85-x24 | done | W14 | Bug Fixes |  |  | **Space in the /skills list** now folds groups, and the filter label is no longer clipped.
- v85-x29 | done | W14 | Bug Fixes |  |  | **Grok** panes in tmux now repaint correctly after certain resize sequences.
- v86-f01 | done | W10 | Features |  |  | **Pretty mode** shows reference-style links the same as inline links.
- v86-x01 | done | W14 | Bug Fixes |  |  | **Loading messages** and input placeholders use a consistent Unicode ellipsis character.
- v86-x02 | done | W8 | Bug Fixes |  |  | **Resume session cards** keep long text and their ellipsis on a single line.
- v86-x03 | done | W8 | Bug Fixes |  |  | **Auth token box** on the welcome screen has rounded corners.
- v86-x04 | done | W14 | Bug Fixes |  |  | **Long file paths** shown in narrow columns stay recognizable.
- v86-x05 | done | W14 | Bug Fixes |  |  | **Settings toggles** and feedback messages use consistent labels.
- v86-x06 | done | W14 | Bug Fixes |  |  | **Status messages** and terminal titles follow consistent capitalization.
- v86-x07 | done | W5 | Bug Fixes |  |  | **Todo lists** in goal overlays match the main Todo pane styling.
- v86-x08 | done | W14 | Bug Fixes |  |  | **/export** status messages match the style of other notices.
- v86-x09 | done | W11 | Bug Fixes |  |  | **List tool rows** show the correct number of files and folders.
- v89-x17 | done | W11 | Bug Fixes |  |  | **Turns and compaction** no longer hang indefinitely when a provider accepts the connection but never sends response headers.
- v90-x11 | done | W11 | Bug Fixes |  |  | **Headless --continue** gives a clearer message when the local session list is permanently incomplete instead of always suggesting a retry.
- v91-x01 | done | W11 | Bug Fixes |  |  | **Headless JSON errors** now preserve any reply text already printed before failure.
- v92-x02 | done | W11 | Bug Fixes |  |  | **Headless runs** (`grok -p`) now stop after 5 minutes of no model output instead of hanging indefinitely.
- v94-f01 | done | W11 | Features |  |  | **--image** flag lets headless prompts (`-p`, `--prompt-file`, etc.) attach image files.
- v94-x08 | already | W11 | Bug Fixes |  |  | **Turn token count** now includes tokens from tool calls and their results.
- v97-f04 | done | W11 | Features |  |  | **Headless runs** can write a newline-delimited JSON event stream with `--output-format stream-json`.
- v97-x04 | done | W11 | Bug Fixes |  |  | **`grok -p --show-thinking`** now fails with a clear error instead of silently ignoring the flag.
- v97-x11 | already | W11 | Bug Fixes |  |  | **`--output-format stream-json`** includes workflow agent output again.
- v98-x02 | done | W11 | Bug Fixes |  |  | **--stream-partial-output** now refuses early in text/json headless runs with a clear error.
- v100-f01 | done | W11 | Features |  |  | **Headless `--output-format stream-json`** writes file reads as `readToolCall` and shell commands as `shellToolCall`, and writes shell output as text.
- v104-x05 | done | W11 | Bug Fixes |  |  | **`grok -p <prompt> -c`** in Grok Build 2.0 suggests `--fork-session` when that session is already open in another Grok.
- v108-x09 | done | W11 | Bug Fixes |  |  | **Headless runs** use the final turn after a failed prompt for the exit code.
- v112-x24 | deferred | W11 | Bug Fixes |  |  | **`grok -p`** waits briefly for the team's local plugin-import setting before it decides whether to load local plugins.
- v114-x01 | done | W11 | Bug Fixes |  |  | **`grok login`** no longer starts an invisible browser on headless Linux machines.
- v118-x04 | done | W11 | Bug Fixes |  |  | **Backgrounded shell commands** no longer lose output or die early when moved with Ctrl+B.
- v86-x10 | done | W14 | Bug Fixes |  |  | The transcript line for nothing to retry no longer ends with a period.
- v86-x11 | done | W14 | Bug Fixes |  |  | **Message previews** and picker rows no longer get cut off by wide characters.
- v86-x12 | done | W14 | Bug Fixes |  |  | Pending action labels in the extensions modal start with a capital letter.
- v86-x13 | done | W12 | Bug Fixes |  |  | **Image preview overlays** show dimensions with the multiplication sign.
- v87-x03 | done | W12 | Bug Fixes |  |  | **The /mcps panel** in minimal mode now shows the same loading, error and layout style as the full view.
- v87-x04 | done | W12 | Bug Fixes |  |  | **The /mcps panel** in minimal mode now shows a search bar and the full set of action hints, and opens forms when their keys are pressed.
- v88-f02 | deferred | W12 | Features |  |  | **MCP servers** can now specify a `headers_helper` command to provide dynamic request headers.
- v88-x17 | done | W12 | Bug Fixes |  |  | **Minimal mode** no longer shows an [Open] button on media rows, which that mode cannot click.
- v88-x23 | done | W12 | Bug Fixes |  |  | **Pasted images** now attach to the correct input field on the dashboard without waiting for other fields.
- v88-x46 | done | W12 | Bug Fixes |  |  | The **MCP form card** in minimal mode now fits the width it draws, so every field stays visible.
- v88-x49 | done | W12 | Bug Fixes |  |  | The **MCP URL rejection card** now shows the full rejected URL even when the error reason wraps to two rows.
- v89-f04 | done | W12 | Features |  |  | **/mcps** now shows hosted sections expanded by default unless they contain more than ten servers.
- v89-x06 | done | W12 | Bug Fixes |  |  | **`grok mcp disable`** (and enable) now correctly stops servers inside already-running TUI sessions.
- v90-f01 | done | W12 | Features |  |  | **/mcps** shows the hosted connectors section even before any have been added.
- v90-f02 | done | W12 | Features |  |  | **/mcps** lets you re-authenticate a hosted connector with `i` then `y` to choose fresh permissions.
- v91-x04 | done | W12 | Bug Fixes |  |  | **Direct MCP tool calls** now truncate oversized results and spill them to files.
- v92-f02 | done | W12 | Features |  |  | **MCP tool results that contain images** now include those images in headless streaming and JSON output.
- v92-x05 | done | W12 | Bug Fixes |  |  | **Image paste** with `grok wrap` now works when Grok runs inside a remote tmux or through a second wrap.
- v93-x03 | deferred | W12 | Bug Fixes |  |  | **Image paste** with `grok wrap` now turns off both paste routes together, including when wrap requirements cannot be read. Mapping recorded as D-353.
- v94-f03 | done | W12 | Features |  |  | **New command** `grok mcp list-tools <name>` prints the tools (with argument names) offered by the named MCP server.
- v94-f04 | done | W12 | Features |  |  | **New `grok mcp login <name>` command** lets you sign in to an MCP server in the browser.
- v94-x10 | deferred | W12 | Bug Fixes |  |  | **MCP server sign-in** in the /mcps panel now reruns a configured headers helper when one is available, instead of always starting OAuth.
- v97-f05 | done | W12 | Features |  |  | **`NODE_EXTRA_CA_CERTS`** is now used to trust extra CA certificates for HTTPS and MCP connections.
- v98-x01 | done | W12 | Bug Fixes |  |  | **MCP sign-in URLs** are now easier to copy when running over SSH or inside tmux.
- v99-x01 | done | W12 | Bug Fixes |  |  | **MCP server sign-in** now works with servers that only support client metadata documents.
- v100-x08 | done | W12 | Bug Fixes |  |  | **MCP sign-in** continues when the saved credential store cannot be read.
- v102-x05 | done | W12 | Bug Fixes |  |  | **The MCP startup chip** is no longer shown in the top row. `/mcps` still lists each server.
- v104-x02 | done | W12 | Bug Fixes |  |  | **`grok inspect`** and **`grok mcp doctor`** now name servers from `~/.cursor/mcp.json` or a project's `.cursor/mcp.json`, and doctor quotes a working `--trust` command.
- v108-x05 | done | W12 | Bug Fixes |  |  | **MCP trust hints** quote the correct `grok --trust mcp ...` command.
- v108-x06 | done | W12 | Bug Fixes |  |  | **`grok mcp doctor`** reports servers that need sign-in instead of a generic handshake failure.
- v108-x18 | already | W12 | Bug Fixes |  |  | **MCP trust hints** say the command allows repo-local servers.
- v108-x21 | done | W12 | Bug Fixes |  |  | **On Linux**, the MCP sign-in link is shown when the sandbox profile blocks opening a browser.
- v110-x24 | deferred | W12 | Bug Fixes | no user-MCP team gate |  | In Grok Build 2.0, local MCP servers start again when your team allows user MCP servers.
- v112-x29 | deferred | W12 | Bug Fixes | no second image row |  | **Image attachments** no longer appear twice in scrollback when the running turn takes them in.
- v113-x09 | deferred | W12 | Bug Fixes | no SSE list drop |  | **MCP tools** from SSE servers now finish loading instead of dropping the tool list.
- v114-x03 | done | W12 | Bug Fixes |  |  | **Ghostty over SSH** now correctly enables Kitty graphics and clipboard support.
- v86-x14 | done | W14 | Bug Fixes |  |  | **Minimal-mode /mcps** list shows server source and tool summaries.
- v86-x15 | done | W14 | Bug Fixes |  |  | Result notices after extension actions stay visible as long as other messages.
- v86-x16 | done | W14 | Bug Fixes |  |  | **Feedback and settings modals** show an Esc hint when the terminal is too small.
- v86-x17 | done | W14 | Bug Fixes |  |  | Toast messages for settings resets and voice errors follow a consistent format.
- v86-x18 | done | W8 | Bug Fixes |  |  | **Update notices** on the welcome screen align consistently.
- v86-x19 | done | W14 | Bug Fixes |  |  | Error messages for failed actions include the reason in a single sentence.
- v86-x20 | done | W14 | Bug Fixes |  |  | The cancel-turn panel uses the correct text color and ellipsis when narrow.
- v86-x21 | deferred | W2 | Bug Fixes |  |  | Several CLI subcommand messages use consistent punctuation and path quoting.
- v86-x22 | done | W3 | Bug Fixes |  |  | Key hints in permission cards are no longer cut off mid-word on narrow terminals.
- v88-x12 | done | W3 | Bug Fixes |  |  | **Permission and question cards** now end long typed answers and form values with an ellipsis on narrow terminals.
- v88-x19 | done | W3 | Bug Fixes |  |  | **Permission cards** now show only the scope arrows that still move the scope.
- v88-x30 | done | W3 | Bug Fixes |  |  | **Trust question keys in minimal mode** now read with single spacing after y/n.
- v88-x35 | done | W3 | Bug Fixes |  |  | The shortcuts bar now shows exactly the scope arrows the permission card above it names.
- v88-x55 | done | W3 | Bug Fixes |  |  | **Scrollbars in question cards** now size correctly when option descriptions wrap to the card width.
- v88-x56 | done | W3 | Bug Fixes |  |  | **Question option lists** no longer show a scrollbar or allow overscroll when every option fits.
- v89-x02 | done | W3 | Bug Fixes |  |  | **Typed or pasted answers** on question cards are no longer misinterpreted as shortcuts.
- v89-x10 | done | W3 | Bug Fixes |  |  | **Question card lists** no longer scroll past the last option while typing an answer.
- v90-x06 | done | W3 | Bug Fixes |  |  | **Local question cards** no longer show an unused free-text input.
- v90-x09 | done | W3 | Bug Fixes |  |  | **Settings saves** write only the keys you changed, and clearing a setting removes its key from config.toml.
- v90-x16 | done | W3 | Bug Fixes |  |  | **Sandbox profile failures** are reported on stderr, the welcome screen, and `/doctor` instead of failing silently.
- v90-x17 | done | W3 | Bug Fixes |  |  | **Sandbox allow paths** containing ~ expand to your home directory, and unknown keys in sandbox.toml are reported as errors.
- v92-x01 | done | W3 | Bug Fixes |  |  | **Question cards** in minimal mode now keep the first option visible instead of scrolling it off-screen.
- v94-f02 | already | W3 | Features |  |  | **Auto-review failures** now show a reason when the permission card is expanded with Ctrl+F.
- v94-x01 | deferred | W3 | Bug Fixes |  |  | **Permission prompts** now ask less often and show clearer options for Bash commands.
- v94-x05 | done | W3 | Bug Fixes |  |  | **`--sandbox disabled`** now starts a session without confinement when no custom profile of that name exists.
- v94-x06 | done | W3 | Bug Fixes |  |  | **Shell permission prompts** after an "Always allow" now start the cursor on "Yes, proceed" instead of the command-specific row.
- v95-x01 | done | W3 | Bug Fixes |  |  | **Approval prompts** now handle narrow or short terminal windows without letting hidden options be chosen by accident.
- v95-x02 | done | W3 | Bug Fixes |  |  | **Quoted grep patterns** no longer trigger unnecessary permission prompts.
- v95-x03 | done | W3 | Bug Fixes |  |  | **Permission prompts** no longer treat a number inside typed text, or Enter right after a number key, as an answer.
- v95-x04 | done | W3 | Bug Fixes |  |  | **Approving a plan** keeps the permission mode you entered plan from, including Auto-review, instead of switching to ask.
- v97-f02 | done | W3 | Features |  |  | **`grok --sandbox enabled`** now starts the workspace sandbox.
- v99-x02 | already | W3 | Bug Fixes |  |  | **Changing the [auth] command** in config now correctly runs the new command instead of reusing an old token.
- v99-x10 | deferred | W3 | Bug Fixes |  |  | **Fixed error messages** when the Node.js binary for Grok's background service lacks execute permissions.
- v106-x04 | done | W3 | Bug Fixes |  |  | **Shift+Tab into Plan** restores your previous permission mode when you approve or leave the plan.
- v108-x02 | done | W3 | Bug Fixes |  |  | **Permission mode** you select sticks for the session when the sandbox prevents saving your config.
- v108-x03 | done | W3 | Bug Fixes |  |  | **A warning** appears when a session opens in a folder the current sandbox profile cannot write to.
- v108-x22 | done | W3 | Bug Fixes |  |  | **Custom CA certificate environment variables** are readable under the strict and minimal sandbox profiles.
- v108-x25 | done | W3 | Bug Fixes |  |  | **The permission-mode toast** for a mode kept only for this session is shorter.
- v109-x01 | done | W3 | Bug Fixes |  |  | **Settings changes** show a clear message when the active sandbox profile blocks the write.
- v109-x03 | done | W3 | Bug Fixes |  |  | **Commands** keep running after an in-place upgrade replaces the Grok executable, including under a sandbox profile.
- v109-x06 | done | W3 | Bug Fixes |  |  | **Folder-trust errors** say when the sandbox profile blocked saving the answer, and suggest `grok --trust` or `--sandbox off`.
- v109-x07 | done | W3 | Bug Fixes |  |  | **Screen mode switches** on macOS keep the active sandbox profile across the fallback restart.
- v109-x09 | done | W3 | Bug Fixes |  |  | **Company certificates** behind symlinks are readable under the strict and minimal sandbox profiles.
- v109-x13 | done | W3 | Bug Fixes |  |  | **Subfolders** of a trusted folder whose `.git` is a file are trusted under the strict sandbox profile.
- v110-x01 | done | W3 | Bug Fixes |  |  | Strict, read-only, and minimal sandbox profiles start when a container socket is a symlink to another runtime socket.
- v110-x02 | already | W3 | Bug Fixes |  |  | Git commits inside submodules work under the workspace sandbox profile.
- v110-x03 | deferred | W3 | Bug Fixes | no path-length refusal |  | Strict and minimal sandbox profiles start on Linux when the Grok home path is long.
- v110-x04 | done | W3 | Bug Fixes |  |  | Signed git commits with GnuPG work under the workspace sandbox profile on Linux.
- v110-x14 | already | W3 | Bug Fixes |  |  | In Grok Build 2.0, Grok starts without the workspace sandbox when your team turns sandboxing off.
- v110-x15 | done | W3 | Bug Fixes |  |  | Appearance and mouse settings changed under a sandbox profile stay for the session and are saved at the next start.
- v110-x19 | done | W3 | Bug Fixes |  |  | A permission refusal shows the rule as you wrote it.
- v110-x21 | deferred | W3 | Bug Fixes | no path-length refusal |  | Workspace and read-only sandbox profiles start when the Grok home path is long.
- v110-x25 | deferred | W3 | Bug Fixes | no shell allowlist prompt |  | When your team limits network access and the sandbox is off, the prompt explains the team limit instead of saying the shell allowlist is empty.
- v111-x03 | already | W3 | Bug Fixes |  |  | **Starting a session** in a folder the sandbox profile cannot write shows a notice that names that folder.
- v111-x14 | already | W3 | Bug Fixes |  |  | **Fixed handling of unreadable Claude settings files** so users now see warnings when permission rules cannot be loaded.
- v111-x17 | done | W3 | Bug Fixes |  |  | **Sandbox notices** now correctly show folder names containing invisible characters.
- v112-f02 | deferred | W3 | Features | no SSH allow path |  | **On Linux, git over SSH** can reach the hosts a sandbox profile's network allow list permits.
- v112-x03 | deferred | W3 | Bug Fixes |  |  | **Session startup** works for teams that turned sandboxing off when a settings read is slow or fails.
- v112-x04 | deferred | W3 | Bug Fixes | no team sandbox fetch |  | **When a team turns sandboxing off**, Grok starts without that sandbox profile if you sign in with a token file or an API key.
- v112-x08 | deferred | W3 | Bug Fixes |  |  | **`grok team switch`** runs under the strict and minimal sandbox profiles.
- v112-x12 | deferred | W3 | Bug Fixes |  |  | **`/team`** shows accurate guidance when a sandbox change requires restarting Grok.
- v112-x14 | done | W3 | Bug Fixes |  |  | **`/fork`** succeeds under the minimal sandbox profile when a custom TMPDIR cannot be read.
- v112-x19 | done | W3 | Bug Fixes |  |  | **Sandbox profiles** start when a denied path is spelled through a symlink or `..`.
- v112-x21 | deferred | W3 | Bug Fixes | no Windows UI sandbox |  | **On Windows, Grok starts** in a sandbox that has disabled the Windows UI libraries.
- v112-x23 | done | W3 | Bug Fixes |  |  | **A sandbox error** for a deny pattern that matches a symlink names the pattern and how to fix it.
- v113-x01 | deferred | W3 | Bug Fixes | no team-held card |  | **Auto-review notes** show again on permission cards that a team is holding.
- v113-x07 | done | W3 | Bug Fixes |  |  | **/session-info** shows how the sandbox profile holds a command's network access.
- v119-x03 | deferred | W3 | Bug Fixes |  |  | **In Grok Build 2.0**, fixed an issue with always-approve mode asking for permission too often.
- v86-x23 | done | W9 | Bug Fixes |  |  | The file-search and prompt-history panels no longer crash on very short terminals.
- v86-x24 | done | W14 | Bug Fixes |  |  | Plan approval text in minimal mode matches the fullscreen version.
- v86-x25 | done | W14 | Bug Fixes |  |  | The extensions modal no longer shrinks narrower than other modals.
- v86-x26 | deferred | W8 | Bug Fixes |  |  | A few welcome-screen tips and labels use more consistent wording.
- v86-x27 | done | W14 | Bug Fixes |  |  | Selected items in pickers highlight their full height.
- v86-x28 | done | W8 | Bug Fixes |  |  | The dashboard footer is padded evenly and the location caption brightens on hover.
- v86-x29 | done | W8 | Bug Fixes |  |  | Content-search results in the resume picker appear under a shorter heading.
- v86-x30 | done | W14 | Bug Fixes |  |  | Overflow messages correctly pluralize and show exact counts.
- v86-x31 | done | W5 | Bug Fixes |  |  | Goal status labels are consistent between the status bar and the goal modal.
- v88-x14 | done | W5 | Bug Fixes |  |  | The `/tasks` block now shows scheduled loops with the same next-fire suffix and empty message as the Tasks pane.
- v88-x28 | done | W5 | Bug Fixes |  |  | Plan revise refusals now appear in minimal mode instead of leaving the review stuck with no message.
- v89-f05 | done | W5 | Features |  |  | **Enter** on a workflow in the /workflows list now opens its file for viewing and searching.
- v89-x12 | done | W5 | Bug Fixes |  |  | **Phase timers** after `/goal pause` now start from zero instead of showing stale time.
- v90-x07 | done | W5 | Bug Fixes |  |  | **Goal paused after 3 rounds without progress** explains why it stopped itself.
- v97-f10 | done | W5 | Features |  |  | **The Tasks pane** now shows nested subagents indented under their parent.
- v99-f01 | already | W5 | Features |  |  | **Workflow** can now be named in `--tools` and `--disallowed-tools` in Grok Build 2.0.
- v107-x08 | done | W5 | Bug Fixes |  |  | **In Grok Build 2.0**, Send Now while a `/goal` is still starting adds your text to that goal instead of cancelling it.
- v108-x14 | done | W5 | Bug Fixes |  |  | **In Grok Build 2.0**, bare `/feedback` and `/goal status` appear when you resume a session.
- v86-x32 | done | W2 | Bug Fixes |  |  | Error messages for `grok -p --resume` when other flags are present are clearer.
- v89-f02 | done | W2 | Features |  |  | **New /models command** refreshes the available model list from the server.
- v89-x07 | already | W2 | Bug Fixes |  |  | **`grok inspect`** now reports the correct project `.grok/config.toml` or `.mcp.json` file for project-defined MCP servers.
- v91-f03 | done | W2 | Features |  |  | **--system-prompt-file <path>** lets you load a system prompt override from a file.
- v91-f04 | done | W2 | Features |  |  | **-p** now accepts flags after it and joins any extra words into the prompt; bare -p reads from stdin.
- v92-f01 | done | W2 | Features |  |  | **Positional prompts without -p** now run headless and print their reply when the process has no terminal for the TUI.
- v97-f06 | done | W2 | Features |  |  | **`grok plugin marketplace add --git-ref`** pins a source to a branch, tag, or commit.
- v97-f07 | done | W2 | Features |  |  | **`grok plugin marketplace add`** lists the source's plugins and refuses a source that has none.
- v97-x02 | done | W2 | Bug Fixes |  |  | **`grok plugin marketplace`** list, remove, and update print one-line results, and a failed update exits 1.
- v97-x06 | done | W2 | Bug Fixes |  |  | **`grok plugin marketplace update`** now accepts a git URL or path as well as a name.
- v98-f01 | done | W2 | Features |  |  | **grok plugin marketplace list --format json** now works and includes gitUrl, gitRef and scope.
- v98-f02 | done | W2 | Features |  |  | **Repeated flags** are now accepted; switches turn on, single-value flags keep the last value, and tool lists join.
- v98-x05 | done | W2 | Bug Fixes |  |  | **grok ls** and session search now clean titles and snippets consistently.
- v98-x06 | done | W2 | Bug Fixes |  |  | **grok plugin marketplace add** no longer suggests --force for a pinned commit the remote answers with a different one.
- v99-f03 | done | W2 | Features |  |  | **`grok about`** now shows version, account and system details in text or JSON.
- v99-f04 | deferred | W2 | Features |  |  | **`grok generate-rule`** now helps create project or user rule files interactively.
- v99-f05 | done | W2 | Features |  |  | **--api-key** and **--auth-token** flags now work the same as their environment-variable counterparts.
- v99-f07 | done | W2 | Features |  |  | **The Grok Build 2.0 installer** creates a `cursor-agent` command when that name is free.
- v99-f08 | already | W2 | Features |  |  | **The Grok Build 2.0 Windows installer** now includes Git.
- v99-x08 | deferred | W2 | Bug Fixes |  |  | **`grok cloud send` and `&`** now explain when this session uses a custom model endpoint and cannot start a cloud session.
- v99-x14 | deferred | W2 | Bug Fixes |  |  | **Remote control requests** now show a clear message when Grok Build cannot control another computer yet.
- v100-x02 | done | W2 | Bug Fixes |  |  | **`--add-dir`** works again in Grok Build 2.0, except when every folder shares one parent.
- v100-x03 | already | W2 | Bug Fixes |  |  | **A forked session in Grok Build 2.0** keeps images, attached files, and code citations from the source prompts.
- v100-x05 | already | W2 | Bug Fixes |  |  | **A prompt that links more files than the mention cap** names the links that were not checked, in Grok Build 2.0.
- v100-x06 | already | W2 | Bug Fixes |  |  | **Session content search** finds an unused fork after Grok restarts.
- v101-x01 | done | W2 | Bug Fixes |  |  | **`/context` in Grok Build 2.0** lists the AGENTS.md and project rules files the session loaded.
- v101-x02 | done | W2 | Bug Fixes |  |  | **A queued prompt in Grok Build 2.0** opens on its own page when its turn starts, with that prompt at the top.
- v101-x04 | done | W2 | Bug Fixes |  |  | **After a reconnect in Grok Build 2.0, a held rewind** no longer leaves the wrong row selected or off the page.
- v101-x08 | deferred | W2 | Bug Fixes |  |  | **Forking a session with very large attachments in Grok Build 2.0** no longer fails in the UI while the fork is still created.
- v102-x02 | done | W2 | Bug Fixes |  |  | **Send Now during a running goal in Grok Build 2.0** drops a recap that would leave that message out.
- v102-x03 | done | W2 | Bug Fixes |  |  | **`/context` in Grok Build 2.0** updates its turn count after a rewind even when that rewind's turn start was not shown.
- v102-x04 | deferred | W2 | Bug Fixes |  |  | **A failed start in Grok Build 2.0** no longer repeats the same system error twice.
- v102-x06 | deferred | W2 | Bug Fixes |  |  | **A prompt given back unsent in Grok Build 2.0** from a steer or Send Now keeps its literal mark, so the next send does not treat it as a command.
- v102-x07 | done | W2 | Bug Fixes |  |  | **`/rewind` in Grok Build 2.0** no longer preselects the point that moved into a steer row that disappeared.
- v102-x08 | already | W2 | Bug Fixes |  |  | **`/context` in Grok Build 2.0** no longer counts a prompt that an exit left unfinished.
- v102-x11 | done | W2 | Bug Fixes |  |  | **A `/compact` during a turn in Grok Build 2.0** still shows its rows after a reconnect.
- v102-x12 | deferred | W2 | Bug Fixes |  |  | **On Windows, a failed start of Grok Build 2.0** stops as soon as it cannot read the service, instead of waiting out the startup deadline.
- v102-x14 | done | W2 | Bug Fixes |  |  | **`/rewind` in Grok Build 2.0** no longer preselects a later steer when the steers above it disappear together.
- v103-x03 | done | W2 | Bug Fixes |  |  | **Reading saved session details in Grok Build 2.0** no longer stalls the session when that read is slow.
- v103-x04 | deferred | W2 | Bug Fixes |  |  | **Opening a `/btw` answer as its own session in Grok Build 2.0** keeps images, attached files, and code citations from the source prompts.
- v103-x05 | deferred | W2 | Bug Fixes |  |  | **A failed start in Grok Build 2.0** names the missing working folder when that is why it cannot find Node.
- v103-x07 | already | W2 | Bug Fixes |  |  | **`/rewind` in Grok Build 2.0** does not open its list when the session is still busy as the turn settles.
- v103-x09 | already | W2 | Bug Fixes |  |  | **`/context` in Grok Build 2.0** keeps its turn count after a reload when a reconnect missed the start of the turn that carried a `/rewind`.
- v103-x10 | done | W2 | Bug Fixes |  |  | **After a reconnect in Grok Build 2.0**, a row you selected stays selected when the reconnect finishes.
- v103-x11 | deferred | W2 | Bug Fixes |  |  | **A prompt given back unsent in Grok Build 2.0** because the send was refused, or after a model switch that does not fit, keeps its literal mark.
- v103-x12 | done | W2 | Bug Fixes |  |  | **`/compact` in Grok Build 2.0** keeps its start and result lines in place after a reload, including in minimal mode.
- v104-f01 | done | W2 | Features |  |  | **Tables** copied from Grok now paste as formatted tables into Outlook, Teams, and other apps that accept HTML.
- v104-x04 | done | W2 | Bug Fixes |  |  | **Send Now** in Grok Build 2.0 no longer drops a message sent into a running goal when that round ends first.
- v104-x06 | deferred | W2 | Bug Fixes |  |  | **A failed start in Grok Build 2.0** names the Node binary it cannot run, instead of telling you to install Node.
- v104-x08 | deferred | W2 | Bug Fixes |  |  | **`grok usage`** in Grok Build 2.0, on a session opened from a `/btw` answer, includes the usage from the source session.
- v104-x09 | done | W2 | Bug Fixes |  |  | **A typed `/compact` in Grok Build 2.0** shows as a prompt row again when the session is reloaded.
- v104-x10 | already | W2 | Bug Fixes |  |  | **A `/compact` typed right after `/rewind` in Grok Build 2.0** still shows that prompt row after a reload.
- v104-x11 | already | W2 | Bug Fixes |  |  | **A full session copy in Grok Build 2.0** (`--fork-session`, or a `/btw` opened as its own session) keeps a typed `/compact` prompt row.
- v106-f01 | done | W2 | Features |  |  | **`gork`** is a command alias that runs the same Grok CLI.
- v106-x08 | already | W2 | Bug Fixes |  |  | **In Grok Build 2.0**, a session fork keeps a `/compact` typed on an imported chat.
- v106-x10 | already | W2 | Bug Fixes |  |  | **In Grok Build 2.0**, a slash command sent right after a `!` shell command no longer appears before that command when you reload the session.
- v106-x11 | already | W2 | Bug Fixes |  |  | **In Grok Build 2.0**, `/loop` runs when you are signed in with an xAI API key or another model endpoint.
- v106-x12 | already | W2 | Bug Fixes |  |  | **In Grok Build 2.0**, a request retries over HTTP/1.1 when a proxy does not negotiate HTTP/2, instead of failing with a protocol error.
- v106-x13 | already | W2 | Bug Fixes |  |  | **In Grok Build 2.0**, long turns on third-party models compact before the context window fills, so the turn can continue.
- v107-x09 | done | W2 | Bug Fixes |  |  | **In Grok Build 2.0**, restoring a session's code keeps a commit or branch you switched to while the session was idle.
- v107-x12 | already | W2 | Bug Fixes |  |  | **In Grok Build 2.0**, resuming a session by title finds it under the new name right after you rename it.
- v107-x13 | already | W2 | Bug Fixes |  |  | **In Grok Build 2.0**, a session started in Grok restores its last saved commit when you load it with code restore.
- v108-x10 | done | W2 | Bug Fixes |  |  | **In Grok Build 2.0**, a forked session restores code from the source session's saved commit right away.
- v108-x11 | done | W2 | Bug Fixes |  |  | **In Grok Build 2.0**, code restore follows a commit or branch you switched to during a turn.
- v108-x12 | done | W2 | Bug Fixes |  |  | **In Grok Build 2.0**, several messages sent into the same running turn each arrive.
- v108-x13 | done | W2 | Bug Fixes |  |  | **In Grok Build 2.0**, session history includes typed `/session-info`, `/context`, and `/compact` commands.
- v108-x16 | done | W2 | Bug Fixes |  |  | **In Grok Build 2.0**, slash commands sent right after rewinding to the start of a session replay correctly on load.
- v108-x19 | done | W2 | Bug Fixes |  |  | **In Grok Build 2.0**, built-in command output appears in session history after rewinds and cancels.
- v108-x20 | done | W2 | Bug Fixes |  |  | **In Grok Build 2.0**, goal control commands and bare `/deep-research` replay on session load.
- v108-x27 | deferred | W2 | Bug Fixes |  |  | **In Grok Build 2.0**, resuming a chat started from another device no longer shows an incorrect warning.
- v108-x28 | done | W2 | Bug Fixes |  |  | **In Grok Build 2.0**, typed commands such as `/context` stay in the right place in history while a goal is running.
- v109-f05 | deferred | W2 | Features |  |  | **`/team`** switches the team Grok runs as from inside a session.
- v109-x12 | done | W2 | Bug Fixes |  |  | **In Grok Build 2.0**, a new session records the commit it started on, so code restore works before the first turn.
- v109-x14 | done | W2 | Bug Fixes |  |  | **In Grok Build 2.0**, a built-in command and a compaction sent after the same prompt keep the order you sent them.
- v109-x20 | done | W2 | Bug Fixes |  |  | **Signature errors** on update name the Grok version and give a reinstall step.
- v109-x21 | deferred | W2 | Bug Fixes | no too-large turn loader |  | **In Grok Build 2.0**, built-in command output still shows in history when its turn is too large to load.
- v109-x23 | done | W2 | Bug Fixes |  |  | **Invalid `--deny` and `--allow` rules** passed on the command line are reported in the session.
- v110-f02 | deferred | W2 | Features |  |  | `grok team switch` shows an arrow-key menu of available teams when no name is supplied.
- v110-x17 | deferred | W2 | Bug Fixes | no too-large turn loader |  | In Grok Build 2.0, a `/compact` you typed still shows in history when that turn is too large to load.
- v111-f02 | deferred | W2 | Features |  |  | **Grok remembers** your SuperGrok route choice and skips the account unification card on later launches.
- v111-x05 | already | W2 | Bug Fixes |  |  | **In Grok Build 2.0**, a forked session keeps built-in slash commands in the right order in history and exports after a rewind.
- v111-x08 | done | W2 | Bug Fixes |  |  | **Startup errors** when another process holds Grok now name the file to stop.
- v111-x11 | already | W2 | Bug Fixes |  |  | **In Grok Build 2.0**, built-in commands typed before the first prompt in a loaded session now appear in history and exports.
- v111-x15 | deferred | W2 | Bug Fixes |  |  | **`grok whoami` and `grok team list`** now show the actual team in use when the picked team is inactive.
- v111-x19 | already | W2 | Bug Fixes |  |  | **In Grok Build 2.0**, compaction rows now appear in history for turns that are too large to display fully.
- v112-x06 | deferred | W2 | Bug Fixes |  |  | **`grok about`** says when the stored team pick is no longer usable.
- v112-x15 | deferred | W2 | Bug Fixes |  |  | **`grok team switch`** explains when a previously picked team is no longer usable.
- v112-x16 | already | W2 | Bug Fixes |  |  | **In Grok Build 2.0**, a `/compact` you typed stays in history and exports when no compaction is recorded.
- v112-x17 | deferred | W2 | Bug Fixes | no team check |  | **`grok about`** omits the "Couldn't check" note for teams reached without direct membership, and skips the check with `--json`.
- v112-x18 | already | W2 | Bug Fixes |  |  | **In Grok Build 2.0**, a fork cut at a prompt keeps `/compact` lines typed behind goal rounds in history and exports.
- v113-f01 | done | W2 | Features |  |  | **`grok --fork`** starts a new session forked from an existing one without stopping the original.
- v113-x13 | done | W2 | Bug Fixes |  |  | **In Grok Build 2.0**, a stopped `/compact` is shown at the start of its turn.
- v113-x15 | done | W2 | Bug Fixes |  |  | **In Grok Build 2.0**, a turn whose result was lost after a reconnect is marked failed instead of left running.
- v113-x19 | done | W2 | Bug Fixes |  |  | **In Grok Build 2.0**, typed commands stay ahead of compaction lines when you reopen a session that contains goal rounds.
- v115-x02 | deferred | W2 | Bug Fixes |  |  | **Grok launcher on Windows** now reports an error immediately if its state folder is inaccessible instead of continuing.
- v118-x01 | done | W2 | Bug Fixes |  |  | **`grok completions`** and **`grok du`** no longer create or modify ~/.grok.
- v120-f02 | deferred | W2 | Features | no model mode |  | **Effort and mode** can now be set together (e.g. `/effort high cost`) on models that support both.
- v120-f04 | deferred | W2 | Features | no model mode |  | **Modes** can now be chosen after Speed, inside bracket ids, or by value name.
- v120-f05 | deferred | W2 | Features | no model mode |  | **`--effort`** flag now accepts modes for models that use modes rather than effort levels.
- v120-x02 | deferred | W2 | Bug Fixes | no model mode |  | A model or mode chosen before the session starts is no longer overwritten by the `--effort` flag.
- v86-x33 | done | W10 | Bug Fixes |  |  | **Double-click** on a thinking block folds or expands it again.
- v86-x34 | done | W9 | Bug Fixes |  |  | **Change directory picker** keeps the folder name visible when a path is too long.
- v86-x35 | done | W14 | Bug Fixes |  |  | **Persona Source path** keeps the filename visible when the full path is too long.
- v86-x36 | done | W14 | Bug Fixes |  |  | **How-to Guides tip** keeps the last folder name visible when the path is too long.
- v86-x37 | done | W9 | Bug Fixes |  |  | **@-file search** keeps the filename visible when a path is too long for the row.
- v87-x01 | deferred | W9 | Bug Fixes |  |  | **Key hints** in fullscreen dialogs now appear with consistent capitalization.
- v87-x06 | done | W9 | Bug Fixes |  |  | **Typing on the permission card** now sends your text as feedback to the model instead of changing the selected row.
- v87-x08 | done | W9 | Bug Fixes |  |  | **Cmd+A** now selects the entire prompt text when using the Rex terminal.
- v87-x14 | done | W9 | Bug Fixes |  |  | **Arrow keys** now navigate prompt dropdowns even when a /btw answer appears underneath.
- v88-x02 | done | W9 | Bug Fixes |  |  | **Prompt border** and mode banner now truncate long model or mode names with an ellipsis.
- v88-x16 | done | W9 | Bug Fixes |  |  | **File search, history and image preview** now show an animated "Loading…" indicator.
- v88-x20 | done | W9 | Bug Fixes |  |  | **Tab** is now the only key that returns to a parked card or plan approval.
- v88-x24 | done | W9 | Bug Fixes |  |  | **Keyboard navigation** in todo, tasks and queue panes now works correctly after the pane changes while hidden.
- v88-x42 | done | W9 | Bug Fixes |  |  | **`/queue` output** now prefixes bash commands with "! " and uses the pane's line-count suffix.
- v89-x03 | done | W9 | Bug Fixes |  |  | **Ctrl+W** now deletes the previous word in the dashboard dispatch and peek reply boxes.
- v90-x01 | done | W9 | Bug Fixes |  |  | **Caret** no longer disappears when typing fills the last row of the prompt.
- v90-x08 | done | W9 | Bug Fixes |  |  | **Tab completion list** on very short terminals no longer hides the selected entry.
- v91-f01 | done | W9 | Features |  |  | **Arrow keys** on the welcome screen now move through the menu directly from the prompt.
- v91-x03 | done | W9 | Bug Fixes |  |  | **Mouse wheel** in Konsole now scrolls three lines per notch, as in Konsole itself.
- v93-x06 | done | W9 | Bug Fixes |  |  | **Queued follow-up messages** now send after one second even when Enter is pressed repeatedly.
- v94-x03 | done | W9 | Bug Fixes |  |  | **Queued follow-up messages** now send as soon as you press Enter, without the one-second wait.
- v95-x08 | done | W9 | Bug Fixes |  |  | **Ctrl+U** on the welcome screen now acts only when the line that offers it is visible.
- v99-f02 | done | W9 | Features |  |  | **Long messages waiting for a subagent** now appear in full in the queue.
- v99-x12 | deferred | W9 | Bug Fixes |  |  | **Cancelled `&` sends** with queued messages no longer restore the send text to the prompt.
- v100-x01 | deferred | W9 | Bug Fixes |  |  | **A prompt returned to the composer unsent** keeps its literal and run-alone options on the next send.
- v101-x09 | done | W9 | Bug Fixes |  |  | **`/compact` in Grok Build 2.0** is refused while a compaction is already queued, and the command returns to the composer.
- v103-x06 | already | W9 | Bug Fixes |  |  | **A second `/compact` in Grok Build 2.0** is refused when the first is still waiting after its turn has ended, and the command returns to the composer.
- v106-x01 | done | W9 | Bug Fixes |  |  | **Ctrl+]** switches to the next session on terminals that send the key as Ctrl+5.
- v106-x02 | already | W9 | Bug Fixes |  |  | **On Windows in VS Code or Cursor**, a terminal version reply no longer types itself into the prompt.
- v111-f01 | done | W9 | Features |  |  | **The shortcuts footer** collapses to a clickable `Shortcuts Ctrl+.` hint by default in Grok Build 2.0.
- v112-x25 | already | W9 | Bug Fixes |  |  | **Composer hints**, including the shortcuts hint, show on the left in a regular session.
- v113-f03 | done | W9 | Features |  |  | **Ctrl+D** in the line viewer now shows a quit confirmation before exiting.
- v113-x06 | deferred | W9 | Bug Fixes | no keyboard-library failure |  | **On Windows, Ctrl+letter** no longer exits Grok when the system keyboard library cannot be loaded.
- v116-x05 | done | W9 | Bug Fixes |  |  | **Non-ASCII keyboard input** now works on Windows consoles; `Ctrl+Z` no longer terminates the session.
- v118-f05 | done | W9 | Features |  |  | **`/side`** is now an alias for `/btw`.
- v119-x01 | done | W9 | Bug Fixes |  |  | **Pasted blocks** ending in a backslash are no longer deleted when you press Enter.
- v120-f06 | deferred | W9 | Features | no reaction hints |  | **Reactions** to your messages now appear as hints below each prompt in the CLI.
- v86-x38 | done | W13 | Bug Fixes |  |  | **Sign-in copy messages** read "Copied!", "Copy sent: verify paste", and "Copy failed".
- v88-x29 | done | W13 | Bug Fixes |  |  | **Failed sign-in in minimal mode** now shows only the error message in red.
- v88-x32 | done | W13 | Bug Fixes |  |  | **Device sign-in in minimal mode** now shows the code by itself with the explanatory caption underneath.
- v88-x33 | done | W13 | Bug Fixes |  |  | **Sign-in starting in minimal mode** now shows "Connecting…" until the flow type is known.
- v88-x34 | done | W13 | Bug Fixes |  |  | **Sign-in text in minimal mode** now wraps cleanly on narrow terminals.
- v88-x36 | done | W13 | Bug Fixes |  |  | `/doctor` now correctly says when a confirmed keyboard protocol is not actually in use.
- v89-x13 | done | W13 | Bug Fixes |  |  | **grok update** no longer mentions internal experiment IDs or config files in its output.
- v89-x16 | done | W13 | Bug Fixes |  |  | **Sign-in screen** no longer names an environment variable when a saved key may have been pasted.
- v90-x03 | done | W13 | Bug Fixes |  |  | **Terms notice** disappears automatically once the matching account is known.
- v90-x04 | done | W13 | Bug Fixes |  |  | **Account, tier and access gate** from a slow sign-in are applied even if they arrive after the first frame.
- v93-x04 | deferred | W13 | Bug Fixes |  |  | **Pasted xAI API keys** now retry on transient timeout errors. Mapping recorded as D-354.
- v94-x04 | done | W13 | Bug Fixes |  |  | **A sign-in that finishes after Esc** still signs you in and shows a notice.
- v94-x07 | already | W13 | Bug Fixes |  |  | **Sign-in notices** now still appear when a startup session picker closes without a pick. Mapping recorded as D-359.
- v94-x09 | done | W13 | Bug Fixes |  |  | **Login wait screen** now shows the full sign-in URL wrapped across rows.
- v97-f11 | done | W13 | Features |  |  | **`grok install <version>`** now works as an alias for `grok update --version <version>`.
- v97-x03 | done | W13 | Bug Fixes |  |  | **Long option labels** on the sign-in screen now wrap onto a second line.
- v97-x08 | done | W13 | Bug Fixes |  |  | **grok update** now explains how to fix the error when npm is missing from PATH.
- v97-x09 | done | W13 | Bug Fixes |  |  | **grok update** now refuses a download if the binary reports the wrong version.
- v97-x10 | done | W13 | Bug Fixes |  |  | **Automatic updates** no longer get permanently stuck after downloading a build that reports the wrong version.
- v98-x03 | done | W13 | Bug Fixes |  |  | **grok update** now shows a clearer message when it cannot write its files.
- v98-x04 | done | W13 | Bug Fixes |  |  | **grok update** now shows a clearer message when the update server cannot be reached.
- v102-x01 | done | W13 | Bug Fixes |  |  | **Sign-in in Grok Build 2.0** shows why the account was refused, and tells you to run `/login` with another account.
- v106-x03 | done | W13 | Bug Fixes |  |  | **In Grok Build 2.0**, login refreshes no longer repeat on every rejected request when the local clock is ahead.
- v106-x05 | done | W13 | Bug Fixes |  |  | **In Grok Build 2.0**, sign-in works again after another Grok process writes a fresh login, without a restart.
- v106-x07 | done | W13 | Bug Fixes |  |  | **In Grok Build 2.0**, a held login is not reused after you sign out in another terminal or correct the system clock.
- v107-x01 | deferred | W13 | Bug Fixes |  |  | **A refused SuperGrok sign-in** drops that saved login and keeps a fallback note on screen.
- v107-x02 | done | W13 | Bug Fixes |  |  | **`/logout`** ends a browser sign-in on the server, not only the login stored on this computer.
- v107-x03 | deferred | W13 | Bug Fixes |  |  | **SuperGrok sign-in** on Windows works with non-ASCII profile paths.
- v107-x04 | done | W13 | Bug Fixes |  |  | **In Grok Build 2.0**, `/logout` ends your session on the server.
- v107-x06 | done | W13 | Bug Fixes |  |  | **`grok update`** prints clearer next steps when npm credentials are rejected by the registry.
- v107-x10 | done | W13 | Bug Fixes |  |  | **`/logout`** shows a warning when no server sign-out is sent.
- v108-x08 | done | W13 | Bug Fixes |  |  | **`grok login` and `grok logout`** succeed when a strict or minimal sandbox profile is set.
- v108-x26 | done | W13 | Bug Fixes |  |  | **Login** no longer crashes on unusual token expiration dates.
- v109-f01 | deferred | W13 | Features |  |  | **Cursor sign-in** shows a team picker when the account belongs to more than one team, and uses the team you pick.
- v109-f02 | deferred | W13 | Features |  |  | **`grok team switch`** picks which Cursor team Grok runs as, without signing in again.
- v109-f04 | deferred | W13 | Features |  |  | **`grok whoami`** and **`grok about`** report the team selected at sign-in.
- v109-x22 | done | W13 | Bug Fixes |  |  | **Update refusal messages** explain that your current Grok installation remains usable.
- v110-f03 | done | W13 | Features |  |  | In Grok Build 2.0, the welcome screen no longer flashes the prompt before the account card.
- v110-x05 | done | W13 | Bug Fixes |  |  | On macOS, an expired login renews under the strict and minimal sandbox profiles.
- v110-x08 | done | W13 | Bug Fixes |  |  | `/logout` and `grok logout` finish sign-out under the strict and minimal sandbox profiles.
- v110-x11 | deferred | W13 | Bug Fixes | no access-scope sign-in |  | When a turn is refused for a missing access scope, Grok opens the xAI sign-in page once, depending on your plan, and asks you to send the message again.
- v110-x22 | already | W13 | Bug Fixes |  |  | On macOS, signing in again after `/logout` under the strict or minimal sandbox profile works without a restart.
- v111-x04 | deferred | W13 | Bug Fixes |  |  | **Logging out now clears** SuperGrok sign-in state so the next launch starts on the default route.
- v112-x01 | deferred | W13 | Bug Fixes |  |  | **SuperGrok sessions** are no longer kept after a full logout in another Grok process.
- v112-x02 | deferred | W13 | Bug Fixes | no Cursor CLI session |  | **On macOS, a failed logout** no longer leaves the session signed in when Cursor CLI is active.
- v112-x11 | deferred | W13 | Bug Fixes |  |  | **Signing in to another team** is no longer blocked after a previous team turns sandboxing back on.
- v112-x13 | already | W13 | Bug Fixes |  |  | **`grok logout`** succeeds on macOS when the login folder is hidden by the active sandbox profile.
- v112-x26 | deferred | W13 | Bug Fixes |  |  | **Logout under a restrictive sandbox** says when the SuperGrok sign-in could not be ended.
- v112-x30 | deferred | W13 | Bug Fixes |  |  | **Team switching** treats a sign-in with no pick that lands during the switch as a switch to the default team.
- v113-x03 | already | W13 | Bug Fixes |  |  | **grok doctor** reads the config file itself when that file fails to load, instead of a cached copy.
- v113-x04 | done | W13 | Bug Fixes |  |  | **A full logout** reports failure when the SuperGrok sign-out cannot be completed.
- v113-x11 | done | W13 | Bug Fixes |  |  | **Update notice** now correctly shows whether a newer version is installing or already installed.
- v113-x12 | done | W13 | Bug Fixes |  |  | **Fixed login, renewal and logout** on Windows when multiple processes contend for auth files.
- v113-x18 | done | W13 | Bug Fixes |  |  | **/session-info** now shows the login method (OAuth, API key, or not signed in) in both the full window and minimal scrollback.
- v115-x01 | deferred | W13 | Bug Fixes |  |  | **`grok update`** on Windows no longer hangs when a launcher mirror is unreachable.
- v119-x04 | deferred | W13 | Bug Fixes |  |  | **In Grok Build 2.0**, fixed an issue with `/usage` not showing Enterprise members their own spend.
- v86-x39 | done | W10 | Bug Fixes |  |  | **URLs typed in user messages** appear as styled clickable links matching assistant links.
- v86-x40 | done | W10 | Bug Fixes |  |  | **Cmd or Ctrl+click** opens links even when the confirmation card is visible.
- v86-x41 | done | W10 | Bug Fixes |  |  | **File links** containing %20 spaces open the correct file instead of reporting it missing.
- v86-x42 | done | W10 | Bug Fixes |  |  | **Dragging from blank areas** of rows no longer starts a text selection and preserves fold/unfold clicks.
- v87-x05 | done | W10 | Bug Fixes |  |  | **Dragging to select text** now skips collapsed tool calls and the turn summary line, copying only the actual conversation.
- v87-x09 | done | W10 | Bug Fixes |  |  | **Links** in replies now highlight when you move the mouse over them, showing they can be clicked.
- v87-x18 | done | W10 | Bug Fixes |  |  | **Use Tool** blocks now show (no output) when a tool returns nothing.
- v88-f03 | done | W10 | Features |  |  | **Links** keep showing the hand pointer when Cmd is pressed or released while the pointer rests on them.
- v88-x08 | done | W10 | Bug Fixes |  |  | **Scrollback** now applies the same selection highlight to Task, Subagent and Workflow rows.
- v88-x11 | done | W10 | Bug Fixes |  |  | **Tips** and answered-question text now dim to match the terminal theme.
- v88-x13 | done | W10 | Bug Fixes |  |  | **Block viewer** search bar and status no longer overlap the last lines of content.
- v88-x18 | done | W10 | Bug Fixes |  |  | **Scrollback** on narrow terminals no longer drops wrapped text or group headers.
- v88-x22 | done | W10 | Bug Fixes |  |  | The first prompt now keeps earlier rows (such as hook notes) visible when they fit on the page.
- v89-f06 | done | W10 | Features |  |  | **New contextual hint** appears when you keep collapsing thoughts while expand-all is on, showing the chord that turns it off.
- v89-x05 | done | W10 | Bug Fixes |  |  | **Background tasks and workflows** now appear in the correct place in the transcript after resuming a session.
- v89-x08 | done | W10 | Bug Fixes |  |  | **Block viewer** search bar no longer selects the line hidden under it.
- v89-x11 | done | W10 | Bug Fixes |  |  | **Dead links** in replies now appear as plain text rather than clickable links.
- v90-f05 | done | W10 | Features |  |  | **Queued subagent messages** no longer show the queued label or surrounding quotes; the marker reads read-only.
- v90-x02 | done | W10 | Bug Fixes |  |  | **LaTeX math** renders paired bars, \middle, and angle brackets correctly.
- v92-f03 | done | W10 | Features |  |  | **Clickable `file://` links** to local files now open the file the same way bare paths do.
- v93-x01 | done | W10 | Bug Fixes |  |  | **Collapsed shell rows** now show links printed by shell commands so you can copy or open them without expanding.
- v94-x02 | done | W10 | Bug Fixes |  |  | **Copies inside tmux 3.3+** now reach the terminal clipboard by default.
- v99-x04 | done | W10 | Bug Fixes |  |  | **Retry prompts** no longer leave stray messages in the scrollback when the session is reconnecting.
- v101-x06 | done | W10 | Bug Fixes |  |  | **Transcript** no longer shows a stray 'Retrying' line after an incompatible model switch returns a queued prompt.
- v102-x10 | done | W10 | Bug Fixes |  |  | **Canceling a queued retry** after a subscription upgrade also removes the Retrying line from the transcript.
- v102-x16 | done | W10 | Bug Fixes |  |  | **A `/plugins` action that fails after its window closes** leaves a notice in the transcript. A failed plugin auto-update is reported as well.
- v103-x02 | done | W10 | Bug Fixes |  |  | **A collapsed shell command** no longer shows a separate link row. Open the command to copy or open a link in its output.
- v103-x08 | done | W10 | Bug Fixes |  |  | **Deleting a queued upgrade retry with `x`** also removes the Retrying line from the transcript.
- v113-x08 | done | W10 | Bug Fixes |  |  | **Voice dictation** no longer drops the end of a recording from the transcript.
- v118-f01 | deferred | W10 | Features |  |  | **In Grok Build 2.0**, pull request links in chat show an icon colored by status: open, draft, merged or closed.
- v118-x02 | already | W10 | Bug Fixes |  |  | **Expanded activity groups** no longer lose their header or dissolve when a thought inside them is expanded.
- v86-x43 | done | W14 | Bug Fixes |  |  | Paths ending in one or more slashes shorten correctly and keep the final folder name readable.
- v86-x44 | done | W14 | Bug Fixes |  |  | **Long setting descriptions** in /settings fit within the modal without being cut off.
- v87-x02 | done | W14 | Bug Fixes |  |  | **Persona names and descriptions** in the agents modal no longer overflow the window when they contain wide characters.
- v87-x07 | done | W14 | Bug Fixes |  |  | **Text left by another program** on the same terminal is now cleared at the end of a tool call, the end of a turn, or when the window regains focus.
- v87-x11 | already | W14 | Bug Fixes |  |  | **Expanded agent details** in /agents now end with an ellipsis instead of being clipped at the modal edge.
- v87-x12 | done | W14 | Bug Fixes |  |  | **`/voice`** on macOS now tells you exactly which app (your terminal) is missing Microphone permission and how to fix it.
- v87-x13 | done | W14 | Bug Fixes |  |  | **Voice error messages** are now saved to scrollback when the toast cuts them off, and toast text no longer shows stray spaces or double ellipses.
- v87-x16 | done | W14 | Bug Fixes |  |  | **Settings rows** in very narrow terminals now show their label instead of a cut restart tag.
- v87-x17 | done | W14 | Bug Fixes |  |  | **Footer hints** in minimal mode no longer truncate mid-word on narrow terminals.
- v88-x03 | done | W14 | Bug Fixes |  |  | **Tokyo Night theme** now dims the unfocused input border correctly.
- v88-x04 | done | W14 | Bug Fixes |  |  | Selecting a multi-line field in a persona now highlights every row, and the collapsed-instructions hint shows the true remaining line count.
- v88-x06 | done | W14 | Bug Fixes |  |  | **Welcome bar** on narrow terminals keeps the current folder name visible by shortening the branch first.
- v88-x09 | done | W14 | Bug Fixes |  |  | **Tasks pane** on narrow terminals no longer paints buttons or timers over the status icon.
- v88-x10 | done | W14 | Bug Fixes |  |  | On the `/agents` modal the Personas tab now colors badges by scope, and empty tool or prompt-extension fields read (empty).
- v88-x26 | done | W14 | Bug Fixes |  |  | **Voice dictation** on Windows now tells you where to turn on microphone access when the OS blocks it.
- v88-x27 | done | W14 | Bug Fixes |  |  | **Welcome screen** rows on light themes now use lighter selection and hover colors.
- v88-x31 | done | W14 | Bug Fixes |  |  | **Minimal mode** status and info rows now end in an ellipsis; transcript progress uses sentence case.
- v88-x37 | deferred | W14 | Bug Fixes |  |  | **Limit-box model switch** now applies the exact settings the backend suggested.
- v88-x40 | done | W14 | Bug Fixes |  |  | **Filtering the Tasks pane** now keeps each row's icon, time and buttons on its own row.
- v88-x44 | done | W14 | Bug Fixes |  |  | Keys in a filtered **Tasks pane** now act on the highlighted row.
- v88-x47 | done | W14 | Bug Fixes |  |  | **Clicks in a scrolled Tasks pane** now select the task under the pointer.
- v88-x48 | done | W14 | Bug Fixes |  |  | **Tasks pane** no longer loses its search bar or shows stale rows after a filter update.
- v88-x50 | already | W14 | Bug Fixes |  |  | **Tasks pane** no longer selects a hidden task when clicking the search or filter status row.
- v88-x57 | deferred | W14 | Bug Fixes |  |  | **Limit-hit model switches** now show the exact settings they will select (for example "Switch to Auto (Standard, Terse)").
- v89-x01 | done | W14 | Bug Fixes |  |  | **/btw answers** now appear in scrollback when a new question is asked.
- v89-x09 | done | W14 | Bug Fixes |  |  | **Search and filter bars** now show `bad pattern` when the regex is invalid.
- v89-x14 | done | W14 | Bug Fixes |  |  | **Double-clicking a folded /btw answer** after scrolling now brings the full answer into view instead of leaving it off-screen.
- v90-x19 | done | W14 | Bug Fixes |  |  | **Tasks pane** no longer shows an invented duration for a shell that is no longer running.
- v93-x02 | already | W14 | Bug Fixes |  |  | **Subagent task output** no longer shows a duplicate "Worked for …" line. Mapping recorded as D-355.
- v93-x05 | deferred | W14 | Bug Fixes |  |  | **Subagent stop failure** messages no longer repeat the prefix text.
- v95-x06 | done | W14 | Bug Fixes |  |  | **Contextual hints** no longer appear under a session load spinner.
- v96-x01 | done | W14 | Bug Fixes |  |  | **Subagent activity labels** match the wording shown in the turn status row.
- v97-f03 | done | W14 | Features |  |  | **Auto theme** now respects more terminal and editor environment variables for light/dark detection.
- v97-f08 | done | W14 | Features |  |  | **Shell integration** can start without the welcome card and exit once a turn has finished.
- v99-x03 | deferred | W14 | Bug Fixes |  |  | **Tool lists from flags and headers** now combine the same way with `-p` as without it.
- v99-x05 | already | W14 | Bug Fixes |  |  | **Prompts with attachments** now replay their blocks in the original order after a session reload.
- v99-x06 | deferred | W14 | Bug Fixes |  |  | **Startup errors** from the background service now give clearer messages when the log tail has no readable lines.
- v99-x07 | done | W14 | Bug Fixes |  |  | **A reconnect** no longer leaves a "Subscription upgraded... Retrying" line when the message was not sent.
- v99-x09 | done | W14 | Bug Fixes |  |  | **Opening a session while following the latest output** now selects the last reply.
- v99-x11 | deferred | W14 | Bug Fixes |  |  | **Messages you type while a `&` send is starting** now go to the cloud session.
- v99-x13 | done | W14 | Bug Fixes |  |  | **Fixed duplicate display** of linked files when echoing a prompt that names a file.
- v99-x15 | deferred | W14 | Bug Fixes |  |  | **Send Now** now tells the user when a copy of the row was also queued and could not be cancelled.
- v100-x04 | done | W14 | Bug Fixes |  |  | **Rewind from a selected steer** opens on that steer, rather than the whole turn.
- v100-x07 | done | W14 | Bug Fixes |  |  | **Send Now** on a queued row says the row is still waiting when Send Now is unavailable, rather than saying the row already left the queue.
- v101-f01 | done | W14 | Features |  |  | **`.cursor/rules/*.mdc` files** load by their frontmatter (`alwaysApply`, `globs`, and `description`).
- v101-x03 | done | W14 | Bug Fixes |  |  | **A failed start with exit status 127** explains that the shell could not find or start the command.
- v101-x07 | done | W14 | Bug Fixes |  |  | **`/rewind`** no longer selects the wrong point when a steer row disappears during turn cancellation.
- v102-f01 | done | W14 | Features |  |  | **Plugin install failures** explain when git is missing, and that you should install git and restart Grok.
- v102-x13 | deferred | W14 | Bug Fixes |  |  | **Cursor CLI chat lookup** treats a symlink under a chat id as no chat.
- v102-x15 | done | W14 | Bug Fixes |  |  | **The installer** prints one short line on success. Download progress, warnings, and errors still print.
- v102-x17 | done | W14 | Bug Fixes |  |  | **An Execute script whose runtime is killed** while it writes an answer stops that script and its running command. Queued calls still run, and the next Execute says that earlier bindings are gone.
- v103-x01 | done | W14 | Bug Fixes |  |  | **Right or `e`** on a folded `/btw` row after scrolling brings the answer into view.
- v104-x01 | done | W14 | Bug Fixes |  |  | **`/model`** shows newly added models when you open it, even if the cached list is a few minutes old.
- v105-x02 | already | W14 | Bug Fixes |  |  | **Long session loads** no longer drop earlier turns after 30 seconds.
- v106-x06 | done | W14 | Bug Fixes |  |  | **A drag** that starts and ends beside the same line of text no longer copies that line's nearest letter.
- v106-x09 | done | W14 | Bug Fixes |  |  | **Session search** still finds a session after you open it, even when its imported copy has no date yet.
- v107-x05 | done | W14 | Bug Fixes |  |  | **Pasting** an image or file path while the @ file picker is open works as it does with the picker closed.
- v107-x11 | done | W14 | Bug Fixes |  |  | **Pasted images** close the @ picker, and a file pick started during a paste's clipboard check is ignored.
- v108-x07 | done | W14 | Bug Fixes |  |  | **Marketplace plugin paths** of `.` or `./` install the entire repository.
- v108-x15 | done | W14 | Bug Fixes |  |  | **Switching models** no longer fails after the previous model used protected reasoning.
- v109-f03 | done | W14 | Features |  |  | **`/session-info`** shows the team the current session belongs to.
- v109-x02 | done | W14 | Bug Fixes |  |  | **Marketplace entries** that are the repository root list and install under the marketplace name when they have no manifest.
- v109-x05 | done | W14 | Bug Fixes |  |  | **A waiting prompt** is delivered again after a brief connection drop.
- v109-x08 | done | W14 | Bug Fixes |  |  | **A failed local plugin install** removes the partial folder it created.
- v109-x10 | done | W14 | Bug Fixes |  |  | **Detected Windows shells** (pwsh, PowerShell, cmd) start from their full paths instead of bare names.
- v109-x11 | deferred | W14 | Bug Fixes |  |  | **`/remote`** shows a clear message when the account has reached its computer limit.
- v109-x15 | deferred | W14 | Bug Fixes |  |  | **Remote Control** failure messages in the `/remote` panel drop the extra prefix and fit on an 80-column screen.
- v109-x16 | done | W14 | Bug Fixes |  |  | **Mode switch failures** show a message instead of reverting with no notice.
- v109-x17 | deferred | W14 | Bug Fixes |  |  | **Long failure messages** in `/remote` wrap instead of being cut off.
- v109-x18 | deferred | W14 | Bug Fixes |  |  | **Windows signature checks** that cannot run report that the signature could not be checked.
- v109-x19 | done | W14 | Bug Fixes |  |  | **A failed mode switch** clears the stale banner and leaves the failure message.
- v109-x24 | done | W14 | Bug Fixes |  |  | **Broken `.grok/config.toml` files** show a warning in the session instead of silently dropping rules.
- v109-x25 | deferred | W14 | Bug Fixes |  |  | **The build-access prompt** appears again after you choose Wait, instead of staying hidden until restart.
- v110-f01 | done | W14 | Features |  |  | A trusted project can enable the plugins it ships from its own `.grok/config.toml`.
- v110-x09 | done | W14 | Bug Fixes |  |  | Reinstalling a marketplace plugin that fails keeps the previous version.
- v110-x10 | done | W14 | Bug Fixes |  |  | A Read, Edit, or Grep rule whose pattern matches no path shows a warning when the session starts.
- v110-x12 | deferred | W14 | Bug Fixes |  |  | A window can open a Remote Control chat while that chat's turn is still running.
- v110-x13 | done | W14 | Bug Fixes |  |  | A build-access refusal shows the refusal alone, without a "Turn failed" prefix.
- v110-x16 | deferred | W14 | Bug Fixes |  |  | A Remote Control session on another device picks up a mode change from this computer right away.
- v110-x18 | deferred | W14 | Bug Fixes |  |  | A Remote Control session on another device keeps working after you close its tab on this computer.
- v110-x23 | deferred | W14 | Bug Fixes |  |  | When another program holds Grok's background service, the error tells you to stop that process and start again.
- v111-f03 | deferred | W14 | Features |  |  | **`/rc` and `/remote-control`** open the same Remote Control dialog as `/remote`.
- v111-f04 | deferred | W14 | Features |  |  | Users on the saved SuperGrok route now see a launch note explaining the /unify command and how to switch plans.
- v111-x01 | done | W14 | Bug Fixes |  |  | **Clicking the open dock tab** folds it and returns focus to the chat.
- v111-x09 | done | W14 | Bug Fixes |  |  | **Long session-creation error messages** are now shown in full instead of being cut off.
- v111-x10 | deferred | W14 | Bug Fixes | folder not named |  | **Error messages** about folders now show the correct folder name.
- v111-x12 | deferred | W14 | Bug Fixes |  |  | **Remote Control** calls to a chat whose tab was just closed are no longer refused after that chat restarts.
- v111-x13 | deferred | W14 | Bug Fixes |  |  | **Goal turns** started in a Remote Control chat now wait for the phone instead of being answered by the window.
- v111-x16 | deferred | W14 | Bug Fixes |  |  | **Team switch** now fails cleanly when the account server does not return the expected links.
- v111-x18 | deferred | W14 | Bug Fixes |  |  | **Sessions** now fail promptly with an error instead of hanging when the background service is unresponsive.
- v111-x20 | deferred | W14 | Bug Fixes |  |  | **Fixed spurious "another program" errors** when the background service exits immediately after starting.
- v111-x21 | deferred | W14 | Bug Fixes |  |  | **Fixed misleading "another program" startup errors** when the background service crashes immediately after becoming ready.
- v111-x23 | deferred | W14 | Bug Fixes | no command expander |  | **A command** with a very deep or very large brace expansion no longer stalls Grok.
- v112-f01 | deferred | W14 | Features |  |  | **Remote Control** takes back a chat from another device after that chat's tab is closed on this computer.
- v112-f04 | deferred | W14 | Features |  |  | **The `/team` list** notes when the picked team is not active, so requests run under the default team.
- v112-x05 | deferred | W14 | Bug Fixes |  |  | **`/team`** retries a refused switch when the error is transient, and names why a switch was refused.
- v112-x07 | deferred | W14 | Bug Fixes | no team pick |  | **`/session-info`** shows the team the session is actually running as, not a stale pick.
- v112-x09 | deferred | W14 | Bug Fixes |  |  | **The team-switch menu** replaces a stored pick that is no longer usable, and stays closed when there is no team to switch to.
- v112-x10 | deferred | W14 | Bug Fixes |  |  | **Team switch refusals** distinguish transient errors from permanent missing-link responses.
- v112-x20 | deferred | W14 | Bug Fixes |  |  | **Remote Control** reports when a chat cannot be loaded on return.
- v112-x22 | deferred | W14 | Bug Fixes |  |  | **`/session-info`** shows an admin team pick without a "could not be checked" suffix.
- v112-x27 | deferred | W14 | Bug Fixes |  |  | **A session signed in with only an API key** uses that key's team and that team's settings.
- v112-x28 | done | W14 | Bug Fixes |  |  | **A long command** with thousands of numbers after a redirect no longer hangs.
- v113-f04 | done | W14 | Features |  |  | **Quit confirmation** now appears inside centered modals such as the command palette and Settings.
- v113-x05 | already | W14 | Bug Fixes |  |  | **Subagents** wait through rate limits and retry instead of failing the request.
- v113-x10 | done | W14 | Bug Fixes |  |  | **Minimal mode** now shows why a new session could not be created, instead of a blank screen.
- v113-x14 | done | W14 | Bug Fixes |  |  | **Quit confirmation** now appears when the first quit key is pressed over image viewers, video viewers, extension modals, and cancel cards.
- v113-x16 | done | W14 | Bug Fixes |  |  | **Pasted text** no longer shows the first few characters as typed input.
- v113-x17 | done | W14 | Bug Fixes |  |  | **Enter and double-click** now expand pasted text inside the /feedback box instead of submitting the report.
- v114-x02 | done | W14 | Bug Fixes |  |  | **Terminal themes** no longer produce stray blue backgrounds inside GNU screen.
- v114-x04 | done | W14 | Bug Fixes |  |  | **Config-driven commands** on Windows now use the system cmd.exe.
- v115-x03 | deferred | W14 | Bug Fixes |  |  | **Config rules** pasted with markup backticks are now correctly detected as containing keys or tokens.
- v115-x04 | deferred | W14 | Bug Fixes |  |  | **Paginated history** displays typed `/compact` commands even when the oldest turn had no prompt.
- v116-x01 | deferred | W14 | Bug Fixes |  |  | **Project dock** now stays visible when a file-link confirmation card appears.
- v116-x02 | done | W14 | Bug Fixes |  |  | **Automatic theme detection** now handles terminals that reply with 1- or 3-digit hex colour channels.
- v116-x03 | done | W14 | Bug Fixes |  |  | **Text cursor** in code and plan viewers no longer lands on non-selectable rows such as [Copy].
- v116-x04 | done | W14 | Bug Fixes |  |  | **Math rendering** now correctly ignores unbalanced brackets and non-length row spacing after \\.
- v117-x01 | deferred | W14 | Bug Fixes |  |  | **Project dock** stays visible when the Teammates modal is open.
- v86-x45 | already | W8 | Bug Fixes |  |  | **Multi-line prompts** in the session picker show their ellipsis on the same row.
- v86-x46 | done | W8 | Bug Fixes |  |  | **@ file picker** in the dashboard no longer crashes on terminals shorter than 10 rows.
- v87-x10 | done | W8 | Bug Fixes |  |  | **Resume search snippets** now fit the list width and keep the matching text visible instead of cutting it off.
- v87-x15 | deferred | W8 | Bug Fixes |  |  | **Opening a /btw answer as its own session** now moves focus to that session's prompt only after the tab is open.
- v87-x19 | done | W8 | Bug Fixes |  |  | **/resume** in minimal mode now shows "y confirm delete · n cancel" before deleting a session.
- v88-f01 | done | W8 | Features |  |  | **`/release-notes`**, `/docs` and `/help` now open when the dashboard is active.
- v88-x01 | done | W8 | Bug Fixes |  |  | The dashboard peek now highlights the selected permission or question option with the same caret and band used elsewhere.
- v88-x05 | done | W8 | Bug Fixes |  |  | **Dashboard** now labels actions "Resume Session" and "Enable Worktree", and the free-text row says "Type your answer here".
- v88-x07 | done | W8 | Bug Fixes |  |  | **`/resume`** search bar on narrow terminals no longer lets the filter chip cover the query text.
- v88-x15 | done | W8 | Bug Fixes |  |  | **`/resume` in minimal mode** now lets arrow keys and Enter act only on rows that are actually shown.
- v88-x25 | done | W8 | Bug Fixes |  |  | **Loaded sessions** now keep their saved model and effort even if the first model list fetch fails.
- v88-x38 | done | W8 | Bug Fixes |  |  | **`/resume` in minimal mode** now shows the same loading spinner and empty states as the full picker.
- v88-x39 | done | W8 | Bug Fixes |  |  | **`/resume` in minimal mode** now keeps message-text matches visible, using the same query the keys use.
- v88-x41 | done | W8 | Bug Fixes |  |  | **`/resume`** search bar now shows which source filter is active when width permits.
- v88-x43 | done | W8 | Bug Fixes |  |  | **`/usage` by-model rows** now say "tokens" in lowercase for consistency.
- v88-x45 | done | W8 | Bug Fixes |  |  | **`/resume` in minimal mode** now draws a flat list when session grouping is off, so selection matches the keys.
- v88-x51 | done | W8 | Bug Fixes |  |  | The TUI no longer waits on a saved turn that has already ended.
- v88-x52 | done | W8 | Bug Fixes |  |  | **`/resume` panel** now shows all fields even when a session's CWD wraps at narrow widths.
- v88-x53 | done | W8 | Bug Fixes |  |  | **Session picker** no longer lets keys or clicks act on sessions while reloading the list.
- v88-x54 | done | W8 | Bug Fixes |  |  | **Session picker keys** now do nothing until the next frame actually draws list rows.
- v88-x58 | done | W8 | Bug Fixes |  |  | **`/resume` and full-screen pickers** no longer truncate cards when a long CWD contains an early space.
- v89-f01 | done | W8 | Features |  |  | **New /rename command** on the dashboard renames the selected session without opening it.
- v89-x04 | already | W8 | Bug Fixes |  |  | **Dashboard peek** still accepts keys and pastes while a dispatch send waits on an image.
- v89-x15 | deferred | W8 | Bug Fixes |  |  | **Picking a default model** now shows a generic error when experiment dismissal can't be saved.
- v90-f03 | done | W8 | Features |  |  | **Answering No with text** on a subagent card shows that subagent's reply in the main chat.
- v90-f04 | done | W8 | Features |  |  | **Sessions** switch models when their model is removed from the available list.
- v90-x05 | done | W8 | Bug Fixes |  |  | **Resumed long sessions** show older history before queued prompts are sent.
- v90-x10 | done | W8 | Bug Fixes |  |  | **Background tasks** interrupted by quitting a session show as cancelled.
- v90-x12 | done | W8 | Bug Fixes |  |  | **Outcome line** for /compact appears before any prompt typed during the compaction.
- v90-x14 | done | W8 | Bug Fixes |  |  | **Subagent views** send slash-like notes as text instead of refusing them.
- v90-x15 | done | W8 | Bug Fixes |  |  | **Dashboard modals and pickers** keep keyboard focus and swallow Ctrl+\ until closed.
- v90-x18 | done | W8 | Bug Fixes |  |  | **Dashboard row highlights** render correctly in Apple Terminal.
- v91-f02 | done | W8 | Features |  |  | **Ctrl+F or /fork** now offers to fork a session that another Grok window has open.
- v91-f05 | done | W8 | Features |  |  | **Ctrl+[ and Ctrl+]** now switch between all open sessions, including fresh ones that have no typed content yet.
- v91-x05 | done | W8 | Bug Fixes |  |  | **Fork offers** for sessions held by another window now appear as a notice instead of a turn-failed error.
- v92-x03 | deferred | W8 | Bug Fixes |  |  | **Session resume errors** now give the same helpful instruction on every route instead of suggesting the TUI picker.
- v95-x05 | done | W8 | Bug Fixes |  |  | **Dashboard** now shows `Esc:back` when Esc returns to the screen you opened it from.
- v95-x07 | done | W8 | Bug Fixes |  |  | **Messages sent from the welcome screen** after `/cd` on the dashboard now run in the new folder.
- v97-f01 | done | W8 | Features |  |  | **Session pickers** now indicate which sessions are already open.
- v97-f09 | done | W8 | Features |  |  | **`--resume=-1`** now resumes the most recent session.
- v97-x01 | done | W8 | Bug Fixes |  |  | **The dashboard** lists the session a `/fork` came from after you quit and reopen.
- v97-x05 | done | W8 | Bug Fixes |  |  | **The dashboard** scrolls by the lines the wheel or trackpad sends.
- v97-x07 | already | W8 | Bug Fixes |  |  | **Session picker** open badges appear only when Enter switches to that session's tab.
- v99-f06 | done | W8 | Features |  |  | **`--resume=-N`** now resumes the Nth most recent session in the current directory.
- v101-x10 | done | W8 | Bug Fixes |  |  | **On the dashboard, `+ N more`** shows the next 8 rows. When every row is visible, the line reads `show fewer`.
- v102-x09 | done | W8 | Bug Fixes |  |  | **Closing the session picker in Grok Build 2.0** stops its search, so the next search is not held up by the closed one.
- v104-x03 | already | W8 | Bug Fixes |  |  | **Prompts queued behind a running turn in Grok Build 2.0** show again after the session list has stopped updating.
- v104-x07 | done | W8 | Bug Fixes |  |  | **Session list** in Grok Build 2.0 puts an unopened `--fork-session` copy after its source, and `--continue` opens the source.
- v105-x01 | done | W8 | Bug Fixes |  |  | **Clicking** beside text on the question card or dashboard peek no longer copies stray characters.
- v107-x07 | done | W8 | Bug Fixes |  |  | **In Grok Build 2.0**, the session list and search show a renamed session under its new title at once.
- v108-x04 | done | W8 | Bug Fixes |  |  | **`/fork` and `--fork-session`** open the new session in the same mode as the source.
- v108-x17 | done | W8 | Bug Fixes |  |  | **Resume and session list** work from folders whose path contains non-UTF-8 characters.
- v109-x04 | done | W8 | Bug Fixes |  |  | **Bare slash commands** such as `/loop` show their usage message on the dashboard and welcome screen.
- v110-x07 | done | W8 | Bug Fixes |  |  | In Grok Build 2.0, a new session shows its git branch in the session list right away.
- v111-x02 | deferred | W8 | Bug Fixes | no full-screen frame on open |  | **Opening the dashboard** no longer flashes a full-screen view first.
- v111-x06 | done | W8 | Bug Fixes |  |  | **In Grok Build 2.0**, session lists show the branch for a titled session created on that branch before its first turn.
- v115-f01 | deferred | W8 | Features |  |  | **Sidebar** now shows more sessions by default on tall terminals to fill available space.
- v116-f01 | deferred | W8 | Features |  |  | **"Open sidebar by default"** setting in `/settings` controls whether the sidebar opens on startup for wide terminals.
- v118-f02 | done | W8 | Features |  |  | **`/sessions`** now opens the session picker modal like `/resume`.
- v118-f03 | deferred | W8 | Features |  |  | **In Grok Build 2.0**, a Project or session that finished while you were elsewhere shows a blue filled diamond in the sidebar until you open it.
- v118-f04 | deferred | W8 | Features |  |  | **In Grok Build 2.0**, the sidebar closes from a `[Hide]` button inside it, instead of a button in the session header.
- v118-x03 | done | W8 | Bug Fixes |  |  | **The dashboard list**, and the sidebar in Grok Build 2.0, takes focus when you move through it, so the input prompt dims.
- v120-f01 | deferred | W8 | Features | no sidebar |  | **`/pin` and `/unpin`** now keep favorite sessions and Projects at the top of the sidebar.
- v120-f03 | deferred | W8 | Features | no sidebar |  | **Sidebar search** is now always available via a pinned footer; type to filter sessions and Projects.
- v120-f07 | deferred | W8 | Features | no projects |  | **New project** option now appears on the home screen with a Ctrl+T shortcut.
- v120-x01 | deferred | W8 | Bug Fixes | no sidebar |  | Clicking a session in the sidebar no longer freezes the interface while it loads.
- v86-p01 | done | W15 | Performance |  |  | **Tasks pane** no longer flickers with changing subagent activity text while work is running.
- v46-p01 | done | W15 | Performance |  |  | list_dir on network or virtual filesystems now skips slow subtree counts and prints a notice instead.
- v46-p02 | done | W15 | Performance |  |  | **Session startup** is faster when loading skills from large directories and shows what it is doing instead of a generic spinner.
- v47-p01 | done | W15 | Performance |  |  | **Sessions** in repositories with an .envrc file now start faster.
- v50-p01 | done | W15 | Performance |  |  | Command hooks no longer cause large memory spikes when they print a lot of output.
- v50-p02 | done | W15 | Performance |  |  | **Retry waits** now vary between processes instead of being identical.
- v51-p01 | done | W15 | Performance |  |  | Opening the resume picker is now much faster on machines with many worktrees.
- v51-p02 | done | W15 | Performance |  |  | **grok worktree commands start faster** by skipping unnecessary model catalog work at boot.
- v52-p01 | done | W15 | Performance |  |  | Multiple Notification hook chains now start in parallel instead of waiting for the previous chain to finish.
- v53-p01 | done | W15 | Performance |  |  | **@-mentions** reuse the file list until the folder tree changes, so suggestions appear faster.
- v54-p01 | already | W15 | Performance |  |  | **The idle welcome screen** uses less CPU.
- v54-p02 | done | W15 | Performance |  |  | **Prompt undo history** is capped by size, so large pastes you delete no longer stay in memory.
- v54-p03 | done | W15 | Performance |  |  | **Typing in a prompt that holds large pastes** is faster.
- v54-p04 | already | W15 | Performance |  |  | **Long sessions** use less memory: long replies scrolled off screen release their render caches.
- v66-p01 | done | W15 | Performance |  |  | **`@` file completion** shows results about 5 ms after you type instead of about 40 ms.
- v69-p01 | already | W15 | Performance |  |  | **Quitting Grok** returns you to your shell sooner because it no longer waits out fixed intervals.
- v73-p01 | deferred | W15 | Performance |  |  | **Startup** no longer waits about 100 ms for a sign-in file when you use an API key or have not signed in yet.
- v74-p01 | done | W15 | Performance |  |  | **Long sessions** use less memory: finished Markdown blocks far off screen release their rendered layout, and search still finds their text.
- v74-p02 | done | W15 | Performance |  |  | **Typing** no longer lags when ffmpeg isn't installed and `PATH` holds slow directories, such as Windows drives under WSL.
- v74-p03 | done | W15 | Performance |  |  | **Long pastes that arrive as keystrokes**, such as pastes on native Windows or in terminals without bracketed paste, no longer freeze the prompt for seconds while the plan-mode tip is on.
- v74-p04 | already | W15 | Performance |  |  | **Pasting long single-line text** such as logs, JSON or base64 into the prompt no longer freezes the TUI for seconds.
- v74-p05 | already | W15 | Performance |  |  | **File watching on Linux** no longer keeps a CPU core busy for about a minute after startup in large repositories.
- v74-p06 | done | W15 | Performance |  |  | **Lower CPU use while subagents run**: the TUI repaints only for animations on screen, about 7 times a second instead of 30 when no running row is visible.
- v74-p07 | done | W15 | Performance |  |  | **`grok --resume <id>`** opens much faster on large session stores, reading only the resumed session instead of every session.
- v78-p01 | done | W15 | Performance |  |  | **grok export** of sessions containing large shell output is now faster and uses less memory.
- v80-p01 | already | W15 | Performance |  |  | **Large pasted text** no longer stalls for many seconds when the terminal lacks bracketed-paste support.
- v80-p02 | done | W15 | Performance |  |  | **Faster startup** on Linux when the system bus is slow or unresponsive.
- v80-p03 | done | W15 | Performance |  |  | **Faster startup** when a Kitty-capable terminal never answers the keyboard protocol query.
- v82-x08 | deferred | W15 | Bug Fixes |  |  | **`/debug tps`** excludes model retry and auto-compaction waits from the tokens-per-second rate.
- v88-p01 | done | W15 | Performance |  |  | **Startup** now overlaps terminal protocol queries with the agent connection for a faster first frame.
- v88-p02 | done | W15 | Performance |  |  | **Inline and minimal mode** startup no longer delays the first frame on terminals that answer the cursor question slowly.
- v92-p01 | deferred | W15 | Performance |  |  | **grok** no longer watches every directory when only tracking the current git branch.
- v95-p01 | done | W15 | Performance |  |  | **Resuming large sessions** is faster because replayed Markdown blocks render only on first draw.
- v98-p01 | done | W15 | Performance |  |  | **Headless mode** now starts faster by listing MCP servers without waiting for connections.
- v99-p01 | deferred | W15 | Performance |  |  | **Image attachment checks** are now faster for messages with multiple images.
- v99-p02 | deferred | W15 | Performance |  |  | **Cloud sends** (`&`, `grok cloud send`) now upload far less data by asking the server what it already has.
- v106-p01 | already | W15 | Performance |  |  | **Repeated searches** of session contents are faster for sessions you have not opened.
- v110-p01 | done | W15 | Performance |  |  | Installing or updating a plugin from a subdirectory downloads only that folder.
- v111-p01 | done | W15 | Performance |  |  | **Sandbox startup** with many denied paths is now faster on Linux.
- v112-p01 | already | W15 | Performance |  |  | **A long command** with redirects and many file names no longer stalls while Grok judges it.
- v114-p01 | done | W15 | Performance |  |  | **Changes panel** no longer hangs on large untracked or changed files.
- v114-p02 | deferred | W15 | Performance | no formula images |  | **Math rendering** now scrolls more smoothly and produces smaller images in Kitty terminals.
- v119-x05 | deferred | W15 | Performance |  |  | **In Grok Build 2.0**, fixed an issue with long sessions using too much memory when they run many subagents.
- v120-p01 | deferred | W15 | Performance | which reads |  | **Session listing** is now faster and performs fewer file reads when many sessions are present.
- v52-f01 | skipped | SKIP | Features | skip-superseded | v63-f01 | **Rex terminal support**: Grok now reports its status (working, waiting for you, done, or failed) to Rex through OSC 7501, so Rex tabs show what each session is doing.
- v55-x01 | skipped | SKIP | Bug Fixes | skip-unspecified |  | Minor bug fixes.
- v56-x01 | skipped | SKIP | Bug Fixes | skip-unspecified |  | Minor bug fixes.
- v57-x01 | skipped | SKIP | Bug Fixes | skip-unspecified |  | Minor bug fixes.
- v58-x01 | skipped | SKIP | Bug Fixes | skip-unspecified |  | Minor bug fixes.
- v71-f08 | skipped | SKIP | Features | skip-superseded | v74-f01 | **Messages from other agents** appear as compact centered rows, and consecutive messages fold into one row.
- v71-f09 | skipped | SKIP | Features | skip-superseded | v74-f01 | **Messages the agent sends to subagents** appear as the same centered rows (`you → <subagent>`) and fold together with the messages it receives.
- v73-f02 | skipped | SKIP | Features | skip-superseded | v74-f01 | **Messages between two subagents** appear in the main session's transcript as centered rows once delivered, such as `find callers → scan src/`.
