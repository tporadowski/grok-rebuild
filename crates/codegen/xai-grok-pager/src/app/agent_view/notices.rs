//! Transient user feedback: toasts, ephemeral tips, mode-switch banners, terminal-size notes, clipboard-copy feedback, and their tick timers.

use super::{
    ActivePane, AgentView, CLIPBOARD_TOAST_DEBOUNCE_MS, MODE_BANNER_FADE_TICKS,
    MODE_BANNER_TOTAL_TICKS, PromptInputMode,
};
#[cfg(test)]
use super::{AgentPane, test_fixtures};
use crate::app::actions::Action;
use crate::theme::Theme;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use std::time::Instant;

impl AgentView {
    /// How long after the last resize event the iTerm2 prompt image preview stays hidden. Longer than `RESIZE_DEBOUNCE` (16ms) so mid-drag stutters don't flash pixels back in, short enough that the preview returns as soon as the drag visibly ends.
    const ITERM2_RESIZE_PREVIEW_QUIET: std::time::Duration = std::time::Duration::from_millis(300);

    /// Extra tick margin past the quiet window, so the draw that repaints the preview runs *after* [`Self::resize_hides_prompt_preview`] flips — ticking exactly to the boundary would leave the preview hidden until some unrelated event triggered a draw.
    const ITERM2_RESIZE_TICK_MARGIN: std::time::Duration = std::time::Duration::from_millis(100);

    /// How long a transient message stays up, in animation ticks (~3s at 30fps).
    /// Extension result notices use the same count.
    pub(crate) const TOAST_TICKS: u8 = 90;

    /// Show a brief toast message (e.g., "Copied!").
    /// Displayed for ~3 seconds (90 ticks at 30fps).
    /// A previous transient toast is replaced; [`Self::sticky_toast`] is preserved and returns after this expires or is dismissed.
    pub fn show_toast(&mut self, msg: &str) {
        self.toast = Some((
            crate::glyphs::sanitize_toast_message(msg).into_owned(),
            Self::TOAST_TICKS,
        ));
    }

    /// Show an ephemeral tip in the banner row above the prompt, gated by the app-level per-session `seen_counts` map (`AppView::tip_seen_counts`).
    /// Returns true when the tip was newly shown (and the per-session count incremented in place, never persisted to disk).
    /// No-op while the row cannot paint (a [`Self::ephemeral_tip_renderable`] refusal), so counts, TTL, and telemetry never burn on an invisible tip.
    pub fn show_ephemeral_tip(
        &mut self,
        tip: crate::tips::EphemeralTip,
        seen_counts: &mut std::collections::HashMap<&'static str, u32>,
    ) -> bool {
        if !self.ephemeral_tip_renderable(self.last_terminal_size.1) {
            return false;
        }
        self.ephemeral_tip.show(tip, seen_counts)
    }

    /// Whether the tip row could paint right now (last drawn size).
    /// Lets app-level triggers skip work that the show gate would refuse anyway.
    pub(crate) fn ephemeral_tip_can_render(&self) -> bool {
        self.ephemeral_tip_renderable(self.last_terminal_size.1)
    }

    /// Single definition of when the clipboard-image tip is eligible at the agent level.
    /// The tip row can paint, no image chips are already attached, and the current model accepts image input.
    pub(crate) fn clipboard_image_tip_eligible(&self) -> bool {
        self.ephemeral_tip_can_render()
            && self.prompt.images.is_empty()
            && self.session.models.current_model_accepts_images()
    }

    /// The one-shot undo-tip signal from the last `PromptWidget::handle_key`, routed as an action so dispatch can reach `app.tip_seen_counts`.
    /// Fires only on a qualifying wipe (set exclusively on `PromptEvent::Edited`).
    pub(super) fn take_prompt_tip_signal(&mut self) -> Option<Action> {
        // Undo (wipe-to-empty) takes precedence
        // The wipe and the typed-keyword nudge are mutually exclusive on a single keypress, so one `Option<Action>` suffices
        // The plan nudge is suppressed in plan mode (a pending switch counts), while the turn is busy, or in a special prompt input mode
        if self.prompt.take_undo_tip_fire() {
            return Some(Action::ShowUndoTip);
        }
        let in_plan = self.plan_mode_pending.unwrap_or(self.plan_mode_active);
        if self.prompt.take_plan_nudge_fire()
            && !in_plan
            && self.session.state.is_idle()
            && self.prompt_input_mode == PromptInputMode::Normal
        {
            return Some(Action::ShowPlanNudge);
        }
        None
    }

