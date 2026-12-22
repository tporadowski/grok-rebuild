//! Login, logout, account switching, and auth-code submission dispatchers.

use super::ctx::{refuse_withheld, restore_auth_return_view, show_welcome};
use super::router::dispatch;
use super::session::lifecycle::{clear_startup_actions, drain_startup_actions};
use crate::app::actions::{Action, Effect};
use crate::app::agent::AgentId;
use crate::app::agent_view::AgentView;
use crate::app::app_view::{ActiveView, AppView, AuthMode, AuthState};
use crate::scrollback::blocks::SessionEvent;
use xai_grok_config::Capability;

/// `/logout`: ask the shell to clear auth, then return to the login screen.
pub(super) fn dispatch_logout(app: &mut AppView) -> Vec<Effect> {
    if refuse_withheld(app, Capability::AccountLogin) {
        return vec![];
    }
    app.logout_pending = true;
    vec![Effect::Logout]
}

/// Ensure `login_method_id` is populated from stored auth methods.
/// On the eager-auth path (cached token) `login_method_id` is never set, because the user skipped the login screen.
/// Does **not** invent `grok.com` when no interactive method is advertised (`preferred_method=api_key` with no key leaves `auth_methods` empty).
pub(super) fn ensure_login_method(app: &mut AppView) {
    if app.login_method_id.is_some() {
        return;
    }
    let (label, method_id, start_mode) =
        crate::acp::find_interactive_login_method(&app.auth_methods);
    if let Some(id) = method_id {
        app.login_label = label;
        app.login_method_id = Some(id);
        app.auth_start_mode = match start_mode {
            crate::acp::AuthStartMode::Pending => AuthMode::Pending,
            crate::acp::AuthStartMode::Command => AuthMode::Command,
        };
    }
    // No interactive method: leave login_method_id unset (fail-closed).
}

/// Error when no interactive login method is available (empty auth_methods, e.g. `preferred_method=api_key` with no credentials).
/// When the list is empty, prefer the shell's `PREFERRED_API_KEY_UNAVAILABLE` copy.
fn no_login_method_error(app: &AppView) -> String {
    if app.auth_methods.is_empty() {
        xai_grok_shell::agent::auth_method::PREFERRED_API_KEY_UNAVAILABLE.to_string()
    } else {
        "No login method available".to_string()
    }
}

/// Abort any in-flight Authenticate/SwitchAccount task *and* its URL poll (single-flight).
/// A new login must not stack device-code mints or let a stale poll steal the successor's URL.
/// No-op when not authenticating or when the abort handles have not been installed yet.
fn abort_prior_auth(app: &mut AppView) {
    if let AuthState::Authenticating {
        handle,
        request_seq,
        ..
    } = &mut app.auth_state
        && let Some(h) = handle.take()
    {
        tracing::debug!(
            request_seq,
            "aborting prior in-flight auth task for single-flight"
        );
        h.abort();
    }
    if let Some((seq, h)) = app.auth_url_poll_handle.take() {
        tracing::debug!(
            request_seq = seq,
            "aborting prior auth URL poll for single-flight"
        );
        h.abort();
    }
}

/// Log out, then start a new login flow in a single sequential task.
pub(super) fn dispatch_switch_account(app: &mut AppView) -> Vec<Effect> {
    if refuse_withheld(app, Capability::AccountLogin) {
        return vec![];
    }
    ensure_login_method(app);

    let Some(method_id) = app.login_method_id.clone() else {
        app.auth_state = AuthState::Pending {
            error: Some(no_login_method_error(app)),
        };
        return vec![];
    };

    abort_prior_auth(app);
    app.esc_dismissed_auth_seq = None;

    let request_seq = app.next_auth_request_seq;
    app.next_auth_request_seq += 1;
    app.auth_code_input.reset();
    app.auth_state = AuthState::Authenticating {
        request_seq,
        handle: None,
        auth_url: None,
        mode: app.auth_start_mode,
    };

    vec![
        Effect::SwitchAccount {
            request_seq,
            method_id,
            use_oauth: app.auth_use_oauth,
        },
        Effect::PollAuthUrl { request_seq },
    ]
}

