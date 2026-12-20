use ratatui::buffer::Buffer;
use ratatui::layout::{Constraint, Flex, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::Span;

use crate::render::SafeBuf;
use crate::theme::Theme;

use super::logo::logo_visual_width;

fn cols(text: &str) -> u16 {
    unicode_width::UnicodeWidthStr::width(text) as u16
}

/// Background for a selected or hovered welcome row.
/// Light themes lift the palette band toward white. Dark themes keep it.
pub(super) fn welcome_row_bg(theme: &Theme, selected: bool, hovered: bool) -> Option<Color> {
    if !selected && !hovered {
        return None;
    }
    let raw = if hovered {
        theme.bg_hover
    } else {
        theme.bg_highlight
    };
    Some(if theme.is_dark() {
        raw
    } else {
        lift_light_band(raw)
    })
}

fn lift_light_band(color: Color) -> Color {
    let Color::Rgb(r, g, b) = color else {
        return color;
    };
    let lift = |channel: u8| channel.saturating_add(24).min(248);
    Color::Rgb(lift(r), lift(g), lift(b))
}

/// Rows [`render_menu`] paints for `items` in a menu area `area_width` columns wide.
/// A label that does not fit before its shortcut takes a second row.
pub(super) fn menu_row_count(area_width: u16, items: &[(&str, &str)], min_width_hint: u16) -> u16 {
    if items.is_empty() {
        return 0;
    }
    if area_width == 0 {
        return items.len() as u16;
    }
    // Menu slots are a few rows, under the logo-art threshold, so this matches the
    // column `render_menu` centers for the sign-in screen.
    let row_width = centered_row_width(area_width, 1, items, min_width_hint);
    let mut rows = 0u16;
    for (key, label) in items {
        rows = rows.saturating_add(u16::from(label_wraps(row_width, key, label)) + 1);
    }
    rows
}

fn desired_menu_width(area_height: u16, items: &[(&str, &str)], min_width_hint: u16) -> u16 {
    // Width: label + gap + key. Keep a 4-col gap between label and key for readability.
    let content_min: u16 = items
        .iter()
        .map(|(key, label)| cols(key).saturating_add(cols(label)).saturating_add(4))
        .max()
        .unwrap_or(0);
    logo_visual_width(area_height)
        .max(30)
        .max(content_min)
        .max(min_width_hint)
}

fn centered_row_width(
    area_width: u16,
    area_height: u16,
    items: &[(&str, &str)],
    min_width_hint: u16,
) -> u16 {
    if area_width == 0 {
        return 0;
    }
    let menu_width = desired_menu_width(area_height, items, min_width_hint);
    let area = Rect::new(0, 0, area_width, 1);
    let [_, menu_centered, _] = Layout::horizontal([
        Constraint::Min(0),
        Constraint::Length(menu_width),
        Constraint::Min(0),
    ])
    .flex(Flex::Center)
    .areas(area);
    menu_centered.width
}

fn drawn_key(key: &str, row_width: u16) -> String {
    let key_width = cols(key);
    let key_room = key_width.min(row_width);
    if key_width == 0 || key_room == key_width {
        key.to_string()
    } else {
        crate::render::line_utils::truncate_str(key, key_room as usize)
    }
}

/// Columns left of the right-aligned shortcut, minus the one-column gap.
fn label_budget(row_width: u16, key: &str) -> u16 {
    let key_drawn_width = cols(&drawn_key(key, row_width));
    row_width.saturating_sub(key_drawn_width).saturating_sub(1)
}

fn label_wraps(row_width: u16, key: &str, label: &str) -> bool {
    if row_width == 0 {
        return false;
    }
    let budget = label_budget(row_width, key);
    budget > 0 && cols(label) > budget
}

fn next_word(text: &str, from: usize) -> Option<(usize, usize)> {
    let rest = text.get(from..)?;
    let trimmed = rest.trim_start();
    if trimmed.is_empty() {
        return None;
    }
    let start = from + (rest.len() - trimmed.len());
    let word = trimmed.split_whitespace().next()?;
    Some((start, start + word.len()))
}

/// Prefix of `text` that fits in `max_cols`, cut on a char boundary.
fn take_columns(text: &str, max_cols: u16) -> &str {
    if max_cols == 0 || text.is_empty() {
        return "";
    }
    let mut width = 0u16;
    for (idx, ch) in text.char_indices() {
        let w = unicode_width::UnicodeWidthChar::width(ch).unwrap_or(0) as u16;
        if width.saturating_add(w) > max_cols {
            return text.get(..idx).unwrap_or("");
        }
        width = width.saturating_add(w);
    }
    text
}

fn second_line(rest: &str, budget: u16) -> Option<String> {
    if rest.is_empty() || budget == 0 {
        return None;
    }
    if cols(rest) <= budget {
        Some(rest.to_string())
    } else {
        let clipped = crate::render::line_utils::truncate_str(rest, budget as usize);
        if clipped.is_empty() {
            None
        } else {
            Some(clipped)
        }
    }
}

/// First line fits beside the shortcut. The remainder continues on one more line.
fn split_option_label(label: &str, first_budget: u16, second_budget: u16) -> (String, Option<String>) {
    if first_budget == 0 || cols(label) <= first_budget {
        let shown = if first_budget == 0 {
            String::new()
        } else {
            label.to_string()
        };
        return (shown, None);
    }
    if second_budget == 0 {
        return (
            crate::render::line_utils::truncate_str(label, first_budget as usize),
            None,
        );
    }
    let mut width = 0u16;
    let mut line1_end = 0usize;
    let mut pos = 0usize;
    let mut any = false;
    while let Some((start, end)) = next_word(label, pos) {
        let word = label.get(start..end).unwrap_or("");
        let word_width = cols(word);
        let gap = u16::from(any);
        if any && width.saturating_add(gap).saturating_add(word_width) > first_budget {
            break;
        }
        if !any && word_width > first_budget {
            let head = take_columns(word, first_budget);
            if head.is_empty() {
                return (
                    crate::render::line_utils::truncate_str(label, first_budget as usize),
                    None,
                );
            }
            let cut = start + head.len();
            let first = label.get(..cut).unwrap_or("").to_string();
            let rest = label.get(cut..).unwrap_or("").trim_start();
            return (first, second_line(rest, second_budget));
        }
        width = width.saturating_add(gap).saturating_add(word_width);
        line1_end = end;
        any = true;
        pos = end;
    }
    let rest = label.get(line1_end..).unwrap_or("").trim_start();
    if rest.is_empty() {
        return (
            crate::render::line_utils::truncate_str(label, first_budget as usize),
            None,
        );
    }
    let first = label.get(..line1_end).unwrap_or("").to_string();
    (first, second_line(rest, second_budget))
}

/// Render the welcome menu rows as `label … shortcut`, padded within each row.
/// A label that does not fit before the shortcut continues on the next row.
/// Returns one Rect per item (height 2 when that label wraps) for hit-testing.
pub fn render_menu(
    area: Rect,
    buf: &mut Buffer,
    theme: &Theme,
    items: &[(&str, &str)],
    selected: Option<usize>,
    mouse_pos: Option<(u16, u16)>,
    min_width_hint: u16,
) -> Vec<Rect> {
    let label_style = Style::default()
        .fg(theme.text_primary)
        .add_modifier(Modifier::BOLD);
    let key_style = Style::default().fg(theme.gray_bright);

    let menu_width = desired_menu_width(area.height, items, min_width_hint);

    let [_, menu_centered, _] = Layout::horizontal([
        Constraint::Min(0),
        Constraint::Length(menu_width),
        Constraint::Min(0),
    ])
    .flex(Flex::Center)
    .areas(area);

    let mut rects = Vec::with_capacity(items.len());
    let mut y = menu_centered.y;
    for (i, (key, label)) in items.iter().enumerate() {
        if y >= menu_centered.y.saturating_add(menu_centered.height) {
            break;
        }

        let is_selected = selected == Some(i);
        let row_width = menu_centered.width;
        let row_right = menu_centered.x.saturating_add(row_width);
        // A zero-width row cannot hold a shortcut. Keep the index, skip the paint.
        if row_width == 0 {
            rects.push(Rect {
                x: menu_centered.x,
                y,
                width: 0,
                height: 0,
            });
            y = y.saturating_add(1);
            continue;
        }
        let key_drawn = drawn_key(key, row_width);
        let key_drawn_width = cols(&key_drawn);
        let key_x = menu_centered
            .x
            .saturating_add(row_width.saturating_sub(key_drawn_width));
        let budget = label_budget(row_width, key);
        let (mut first, mut second) = split_option_label(label, budget, row_width);
        let bottom = menu_centered.y.saturating_add(menu_centered.height);
        let items_after = items.len().saturating_sub(i.saturating_add(1)) as u16;
        // Keep later options on screen when the slot was not grown for this wrap.
        if second.is_some() && bottom.saturating_sub(y) < 2u16.saturating_add(items_after) {
            first = crate::render::line_utils::truncate_str(label, budget as usize);
            second = None;
        }
        let row_height = if second.is_some() { 2 } else { 1 };
        let hovered = mouse_pos.is_some_and(|(mx, my)| {
            my >= y && my < y.saturating_add(row_height) && mx >= menu_centered.x && mx < row_right
        });
        let band = welcome_row_bg(theme, is_selected, hovered);
        let emphasized = is_selected || hovered;
        let key_width = cols(key);
        let key_room = key_width.min(row_width);
        let label_len = cols(&first);

        let row_rect = Rect {
            x: menu_centered.x,
            y,
            width: menu_centered.width,
            height: row_height,
        };
        rects.push(row_rect);

        // Fill row background when selected or hovered, including a wrapped second line.
        if let Some(bg) = band {
            let hover_bg = Style::default().bg(bg);
            for row in y..y.saturating_add(row_height) {
                for x in menu_centered.x..row_right {
                    if let Some(cell) = buf.cell_mut((x, row)) {
                        cell.set_style(hover_bg);
                    }
                }
            }
        }

        // Label, flush with the left edge of the menu column.
        let lstyle = if let Some(bg) = band {
            label_style.bg(bg)
        } else {
            label_style
        };
        if label_len > 0 {
            buf.set_span_safe(
                menu_centered.x,
                y,
                &Span::styled(first.as_str(), lstyle),
                label_len,
            );
        }
        if let Some(rest) = second.as_deref() {
            let rest_len = cols(rest);
            if rest_len > 0 {
                buf.set_span_safe(
                    menu_centered.x,
                    y.saturating_add(1),
                    &Span::styled(rest, lstyle),
                    rest_len,
                );
            }
        }

        // Key shortcut flush with the right edge of the menu column.
        let kstyle = if let Some(bg) = band {
            key_style.bg(bg)
        } else {
            key_style
        };
        if key_drawn_width > 0 {
            buf.set_span_safe(
                key_x,
                y,
                &Span::styled(key_drawn.as_str(), kstyle),
                key_drawn_width,
            );
        }

        // Restyle the [x] dismiss control (for the import row). A clipped key no longer holds it.
        if key_room == key_width
            && let Some(x_offset) = key.rfind("[x]")
        {
            let key_x_start = key_x;
            let dismiss_start = key_x_start.saturating_add(x_offset as u16);
            let dismiss_end = dismiss_start + 3;
            let mouse_on_dismiss = mouse_pos
                .is_some_and(|(mx, my)| my == y && mx >= dismiss_start && mx < dismiss_end);
            let dismiss_color = if mouse_on_dismiss {
                theme.text_primary
            } else {
                theme.gray_bright
            };
            let dismiss_style = if let Some(bg) = band {
                Style::default()
                    .fg(dismiss_color)
                    .bg(bg)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default()
                    .fg(dismiss_color)
                    .add_modifier(Modifier::BOLD)
            };
            for (offset, ch) in "[x]".chars().enumerate() {
                let col = dismiss_start + offset as u16;
                if let Some(cell) = buf.cell_mut((col, y)) {
                    cell.set_char(ch);
                    cell.set_style(dismiss_style);
                }
            }
        }

        // Terminal theme (Reset band slots): the selection/hover cue is
        // reverse video; the row is all default-fg text so it inverts
        // uniformly. RGB themes keep their bg_highlight band.
        if emphasized && theme.is_bandless() {
            buf.set_style(row_rect, Style::default().add_modifier(Modifier::REVERSED));
        }

        y = y.saturating_add(row_height);
    }

    rects
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::buffer::Buffer;

    fn channel_sum(color: Color) -> i32 {
        let Color::Rgb(r, g, b) = color else {
            panic!("welcome band must stay rgb, got {color:?}");
        };
        i32::from(r) + i32::from(g) + i32::from(b)
    }

    #[test]
    #[serial_test::serial]
    fn light_welcome_rows_use_lighter_selection_and_hover() {
        let _guard = crate::theme::cache::pin_theme();
        crate::theme::cache::set_terminal_native_lock(false);
        crate::theme::cache::set(crate::theme::ThemeKind::GrokDay);
        let theme = Theme::current();
        assert!(!theme.is_dark());
        let source = Theme::grokday();
        let area = Rect::new(0, 0, 40, 4);
        let items = [("a", "Resume"), ("b", "Quit"), ("c", "New")];
        let mut buf = Buffer::empty(area);
        render_menu(
            area,
            &mut buf,
            &theme,
            &items,
            Some(0),
            Some((20, 1)),
            0,
        );
        let selected = buf.cell((20, 0)).expect("selected row").bg;
        let hovered = buf.cell((20, 1)).expect("hovered row").bg;
        let idle = buf.cell((20, 2)).expect("idle row").bg;
        assert!(
            channel_sum(selected) > channel_sum(source.bg_highlight),
            "selection {selected:?} should be lighter than {:?}",
            source.bg_highlight
        );
        assert!(
            channel_sum(hovered) > channel_sum(source.bg_hover),
            "hover {hovered:?} should be lighter than {:?}",
            source.bg_hover
        );
        assert_ne!(selected, hovered);
        assert_ne!(idle, selected);
        assert_ne!(idle, hovered);

        crate::theme::cache::set(crate::theme::ThemeKind::TokyoNight);
        let dark = Theme::current();
        assert!(dark.is_dark());
        let mut buf = Buffer::empty(area);
        render_menu(area, &mut buf, &dark, &items, Some(0), None, 0);
        assert_eq!(buf.cell((20, 0)).expect("dark selected").bg, dark.bg_highlight);
    }

    fn row_string(buf: &Buffer, y: u16) -> String {
        let width = buf.area().width;
        let mut out = String::new();
        for x in 0..width {
            if let Some(cell) = buf.cell((x, y)) {
                out.push_str(cell.symbol());
            }
        }
        out
    }

    #[test]
    fn long_option_label_wraps_onto_a_second_line() {
        let theme = Theme::grokday();
        let label = "Login with Northwind Trading Company";
        let items = [("l", label), ("q", "Quit")];
        // Column clamps to 24. Budget beside "l" is 22, so "Trading Company" wraps.
        let area = Rect::new(0, 0, 24, 4);
        let mut buf = Buffer::empty(area);
        let rects = render_menu(area, &mut buf, &theme, &items, None, Some((2, 1)), 0);
        assert_eq!(rects.len(), 2);
        let login = rects.first().expect("login option");
        let quit = rects.get(1).expect("quit option");
        assert_eq!(login.height, 2, "wrapped option covers both rows");
        assert_eq!(login.y, 0);
        assert_eq!(quit.y, 2);
        assert_eq!(quit.height, 1);
        let row0 = row_string(&buf, 0);
        let row1 = row_string(&buf, 1);
        let row2 = row_string(&buf, 2);
        assert!(
            row0.contains("Login with Northwind"),
            "first row keeps the prefix: {row0:?}"
        );
        assert!(
            !row0.contains("Company"),
            "overflow leaves the first row: {row0:?}"
        );
        assert!(
            row0.trim_end().ends_with('l'),
            "shortcut stays on the first row: {row0:?}"
        );
        assert!(
            row1.contains("Trading Company"),
            "second row shows the rest: {row1:?}"
        );
        assert!(
            !row1.trim_end().ends_with('l'),
            "shortcut is not repeated: {row1:?}"
        );
        assert!(row2.contains("Quit"), "{row2:?}");
        assert!(row2.trim_end().ends_with('q'), "{row2:?}");
        let hovered = buf.cell((2, 1)).expect("wrap row").bg;
        let idle = buf.cell((2, 2)).expect("quit row").bg;
        assert_ne!(hovered, idle, "the second line is part of the option hit target");
    }
}