    /// Whether the ephemeral tip needs tick / animation this frame.
    /// False when the session announcement banner occludes the tip slot, so a session-long freeze cannot keep the metronome hot.
    /// Their TTL burns only while the row can paint, so an occluder pauses them rather than expiring them off-screen.
    pub(crate) fn ephemeral_tip_needs_tick(&self) -> bool {
        self.ephemeral_tip.is_active()
            && !self.session_banner_active
            && !self.privacy_banner.active
            && (!self.ephemeral_tip.active_is_ambient() || self.ephemeral_tip_can_render())
    }

    /// Advance tip TTL only when the tip is allowed to tick (see [`Self::ephemeral_tip_needs_tick`]).
    pub(crate) fn tick_ephemeral_tip(&mut self) -> bool {
        // Any prompt edit since the word-select tip was shown (typed, pasted, dropped; every edit path funnels into the prompt text) retires it
        // The snapshot drops once the tip is gone for any reason
        // A visible tip is always ticking (it keeps the metronome running), so the sweep runs within a frame of the edit
        if self.ephemeral_tip.current_key() == Some(crate::tips::word_select::WORD_SELECT_TIP_KEY) {
            if self.word_select_tip_prompt_snapshot.as_deref() != Some(self.prompt.text()) {
                self.ephemeral_tip
                    .clear(crate::tips::word_select::WORD_SELECT_TIP_KEY);
                self.word_select_tip_prompt_snapshot = None;
                return true;
            }
        } else if self.word_select_tip_prompt_snapshot.is_some() {
            self.word_select_tip_prompt_snapshot = None;
        }
        if !self.ephemeral_tip_needs_tick() {
            return false;
        }
        self.ephemeral_tip.tick()
    }

    /// A view opening over an already-shown tip therefore also stops the row's reservation until it closes.
    /// A long-lived occluder therefore cannot burn the tip off-screen or keep `needs_animation` hot.
    /// A new banner-covering view must be added here too.
    pub(super) fn ephemeral_tip_renderable(&self, screen_height: u16) -> bool {
        let occluded = !self.permission_queue.is_empty()
            || self.question_view.is_some()
            || self.active_modal.is_some()
            // The privacy upsell banner owns the slot until acted on, a session-long occluder like the session announcement banner
            || self.privacy_banner.active
            // Subagent fullscreen takeover: draw early-returns into draw_subagent_fullscreen and never paints the parent banner
            || self.active_subagent.is_some()
            // Fullscreen viewers render after the banner paints: image/video/block dim the whole region down to the shortcuts row (banner included)
            // line_viewer's overlay stops at turn_status.y when a turn status shows, so it does NOT always cover the banner
            // Kept anyway as a safe over-refusal: the gate cannot know layout heights, and a tip during viewer reading is unwanted regardless
            || self.line_viewer.is_some()
            || self.image_viewer.is_some()
            || self.video_viewer.is_some()
            || self.block_viewer.is_some()
            // /gboom dims the same down-to-shortcuts region as the video viewer.
            || self.gboom.is_some()
            // Extensions/agents modals are centered popups (render_modal_window) that capture all input and early-return out of draw
            // They are distinct from active_modal, and persona_detail only renders atop the agents modal
            // A tip could at most peek beside the modal, so refuse
            || self.extensions_modal.is_some()
            || self.agents_modal.is_some()
            // Goal-detail is a vertically-centered overlay painted after the tip; its box only reaches the banner row for tall/content-rich goals
            // Kept unconditional as a safe over-refusal (like the modals and line_viewer): a tip during goal reading is unwanted regardless
            || (self.show_goal_detail && self.goal_state.is_some())
            || self.show_workflows
            // Prompt dropdowns (@/slash/completion/history) render in the row directly above the prompt (the banner row), clearing it
            || self.prompt.any_dropdown_open()
            || self.session_banner_active
            // Session create paints a braille spinner ("Starting session…" or a setup step such as "Loading skills…")
            // in the turn-status row, which the layout stacks directly above this banner. A contextual hint there sits under that spinner.
            || self.session_starting_since.is_some();
        !self.terminal_size_stale && crate::tips::tip_row_renderable(occluded, screen_height)
    }

