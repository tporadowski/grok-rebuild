use super::*;
use crate::views::list_pane::{ListItem, ListPaneState, WrapMode};
use crossterm::event::{KeyEvent, MouseButton, MouseEventKind};
use ratatui::text::Line;

fn area() -> Rect {
    Rect::new(0, 0, 80, 24)
}

fn esc() -> KeyEvent {
    KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)
}

fn pane(text: &str) -> BlockViewerPane {
    let mut pane = BlockViewerPane::for_plain_text("title", text);
    pane.prepare_for_test(area());
    pane
}

fn running_markdown_pane(text: &str) -> BlockViewerPane {
    let entry = ScrollbackEntry::running(RenderBlock::agent_message(text));
    let mut pane = BlockViewerPane::for_markdown(entry.id, &entry).expect("markdown");
    pane.prepare_for_test(area());
    pane
}

#[test]
fn copy_button_row_is_not_a_cursor_stop() {
    let lines = ContentLine::from_lines(&[
        Line::from("fn main() {}"),
        Line::from("[Copy] rust"),
        Line::from("next"),
    ]);
    assert!(ListItem::is_selectable(&lines[0]));
    assert!(!ListItem::is_selectable(&lines[1]));
    assert!(ListItem::is_selectable(&lines[2]));
    let mut state = ListPaneState::new(WrapMode::NoWrap, false);
    state.prepare_layout(&lines, 40, 10);
    state.select_first(&lines);
    assert_eq!(state.selected_id(), Some(0));
    state.select_next(&lines);
    assert_eq!(state.selected_id(), Some(2));
}

#[test]
fn format_blockquote_cases() {
    assert_eq!(format_blockquote(""), "");
    assert_eq!(format_blockquote("\n"), "");
    assert_eq!(format_blockquote("\n\n"), "");
    assert_eq!(format_blockquote("hello"), "> hello");
    assert_eq!(format_blockquote("hello\n"), "> hello");
    assert_eq!(format_blockquote("one\n\ntwo"), "> one\n>\n> two");
    assert_eq!(
        format_blockquote("one\ntwo\nthree\n"),
        "> one\n> two\n> three"
    );
}

#[test]
fn mouse_up_leaves_sticky_highlight() {
    let mut pane = pane("hello world");
    pane.handle_mouse(MouseEventKind::Down(MouseButton::Left), 0, 2);
    pane.handle_mouse(MouseEventKind::Drag(MouseButton::Left), 5, 2);
    pane.handle_mouse(MouseEventKind::Up(MouseButton::Left), 5, 2);
    let drag = pane.text_drag.expect("sticky highlight after mouse-up");
    assert!(!drag.active);
    assert!(drag.is_non_empty());
    assert!(pane.drag_copy_text.is_some());
}

#[test]
fn double_click_selects_word() {
    let mut pane = pane("hello world");
    pane.handle_mouse(MouseEventKind::Down(MouseButton::Left), 0, 2);
    pane.handle_mouse(MouseEventKind::Up(MouseButton::Left), 0, 2);
    pane.handle_mouse(MouseEventKind::Down(MouseButton::Left), 0, 2);
    pane.handle_mouse(MouseEventKind::Up(MouseButton::Left), 0, 2);
    let drag = pane.text_drag.expect("word range after double-click");
    assert!(!drag.active);
    let copied = pane.drag_copy_text.as_deref().unwrap_or("");
    assert_eq!(copied, "hello");
    assert_eq!(pane.selected_plain_text(), "hello");
}

#[test]
fn triple_click_selects_paragraph() {
    let mut pane = pane("alpha line\nbeta line\n\ngamma line");
    pane.handle_mouse(MouseEventKind::Down(MouseButton::Left), 0, 2);
    pane.handle_mouse(MouseEventKind::Up(MouseButton::Left), 0, 2);
    pane.handle_mouse(MouseEventKind::Down(MouseButton::Left), 0, 2);
    pane.handle_mouse(MouseEventKind::Up(MouseButton::Left), 0, 2);
    pane.handle_mouse(MouseEventKind::Down(MouseButton::Left), 0, 2);
    pane.handle_mouse(MouseEventKind::Up(MouseButton::Left), 0, 2);
    let copied = pane.drag_copy_text.as_deref().unwrap_or("");
    assert!(
        copied.contains("alpha line") && copied.contains("beta line"),
        "triple-click should cover the paragraph, got {copied:?}"
    );
    assert!(
        !copied.contains("gamma line"),
        "triple-click should stop at the blank line, got {copied:?}"
    );
}

