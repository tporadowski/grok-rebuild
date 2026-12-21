//! Rewind picker: anchor syncing, dim ranges, and key/mouse handling.
use super::AgentView;
use crate::app::actions::Action;
use crate::app::app_view::InputOutcome;
use crossterm::event::{KeyEvent, MouseButton, MouseEvent, MouseEventKind};
impl AgentView {
    pub(super) fn sync_rewind_anchor_to_picker(&mut self) {
        let prompt_index = {
            let Some(ref rw) = self.rewind_state else {
                return;
            };
            let crate::views::rewind::RewindPhase::Picker {
                ref points,
                selected,
            } = rw.phase
            else {
                return;
            };
            let Some(point) = points.get(selected) else {
                return;
            };
            point.prompt_index
        };
        let entry_idx = crate::app::dispatch::find_user_prompt_entry_for_shell_index(
            &self.scrollback,
            prompt_index,
        );
        if let Some(ref mut rw) = self.rewind_state {
            rw.anchor_entry_idx = entry_idx.unwrap_or(0);
        }
        if let Some(idx) = entry_idx {
            self.scrollback.scroll_to_entry_center(idx);
        }
    }

    /// The prompt a rewind that stayed open across a reconnect is holding.
    fn held_rewind_prompt_index(state: &crate::views::rewind::RewindState) -> Option<usize> {
        use crate::views::rewind::RewindPhase;
        match &state.phase {
            RewindPhase::Picker { points, selected } => {
                points.get(*selected).map(|point| point.prompt_index)
            }
            RewindPhase::Confirm {
                target_prompt_index,
                ..
            }
            | RewindPhase::Executing {
                target_prompt_index,
            } => Some(*target_prompt_index),
            RewindPhase::Loading | RewindPhase::CancelOffer { .. } | RewindPhase::Error { .. } => {
                state.selected_prompt_index
            }
        }
    }