    /// Draw-path re-measure: record the size of the rect this view painted into and mark the measurement fresh again.
    /// Only draw calls this: the rect can be smaller than the terminal (dashboard overlay header band/popup, dev tracing split).
    /// A resize event must NOT write an extrapolated size here; it flags staleness via `note_terminal_resize` and the next draw re-measures.
    pub(crate) fn note_terminal_size(&mut self, size: (u16, u16)) {
        if self.last_terminal_size != (0, 0) && self.last_terminal_size != size {
            self.inline_media_ids.clear();
            self.inline_media_iterm_emitted.clear();
            crate::terminal::overlay::reset_owner();
        }
        self.last_terminal_size = size;
        self.terminal_size_stale = false;
    }

    /// Event-path resize note: the terminal changed size, so the height in `last_terminal_size` no longer describes what this view can paint.
    /// Overlays (dashboard overlay header/popup, dev tracing split) mean the view's rect is not derivable from the event's full-terminal size.
    /// Resize draws are debounced (`RESIZE_DEBOUNCE`), so that window is a frame's worth of events, and a refusal burns nothing.
    pub(crate) fn note_terminal_resize(&mut self) {
        self.terminal_size_stale = true;
        self.last_resize_at = Some(std::time::Instant::now());
    }

    /// iTerm2 only: it rescales committed pixels with the grid during a drag (no clear primitive); hiding the preview repaints its cells — the erase on iTerm2 — until the size has been stable for [`Self::ITERM2_RESIZE_PREVIEW_QUIET`]. Kitty terminals drop and re-place images cleanly on resize, so they skip the quiet window.
    pub(crate) fn resize_hides_prompt_preview(&self) -> bool {
        self.within_resize_quiet(std::time::Duration::ZERO)
    }

    /// Keep fast ticks alive [`Self::ITERM2_RESIZE_TICK_MARGIN`] past the quiet window so the preview repaints without an unrelated event.
    /// quiet window so the preview repaints without an unrelated event.
    pub(crate) fn resize_preview_needs_tick(&self) -> bool {
        self.within_resize_quiet(Self::ITERM2_RESIZE_TICK_MARGIN)
    }

    fn within_resize_quiet(&self, margin: std::time::Duration) -> bool {
        use crate::terminal::image::{GraphicsProtocol, prompt_preview_graphics_protocol};
        prompt_preview_graphics_protocol() == GraphicsProtocol::ITerm2
            && self
                .last_resize_at
                .is_some_and(|at| at.elapsed() < Self::ITERM2_RESIZE_PREVIEW_QUIET + margin)
    }

    /// Set or clear the sticky status banner (process-wide indicators should use [`Self::set_sticky_toast_recursive`] on every agent view).
    pub fn set_sticky_toast(&mut self, msg: Option<&str>) {
        self.sticky_toast = msg.map(|m| crate::glyphs::sanitize_toast_message(m).into_owned());
    }

    /// Release the hook-block queue hold (see `hook_block_hold`).
    /// Also drops the blocked-prompt context: with the hold gone there is no card left to reopen.
    pub(in crate::app) fn release_hook_block_hold(&mut self) {
        self.session.hook_block_hold = false;
        self.session.blocked_prompt = None;
    }

    /// A new submission is the next turn. Take the hook-blocked row out of the queue so the drain cannot send it.
    /// Explicit Resend and saving an edit of that row do not call this.
    /// When the blocked-prompt card is open, its stashed composer draft is returned for the caller to put back.
    pub(in crate::app) fn drop_blocked_prompt_for_new_submission(
        &mut self,
    ) -> Option<crate::views::prompt_widget::StashedPrompt> {
        let Some(row_id) = self
            .session
            .blocked_prompt
            .as_ref()
            .map(|blocked| blocked.row_id)
        else {
            return None;
        };
        if let Some(removed) = self.remove_local_queue_row(row_id) {
            for image in &removed.images {
                crate::prompt_images::cleanup_image(
                    crate::prompt_images::SessionPathPolicy::Preserve,
                    image,
                );
            }
        } else {
            self.release_hook_block_hold();
        }
        let blocked_card = matches!(
            self.question_view
                .as_ref()
                .and_then(|question| question.local_kind.as_ref()),
            Some(crate::views::question_view::LocalQuestionKind::PromptBlocked { row_id: card_row })
                if *card_row == row_id
        );
        if !blocked_card {
            return None;
        }
        let question = self.question_view.take()?;
        self.cleanup_question_state();
        Some(question.stashed_prompt)
    }

    /// Put a blocked-prompt card's composer draft back when the live composer was cleared for that card.
    pub(in crate::app) fn restore_blocked_card_draft(
        &mut self,
        draft: Option<crate::views::prompt_widget::StashedPrompt>,
    ) {
        let Some(draft) = draft else {
            return;
        };
        if self.prompt.text().is_empty() {
            self.prompt.restore(draft);
        }
    }

