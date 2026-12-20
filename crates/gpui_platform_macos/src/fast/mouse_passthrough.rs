//! A window that lets mouse events through to the window below it.
//!
//! Toasts and notifications float above the app without being interactive:
//! clicks land on whatever is underneath, and the window never takes key or
//! main status. The AppKit calls stay at the call site (`setIgnoresMouseEvents:`
//! and `setAcceptsMouseMovedEvents:`); this module owns the decisions they are
//! made from, so the hooks in `window.rs` stay one line each.

/// Whether a window may join the user's tab group: transient chrome (popups,
/// passthrough windows) never does.
pub(crate) fn allows_automatic_tabbing(
    tabbing_identifier_is_set: bool,
    mouse_passthrough: bool,
) -> bool {
    tabbing_identifier_is_set && !mouse_passthrough
}

/// Whether the window ignores mouse events, so clicks reach the window below.
pub(crate) fn ignores_mouse_events(mouse_passthrough: bool) -> bool {
    mouse_passthrough
}

/// Whether the window wants mouse-moved events and a tracking area. A
/// passthrough window gets neither, so AppKit sends its events on.
pub(crate) fn tracks_mouse(mouse_passthrough: bool) -> bool {
    !mouse_passthrough
}

/// Whether an opened window may become key: a passthrough window only orders
/// itself front.
pub(crate) fn wants_key(focus: bool, mouse_passthrough: bool) -> bool {
    focus && !mouse_passthrough
}

#[cfg(test)]
mod tests {
    use super::{allows_automatic_tabbing, ignores_mouse_events, tracks_mouse, wants_key};

    #[test]
    fn a_passthrough_window_never_tabs_tracks_or_takes_key() {
        assert!(!allows_automatic_tabbing(true, true));
        assert!(ignores_mouse_events(true));
        assert!(!tracks_mouse(true));
        assert!(!wants_key(true, true));
        // Ordering a passthrough window front is still allowed.
        assert!(!wants_key(false, true));
    }

    #[test]
    fn an_interactive_window_behaves_as_before() {
        assert!(allows_automatic_tabbing(true, false));
        assert!(!allows_automatic_tabbing(false, false));
        assert!(!ignores_mouse_events(false));
        assert!(tracks_mouse(false));
        assert!(wants_key(true, false));
        assert!(!wants_key(false, false));
    }
}