#[test]
fn triple_click_blank_does_not_stick() {
    let mut pane = pane("hello\n\nworld");
    for _ in 0..3 {
        pane.handle_mouse(MouseEventKind::Down(MouseButton::Left), 0, 3);
        pane.handle_mouse(MouseEventKind::Up(MouseButton::Left), 0, 3);
    }
    assert!(
        pane.text_drag.is_none(),
        "triple-click on a blank line must not leave a sticky highlight"
    );
    assert!(pane.is_close_key(&esc()));
}

#[test]
fn preamble_len_change_clears_sticky_highlight() {
    let mut pane = pane("body line");
    pane.install_prepend_lines(&[Line::from("header")]);
    pane.text_drag = Some(TextDrag {
        anchor: TextEndpoint {
            item_idx: 1,
            col: 0,
        },
        head: TextEndpoint {
            item_idx: 1,
            col: 4,
        },
        active: false,
    });
    pane.install_prepend_lines(&[Line::from("header"), Line::from(""), Line::from("wrapped")]);
    assert!(
        pane.text_drag.is_none(),
        "sticky highlight must drop when preamble length changes"
    );
}

#[test]
fn selected_plain_text_preamble_drag_quotes_header() {
    let mut pane = pane("body line");
    pane.install_prepend_lines(&[Line::from("header")]);
    pane.prepare_for_test(area());
    pane.select_body_line_for_test(2);
    pane.text_drag = Some(TextDrag {
        anchor: TextEndpoint {
            item_idx: 0,
            col: 0,
        },
        head: TextEndpoint {
            item_idx: 0,
            col: 5,
        },
        active: false,
    });
    assert_eq!(pane.selected_plain_text(), "header");
}

#[test]
fn selected_plain_text_follow_mode_skips_offscreen_lines() {
    let mut pane = running_markdown_pane("tail");
    let start_id = pane.items.len() as u64;
    for i in 0..40 {
        pane.items.push(ContentLine {
            content: Line::default(),
            plain_text: String::new(),
            id: start_id + i,
            bg: None,
        });
    }
    pane.prepare_for_test(Rect::new(0, 0, 80, 8));
    assert!(pane.list_state.follow_mode);
    assert_eq!(pane.list_state.selected_index(), None);
    assert!(
        pane.selected_plain_text().is_empty(),
        "trailing blanks filling the viewport must not quote off-screen text"
    );
}

#[test]
fn selected_plain_text_filter_uses_physical_index() {
    let mut pane = pane("alpha\nbeta\ngamma");
    pane.list_state
        .set_filter(Some(crate::views::list_pane::FilterMatcher::substring(
            "gamma",
        )));
    pane.prepare_for_test(area());
    assert_eq!(pane.list_state.selected_index(), Some(0));
    assert_eq!(pane.selected_plain_text(), "gamma");
}

#[test]
fn selected_plain_text_visual_filter_uses_physical_index() {
    let mut pane = pane("alpha\nzzz\nalso");
    pane.list_state
        .set_filter(Some(crate::views::list_pane::FilterMatcher::substring("a")));
    pane.prepare_for_test(area());
    assert!(pane.handle_key(&KeyEvent::new(KeyCode::Char('v'), KeyModifiers::NONE)));
    assert!(pane.handle_key(&KeyEvent::new(KeyCode::Char('j'), KeyModifiers::NONE)));
    pane.prepare_for_test(area());
    assert_eq!(pane.selected_plain_text(), "alpha\nalso");
}

fn double_click_word(pane: &mut BlockViewerPane) {
    pane.handle_mouse(MouseEventKind::Down(MouseButton::Left), 0, 2);
    pane.handle_mouse(MouseEventKind::Up(MouseButton::Left), 0, 2);
    pane.handle_mouse(MouseEventKind::Down(MouseButton::Left), 0, 2);
    pane.handle_mouse(MouseEventKind::Up(MouseButton::Left), 0, 2);
}

