use ratatui::buffer::Buffer;
use ratatui::layout::Rect;

use crate::app::app_view::SessionPickerEntry;
use crate::theme::Theme;

/// Which surface a picker fetch was issued for.
/// Results route back to the requesting host's storage only; a live picker on another host never absorbs them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionPickerHost {
    /// Welcome-screen picker (`session_picker_*` fields on `AppView`).
    Welcome,
    /// `/resume` modal on the active agent (`ActiveModal::SessionPicker`).
    AgentModal,
    /// Dashboard picker (`AppView::dashboard_session_picker`).
    Dashboard,
}

/// Shared by dashboard picker paint and input so a copy change cannot update only one site.
pub(crate) const DASHBOARD_PICKER_TITLE: &str = "Open session";

/// State for one session-picker incarnation.
/// Host-agnostic: everything a picker accumulates between open and dismiss, nothing about how a host renders it or maps its keys.
#[derive(Debug)]
pub struct SessionPickerSurface {
    /// Incarnation identity; results apply only when it matches.
    pub generation: u64,
    pub state: crate::views::picker::PickerState,
    pub window: crate::views::modal_window::ModalWindowState,
    pub entries: Option<Vec<crate::app::app_view::SessionPickerEntry>>,
    pub loading: bool,
    pub lanes: crate::views::session_picker::SessionPickerLanes,
    pub content_results: Option<Vec<xai_grok_shell::extensions::session_search::SearchSessionHit>>,
    pub content_loading: bool,
    /// Per-surface counters; the dashboard host does not share the welcome picker's `session_picker_list_seq` / `session_picker_deep_search_seq`.
    pub list_seq: u64,
    pub deep_search_seq: u64,
    /// Invalidates in-flight card-detail reads when this surface's rows or filters change.
    pub detail_seq: u64,
    pub entries_query: Option<String>,
    pub source_filter: crate::views::session_picker::SourceFilter,
    pub pending_delete: Option<crate::views::session_picker::PendingDelete>,
    /// `nextCursor` from the last page. `None` means the loaded rows are the end.
    pub next_cursor: Option<String>,
    /// A continuation page is already in flight.
    pub paging: bool,
    /// Host rule for the open badge. The paint computes the tab list from live agents.
    pub(crate) focus_host: crate::views::session_picker::PickerFocusHost,
}

impl SessionPickerSurface {
    #[must_use]
    pub fn new(generation: u64) -> Self {
        Self {
            generation,
            state: crate::views::picker::PickerState::default(),
            window: crate::views::modal_window::ModalWindowState::new(),
            entries: None,
            loading: false,
            lanes: Default::default(),
            content_results: None,
            content_loading: false,
            list_seq: 0,
            deep_search_seq: 0,
            detail_seq: 0,
            entries_query: None,
            source_filter: Default::default(),
            pending_delete: None,
            next_cursor: None,
            paging: false,
            focus_host: crate::views::session_picker::PickerFocusHost::Dashboard { sticky_chat: false },
        }
    }
}

pub(crate) enum SessionPickerRenderMode<'a> {
    Fullscreen,
    Modal {
        window: &'a mut crate::views::modal_window::ModalWindowState,
        title: &'a str,
    },
}

pub(crate) struct SessionPickerRenderCtx<'a> {
    pub(crate) state: &'a mut crate::views::picker::PickerState,
    pub(crate) sessions: Option<&'a [SessionPickerEntry]>,
    pub(crate) cwd: &'a std::path::Path,
    pub(crate) loading: bool,
    pub(crate) pending_hint: Option<crate::views::shortcuts_bar::PendingHint>,
    pub(crate) shortcuts_area: Option<Rect>,
    pub(crate) content_results:
        Option<&'a [xai_grok_shell::extensions::session_search::SearchSessionHit]>,
    pub(crate) content_loading: bool,
    pub(crate) entries_query: Option<&'a str>,
    pub(crate) tick: u64,
    pub(crate) grouped: bool,
    pub(crate) source_filter: crate::views::session_picker::SourceFilter,
    pub(crate) pending_delete: bool,
    pub(crate) chat_mode: bool,
    /// Tabs Enter would switch to, and which host rule this paint uses.
    pub(crate) open_sessions: crate::views::session_picker::OpenSessionRows<'a>,
}

pub(crate) fn render_session_picker(
    area: Rect,
    buf: &mut Buffer,
    theme: &Theme,
    mode: SessionPickerRenderMode<'_>,
    ctx: &mut SessionPickerRenderCtx<'_>,
) -> crate::views::picker::PickerHitAreas {
    ctx.state.empty_label = crate::views::session_picker::session_picker_empty_label(
        ctx.sessions,
        ctx.entries_query,
    );
    match mode {
        SessionPickerRenderMode::Fullscreen => {
            crate::views::welcome::render_session_picker_body(area, buf, theme, ctx)
        }
        SessionPickerRenderMode::Modal { window, title } => {
            render_simple_session_picker_modal(area, buf, theme, window, title, ctx)
        }
    }
}