/// Scan the trailing run of session-event / system blocks for a [`SessionEvent::ReAuthRequired`] prompt.
/// Used by the `PromptResponse` handler to suppress the redundant "Turn failed" block after a 401.
/// The re-auth prompt is pushed by the `RetryState` handler, which runs first.
pub(super) fn scrollback_has_recent_reauth_prompt(
    scrollback: &crate::scrollback::state::ScrollbackState,
) -> bool {
    trailing_session_events(scrollback).any(|(_, ev)| matches!(ev, SessionEvent::ReAuthRequired))
}

/// True if the trailing run of session/system blocks has a terminal context-overflow block ([`SessionEvent::ContextTooLarge`] or `CompactionFailed`).
/// Lets `PromptResponse` suppress the redundant `TurnFailed`, mirroring reauth.
pub(super) fn scrollback_has_recent_context_too_large(
    scrollback: &crate::scrollback::state::ScrollbackState,
) -> bool {
    trailing_session_events(scrollback).any(|(_, ev)| {
        matches!(
            ev,
            SessionEvent::ContextTooLarge | SessionEvent::CompactionFailed { .. }
        )
    })
}

pub(crate) fn scrollback_has_recent_disk_full(
    scrollback: &crate::scrollback::state::ScrollbackState,
) -> bool {
    trailing_session_events(scrollback).any(|(_, ev)| matches!(ev, SessionEvent::DiskFull))
}

/// True if the trailing run already has a dedicated terminal error banner that replaces `TurnFailed`.
/// `CompactionFailed` is deliberately excluded: it can appear mid-turn.
/// On the reconcile/viewer paths a stale one must not swallow the only banner an unrelated error gets.
pub(in crate::app) fn scrollback_has_recent_error_banner(
    scrollback: &crate::scrollback::state::ScrollbackState,
) -> bool {
    trailing_session_events(scrollback).any(|(_, ev)| dedicated_error_banner(ev))
}

/// A banner that already tells the user what to do, so a later `TurnFailed` must not replace it.
/// A `legacy_auth` retry keeps the shell's migration hint. A generic `RetryFailed` does not.
fn dedicated_error_banner(ev: &SessionEvent) -> bool {
    match ev {
        SessionEvent::ReAuthRequired
        | SessionEvent::ContextTooLarge
        | SessionEvent::DiskFull
        | SessionEvent::RequestFailed { .. } => true,
        SessionEvent::RetryFailed { error_type, .. } => {
            error_type.as_deref() == Some("legacy_auth")
        }
        _ => false,
    }
}

/// True if the trailing run already has a formatted [`SessionEvent::RequestFailed`] banner.
/// Lets `PromptResponse` skip the redundant `TurnFailed`.
/// Deliberately does not match `RetryFailed`.
pub(super) fn scrollback_has_recent_request_failed(
    scrollback: &crate::scrollback::state::ScrollbackState,
) -> bool {
    trailing_session_events(scrollback)
        .any(|(_, ev)| matches!(ev, SessionEvent::RequestFailed { .. }))
}

/// The trailing run of session events, newest first: yields `(index, event)` for each session-event block at the tail of the scrollback.
/// It skips interleaved system messages and stops at the first substantive block.
/// Banners for the finishing turn live in this run; they were pushed just before its `PromptResponse` arrived.
pub(super) fn trailing_session_events(
    scrollback: &crate::scrollback::state::ScrollbackState,
) -> impl Iterator<Item = (usize, &SessionEvent)> {
    use crate::scrollback::block::RenderBlock;
    (0..scrollback.len())
        .rev()
        .map(|idx| (idx, scrollback.entry(idx).map(|e| &e.block)))
        .take_while(|(_, block)| {
            matches!(
                block,
                Some(RenderBlock::SessionEvent(_) | RenderBlock::System(_))
            )
        })
        .filter_map(|(idx, block)| match block {
            Some(RenderBlock::SessionEvent(ev)) => Some((idx, &ev.event)),
            _ => None,
        })
}

/// Put a prompt the server refused back into an empty composer so the user can send it.
/// A draft already in the composer stays. Nothing is enqueued.
fn restore_refused_prompt_for_manual_resend(
    agent: &mut AgentView,
    prompt: crate::app::agent::InFlightPrompt,
) {
    if !agent.prompt.is_effectively_empty() {
        return;
    }
    let cursor = prompt.text.len();
    agent.prompt.set_text(&prompt.text);
    agent.prompt.restore_chip_elements(&prompt.chip_elements);
    agent.prompt.set_images(prompt.images);
    agent.prompt.set_cursor(cursor);
}

