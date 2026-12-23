//! Whether `webbrowser::open` would show a window the user can see.

use std::ffi::OsString;

/// A Linux machine with neither `DISPLAY` nor `WAYLAND_DISPLAY` cannot show a
/// browser window. Opening one anyway starts a process the user never sees.
/// Other platforms still try.
pub(crate) fn can_show_a_browser_window() -> bool {
    can_show_a_browser_window_with(
        std::env::var_os("DISPLAY"),
        std::env::var_os("WAYLAND_DISPLAY"),
    )
}

pub(crate) fn can_show_a_browser_window_with(
    display: Option<OsString>,
    wayland: Option<OsString>,
) -> bool {
    #[cfg(target_os = "linux")]
    {
        nonempty(display) || nonempty(wayland)
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = (display, wayland);
        true
    }
}

#[cfg(target_os = "linux")]
fn nonempty(value: Option<OsString>) -> bool {
    value.is_some_and(|text| !text.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn linux_without_a_display_does_not_open_a_browser() {
        let shown = can_show_a_browser_window_with(None, None);
        let blank = can_show_a_browser_window_with(Some(OsString::new()), Some(OsString::new()));
        if cfg!(target_os = "linux") {
            assert!(!shown);
            assert!(!blank);
        } else {
            assert!(shown);
            assert!(blank);
        }
    }

    #[test]
    fn a_display_or_wayland_socket_still_opens_a_browser() {
        assert!(can_show_a_browser_window_with(Some(":0".into()), None));
        assert!(can_show_a_browser_window_with(
            None,
            Some("wayland-0".into())
        ));
    }
}
