//! Headless keystroke dispatch with text-input priority, for `Window` and
//! `VisualTestContext` (P-C).
//!
//! [`Window::dispatch_keystroke`] sends a keystroke the way the platform
//! keydown path does; the text-input variant marks the key as preferring the
//! focused input, so headless tests can exercise the P-C rule without a real
//! event loop.

#[cfg(any(test, feature = "test-support"))]
use crate::VisualTestContext;
use crate::{App, Keystroke, PlatformInput, Window};

impl Window {
    /// Dispatches a keystroke as though the user had typed it, with the same
    /// text-input priority a real keyboard gives character keys: when the
    /// focused element accepts text input, keybindings are skipped and the
    /// keystroke belongs to the element. [`Self::dispatch_keystroke`] keeps
    /// the platform keydown default (bindings first).
    pub fn dispatch_keystroke_preferring_input(
        &mut self,
        keystroke: Keystroke,
        cx: &mut App,
    ) -> bool {
        let keystroke = keystroke.with_simulated_ime();
        let result = self.dispatch_event(
            PlatformInput::KeyDown(crate::KeyDownEvent {
                keystroke: keystroke.clone(),
                is_held: false,
                prefer_character_input: true,
            }),
            cx,
        );
        if !result.propagate {
            return true;
        }
        if let Some(input) = keystroke.key_char
            && let Some(mut input_handler) = self.platform_window.take_input_handler()
        {
            input_handler.dispatch_input(&input, self, cx);
            self.platform_window.set_input_handler(input_handler);
            return true;
        }
        false
    }
}

#[cfg(any(test, feature = "test-support"))]
impl VisualTestContext {
    /// [`Window::dispatch_keystroke_preferring_input`] on `window`.
    pub fn dispatch_keystroke_preferring_input(&mut self, keystroke: Keystroke) {
        self.update(|window, cx| window.dispatch_keystroke_preferring_input(keystroke, cx));
    }
}