    /// Whether this view or a nested subagent still owes a full-screen clear.
    pub(crate) fn take_foreign_screen_clear(&mut self) -> bool {
        let mut any = self.session.tracker.take_foreign_screen_clear();
        for child in self.subagent_views.values_mut() {
            any |= child.take_foreign_screen_clear();
        }
        any
    }

    /// Propagate sticky status to this view and every nested subagent view.
    pub fn set_sticky_toast_recursive(&mut self, msg: Option<&str>) {
        self.set_sticky_toast(msg);
        for child in self.subagent_views.values_mut() {
            child.set_sticky_toast_recursive(msg);
        }
    }

    /// Show a toast with an explicit tick duration.
    pub fn show_toast_ticks(&mut self, msg: &str, ticks: u8) {
        self.toast = Some((
            crate::glyphs::sanitize_toast_message(msg).into_owned(),
            ticks,
        ));
    }

    /// Message currently drawn in the toast slot: transient wins while active, otherwise sticky status (if any).
    pub(super) fn active_toast_message(&self) -> Option<&str> {
        if let Some((ref msg, _)) = self.toast {
            return Some(msg.as_str());
        }
        let sticky = self.sticky_toast.as_deref()?;
        // The mouse-off banner advertises how to re-enable
        // `Ctrl+R` only works from scrollback, so show `/toggle-mouse-reporting` when the prompt is focused (it toggles from any pane)
        // Storage keeps the scrollback form; swap the displayed text here.
        if sticky == crate::app::MOUSE_OFF_HINT_SCROLLBACK && self.active_pane == ActivePane::Prompt
        {
            return Some(crate::app::MOUSE_OFF_HINT_PROMPT);
        }
        Some(sticky)
    }

    /// Show a transient "Switched to mode: ..." banner above the prompt.
    /// Triggered on Shift+Tab mode cycles.
    /// Renders at full visibility for 2 s, then fades out over the final 0.3 s.
    pub fn show_mode_switch_banner(&mut self, mode_name: &str) {
        let msg = format!("{MODE_SWITCH_LABEL}{mode_name}");
        self.mode_switch_banner = Some((msg, MODE_BANNER_TOTAL_TICKS));
    }

    /// Tick the mode-switch banner timer.
    /// Returns true if a redraw is needed (active or just expired).
    pub fn tick_mode_banner(&mut self) -> bool {
        if let Some((_, ref mut remaining)) = self.mode_switch_banner {
            if *remaining == 0 {
                self.mode_switch_banner = None;
                return true;
            }
            *remaining = remaining.saturating_sub(1);
            return true; // redraw to advance fade
        }
        false
    }

    /// Copy text to clipboard (a backup file is always written too; see `copy_text_or_file`) and show the result toast.
    /// When every trusted clipboard backend fails (common on Apple Terminal over SSH), the toast points at the backup file
    /// (`~/.grok/last-copy.txt`, or `GROK_COPY_FILE`) instead. The returned
    pub fn copy_to_clipboard(&mut self, text: &str) -> crate::clipboard::CopyDelivery {
        let delivery = crate::clipboard::copy_text_or_file(text);
        self.show_toast_ticks(delivery.toast_message().as_ref(), delivery.toast_ticks());
        delivery
    }

    /// Plain `text` on every clipboard leg, and `html` on the native clipboard for HTML paste targets.
    pub fn copy_to_clipboard_with_html(
        &mut self,
        text: &str,
        html: &str,
    ) -> crate::clipboard::CopyDelivery {
        let delivery = crate::clipboard::copy_text_or_file_with_html(text, html);
        self.show_toast_ticks(delivery.toast_message().as_ref(), delivery.toast_ticks());
        delivery
    }

    /// Like [`copy_to_clipboard`] but debounces the toast to prevent rapid flickering during quick word/line selections.
    pub(super) fn copy_to_clipboard_debounced(&mut self, text: &str) {
        let now = Instant::now();
        let too_soon = self
            .last_clipboard_toast_at
            .is_some_and(|t| now.duration_since(t).as_millis() < CLIPBOARD_TOAST_DEBOUNCE_MS);
        if too_soon {
            // Still deliver (clipboard or file fallback), just skip the toast.
            let _ = crate::clipboard::copy_text_or_file(text);
            return;
        }
        self.last_clipboard_toast_at = Some(now);
        self.copy_to_clipboard(text);
    }