#[test]
fn clearing_highlight_resets_multi_click() {
    {
        let mut pane = pane("hello world\n\nsecond");
        double_click_word(&mut pane);
        assert_eq!(pane.selected_plain_text(), "hello");
        assert!(pane.handle_key(&KeyEvent::new(KeyCode::Char('j'), KeyModifiers::NONE)));
        pane.handle_mouse(MouseEventKind::Down(MouseButton::Left), 0, 2);
        pane.handle_mouse(MouseEventKind::Up(MouseButton::Left), 0, 2);
        assert!(
            pane.text_drag.is_none(),
            "j must reset click_count so the next click is not a paragraph select"
        );
    }

    let mut pane = pane("hello world\n\nsecond");
    double_click_word(&mut pane);
    assert!(pane.handle_key(&esc()));
    pane.handle_mouse(MouseEventKind::Down(MouseButton::Left), 0, 2);
    pane.handle_mouse(MouseEventKind::Up(MouseButton::Left), 0, 2);
    assert!(
        pane.text_drag.is_none(),
        "Esc must reset click_count so the next click is not a paragraph select"
    );
    assert_eq!(pane.selected_plain_text(), "hello world");
}

#[test]
fn sticky_highlight_clears_on_raw_toggle() {
    let mut pane = pane("hello world\nsecond line");
    pane.kind = ViewerKind::Markdown;
    pane.handle_mouse(MouseEventKind::Down(MouseButton::Left), 0, 2);
    pane.handle_mouse(MouseEventKind::Drag(MouseButton::Left), 5, 2);
    pane.handle_mouse(MouseEventKind::Up(MouseButton::Left), 5, 2);
    assert!(pane.text_drag.is_some());
    assert!(pane.handle_key(&KeyEvent::new(KeyCode::Char('r'), KeyModifiers::NONE)));
    assert!(pane.text_drag.is_none());
}

#[test]
fn content_rebuild_clears_sticky_and_visual() {
    let mut entry = ScrollbackEntry::running(RenderBlock::agent_message_streaming());
    entry
        .block
        .as_agent_message_mut()
        .expect("agent")
        .push_chunk("hello world");
    let mut pane = BlockViewerPane::for_markdown(entry.id, &entry).expect("markdown");
    pane.prepare_for_test(area());
    pane.text_drag = Some(TextDrag {
        anchor: TextEndpoint {
            item_idx: 0,
            col: 0,
        },
        head: TextEndpoint {
            item_idx: 0,
            col: 4,
        },
        active: false,
    });
    pane.drag_copy_text = Some("hello".into());
    assert_eq!(pane.selected_plain_text(), "hello");

    entry
        .block
        .as_agent_message_mut()
        .expect("agent")
        .push_chunk("\n\nmore");
    assert!(pane.tick(&entry));
    pane.prepare_for_test(area());
    assert!(pane.text_drag.is_none());
    assert!(pane.drag_copy_text.is_none());
    assert_eq!(pane.selected_plain_text(), "more");

    pane.list_state.enter_visual_mode(&pane.cached_unified);
    assert!(pane.list_state.visual_mode);
    entry
        .block
        .as_agent_message_mut()
        .expect("agent")
        .push_chunk("\n\nextra");
    assert!(pane.tick(&entry));
    assert!(!pane.list_state.visual_mode);
}

#[test]
fn selected_plain_text_fresh_open_skips_preamble() {
    let entry = ScrollbackEntry::new(RenderBlock::agent_message("hello"));
    let mut pane = BlockViewerPane::for_markdown(entry.id, &entry).expect("markdown");
    pane.install_prepend_lines(&[Line::from("header")]);
    pane.prepare_for_test(area());
    assert_eq!(pane.selected_plain_text(), "hello");
}

#[test]
fn search_bar_click_does_not_select_the_line_under_it() {
    let body = (0..30)
        .map(|i| format!("LINE{i:02}"))
        .collect::<Vec<_>>()
        .join("\n");
    let mut pane = pane(&body);
    let before = pane.selected_plain_text();
    assert!(!before.is_empty());
    pane.handle_key(&KeyEvent::new(KeyCode::Char('/'), KeyModifiers::NONE));
    let area = area();
    let bar_row = area.y + area.height - 1;
    pane.handle_mouse(MouseEventKind::Down(MouseButton::Left), 2, bar_row);
    pane.handle_mouse(MouseEventKind::Up(MouseButton::Left), 2, bar_row);
    assert_eq!(
        pane.selected_plain_text(),
        before,
        "the search bar must not select the line it covers"
    );
    pane.handle_mouse(MouseEventKind::Down(MouseButton::Left), 2, bar_row - 1);
    pane.handle_mouse(MouseEventKind::Up(MouseButton::Left), 2, bar_row - 1);
    assert_eq!(
        pane.selected_plain_text(),
        before,
        "the divider above the search bar must not select the line under it"
    );
    pane.handle_mouse(MouseEventKind::Down(MouseButton::Left), 2, 3);
    pane.handle_mouse(MouseEventKind::Up(MouseButton::Left), 2, 3);
    let clicked = pane.selected_plain_text();
    assert_ne!(clicked, before, "a content row still selects its line");
    assert!(clicked.starts_with("LINE"), "clicked {clicked:?}");
}