    /// After a reload swaps the transcript, point the open rewind at that prompt's new row.
    /// Follow would otherwise highlight the last reply and leave this row off the page.
    pub(super) fn rebind_held_rewind_after_reload(&mut self) {
        let Some(prompt_index) = self
            .rewind_state
            .as_ref()
            .and_then(Self::held_rewind_prompt_index)
        else {
            return;
        };
        let Some(entry_idx) = crate::app::dispatch::find_user_prompt_entry_for_shell_index(
            &self.scrollback,
            prompt_index,
        ) else {
            return;
        };
        if let Some(rw) = self.rewind_state.as_mut() {
            rw.anchor_entry_idx = entry_idx;
        }
        self.scrollback.reveal_entry_on_next_layout(entry_idx);
    }
    pub(super) fn rewind_dim_from_entry(&self) -> Option<usize> {
        let rw = self.rewind_state.as_ref()?;
        match &rw.phase {
            crate::views::rewind::RewindPhase::Picker { .. }
            | crate::views::rewind::RewindPhase::Confirm { .. }
            | crate::views::rewind::RewindPhase::Executing { .. } => Some(rw.anchor_entry_idx),
            crate::views::rewind::RewindPhase::Loading
            | crate::views::rewind::RewindPhase::CancelOffer { .. }
            | crate::views::rewind::RewindPhase::Error { .. } => None,
        }
    }
    /// Refresh the scrollback's "awaiting user input" marks.
    /// Recomputed every frame because the queue/question state is fully owned by `AgentView` and changes asynchronously.
    /// On Cancelled requests we never observe a matching "pop" event.
    pub(crate) fn sync_pending_user_input_marks(&mut self) {
        let already_pending = self.scrollback.pending_user_input_ids();
        self.scrollback.clear_all_pending_user_input();
        for perm in &self.permission_queue {
            let tc_id = perm.request.request.tool_call.tool_call_id.0.as_ref();
            if let Some(entry_id) = self.session.tracker.pending_tool_entry_id(tc_id) {
                self.scrollback.set_pending_user_input(entry_id, true);
                if !already_pending.contains(&entry_id) {
                    self.scrollback.open_permission_edit(entry_id);
                }
            }
        }
        if let Some(qv) = self.question_view.as_ref()
            && let Some(entry_id) = self.session.tracker.pending_tool_entry_id(&qv.tool_call_id)
        {
            self.scrollback.set_pending_user_input(entry_id, true);
        }
        let still_pending = self.scrollback.pending_user_input_ids();
        for id in already_pending.difference(&still_pending) {
            self.scrollback.close_permission_edit(*id);
        }
    }
    pub(super) fn handle_rewind_key(&mut self, key: &KeyEvent) -> InputOutcome {
        let Some(ref state) = self.rewind_state else {
            return InputOutcome::Unchanged;
        };
        let input = crate::views::rewind::handle_rewind_key(state, key);
        match input {
            crate::views::rewind::RewindInput::MoveUp => {
                if let Some(ref mut rw) = self.rewind_state {
                    crate::views::rewind::move_cursor(&mut rw.phase, -1);
                    self.sync_rewind_anchor_to_picker();
                }
                InputOutcome::Changed
            }
            crate::views::rewind::RewindInput::MoveDown => {
                if let Some(ref mut rw) = self.rewind_state {
                    crate::views::rewind::move_cursor(&mut rw.phase, 1);
                    self.sync_rewind_anchor_to_picker();
                }
                InputOutcome::Changed
            }
            crate::views::rewind::RewindInput::ConfirmCursor => {
                let Some(ref state) = self.rewind_state else {
                    return InputOutcome::Unchanged;
                };
                let resolved = crate::views::rewind::confirm_cursor(&state.phase);
                Self::rewind_input_to_outcome(resolved)
            }
            other => Self::rewind_input_to_outcome(other),
        }
    }
    /// Map a terminal `RewindInput` (one that doesn't itself move the cursor) to the corresponding `InputOutcome`.
    /// Shared by the key and mouse paths so the two can't drift.
    fn rewind_input_to_outcome(input: crate::views::rewind::RewindInput) -> InputOutcome {
        use crate::views::rewind::RewindInput;
        match input {
            RewindInput::Dismissed => InputOutcome::Action(Action::RewindDismiss),
            RewindInput::CancelTurnThenProceed => InputOutcome::Action(Action::RewindCancelOffer),
            RewindInput::DismissError => InputOutcome::Action(Action::RewindDismissError),
            RewindInput::Confirm(target) => InputOutcome::Action(Action::RewindConfirm(target)),
            RewindInput::ConfirmNeverAsk(target) => {
                InputOutcome::Action(Action::RewindConfirmNeverAsk(target))
            }
            RewindInput::PickerSelect(prompt_index) => {
                InputOutcome::Action(Action::RewindPickerSelect(prompt_index))
            }
            RewindInput::MoveUp
            | RewindInput::MoveDown
            | RewindInput::ConfirmCursor
            | RewindInput::Consumed => InputOutcome::Changed,
        }
    }
    /// Mouse on the rewind overlay: hover moves the cursor; left-click moves then activates (Enter).
    /// Picker hover/click refresh dim via `sync_rewind_anchor_to_picker`, same as keyboard j/k.
    pub(super) fn handle_rewind_mouse(&mut self, mouse: &MouseEvent) -> InputOutcome {
        use crate::views::rewind::{rewind_activate, rewind_row_at, set_rewind_cursor};
        let area = self.pane_areas.prompt;
        let Some(idx) = self
            .rewind_state
            .as_ref()
            .and_then(|rw| rewind_row_at(&rw.phase, area, mouse.column, mouse.row))
        else {
            return InputOutcome::Unchanged;
        };
        match mouse.kind {
            MouseEventKind::Moved => {
                let is_picker = matches!(
                    self.rewind_state.as_ref().map(|s| &s.phase),
                    Some(crate::views::rewind::RewindPhase::Picker { .. })
                );
                let changed = self
                    .rewind_state
                    .as_mut()
                    .is_some_and(|rw| set_rewind_cursor(&mut rw.phase, idx));
                if !changed {
                    return InputOutcome::Unchanged;
                }
                if is_picker {
                    self.sync_rewind_anchor_to_picker();
                }
                InputOutcome::Changed
            }
            MouseEventKind::Down(MouseButton::Left) => {
                let (is_picker, activated) = {
                    let Some(rw) = self.rewind_state.as_mut() else {
                        return InputOutcome::Unchanged;
                    };
                    set_rewind_cursor(&mut rw.phase, idx);
                    let is_picker =
                        matches!(rw.phase, crate::views::rewind::RewindPhase::Picker { .. });
                    let activated = rewind_activate(&rw.phase);
                    (is_picker, activated)
                };
                if is_picker {
                    self.sync_rewind_anchor_to_picker();
                }
                Self::rewind_input_to_outcome(activated)
            }
            _ => InputOutcome::Unchanged,
        }
    }
}
#[cfg(test)]
mod sync_rewind_anchor_to_picker_tests {
    use super::*;
    use crate::acp::model_state::ModelState;
    use crate::app::agent::{AgentId, AgentSession, AgentState};
    use crate::scrollback::block::RenderBlock;
    use crate::scrollback::blocks::UserPromptBlock;
    use crate::scrollback::state::ScrollbackState;
    fn make_agent() -> AgentView {
        let (tx, _rx) = tokio::sync::mpsc::unbounded_channel();
        AgentView::new(
            AgentSession {
                id: AgentId(0),
                acp_tx: tx,
                session_id: None,
                models: ModelState::default(),
                state: AgentState::Idle,
                tracker: crate::acp::tracker::AcpUpdateTracker::new(),
                cwd: std::path::PathBuf::from("/tmp"),
                is_worktree: false,
                forked_from: None,
                pending_prompts: std::collections::VecDeque::new(),
                next_queue_id: 0,
                yolo_mode: false,
                auto_mode: false,
                prompt_history: Vec::new(),
                prompt_history_loading: false,
                loading_replay: false,
                restore_degree: None,
                rate_limited: false,
                model_incompatible: false,
                credit_limit_blocked: false,
                free_usage_blocked: false,
                available_commands: Vec::new(),
                available_commands_generation: 0,
                available_tools: None,
                model_switch_pending: false,
                hook_block_hold: false,
                blocked_prompt: None,
                user_model_preference: None,
                deferred_model_switch: None,
                bg_tasks: std::collections::BTreeMap::new(),
                bg_tool_call_to_task: std::collections::HashMap::new(),
                scheduled_tasks: std::collections::HashMap::new(),
                in_flight_prompt: None,
                compact_held_prompt: None,
                current_prompt_id: None,
                created_via_new: false,
            },
            ScrollbackState::new(),
        )
    }
    fn user_block(text: &str, pi: Option<usize>) -> RenderBlock {
        let mut b = UserPromptBlock::new(text);
        b.prompt_index = pi;
        RenderBlock::UserPrompt(b)
    }
    fn run_with_indices(prompt_indices: [Option<usize>; 3]) -> (AgentView, usize, usize, usize) {
        let mut agent = make_agent();
        let alpha = agent
            .scrollback
            .push_block(user_block("alpha", prompt_indices[0]));
        agent.scrollback.push_block(RenderBlock::agent_message("a"));
        let bravo = agent
            .scrollback
            .push_block(user_block("bravo", prompt_indices[1]));
        agent.scrollback.push_block(RenderBlock::agent_message("b"));
        let charlie = agent
            .scrollback
            .push_block(user_block("charlie", prompt_indices[2]));
        agent.scrollback.push_block(RenderBlock::agent_message("c"));
        let alpha_idx = agent.scrollback.index_of_id(alpha).unwrap();
        let bravo_idx = agent.scrollback.index_of_id(bravo).unwrap();
        let charlie_idx = agent.scrollback.index_of_id(charlie).unwrap();
        (agent, alpha_idx, bravo_idx, charlie_idx)
    }
    fn set_selected(agent: &mut AgentView, sel: usize) {
        use crate::views::rewind::RewindPhase;
        if let Some(rw) = agent.rewind_state.as_mut()
            && let RewindPhase::Picker { selected, .. } = &mut rw.phase
        {
            *selected = sel;
        }
    }
    fn install_picker(agent: &mut AgentView) {
        use crate::views::rewind::{RewindPhase, RewindPointInfo, RewindState};
        let pt = |pi: usize, preview: &str| RewindPointInfo {
            prompt_index: pi,
            created_at: String::new(),
            num_file_snapshots: 0,
            has_file_changes: false,
            prompt_preview: Some(preview.into()),
        };
        let points = vec![pt(2, "charlie"), pt(1, "bravo"), pt(0, "alpha")];
        agent.rewind_state = Some(RewindState {
            phase: RewindPhase::Picker {
                points,
                selected: 0,
            },
            anchor_entry_idx: 0,
            stashed_draft: None,
            selected_prompt_index: None,
        });
    }
    #[test]
    fn anchor_tracks_each_picker_row_when_prompt_index_is_set() {
        let (mut agent, alpha_idx, bravo_idx, charlie_idx) =
            run_with_indices([Some(0), Some(1), Some(2)]);
        install_picker(&mut agent);
        agent.sync_rewind_anchor_to_picker();
        assert_eq!(
            agent.rewind_state.as_ref().unwrap().anchor_entry_idx,
            charlie_idx,
            "selected=0 → charlie"
        );
        set_selected(&mut agent, 1);
        agent.sync_rewind_anchor_to_picker();
        assert_eq!(
            agent.rewind_state.as_ref().unwrap().anchor_entry_idx,
            bravo_idx,
            "selected=1 → bravo"
        );
        set_selected(&mut agent, 2);
        agent.sync_rewind_anchor_to_picker();
        assert_eq!(
            agent.rewind_state.as_ref().unwrap().anchor_entry_idx,
            alpha_idx,
            "selected=2 → alpha"
        );
    }
    #[test]
    fn anchor_tracks_each_picker_row_when_prompt_index_is_missing() {
        let (mut agent, alpha_idx, bravo_idx, charlie_idx) = run_with_indices([None, None, None]);
        install_picker(&mut agent);
        agent.sync_rewind_anchor_to_picker();
        assert_eq!(
            agent.rewind_state.as_ref().unwrap().anchor_entry_idx,
            charlie_idx,
            "fallback: selected=0 → charlie"
        );
        set_selected(&mut agent, 1);
        agent.sync_rewind_anchor_to_picker();
        assert_eq!(
            agent.rewind_state.as_ref().unwrap().anchor_entry_idx,
            bravo_idx,
            "fallback: selected=1 → bravo (regression: was alpha before fix)"
        );
        set_selected(&mut agent, 2);
        agent.sync_rewind_anchor_to_picker();
        assert_eq!(
            agent.rewind_state.as_ref().unwrap().anchor_entry_idx,
            alpha_idx,
            "fallback: selected=2 → alpha"
        );
    }