    /// Like [`copy_to_clipboard_debounced`], and offers `html` beside the plain text.
    pub(super) fn copy_to_clipboard_debounced_with_html(&mut self, text: &str, html: &str) {
        let now = Instant::now();
        let too_soon = self
            .last_clipboard_toast_at
            .is_some_and(|t| now.duration_since(t).as_millis() < CLIPBOARD_TOAST_DEBOUNCE_MS);
        if too_soon {
            let _ = crate::clipboard::copy_text_or_file_with_html(text, html);
            return;
        }
        self.last_clipboard_toast_at = Some(now);
        self.copy_to_clipboard_with_html(text, html);
    }

    /// Returns `true` if the terminal can render pixel images.
    /// Shows a toast and returns `false` when no graphics protocol is available.
    pub(crate) fn guard_image_support(&mut self) -> bool {
        if crate::terminal::image::detect_graphics_protocol().supports_images() {
            return true;
        }
        let msg = match crate::terminal::terminal_context().graphics_protocol_skip_reason() {
            Some("tmux") => "Inline images disabled within tmux.",
            _ => "Image rendering not supported in this terminal",
        };
        self.show_toast_ticks(msg, 60);
        false
    }

    /// Tick the transient toast timer. Call once per animation tick.
    /// Returns true if the transient toast was removed (needs redraw so a sticky banner can reappear).
    pub fn tick_toast(&mut self) -> bool {
        if let Some((_, ref mut remaining)) = self.toast {
            if *remaining == 0 {
                self.toast = None;
                return true;
            }
            *remaining = remaining.saturating_sub(1);
        }
        false
    }

    /// Tick the memory modal's transient copy message. Returns true if it just expired.
    pub fn tick_memory_modal_status(&mut self) -> bool {
        match self.active_modal.as_mut() {
            Some(crate::views::modal::ActiveModal::MemoryBrowser { state }) => state.tick_status(),
            _ => false,
        }
    }

    /// A memory-modal copy message is counting down, so the animation tick must keep running.
    pub fn memory_modal_status_needs_tick(&self) -> bool {
        match self.active_modal.as_ref() {
            Some(crate::views::modal::ActiveModal::MemoryBrowser { state }) => {
                state.status_is_transient()
            }
            _ => false,
        }
    }

    /// Tick the extensions modal's transient result notice.
    /// Returns true if it just expired (needs a redraw to erase the badge / status line).
    pub fn tick_extensions_result_notice(&mut self) -> bool {
        self.extensions_modal
            .as_mut()
            .is_some_and(|m| m.tick_result_notice())
    }

    /// When the opener cannot run (headless Linux VM, missing `xdg-open`, etc.), push a system message with the full URL so the user can copy it.
    /// Also best-effort copy to the clipboard, since OSC 52 works over SSH even without a local display.
    /// Unsafe schemes are rejected silently (same as [`open_url_if_safe`]).
    pub(crate) fn open_url_or_show(&mut self, url: &str) {
        use crate::app::link_opener::{OpenUrlResult, browser_unavailable_message, try_open_url};
        use crate::scrollback::block::RenderBlock;
        use crate::terminal::hyperlinks::SchemeFilter;

        match try_open_url(url, SchemeFilter::Standard) {
            OpenUrlResult::Opened | OpenUrlResult::RejectedScheme => {}
            OpenUrlResult::BrowserUnavailable => {
                self.scrollback
                    .push_block(RenderBlock::system(browser_unavailable_message(url)));
                // Best-effort clipboard so SSH/VM users can paste into a browser on another machine without selecting TUI text
                let _ = crate::clipboard::SystemClipboard::try_set(url);
                self.show_toast(crate::app::link_opener::link_open_notice(
                    crate::app::link_opener::current_open_block(),
                ));
            }
        }
    }

    /// [`Self::open_url_or_show`] minus the automatic clipboard copy, for server-controlled URLs (MCP elicitation).
    /// Silently seeding the clipboard invites pasting attacker-chosen text into a shell on the headless fallback path.
    /// The full URL stays visible in scrollback (and on the card) for a deliberate manual copy instead.
    pub(crate) fn open_untrusted_url_or_show(&mut self, url: &str) {
        use crate::app::link_opener::{OpenUrlResult, browser_unavailable_message, try_open_url};
        use crate::scrollback::block::RenderBlock;
        use crate::terminal::hyperlinks::SchemeFilter;

        match try_open_url(url, SchemeFilter::Standard) {
            OpenUrlResult::Opened | OpenUrlResult::RejectedScheme => {}
            OpenUrlResult::BrowserUnavailable => {
                self.scrollback
                    .push_block(RenderBlock::system(browser_unavailable_message(url)));
                self.show_toast(crate::app::link_opener::link_open_notice(
                    crate::app::link_opener::current_open_block(),
                ));
            }
        }
    }