#[test]
fn mouse_click_moves_cursor_for_quote() {
    let mut pane = pane("first\nsecond");
    pane.handle_mouse(MouseEventKind::Down(MouseButton::Left), 0, 3);
    pane.handle_mouse(MouseEventKind::Up(MouseButton::Left), 0, 3);
    assert!(pane.text_drag.is_none());
    assert_eq!(pane.selected_plain_text(), "second");
}

#[test]
fn mouse_drag_filter_skips_hidden_lines() {
    let mut pane = pane("alpha\nzzz\nalso");
    pane.list_state
        .set_filter(Some(crate::views::list_pane::FilterMatcher::substring("a")));
    pane.prepare_for_test(area());
    pane.handle_mouse(MouseEventKind::Down(MouseButton::Left), 0, 0);
    pane.handle_mouse(MouseEventKind::Drag(MouseButton::Left), 10, 1);
    pane.handle_mouse(MouseEventKind::Up(MouseButton::Left), 10, 1);
    assert_eq!(pane.selected_plain_text(), "alpha\nalso");
}

#[test]
fn double_click_one_character_word_quotes_the_word() {
    let mut pane = pane("I am");
    pane.handle_mouse(MouseEventKind::Down(MouseButton::Left), 0, 2);
    pane.handle_mouse(MouseEventKind::Up(MouseButton::Left), 0, 2);
    pane.handle_mouse(MouseEventKind::Down(MouseButton::Left), 0, 2);
    pane.handle_mouse(MouseEventKind::Up(MouseButton::Left), 0, 2);
    assert_eq!(pane.selected_plain_text(), "I");
    assert!(pane.has_sticky_selection());
}

#[test]
fn click_empty_space_clears_sticky_highlight() {
    let mut pane = pane("hello world");
    pane.handle_mouse(MouseEventKind::Down(MouseButton::Left), 0, 2);
    pane.handle_mouse(MouseEventKind::Drag(MouseButton::Left), 5, 2);
    pane.handle_mouse(MouseEventKind::Up(MouseButton::Left), 5, 2);
    assert!(pane.has_sticky_selection());
    pane.handle_mouse(MouseEventKind::Down(MouseButton::Left), 0, 20);
    pane.handle_mouse(MouseEventKind::Up(MouseButton::Left), 0, 20);
    assert!(
        pane.text_drag.is_none(),
        "click in empty space must drop the sticky highlight"
    );
    assert_eq!(pane.selected_plain_text(), "hello world");
}

#[test]
fn mouse_click_filter_selects_full_message_line() {
    let mut pane = pane("alpha\nbeta\ngamma");
    pane.list_state
        .set_filter(Some(crate::views::list_pane::FilterMatcher::substring(
            "gamma",
        )));
    pane.prepare_for_test(area());
    pane.handle_mouse(MouseEventKind::Down(MouseButton::Left), 0, 0);
    pane.handle_mouse(MouseEventKind::Drag(MouseButton::Left), 5, 0);
    pane.handle_mouse(MouseEventKind::Up(MouseButton::Left), 5, 0);
    assert_eq!(pane.selected_plain_text(), "gamma");
}

#[test]
fn finish_selects_last_nonempty_line() {
    let mut entry = ScrollbackEntry::running(RenderBlock::agent_message_streaming());
    entry
        .block
        .as_agent_message_mut()
        .expect("agent")
        .push_chunk("hello\n\n");
    let mut pane = BlockViewerPane::for_markdown(entry.id, &entry).expect("markdown");
    pane.prepare_for_test(area());
    assert!(pane.list_state.follow_mode);
    entry.is_running = false;
    assert!(pane.tick(&entry));
    pane.prepare_for_test(area());
    assert!(!pane.list_state.follow_mode);
    assert_eq!(pane.selected_plain_text(), "hello");
}