    fn entry_on_page(sb: &ScrollbackState, idx: usize) -> bool {
        let (scroll, vh, _) = sb.scroll_info();
        let Some(vy) = sb.get_cached_virtual_y() else {
            return false;
        };
        let Some(&entry_y) = vy.get(idx) else {
            return false;
        };
        let height = sb.get_cached_entry_height(idx).unwrap_or(0) as usize;
        if height == 0 {
            return false;
        }
        let bottom = scroll.saturating_add(vh as usize);
        entry_y < bottom && entry_y.saturating_add(height) > scroll
    }

    /// Replay a long transcript with prompt 0 in the middle, then lay it out on a short page.
    /// Follow starts on, so a reload that forgets the held rewind highlights the last reply at the bottom.
    fn replay_prompt_in_the_middle(agent: &mut AgentView) -> usize {
        assert!(
            agent.scrollback.is_follow_mode(),
            "precondition: follow is on before the reconnect"
        );
        agent.begin_session_reload(1);
        agent.mark_reload_replay_seen();
        for i in 0..20 {
            agent
                .scrollback
                .push_block(RenderBlock::agent_message(format!("above {i}")));
        }
        let prompt_id = agent
            .scrollback
            .push_block(user_block("held prompt", Some(0)));
        agent
            .scrollback
            .push_block(RenderBlock::agent_message("the reply"));
        for i in 0..20 {
            agent
                .scrollback
                .push_block(RenderBlock::agent_message(format!("below {i}")));
        }
        assert!(agent.finish_session_reload(1, true));
        agent.scrollback.prepare_layout(80, 8);
        agent
            .scrollback
            .index_of_id(prompt_id)
            .expect("replayed prompt")
    }