/// Strip the trailing run of auth-error blocks (the `ReAuthRequired` prompt plus any stale `RetryFailed` / `TurnFailed`) from an agent's scrollback.
/// Called after a successful mid-session re-auth so the prompt disappears once the user returns to the session.
/// Mirrors how the credit-limit upsell strips its stale blocks.
pub(super) fn strip_trailing_auth_error_blocks(agent: &mut AgentView) {
    let to_remove: Vec<usize> = trailing_session_events(&agent.scrollback)
        .filter(|(_, ev)| {
            matches!(
                ev,
                SessionEvent::ReAuthRequired
                    | SessionEvent::RequestFailed { .. }
                    | SessionEvent::RetryFailed { .. }
                    | SessionEvent::TurnFailed { .. }
            )
        })
        .map(|(idx, _)| idx)
        .collect();
    for idx in to_remove {
        agent.scrollback.remove_from(idx);
    }
}

/// Start an interactive login flow. Triggered by pressing 'l' on the welcome screen or by the `/login` slash command.
/// Only the welcome view renders the auth UI (the external auth provider's sign-in URL and status).
/// A mid-session invocation therefore stashes the caller's view in `auth_return_view` and switches to `Welcome` so the flow is visible.
/// A build without account logins refuses it from every surface: a slash command, a menu, startup.
pub(super) fn dispatch_login(app: &mut AppView) -> Vec<Effect> {
    if refuse_withheld(app, Capability::AccountLogin) {
        return vec![];
    }
    ensure_login_method(app);
    let Some(method_id) = app.login_method_id.clone() else {
        app.auth_state = AuthState::Pending {
            error: Some(no_login_method_error(app)),
        };
        return vec![];
    };

    // Show the auth UI when triggered from inside a session
    // `show_welcome` resets ephemeral state here, covering the AuthComplete / cancel-login fallbacks too (`auth_return_view` is only ever set here)
    if !matches!(app.active_view, ActiveView::Welcome) {
        app.auth_return_view = Some(app.active_view);
        show_welcome(app);
    }

    abort_prior_auth(app);
    app.esc_dismissed_auth_seq = None;

    let request_seq = app.next_auth_request_seq;
    app.next_auth_request_seq += 1;
    app.auth_code_input.reset();
    app.auth_state = AuthState::Authenticating {
        request_seq,
        handle: None,
        auth_url: None,
        mode: app.auth_start_mode,
    };

    vec![
        Effect::Authenticate {
            request_seq,
            method_id,
            use_oauth: app.auth_use_oauth,
            force_interactive: true,
        },
        Effect::PollAuthUrl { request_seq },
    ]
}

/// Dismiss the sign-in screen. The attempt keeps running: a success after Esc still signs in.
/// Mid-session login returns to the session. A welcome-screen Esc stays on welcome.
pub(super) fn dispatch_cancel_login(app: &mut AppView) -> Vec<Effect> {
    let return_view = app.auth_return_view.take();
    let cancel_seq = match &app.auth_state {
        AuthState::Authenticating { request_seq, .. } => Some(*request_seq),
        _ => None,
    };
    if return_view.is_none() && cancel_seq.is_none() {
        return vec![];
    }
    if let Some(request_seq) = cancel_seq {
        app.esc_dismissed_auth_seq = Some(request_seq);
    }
    app.auth_state = AuthState::Done;
    app.auth_show_raw_url = false;
    app.auth_code_input.reset();
    if let Some(return_view) = return_view {
        restore_auth_return_view(app, return_view);
    }
    // This runs on all agents because the login may have been started from the dashboard
    // Clearing the stash alone is not enough
    // A leftover `ReAuthRequired` block would let a later `PromptResponse` re-detect it via `scrollback_has_recent_reauth_prompt`
    for agent in app.agents.values_mut() {
        agent.reauth_stashed_prompt = None;
        strip_trailing_auth_error_blocks(agent);
    }
    vec![]
}

/// User submitted a manually-pasted auth token in loopback mode.
pub(super) fn dispatch_submit_auth_code(app: &mut AppView, code: String) -> Vec<Effect> {
    let request_seq = match &app.auth_state {
        AuthState::Authenticating { request_seq, .. } => *request_seq,
        _ => return vec![],
    };

    vec![Effect::SubmitAuthCode { request_seq, code }]
}

// TaskResult handlers.