#[test]
fn pin_to_tail_skips_trailing_blanks() {
    let mut pane = running_markdown_pane("hello");
    let Some(hello_id) = pane.items.first().map(|item| item.id) else {
        panic!("expected a body line");
    };
    pane.items.push(ContentLine {
        content: Line::default(),
        plain_text: String::new(),
        id: hello_id + 1,
        bg: None,
    });
    pane.pin_to_tail();
    pane.prepare_for_test(area());
    assert_eq!(pane.list_state.selected_id(), Some(hello_id));
    assert_eq!(pane.selected_plain_text(), "hello");
    let vi = pane.list_state.selected_index().expect("selected");
    assert!(
        pane.list_state.visible_range().contains(&vi),
        "last nonempty line must stay on screen after pin"
    );
}

#[test]
fn ensure_body_cursor_drops_stale_preamble_id() {
    let entry = ScrollbackEntry::new(RenderBlock::agent_message("hello"));
    let mut pane = BlockViewerPane::for_markdown(entry.id, &entry).expect("markdown");
    pane.list_state.select_by_id(u64::MAX - 5);
    pane.install_prepend_lines(&[Line::from("header")]);
    pane.prepare_for_test(area());
    let first_id = pane
        .items
        .first()
        .map(|item| item.id)
        .expect("expected a body line");
    assert_eq!(pane.list_state.selected_id(), Some(first_id));
    assert_eq!(pane.selected_plain_text(), "hello");
}

#[test]
fn selected_plain_text_visual_includes_preamble() {
    let entry = ScrollbackEntry::new(RenderBlock::agent_message("hello"));
    let mut pane = BlockViewerPane::for_markdown(entry.id, &entry).expect("markdown");
    pane.install_prepend_lines(&[Line::from("header")]);
    pane.list_state.select_by_id(u64::MAX);
    pane.prepare_for_test(area());
    assert!(pane.handle_key(&KeyEvent::new(KeyCode::Char('v'), KeyModifiers::NONE)));
    assert!(pane.handle_key(&KeyEvent::new(KeyCode::Char('j'), KeyModifiers::NONE)));
    pane.prepare_for_test(area());
    assert_eq!(pane.selected_plain_text(), "header\nhello");
}

#[test]
fn a_failed_tool_search_viewer_shows_the_error() {
    let block = crate::scrollback::blocks::IntegrationSearchToolCallBlock::new("slack")
        .with_error("no such server");
    let entry = ScrollbackEntry::new(RenderBlock::ToolCall(ToolCallBlock::IntegrationSearch(
        block,
    )));
    let pane = BlockViewerPane::for_integration_search(entry.id, &entry).expect("search viewer");
    let text: Vec<&str> = pane
        .items
        .iter()
        .map(|item| item.plain_text.as_str())
        .collect();
    assert_eq!(text, ["0 results", "", "no such server"]);
}