    fn install_held_picker(agent: &mut AgentView) {
        use crate::views::rewind::{RewindPhase, RewindPointInfo, RewindState};
        let point = |pi: usize, preview: &str| RewindPointInfo {
            prompt_index: pi,
            created_at: String::new(),
            num_file_snapshots: 0,
            has_file_changes: false,
            prompt_preview: Some(preview.into()),
        };
        agent.rewind_state = Some(RewindState {
            phase: RewindPhase::Picker {
                points: vec![point(0, "held prompt"), point(1, "later")],
                selected: 0,
            },
            anchor_entry_idx: 3,
            stashed_draft: None,
            selected_prompt_index: Some(0),
        });
    }

    #[test]
    fn held_picker_after_reconnect_keeps_its_prompt_on_the_page() {
        let mut agent = make_agent();
        install_held_picker(&mut agent);
        let prompt_idx = replay_prompt_in_the_middle(&mut agent);
        assert_eq!(agent.scrollback.selected(), Some(prompt_idx));
        assert!(
            entry_on_page(&agent.scrollback, prompt_idx),
            "scroll {} hides the held prompt",
            agent.scrollback.scroll_offset()
        );
        assert_eq!(
            agent.rewind_state.as_ref().unwrap().anchor_entry_idx,
            prompt_idx
        );
        assert!(!agent.scrollback.is_follow_mode());
        match &agent.rewind_state.as_ref().unwrap().phase {
            crate::views::rewind::RewindPhase::Picker { selected, .. } => {
                assert_eq!(*selected, 0);
            }
            other => panic!("picker stayed open, got {other:?}"),
        }
    }