const SESSION_SEARCH_LABEL: &str = " search: ";

pub(crate) fn render_session_picker_search_bar(
    buf: &mut Buffer,
    area: Rect,
    theme: &Theme,
    state: &crate::views::picker::PickerState,
    trailing_width: u16,
) {
    crate::views::picker::render_picker_search_bar_with_trailing(
        buf,
        area.x,
        area.y,
        area.width,
        theme,
        state,
        state.search_active,
        true,
        Some(theme.bg_base),
        trailing_width,
    );
    let layout = crate::views::picker::search_bar_layout(area.width, trailing_width);
    let label_w = u16::try_from(SESSION_SEARCH_LABEL.len()).unwrap_or(0);
    if state.search_active {
        let width = label_w.min(layout.render_width());
        if width > 0 {
            buf.set_style(
                Rect::new(area.x, area.y, width, 1),
                ratatui::style::Style::default()
                    .fg(theme.text_primary)
                    .add_modifier(ratatui::style::Modifier::BOLD),
            );
        }
    } else if !state.query().is_empty() {
        let start = area.x.saturating_add(label_w);
        let end = area.x.saturating_add(layout.render_width());
        let width = end.saturating_sub(start);
        if width > 0 {
            buf.set_style(Rect::new(start, area.y, width, 1), theme.dim());
        }
    }
}

/// `/resume` search row. The filter chip keeps the right-hand columns when they fit, and stays off when they do not, so it cannot paint over the query.
pub(crate) fn render_resume_search_row(
    buf: &mut Buffer,
    area: Rect,
    theme: &Theme,
    state: &crate::views::picker::PickerState,
    filter: Option<(&str, &str, bool)>,
) -> Option<Rect> {
    let trailing = filter
        .map(|(label, key, _)| crate::views::picker::filter_indicator_width(label, key))
        .unwrap_or(0);
    render_session_picker_search_bar(buf, area, theme, state, trailing);
    let (label, key, active) = filter?;
    if crate::views::picker::search_bar_layout(area.width, trailing).trailing_width() == 0 {
        return None;
    }
    Some(crate::views::picker::render_filter_indicator(
        buf,
        area.x,
        area.y,
        area.width,
        theme,
        label,
        key,
        active,
        state.filter_hovered,
    ))
}

fn empty_hit_areas() -> crate::views::picker::PickerHitAreas {
    crate::views::picker::PickerHitAreas {
        close_button: Rect::default(),
        search_bar: Rect::default(),
        item_rects: vec![],
        entry_indices: vec![],
        tab_rects: vec![],
        filter_rect: None,
    }
}