/// The search bar, the accepted search status, and the visual-mode status sit under a divider.
/// None of those rows may cover a content line.
#[test]
fn search_bar_and_status_stay_below_the_last_content_line() {
    use crate::actions::ActionRegistry;
    use crate::app::agent_view::test_fixtures::make_agent;
    use crate::scrollback::render::ScratchBuffer;
    use crossterm::event::Event;
    use ratatui::buffer::Buffer;

    let body = (0..50)
        .map(|i| format!("LINE{i:02}"))
        .collect::<Vec<_>>()
        .join("\n");
    let mut agent = make_agent();
    agent.block_viewer = Some(BlockViewerPane::for_plain_text("notes", &body));
    let reg = ActionRegistry::defaults();
    let area = Rect::new(0, 0, 100, 40);

    let draw = |agent: &mut crate::app::agent_view::AgentView| {
        let mut buf = Buffer::empty(area);
        let mut scratch = ScratchBuffer::new();
        let _ = agent.draw(
            area,
            &mut buf,
            &reg,
            &mut scratch,
            None,
            false,
            crate::app::agent_view::BannerSlotParams::none(),
            false,
            &mut Vec::new(),
            crate::app::agent_view::AppRenderParams::default(),
        );
        buf
    };
    let row_text = |buf: &Buffer, y: u16| -> String {
        (0..buf.area.width)
            .map(|x| buf.cell((x, y)).map(|c| c.symbol()).unwrap_or(""))
            .collect()
    };
    let find_row = |buf: &Buffer, needle: &str| -> u16 {
        (0..buf.area.height)
            .find(|&y| row_text(buf, y).contains(needle))
            .unwrap_or_else(|| panic!("missing {needle}"))
    };
    let key = |code| {
        Event::Key(KeyEvent::new(code, KeyModifiers::NONE))
    };

    let _ = draw(&mut agent);
    agent.handle_input(&key(KeyCode::Char('/')), &reg);
    let buf = draw(&mut agent);
    let search_y = find_row(&buf, "search:");
    let divider = row_text(&buf, search_y - 1);
    let content = row_text(&buf, search_y - 2);
    assert!(
        divider.contains('─'),
        "a divider sits above the search bar: {divider:?}"
    );
    assert!(
        content.contains("LINE"),
        "the last content line stays above the divider: {content:?}"
    );
    assert!(
        !divider.contains("LINE"),
        "the divider must not cover a content line: {divider:?}"
    );
    assert!(
        !row_text(&buf, search_y).contains("LINE"),
        "the search bar must not cover a content line"
    );

    agent.handle_input(&key(KeyCode::Char('L')), &reg);
    agent.handle_input(&key(KeyCode::Enter), &reg);
    let buf = draw(&mut agent);
    let status_y = find_row(&buf, "[search:");
    let divider = row_text(&buf, status_y - 1);
    let content = row_text(&buf, status_y - 2);
    assert!(divider.contains('─'), "a divider sits above the search status: {divider:?}");
    assert!(
        content.contains("LINE"),
        "content stays above the search status: {content:?}"
    );
    assert!(!divider.contains("LINE"), "{divider:?}");
    assert!(!row_text(&buf, status_y).contains("LINE"));

    let mut agent = make_agent();
    agent.block_viewer = Some(BlockViewerPane::for_plain_text("notes", &body));
    let _ = draw(&mut agent);
    agent.handle_input(&key(KeyCode::Char('v')), &reg);
    let buf = draw(&mut agent);
    let selected_y = find_row(&buf, "Selected:");
    let divider = row_text(&buf, selected_y - 1);
    let content = row_text(&buf, selected_y - 2);
    assert!(
        divider.contains('─'),
        "a divider sits above the selection status: {divider:?}"
    );
    assert!(
        content.contains("LINE"),
        "content stays above the selection status: {content:?}"
    );
    assert!(!divider.contains("LINE"), "{divider:?}");
    assert!(!row_text(&buf, selected_y).contains("LINE"));
}

/// `y` copies the unified diff and the hint says so. `Y` copies the path and the hint says so.
#[test]
fn edit_copy_hint_names_the_patch_that_copy_text_returns() {
    use similar::ChangeTag;
    use xai_grok_pager_diff::DiffLine;

    let path = "src/lib.rs";
    let hunk = vec![DiffLine {
        text: "let n = 1;\n".into(),
        lo: 0,
        ln: 1,
        tag: ChangeTag::Insert,
    }];
    let entry = ScrollbackEntry::new(RenderBlock::edit_with_hunks(path, vec![hunk]));
    let patch = entry.block.copy_text(false).expect("edit copy");
    assert!(
        patch.contains("@@"),
        "edit copy_text must be a unified diff, got {patch}"
    );
    assert_ne!(patch, path);
    assert_eq!(entry.block.copy_content_hint(), Some("copy patch"));
    assert_eq!(entry.block.copy_meta_label(), Some("copy path"));
    assert_eq!(entry.block.copy_meta().as_deref(), Some(path));

    let mut pane = BlockViewerPane::for_edit(entry.id, &entry).expect("edit viewer");
    let hints = pane.shortcuts_hints();
    assert!(
        hints.iter().any(|hint| hint.label == "copy patch"),
        "y hint must name the patch, got {hints:?}"
    );
    assert!(
        hints.iter().any(|hint| hint.label == "copy path"),
        "Y hint must name the path, got {hints:?}"
    );

    assert!(pane.handle_key(&KeyEvent::new(KeyCode::Char('y'), KeyModifiers::NONE)));
    let copied = pane.process_pending_copy(&entry).expect("y copies");
    assert_eq!(copied, patch, "y must copy the same patch copy_text returns");

    assert!(pane.handle_key(&KeyEvent::new(
        KeyCode::Char('Y'),
        KeyModifiers::SHIFT
    )));
    let meta = pane.process_pending_copy(&entry).expect("Y copies");
    assert_eq!(meta, path);
}