/// Account, tier, and access gate from eager auth that missed the first frame.
pub(super) fn handle_late_sign_in_meta(
    app: &mut AppView,
    meta: serde_json::Value,
) -> Vec<Effect> {
    app.awaiting_account_card = false;
    let Ok(auth_meta) = serde_json::from_value::<xai_grok_login::AuthMeta>(meta) else {
        app.welcome_prompt_focused = !app.is_access_blocked();
        return vec![];
    };
    app.apply_auth_meta(&auth_meta);
    app.welcome_prompt_focused = !app.is_access_blocked();
    let mut effects = Vec::new();
    if app.needs_team_capability_hydration() {
        effects.push(Effect::HydrateTeamCapability {
            identity: app.auth_identity(),
        });
    }
    effects
}

pub(super) fn handle_auth_complete(
    app: &mut AppView,
    request_seq: u64,
    meta: Option<serde_json::Value>,
) -> Vec<Effect> {
    if app.esc_dismissed_auth_seq == Some(request_seq) {
        app.esc_dismissed_auth_seq = None;
        if let Some(meta_val) = meta.as_ref()
            && let Ok(auth_meta) =
                serde_json::from_value::<xai_grok_login::AuthMeta>(meta_val.clone())
        {
            app.apply_auth_meta(&auth_meta);
        }
        app.show_toast("Signed in");
        return dispatch(Action::RequestBundleStatus, app);
    }
    if let AuthState::Authenticating {
        request_seq: current_seq,
        ..
    } = &app.auth_state
        && *current_seq == request_seq
    {
        if let Some(meta_val) = meta.as_ref()
            && let Ok(auth_meta) =
                serde_json::from_value::<xai_grok_login::AuthMeta>(meta_val.clone())
        {
            app.apply_auth_meta(&auth_meta);
        }

        app.auth_state = AuthState::Done;
        app.auth_show_raw_url = false;
        app.welcome_prompt_focused = !app.is_access_blocked();
        app.auth_code_input.reset();

        // Mid-session re-auth (`/login` or a 401 prompt): restore the view the user was on instead of running the startup load-session flow
        // The session state lives in `app.agents`, independent of `active_view`, so it is preserved across the auth detour
        if let Some(return_view) = app.auth_return_view.take() {
            restore_auth_return_view(app, return_view);
            // Mid-session re-auth returns to the existing session, not the startup flow
            // Discard any deferred startup stash rather than leaving it to fire later
            // One example: an incidental `Ctrl+N` pressed during /login that the chokepoint deferred
            clear_startup_actions(app);
            // Re-auth succeeded: hide the now-stale sign-in block. The refused prompt is not sent.
            // The block already told the user to resend, so an empty composer gets that prompt back.
            // Auth is global, so handle every agent (the login may have been started from the dashboard, not the agent that 401'd)
            for agent in app.agents.values_mut() {
                strip_trailing_auth_error_blocks(agent);
                if let Some(prompt) = agent.reauth_stashed_prompt.take() {
                    restore_refused_prompt_for_manual_resend(agent, prompt);
                }
            }
            let mut effects = dispatch(Action::RequestBundleStatus, app);
            if app.usage_visible {
                effects.push(Effect::FetchAppBilling { nonce: 0 });
            }
            return effects;
        }

        // Request bundle status only; the shell auto-syncs after auth
        let mut effects = dispatch(Action::RequestBundleStatus, app);

        // Start auto-checking subscription if gated.
        // Check immediately (don't wait 5s) then schedule the timer.
        if !app.has_access() {
            app.paywall_check_started = Some(std::time::Instant::now());
            effects.push(Effect::CheckSubscription { verify: None });
            effects.push(Effect::SchedulePaywallCheck);
        }
        // Fetch billing so the welcome screen can show a credit warning.
        if app.usage_visible {
            effects.push(Effect::FetchAppBilling { nonce: 0 });
        }
        // Fetch changelog (mirrors startup path for interactive login).
        effects.push(Effect::FetchChangelog);

        // ZDR-blocked users stay on the welcome screen; discard any deferred startup (they cannot start a session)
        if app.is_zdr_blocked() {
            clear_startup_actions(app);
            return effects;
        }

        // Replay deferred session startup once both gates are open
        // If trust is still Pending its question renders next and its answer drains instead
        // The trust handlers use the same predicate, so the deferred startup runs exactly once after whichever gate resolves last
        if app.session_startup_allowed() {
            effects.extend(drain_startup_actions(app));
        }
        return effects;
    }
    vec![]
}