fn render_simple_session_picker_modal(
    area: Rect,
    buf: &mut Buffer,
    theme: &Theme,
    window: &mut crate::views::modal_window::ModalWindowState,
    title: &str,
    ctx: &mut SessionPickerRenderCtx<'_>,
) -> crate::views::picker::PickerHitAreas {
    use crate::views::modal_window::{ModalSizing, ModalWindowConfig, Shortcut};
    use crate::views::picker::{self, PickerField};

    let shortcuts = vec![
        Shortcut {
            label: "\u{2191}\u{2193} nav",
            clickable: false,
            id: 0,
        },
        Shortcut {
            label: "Enter select",
            clickable: false,
            id: 0,
        },
        Shortcut {
            label: "/ search",
            clickable: false,
            id: 0,
        },
        Shortcut {
            label: "Esc close",
            clickable: false,
            id: 0,
        },
    ];
    let modal_config = ModalWindowConfig {
        title,
        tabs: None,
        shortcuts: &shortcuts,
        sizing: ModalSizing {
            width_pct: 0.65,
            max_width: 120,
            min_width: 48,
            v_margin: 4,
            h_pad: 2,
            v_pad: 1,
            footer_lines: 2,
        },
        fold_info: None,
    };
    let Some(modal) =
        crate::views::modal_window::render_modal_window(buf, area, window, &modal_config, theme)
    else {
        ctx.state.hit_areas = None;
        return empty_hit_areas();
    };

    let content = modal.content;
    render_session_picker_search_bar(
        buf,
        Rect::new(content.x, content.y, content.width, 1),
        theme,
        ctx.state,
        0,
    );
    ctx.state.filter_area = None;
    let separator_y = content.y + 1;
    if separator_y < content.y + content.height {
        picker::render_divider(
            buf,
            modal.inner_x,
            separator_y,
            modal.inner_width,
            theme,
            Some(theme.bg_base),
        );
    }
    let loaded_note = ctx
        .sessions
        .map(|sessions| crate::views::session_picker::loaded_sessions_label(sessions.len()));
    let note_rows = u16::from(loaded_note.is_some());
    if let Some(note) = loaded_note.as_deref()
        && separator_y + 1 < content.y + content.height
    {
        buf.set_stringn(
            content.x + 1,
            separator_y + 1,
            note,
            content.width.saturating_sub(1) as usize,
            ratatui::style::Style::default().fg(theme.gray_dim),
        );
    }

    let query =
        crate::views::session_picker::effective_filter_query(ctx.state.query(), ctx.entries_query);
    let sessions = ctx.sessions.unwrap_or(&[]);
    let filtered =
        crate::app::app_view::filter_session_entries(ctx.sessions, query, ctx.source_filter);
    let built = crate::views::session_picker::build_session_entry_data(
        sessions,
        &filtered,
        ctx.state,
        content.width,
        ctx.open_sessions,
    );
    let fields: Vec<Vec<PickerField<'_>>> = built
        .iter()
        .map(|entry| {
            entry
                .field_data
                .iter()
                .map(|(label, value)| PickerField { label, value })
                .collect()
        })
        .collect();
    let current_repo = crate::views::session_picker::repo_name_from_cwd(&ctx.cwd.to_string_lossy());
    let (entries, non_selectable) = crate::views::session_picker::build_visible_picker_entries(
        ctx.grouped,
        sessions,
        &filtered,
        &built,
        &fields,
        ctx.state,
        Some(current_repo.as_str()),
    );
    let entries_area = Rect {
        x: content.x,
        y: separator_y + 1 + note_rows,
        width: content.width,
        height: content.height.saturating_sub(
            separator_y
                .saturating_add(1)
                .saturating_add(note_rows)
                .saturating_sub(content.y),
        ),
    };
    let content_hit = picker::render_picker_content_with_scrollbar_x(
        buf,
        entries_area,
        theme,
        ctx.state,
        &entries,
        &non_selectable,
        &[],
        Some(theme.bg_base),
        ctx.loading,
        ctx.tick,
        modal.inner_x + modal.inner_width - 1,
    );
    crate::views::picker::PickerHitAreas {
        close_button: Rect::default(),
        search_bar: Rect::new(content.x, content.y, content.width, 1),
        item_rects: content_hit.item_rects,
        entry_indices: content_hit.entry_indices,
        tab_rects: vec![],
        filter_rect: None,
    }
}

#[cfg(test)]
mod tests {
    use ratatui::buffer::Buffer;
    use ratatui::layout::Rect;
    use ratatui::style::Modifier;

    use super::render_session_picker_search_bar;
    use crate::theme::Theme;

    fn paint_inactive_query(theme: &Theme) -> Buffer {
        let area = Rect::new(0, 0, 40, 1);
        let mut buf = Buffer::empty(area);
        let mut state = crate::views::picker::PickerState::default();
        state.search_active = false;
        state.set_query("alpha");
        render_session_picker_search_bar(&mut buf, area, theme, &state, 0);
        buf
    }

    fn row_text(buf: &Buffer) -> String {
        (0..buf.area.width).fold(String::new(), |mut text, x| {
            if let Some(cell) = buf.cell((x, 0)) {
                text.push_str(cell.symbol());
            }
            text
        })
    }

    fn assert_inactive_query_is_dim(theme: &Theme) {
        let buf = paint_inactive_query(theme);
        let text = row_text(&buf);
        assert!(
            text.contains(" search:"),
            "idle query must keep the search label, got {text:?}"
        );
        assert!(
            !text.contains(">search:"),
            "idle query must not use the editing marker, got {text:?}"
        );
        assert!(
            text.contains("alpha"),
            "idle query must keep the typed text, got {text:?}"
        );

        let label_w = u16::try_from(" search: ".len()).unwrap_or(0);
        let mut saw_query = false;
        for x in label_w..buf.area.width {
            let Some(cell) = buf.cell((x, 0)) else {
                continue;
            };
            if cell.symbol().trim().is_empty() {
                continue;
            }
            saw_query = true;
            let dim = theme.dim();
            if theme.is_bandless() {
                assert!(
                    cell.modifier.contains(Modifier::DIM),
                    "terminal-native idle query must use DIM, got {cell:?}"
                );
            } else if let Some(fg) = dim.fg {
                assert_eq!(cell.fg, fg, "idle query must use theme.dim(), got {cell:?}");
            }
        }
        assert!(saw_query, "query glyphs missing from {text:?}");

        let caret = (0..buf.area.width).any(|x| {
            buf.cell((x, 0)).is_some_and(|cell| {
                if theme.is_bandless() {
                    cell.modifier.contains(Modifier::REVERSED)
                } else {
                    cell.bg == theme.text_primary
                }
            })
        });
        assert!(!caret, "idle query must not paint a caret, got {text:?}");
    }