/// The web-fetch hint names the abbreviation in the same uppercase the rest of the UI uses.
#[test]
fn web_fetch_copy_hint_says_copy_url() {
    let fetch = crate::scrollback::blocks::tool::WebFetchToolCallBlock::new(
        "https://example.com/docs",
    );
    let entry = ScrollbackEntry::new(RenderBlock::ToolCall(ToolCallBlock::WebFetch(fetch)));
    assert_eq!(entry.block.copy_meta_label(), Some("copy URL"));
    assert_eq!(
        entry.block.copy_meta().as_deref(),
        Some("https://example.com/docs")
    );
    let pane = BlockViewerPane::for_web_fetch(entry.id, &entry).expect("web fetch viewer");
    let hints = pane.shortcuts_hints();
    assert!(
        hints.iter().any(|hint| hint.label == "copy URL"),
        "Y hint must name the URL, got {hints:?}"
    );
}

#[test]
fn shift_y_in_the_markdown_viewer_copies_the_code_block_under_the_cursor() {
    let md = concat!(
        "intro\n\n",
        "```rust\nfn main() {\n    println!(\"hi\");\n}\n```\n\n",
        "between\n\n",
        "```python\nprint('x')\n```\n",
    );
    for block in [RenderBlock::agent_message(md), RenderBlock::thinking(md)] {
        let entry = ScrollbackEntry::new(block);
        let mut pane = BlockViewerPane::for_markdown(entry.id, &entry).expect("markdown");
        pane.prepare_for_test(Rect::new(0, 0, 80, 40));
        assert!(
            pane.shortcuts_hints()
                .iter()
                .any(|hint| hint.label == "copy code"),
            "the markdown viewer names Shift+Y"
        );

        let close = pane
            .items
            .iter()
            .position(|item| item.plain_text.trim() == "}")
            .expect("last line of the rust block");
        pane.select_body_line_for_test(close);
        assert!(pane.handle_key(&KeyEvent::new(KeyCode::Char('Y'), KeyModifiers::SHIFT)));
        let copied = pane
            .process_pending_copy(&entry)
            .expect("Shift+Y copies the block");
        assert!(
            copied.contains("fn main()") && copied.contains("println!(\"hi\")"),
            "the cursor's line copies the whole fence, got {copied:?}"
        );
        assert!(
            !copied.contains("```") && !copied.contains("print('x')"),
            "the copy is the fence body, got {copied:?}"
        );

        pane.select_body_line_for_test(close);
        assert!(pane.handle_key(&KeyEvent::new(
            KeyCode::Char('y'),
            KeyModifiers::SHIFT
        )));
        let again = pane.process_pending_copy(&entry).expect("y+shift");
        assert!(again.contains("fn main()"));

        let prose = pane
            .items
            .iter()
            .position(|item| item.plain_text.contains("between"))
            .expect("prose between the fences");
        pane.select_body_line_for_test(prose);
        assert!(pane.handle_key(&KeyEvent::new(KeyCode::Char('Y'), KeyModifiers::SHIFT)));
        assert!(
            pane.process_pending_copy(&entry).is_none(),
            "prose has no code block to copy"
        );

        let python = pane
            .items
            .iter()
            .position(|item| item.plain_text.contains("'x'"))
            .expect("python line");
        pane.select_body_line_for_test(python);
        assert!(pane.handle_key(&KeyEvent::new(KeyCode::Char('Y'), KeyModifiers::SHIFT)));
        let copied = pane.process_pending_copy(&entry).expect("python block");
        assert!(
            copied.contains("print('x')") && !copied.contains("fn main"),
            "the second fence copies on its own, got {copied:?}"
        );
    }
}

#[test]
fn clipboard_span_wraps_a_fully_covered_inline_code_span() {
    let _theme = crate::theme::cache::pin_theme();
    let theme = crate::theme::Theme::current();
    let code = Style::new().fg(theme.md_code).add_modifier(Modifier::BOLD);
    let line = Line::from(vec![
        Span::raw("hello "),
        Span::styled("abc", code),
        Span::raw(" tail"),
    ]);
    assert_eq!(
        clipboard_from_spans(&line, false, 0, u16::MAX),
        "hello `abc` tail"
    );
    assert_eq!(clipboard_from_spans(&line, false, 6, 9), "`abc`");
    assert_eq!(
        clipboard_from_spans(&line, false, 7, 8),
        "b",
        "a partial span stays on the painted columns"
    );
    assert_eq!(
        clipboard_from_spans(&line, true, 0, u16::MAX),
        "hello abc tail",
        "a fenced code line does not gain inline fences"
    );

    let embedded = Line::from(vec![Span::styled("a`b", code)]);
    assert_eq!(
        clipboard_from_spans(&embedded, false, 0, u16::MAX),
        "``a`b``"
    );

    let raw = Line::from(vec![
        Span::raw("hello "),
        Span::raw("`"),
        Span::styled("abc", code),
        Span::raw("`"),
        Span::raw(" tail"),
    ]);
    assert_eq!(
        clipboard_from_spans(&raw, false, 0, u16::MAX),
        "hello `abc` tail",
        "raw mode already paints the fences"
    );
}