pub(super) fn handle_auth_url_ready(
    app: &mut AppView,
    request_seq: u64,
    auth_url: Option<String>,
    external: bool,
    mode: Option<String>,
) -> Vec<Effect> {
    if let AuthState::Authenticating {
        request_seq: current_seq,
        auth_url: current_url,
        mode: current_mode,
        ..
    } = &mut app.auth_state
        && *current_seq == request_seq
    {
        *current_url = auth_url;
        // Prefer `mode`; fall back to `external` for older agents
        // An old-agent device login lands on Loopback (harmless paste box; the background poll still completes)
        *current_mode = match mode.as_deref() {
            Some("device") => AuthMode::Device,
            Some("command") => AuthMode::Command,
            Some("loopback") => AuthMode::Loopback,
            _ if external => AuthMode::Command,
            _ => AuthMode::Loopback,
        };
    }
    vec![]
}

pub(super) fn handle_mcp_auth_trigger_done(
    app: &mut AppView,
    agent_id: AgentId,
    server_name: String,
    result: Result<crate::app::actions::McpAuthTriggerOutcome, String>,
) -> Vec<Effect> {
    let Some(agent) = app.agents.get_mut(&agent_id) else {
        return vec![];
    };
    if let Some(ref mut modal) = agent.extensions_modal {
        modal.pending_action = None;
        modal.pending_entry_index = None;
        modal.clear_managed_connectors_wait();
        match result {
            Ok(crate::app::actions::McpAuthTriggerOutcome::Authenticated) => {}
            Ok(crate::app::actions::McpAuthTriggerOutcome::SetupRequired(setup)) => {
                let setup_values = match &modal.mcps_data {
                    crate::views::extensions_modal::TabDataState::Loaded(servers) => servers
                        .iter()
                        .find(|server| server.name == server_name)
                        .map(|server| server.setup_values.clone())
                        .unwrap_or_default(),
                    _ => std::collections::HashMap::new(),
                };
                if let Some(form) = crate::views::extensions_modal::McpSetupFormState::from_setup(
                    server_name.clone(),
                    setup,
                    setup_values,
                ) {
                    modal.mcp_setup = Some(form);
                } else {
                    modal.modal_message =
                        Some(crate::views::extensions_modal::ModalMessage::Error(
                            format!("{server_name}: setup schema is not supported in this UI"),
                        ));
                }
                return vec![];
            }
            Err(e) => {
                let msg = if e.starts_with("To authenticate") {
                    format!("{server_name}: {e}")
                } else if e.contains(&server_name) {
                    format!("Auth failed: {e}")
                } else {
                    format!("{server_name} auth failed: {e}")
                };
                modal.modal_message =
                    Some(crate::views::extensions_modal::ModalMessage::Error(msg));
                if let Some(session_id) = agent.session.session_id.clone() {
                    return vec![Effect::FetchMcpsList {
                        agent_id,
                        session_id,
                        cache: false,
                    }];
                }
                return vec![];
            }
        }
    }
    // No toast on success: the row transition from the FetchMcpsList refresh below is the confirmation
    let Some(session_id) = agent.session.session_id.clone() else {
        return vec![];
    };
    vec![Effect::FetchMcpsList {
        agent_id,
        session_id,
        cache: false,
    }]
}

pub(super) fn handle_mcp_setup_submit_done(
    app: &mut AppView,
    agent_id: AgentId,
    server_name: String,
    result: Result<(), String>,
) -> Vec<Effect> {
    let Some(agent) = app.agents.get_mut(&agent_id) else {
        return vec![];
    };
    if let Some(ref mut modal) = agent.extensions_modal {
        if let Err(e) = result {
            modal.pending_action = None;
            modal.pending_entry_index = None;
            modal.modal_message = Some(crate::views::extensions_modal::ModalMessage::Error(
                format!("{server_name} setup failed: {e}"),
            ));
            return vec![];
        }
        modal.pending_action = Some(format!("Authenticating {server_name}\u{2026}"));
        modal.pending_entry_index = None;
    }
    let Some(session_id) = agent.session.session_id.clone() else {
        if let Some(ref mut modal) = agent.extensions_modal {
            modal.pending_action = None;
            modal.modal_message = Some(crate::views::extensions_modal::ModalMessage::Error(
                format!("{server_name}: no active session for authentication"),
            ));
        }
        return vec![];
    };
    vec![Effect::McpAuthTrigger {
        agent_id,
        session_id,
        server_name,
    }]
}