    /// Re-bind orphan `[Image #N]` text to the images the composer still holds, then name the
    /// placeholders no record backs. Logged against this session; the caller queues the message on
    /// `AppView::pending_image_notices`.
    pub(crate) fn unbound_image_placeholder_notice(&mut self) -> Option<String> {
        self.prompt.rebind_image_placeholders();
        let unbound = self.prompt.unbound_image_placeholders();
        if unbound.is_empty() {
            return None;
        }
        let numbers = image_number_list(&unbound);
        let message = if unbound.len() == 1 {
            format!("Image {numbers} not attached — placeholder sent as text")
        } else {
            format!("Images {numbers} not attached — placeholders sent as text")
        };
        crate::unified_log::warn(
            "prompt.image_placeholder_unbound",
            self.session.session_id.as_ref().map(|s| s.0.as_ref()),
            Some(serde_json::json!({
                "display_numbers": unbound,
                "attached": self.prompt.images.len(),
            })),
        );
        Some(message)
    }

    /// Attached images left off the wire, logged against this session.
    /// Over-limit images name the 50 MB cap; other failures keep the unreadable sentence.
    pub(crate) fn notice_skipped_sends(
        &self,
        build: &crate::prompt_images::ContentBlocksBuild,
    ) -> Option<String> {
        if build.skipped.is_empty() {
            return None;
        }
        crate::unified_log::warn(
            "prompt.image_send_skipped",
            self.session.session_id.as_ref().map(|s| s.0.as_ref()),
            Some(serde_json::json!({ "display_numbers": build.skipped_display_numbers })),
        );
        build.skip_notice()
    }

    /// Attached images whose bytes could not be loaded for the wire, logged against this session.
    pub(crate) fn skipped_image_send_notice(&self, display_numbers: &[usize]) -> Option<String> {
        if display_numbers.is_empty() {
            return None;
        }
        let numbers = image_number_list(display_numbers);
        let noun = if display_numbers.len() == 1 {
            "Image"
        } else {
            "Images"
        };
        crate::unified_log::warn(
            "prompt.image_send_skipped",
            self.session.session_id.as_ref().map(|s| s.0.as_ref()),
            Some(serde_json::json!({ "display_numbers": display_numbers })),
        );
        Some(format!("{noun} {numbers} couldn't be read — not sent"))
    }

    /// Composer images a submission cannot carry, logged against this session; the caller releases
    /// the records.
    pub(crate) fn images_dropped_by_command_notice(
        &self,
        count: usize,
        dropped_by: ImagesDroppedBy,
    ) -> String {
        let (message, ctx) = match dropped_by {
            ImagesDroppedBy::CompactCommand => (
                "Images not sent with /compact — paste them again".to_owned(),
                serde_json::json!({ "count": count, "reason": "compact_command" }),
            ),
            ImagesDroppedBy::SkillPrompt => (
                "Images not sent with a skill prompt — paste them again".to_owned(),
                serde_json::json!({ "count": count, "reason": "skill_prompt" }),
            ),
            ImagesDroppedBy::SlashAction(command) => (
                format!("Images not sent with /{command} — paste them again"),
                serde_json::json!({
                    "count": count,
                    "reason": "slash_action",
                    "command": command,
                }),
            ),
        };
        crate::unified_log::info(
            "prompt.images_dropped_by_command",
            self.session.session_id.as_ref().map(|s| s.0.as_ref()),
            Some(ctx),
        );
        message
    }
}

/// Which submission left the composer images behind.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ImagesDroppedBy {
    /// `/compact` queued as a command row.
    CompactCommand,
    /// Skill injection: the wire carries the skill blocks only.
    SkillPrompt,
    /// A slash command whose result cannot carry images; holds the command token.
    SlashAction(String),
}

/// `#1, #3` for a toast.
fn image_number_list(display_numbers: &[usize]) -> String {
    display_numbers
        .iter()
        .map(|n| format!("#{n}"))
        .collect::<Vec<_>>()
        .join(", ")
}

