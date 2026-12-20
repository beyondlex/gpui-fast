//! Keystroke classification gpui-fast adds, kept out of upstream's
//! `platform/keystroke.rs`.

use crate::Keystroke;

impl Keystroke {
    /// Whether this is an unmodified printable keystroke — a character the
    /// user typed, carrying nothing but shift (a capital). These belong to the
    /// focused text input whenever one accepts text: binding dispatch has no
    /// claim on a character nobody bound, but list-navigation letters (j/k…)
    /// are bound conditionally in every window, and without this
    /// classification they would eat the character instead of letting the
    /// focused element type it.
    pub fn is_unmodified_printable(&self) -> bool {
        self.key_char
            .as_ref()
            .is_some_and(|key_char| key_char.chars().all(|c| !c.is_control()))
            && !self.modifiers.control
            && !self.modifiers.platform
            && !self.modifiers.alt
            && !self.modifiers.function
    }
}