#[test]
fn markdown_viewer_y_keeps_backticks_around_inline_code() {
    use std::sync::{Arc, Mutex};
    use xai_ratatui_textarea::ClipboardProvider;

    // `NO_COLOR` quantizes every theme color to Reset, and the renderer then
    // drops that foreground. Pin a real palette so inline code is distinguishable.
    let _theme = crate::theme::cache::pin_theme();

    #[derive(Debug)]
    struct RecordingClip {
        last: Arc<Mutex<Option<String>>>,
    }
    impl ClipboardProvider for RecordingClip {
        fn get(&mut self) -> Option<String> {
            self.last.lock().unwrap().clone()
        }
        fn set(&mut self, text: &str) {
            *self.last.lock().unwrap() = Some(text.to_string());
        }
    }

    let entry = ScrollbackEntry::new(RenderBlock::agent_message("use `ls` here"));
    let mut pane = BlockViewerPane::for_markdown(entry.id, &entry).expect("markdown");
    pane.prepare_for_test(area());
    let clip = Arc::new(Mutex::new(None));
    pane.list_state
        .set_clipboard_provider(Box::new(RecordingClip { last: clip.clone() }));
    let idx = pane
        .items
        .iter()
        .position(|item| item.plain_text.contains("ls"))
        .expect("the prose line");
    let painted = pane
        .items
        .get(idx)
        .map(|item| item.copy_text())
        .unwrap_or_default();
    assert!(
        !painted.contains('`'),
        "the painted line hides fences, got {painted:?}"
    );
    pane.select_body_line_for_test(idx);
    assert!(pane.handle_key(&KeyEvent::new(KeyCode::Char('y'), KeyModifiers::NONE)));
    let copied = clip.lock().unwrap().clone().unwrap_or_default();
    assert!(
        copied.contains("`ls`"),
        "y should restore the fence, got {copied:?}"
    );

    let fenced = ScrollbackEntry::new(RenderBlock::agent_message("```\nfn main() {}\n```\n"));
    let mut code_pane = BlockViewerPane::for_markdown(fenced.id, &fenced).expect("code");
    code_pane.prepare_for_test(area());
    let code_clip = Arc::new(Mutex::new(None));
    code_pane
        .list_state
        .set_clipboard_provider(Box::new(RecordingClip {
            last: code_clip.clone(),
        }));
    let code_idx = code_pane
        .items
        .iter()
        .position(|item| item.plain_text.contains("fn main"))
        .expect("code line");
    code_pane.select_body_line_for_test(code_idx);
    assert!(code_pane.handle_key(&KeyEvent::new(KeyCode::Char('y'), KeyModifiers::NONE)));
    let code_copied = code_clip.lock().unwrap().clone().unwrap_or_default();
    let code_painted = code_pane
        .items
        .get(code_idx)
        .map(|item| item.copy_text())
        .unwrap_or_default();
    assert_eq!(
        code_copied, code_painted,
        "a fenced line must not gain inline fences"
    );

    let mut raw_entry = ScrollbackEntry::new(RenderBlock::agent_message("use `ls` here"));
    raw_entry.toggle_raw();
    let mut raw = BlockViewerPane::for_markdown(raw_entry.id, &raw_entry).expect("raw");
    raw.prepare_for_test(area());
    let raw_clip = Arc::new(Mutex::new(None));
    raw.list_state
        .set_clipboard_provider(Box::new(RecordingClip {
            last: raw_clip.clone(),
        }));
    let raw_idx = raw
        .items
        .iter()
        .position(|item| item.plain_text.contains("ls"))
        .expect("raw prose");
    raw.select_body_line_for_test(raw_idx);
    assert!(raw.handle_key(&KeyEvent::new(KeyCode::Char('y'), KeyModifiers::NONE)));
    let raw_copied = raw_clip.lock().unwrap().clone().unwrap_or_default();
    assert_eq!(
        raw_copied.matches('`').count(),
        2,
        "raw mode must not double the fence, got {raw_copied:?}"
    );
}