    #[test]
    fn held_confirm_after_reconnect_keeps_its_prompt_on_the_page() {
        use crate::views::rewind::{RewindPhase, RewindState};
        let mut agent = make_agent();
        agent.rewind_state = Some(RewindState {
            phase: RewindPhase::Confirm {
                target_prompt_index: 0,
                active_idx: 1,
                prompt_preview: Some("held prompt".into()),
            },
            anchor_entry_idx: 3,
            stashed_draft: None,
            selected_prompt_index: Some(0),
        });
        let prompt_idx = replay_prompt_in_the_middle(&mut agent);
        assert_eq!(agent.scrollback.selected(), Some(prompt_idx));
        assert!(entry_on_page(&agent.scrollback, prompt_idx));
        assert_eq!(
            agent.rewind_state.as_ref().unwrap().anchor_entry_idx,
            prompt_idx
        );
        assert!(!agent.scrollback.is_follow_mode());
        match &agent.rewind_state.as_ref().unwrap().phase {
            RewindPhase::Confirm { active_idx, .. } => assert_eq!(*active_idx, 1),
            other => panic!("confirm stayed open, got {other:?}"),
        }
    }

    #[test]
    fn reconnect_without_a_rewind_still_follows_the_last_reply() {
        let mut agent = make_agent();
        let prompt_idx = replay_prompt_in_the_middle(&mut agent);
        assert!(agent.scrollback.is_follow_mode());
        let selected = agent.scrollback.selected().expect("follow selects a row");
        let last_reply = (0..agent.scrollback.len()).rev().find(|&i| {
            matches!(
                agent.scrollback.entry(i).map(|entry| &entry.block),
                Some(RenderBlock::AgentMessage(_))
            )
        });
        assert_eq!(Some(selected), last_reply);
        assert_ne!(selected, prompt_idx);
        assert!(
            !entry_on_page(&agent.scrollback, prompt_idx),
            "follow stays at the bottom, so the middle prompt is off the page"
        );
    }