/// Text before the mode name on the Shift+Tab banner.
pub(crate) const MODE_SWITCH_LABEL: &str = "Switched to mode: ";

/// Color for an Agent, Plan, or Ask name. Other banner names stay in the secondary text color.
/// Plan and Ask use the accents those modes already use. Agent is the default mode, so it uses the primary text color.
pub(crate) fn mode_switch_name_color(name: &str, theme: &Theme) -> Option<ratatui::style::Color> {
    match name {
        "Agent" => Some(theme.text_primary),
        "Plan" => Some(theme.accent_plan),
        "Ask" => Some(theme.accent_success),
        _ => None,
    }
}

/// Paint the mode-switch banner. The mode name is drawn in [`mode_switch_name_color`] when it is Agent, Plan, or Ask.
pub(crate) fn paint_mode_switch_banner(
    buf: &mut Buffer,
    area: Rect,
    msg: &str,
    remaining: u8,
    theme: &Theme,
) {
    if area.height == 0 || area.width <= 4 {
        return;
    }
    let bg = theme.bg_base;
    for col in 0..area.width {
        if let Some(cell) = buf.cell_mut((area.x + col, area.y)) {
            cell.set_char(' ');
            cell.fg = bg;
            cell.bg = bg;
        }
    }
    let opacity = if remaining > MODE_BANNER_FADE_TICKS {
        1.0
    } else {
        remaining as f32 / MODE_BANNER_FADE_TICKS as f32
    };
    let base_fg = theme.text_secondary;
    let fg = crate::render::color::blend_color(bg, base_fg, opacity).unwrap_or(base_fg);
    let name = msg.strip_prefix(MODE_SWITCH_LABEL);
    let name_fg = name
        .and_then(|name| mode_switch_name_color(name, theme))
        .map(|color| crate::render::color::blend_color(bg, color, opacity).unwrap_or(color));
    let text = format!("  {msg}");
    let maxw = area.width.saturating_sub(2) as usize;
    // Display columns, so a long mode name ends in `…` inside the row.
    let display = crate::render::line_utils::truncate_str(&text, maxw);
    let name_start = 2 + MODE_SWITCH_LABEL.chars().count();
    let name_end = name_start + name.map(|mode_name| mode_name.chars().count()).unwrap_or(0);
    for (i, ch) in display.chars().enumerate() {
        if let Some(cell) = buf.cell_mut((area.x + i as u16, area.y)) {
            cell.set_char(ch);
            let in_name = name_fg.is_some() && i >= name_start && i < name_end && ch != '…';
            cell.fg = if in_name { name_fg.unwrap_or(fg) } else { fg };
            cell.bg = bg;
        }
    }
}

#[cfg(test)]
mod mode_switch_banner_tests {
    use super::*;
    use ratatui::buffer::Buffer;
    use ratatui::layout::Rect;

    fn row_text(buf: &Buffer, width: u16) -> String {
        (0..width)
            .filter_map(|x| buf.cell((x, 0)).map(|cell| cell.symbol().to_string()))
            .collect()
    }

    fn fg_at(buf: &Buffer, x: u16) -> ratatui::style::Color {
        buf.cell((x, 0)).expect("cell").fg
    }

    #[test]
    fn mode_switch_banner_paints_agent_plan_and_ask_in_their_own_colors() {
        let _guard = crate::theme::cache::pin_theme();
        crate::theme::cache::set(crate::theme::ThemeKind::GrokNight);
        let theme = Theme::current();
        let area = Rect::new(0, 0, 80, 1);
        let cases = [
            ("Agent", theme.text_primary),
            ("Plan", theme.accent_plan),
            ("Ask", theme.accent_success),
        ];
        let mut seen = Vec::new();
        for (name, expected) in cases {
            let mut buf = Buffer::empty(area);
            let msg = format!("{MODE_SWITCH_LABEL}{name}");
            paint_mode_switch_banner(&mut buf, area, &msg, MODE_BANNER_TOTAL_TICKS, &theme);
            let text = row_text(&buf, area.width);
            let byte = text
                .find(name)
                .unwrap_or_else(|| panic!("banner missing {name}: {text:?}"));
            let x = text
                .get(..byte)
                .map(|prefix| prefix.chars().count())
                .unwrap_or(0) as u16;
            assert_eq!(
                fg_at(&buf, 2),
                theme.text_secondary,
                "prefix stays secondary"
            );
            for offset in 0..name.chars().count() {
                assert_eq!(
                    fg_at(&buf, x + offset as u16),
                    expected,
                    "{name} char {offset}"
                );
            }
            let before = x.saturating_sub(1);
            assert_eq!(fg_at(&buf, before), theme.text_secondary);
            seen.push(expected);
        }
        assert_ne!(seen.first(), seen.get(1));
        assert_ne!(seen.get(1), seen.get(2));
        assert_ne!(seen.first(), seen.get(2));

        let mut buf = Buffer::empty(area);
        paint_mode_switch_banner(
            &mut buf,
            area,
            "Switched to mode: Auto-review",
            MODE_BANNER_TOTAL_TICKS,
            &theme,
        );
        let text = row_text(&buf, area.width);
        let byte = text.find("Auto-review").expect("auto-review name");
        let x = text
            .get(..byte)
            .map(|prefix| prefix.chars().count())
            .unwrap_or(0) as u16;
        assert_eq!(fg_at(&buf, x), theme.text_secondary);
    }