    #[test]
    fn inactive_nonempty_query_is_dim_without_a_caret() {
        assert_inactive_query_is_dim(&Theme::groknight());
        assert_inactive_query_is_dim(&Theme::terminal());
    }

    #[test]
    fn focused_search_label_uses_the_title_color() {
        let theme = Theme::groknight();
        let area = Rect::new(0, 0, 40, 1);
        let mut buf = Buffer::empty(area);
        let mut state = crate::views::picker::PickerState::default();
        state.search_active = true;
        render_session_picker_search_bar(&mut buf, area, &theme, &state, 0);
        let text = row_text(&buf);
        assert!(text.contains(" search:"), "{text:?}");
        assert!(!text.contains('>'), "{text:?}");
        let labeled = (0..buf.area.width).any(|x| {
            buf.cell((x, 0)).is_some_and(|cell| {
                cell.symbol() == "s"
                    && cell.fg == theme.text_primary
                    && cell.modifier.contains(Modifier::BOLD)
            })
        });
        assert!(labeled, "focused label must match the modal title color");
    }

    fn row_symbols(buf: &Buffer, y: u16) -> String {
        (0..buf.area.width).fold(String::new(), |mut text, x| {
            if let Some(cell) = buf.cell((x, y)) {
                text.push_str(cell.symbol());
            }
            text
        })
    }

    /// A narrow `/resume` row drops the filter chip instead of painting it over the query.
    /// A wider row keeps both, and the chip starts after the query columns.
    #[test]
    fn resume_search_filter_does_not_cover_the_query() {
        let theme = Theme::groknight();
        let label = crate::views::session_picker::SourceFilter::Grok.label();
        let key = "f";

        let narrow = Rect::new(0, 0, 16, 1);
        let mut narrow_buf = Buffer::empty(narrow);
        let mut narrow_state = crate::views::picker::PickerState::default();
        narrow_state.search_active = true;
        narrow_state.set_query("project-alpha");
        let chip = super::render_resume_search_row(
            &mut narrow_buf,
            narrow,
            &theme,
            &narrow_state,
            Some((label, key, false)),
        );
        let narrow_text = row_symbols(&narrow_buf, 0);
        assert!(chip.is_none(), "narrow row must omit the chip, got {chip:?}");
        assert!(
            narrow_text.contains("alpha"),
            "the query tail must stay visible, got {narrow_text:?}"
        );
        assert!(
            !narrow_text.contains(label),
            "the chip must not replace the query, got {narrow_text:?}"
        );

        let wide = Rect::new(0, 0, 40, 1);
        let mut wide_buf = Buffer::empty(wide);
        for x in 0..wide.width {
            if let Some(cell) = wide_buf.cell_mut((x, 0)) {
                cell.set_symbol("#");
            }
        }
        let mut wide_state = crate::views::picker::PickerState::default();
        wide_state.search_active = true;
        let query = "abcdefghijklmnopqrstuvwxyz0123";
        wide_state.set_query(query);
        let chip = super::render_resume_search_row(
            &mut wide_buf,
            wide,
            &theme,
            &wide_state,
            Some((label, key, false)),
        )
        .expect("wide row keeps the filter chip");
        let trailing = crate::views::picker::filter_indicator_width(label, key);
        let layout = crate::views::picker::search_bar_layout(wide.width, trailing);
        assert!(layout.trailing_width() > 0);
        assert!(
            chip.x >= layout.render_width(),
            "chip at {} must start after the query columns {}",
            chip.x,
            layout.render_width()
        );
        assert_eq!(
            wide_buf.cell((layout.render_width(), 0)).map(|cell| cell.symbol()),
            Some("#"),
            "the gap before the chip must not be query text"
        );
        let chip_text: String = (chip.x..chip.x.saturating_add(chip.width))
            .filter_map(|x| wide_buf.cell((x, 0)).map(|cell| cell.symbol().to_string()))
            .collect();
        assert!(
            chip_text.contains(label),
            "chip must keep its label, got {chip_text:?}"
        );
        let shown = row_symbols(&wide_buf, 0);
        assert!(
            shown.contains("uvwxyz0123"),
            "the query tail beside the cursor must remain, got {shown:?}"
        );
        assert!(
            !chip_text.contains('z'),
            "a query tail must not sit inside the chip, got {chip_text:?}"
        );
    }
}