    #[test]
    fn selected_row_stays_selected_when_reconnect_finishes() {
        let mut agent = make_agent();
        for i in 0..12 {
            agent
                .scrollback
                .push_block(RenderBlock::agent_message(format!("above {i}")));
        }
        let chosen = agent
            .scrollback
            .push_block(RenderBlock::agent_message("chosen reply"));
        for i in 0..12 {
            agent
                .scrollback
                .push_block(RenderBlock::agent_message(format!("below {i}")));
        }
        let chosen_idx = agent.scrollback.index_of_id(chosen).expect("chosen reply");
        assert!(
            agent.scrollback.is_follow_mode(),
            "precondition: follow is on before the reconnect"
        );
        agent.scrollback.set_selected(Some(chosen_idx));
        agent.begin_session_reload(1);
        agent.mark_reload_replay_seen();
        for i in 0..12 {
            agent
                .scrollback
                .push_block(RenderBlock::agent_message(format!("above {i}")));
        }
        agent
            .scrollback
            .push_block(RenderBlock::agent_message("chosen reply"));
        for i in 0..12 {
            agent
                .scrollback
                .push_block(RenderBlock::agent_message(format!("below {i}")));
        }
        agent
            .scrollback
            .push_block(RenderBlock::agent_message("newest tail"));
        assert!(agent.finish_session_reload(1, true));
        agent.scrollback.prepare_layout(80, 8);
        let selected = agent
            .scrollback
            .selected()
            .expect("the row selected before reconnect");
        let text = match agent.scrollback.entry(selected).map(|entry| &entry.block) {
            Some(RenderBlock::AgentMessage(message)) => message.text(),
            other => panic!("selected row is an agent reply, got {other:?}"),
        };
        assert_eq!(text, "chosen reply");
        assert!(!agent.scrollback.is_follow_mode());
        assert!(
            entry_on_page(&agent.scrollback, selected),
            "the selected row stays on the page"
        );
    }
}

#[cfg(test)]
mod confirm_short_terminal_tests {
    use super::super::{AppRenderParams, BannerSlotParams, test_fixtures};
    use super::AgentView;
    use crate::actions::ActionRegistry;
    use crate::scrollback::render::ScratchBuffer;
    use crate::views::rewind::{RewindPhase, RewindState};
    use crossterm::event::{KeyModifiers, MouseEvent, MouseEventKind};
    use ratatui::buffer::Buffer;
    use ratatui::layout::Rect;

    fn open_confirm(agent: &mut AgentView) {
        agent.rewind_state = Some(RewindState {
            phase: RewindPhase::Confirm {
                target_prompt_index: 1,
                active_idx: 0,
                prompt_preview: Some("ship the port".into()),
            },
            anchor_entry_idx: 0,
            stashed_draft: None,
            selected_prompt_index: Some(1),
        });
    }

    fn draw(agent: &mut AgentView, area: Rect) -> String {
        let mut buf = Buffer::empty(area);
        let mut scratch = ScratchBuffer::new();
        agent.draw(
            area,
            &mut buf,
            &ActionRegistry::defaults(),
            &mut scratch,
            None,
            false,
            BannerSlotParams::none(),
            false,
            &mut Vec::new(),
            AppRenderParams::default(),
        );
        let mut rows = Vec::new();
        for y in 0..area.height {
            let mut row = String::new();
            for x in 0..area.width {
                if let Some(cell) = buf.cell((x, y)) {
                    row.push_str(cell.symbol());
                }
            }
            rows.push(row);
        }
        rows.join("\n")
    }

    #[test]
    fn rewind_confirm_draw_survives_a_short_terminal_and_a_shrink() {
        let mut agent = test_fixtures::make_agent();
        open_confirm(&mut agent);
        let tall = Rect::new(0, 0, 80, 24);
        let text = draw(&mut agent, tall);
        assert!(
            text.contains("ship the port"),
            "a normal terminal shows the confirm preview:\n{text}"
        );
        assert!(
            text.contains("don't ask again"),
            "a normal terminal shows every choice:\n{text}"
        );
        assert!(
            matches!(
                agent.rewind_state.as_ref().map(|state| &state.phase),
                Some(RewindPhase::Confirm { .. })
            ),
            "drawing does not dismiss the confirmation"
        );

        for height in [12u16, 8, 6, 4, 2, 1] {
            let short = Rect::new(0, 0, 80, height);
            let _painted = draw(&mut agent, short);
            let prompt = agent.pane_areas.prompt;
            assert!(
                prompt.bottom() <= height,
                "height {height}: prompt {prompt:?} leaves the screen"
            );
        }

        let _ = draw(&mut agent, tall);
        let _ = draw(&mut agent, Rect::new(0, 0, 40, 8));
        for row in 0..8 {
            let mouse = MouseEvent {
                kind: MouseEventKind::Moved,
                column: 5,
                row,
                modifiers: KeyModifiers::empty(),
            };
            let _ = agent.handle_rewind_mouse(&mouse);
        }
        assert!(
            matches!(
                agent.rewind_state.as_ref().map(|state| &state.phase),
                Some(RewindPhase::Confirm { .. })
            ),
            "a shrink leaves the confirmation open"
        );
    }
}
