//! Whether a keystroke belongs to the focused text input or to the keymap,
//! gpui-fast's P-C rule (the unmodified-printable branch).
//!
//! Upstream lets a typed character reach binding dispatch first; a window with
//! conditional letter bindings (j/k…) would then eat the character the user is
//! typing into the focused field. An unmodified printable key whose focus
//! accepts text belongs to the element instead, unless a multi-stroke sequence
//! is pending (that continuation must complete the binding, so `ctrl-x k`
//! still fires).

use std::any::Any;

use crate::{App, InputPreference, KeyDownEvent, Window};

impl Window {
    /// [`preference`] for the pending state as it stands now.
    pub(crate) fn input_preference(&mut self, event: &dyn Any, cx: &mut App) -> InputPreference {
        let had_pending = self.has_pending_keystrokes();
        preference(self, event, had_pending, cx)
    }
}

/// Whether `event` prefers the focused text input over keybindings: the
/// platform's AltGr-style flag, or an unmodified printable key with no
/// pending chord whose focus accepts text.
///
/// `had_pending` is snapshotted by the caller before dispatch consumes the
/// pending keystrokes: the continuation of a chord (`ctrl-x k`) must still be
/// recognized as that chord's tail, not as a typed character.
pub(crate) fn preference(
    window: &mut Window,
    event: &dyn Any,
    had_pending: bool,
    cx: &mut App,
) -> InputPreference {
    let prefer_character_input =
        event
            .downcast_ref::<KeyDownEvent>()
            .is_some_and(|key_down_event| {
                key_down_event.prefer_character_input
                    || (key_down_event.keystroke.is_unmodified_printable() && !had_pending)
            });
    if !prefer_character_input {
        return InputPreference::KeyBindings;
    }
    let Some(mut input_handler) = window.platform_window.take_input_handler() else {
        return InputPreference::KeyBindings;
    };
    let accepts_text_input = input_handler.accepts_text_input(window, cx);
    window.platform_window.set_input_handler(input_handler);
    if accepts_text_input {
        InputPreference::CharacterInput
    } else {
        InputPreference::KeyBindings
    }
}