    /// A mode name wider than the banner ends in an ellipsis inside the row (`v88-x02`).
    #[test]
    fn mode_switch_banner_truncates_a_long_mode_name() {
        let theme = Theme::default();
        let area = Rect::new(0, 0, 28, 1);
        let mut buf = Buffer::empty(area);
        let mode = "custom-mode-name-that-overflows";
        let msg = format!("{MODE_SWITCH_LABEL}{mode}");
        paint_mode_switch_banner(&mut buf, area, &msg, MODE_BANNER_TOTAL_TICKS, &theme);
        let text = row_text(&buf, area.width);
        assert!(
            text.contains('\u{2026}'),
            "a long mode name ends in an ellipsis: {text:?}"
        );
        assert!(
            !text.contains("overflows"),
            "the mode tail stays off the banner: {text:?}"
        );
        assert!(
            text.contains("Switched to mode:"),
            "the label stays when the name is what overflows: {text:?}"
        );
    }
}

#[cfg(test)]
mod mouse_off_banner_tests {
    use super::test_fixtures::make_running_agent;
    use super::*;

    #[test]
    fn mouse_off_banner_key_swaps_with_focused_pane() {
        let mut view = make_running_agent();
        view.set_sticky_toast(Some(crate::app::MOUSE_OFF_HINT_SCROLLBACK));

        // Scrollback focus: Ctrl+R works there, so advertise it.
        view.active_pane = AgentPane::Scrollback;
        assert_eq!(
            view.active_toast_message(),
            Some(crate::app::MOUSE_OFF_HINT_SCROLLBACK)
        );

        // Prompt focus: the toggle chord is scrollback-only, so advertise the command.
        view.active_pane = AgentPane::Prompt;
        assert_eq!(
            view.active_toast_message(),
            Some(crate::app::MOUSE_OFF_HINT_PROMPT)
        );

        // A transient toast still wins over the sticky banner, regardless of pane.
        view.show_toast("Copied!");
        assert_eq!(view.active_toast_message(), Some("Copied!"));
    }

    #[test]
    fn non_mouse_sticky_banner_is_not_swapped() {
        let mut view = make_running_agent();
        view.set_sticky_toast(Some("Reconnecting"));
        view.active_pane = AgentPane::Prompt;
        assert_eq!(view.active_toast_message(), Some("Reconnecting"));
    }

    #[test]
    fn show_toast_scrubs_control_chars() {
        let mut view = make_running_agent();
        view.show_toast("a\nb\rc\thttps://x.ai");
        let msg = view.toast.as_ref().map(|(m, _)| m.as_str()).unwrap_or("");
        assert!(
            !msg.chars().any(char::is_control),
            "show_toast must scrub controls: {msg:?}"
        );
        assert!(msg.contains("https://x.ai"), "{msg:?}");
    }

    #[test]
    fn show_toast_ticks_scrubs_control_chars() {
        let mut view = make_running_agent();
        view.show_toast_ticks("x\ny\tz", 10);
        let msg = view.toast.as_ref().map(|(m, _)| m.as_str()).unwrap_or("");
        assert!(
            !msg.chars().any(char::is_control),
            "show_toast_ticks must scrub controls: {msg:?}"
        );
    }

    #[test]
    fn set_sticky_toast_scrubs_control_chars() {
        let mut view = make_running_agent();
        view.set_sticky_toast(Some("sticky\nline"));
        let msg = view.sticky_toast.as_deref().unwrap_or("");
        assert!(
            !msg.chars().any(char::is_control),
            "sticky toast must scrub controls: {msg:?}"
        );
    }
}
