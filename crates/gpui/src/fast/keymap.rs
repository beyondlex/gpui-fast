//! Keymap depth model: a conditional binding strictly outranks an
//! unconditional one.
//!
//! Upstream's `binding_enabled` returns the whole context stack's depth for an
//! unconditional binding. `depth_of` can only return the same stack length, so
//! the two can tie, and a tie falls back to registration order. In practice an
//! unconditional binding registered first can never be beaten by a conditional
//! binding on a deeper context, which is backwards: the more specific
//! binding should win no matter which was registered first.
//!
//! Returning the root depth `Some(0)` for an unconditional binding makes a
//! conditional match at any deeper position win strictly, independent of
//! registration order.

use crate::KeyBinding;

/// The depth at which `binding` competes for dispatch: a conditional binding
/// matches at the deepest stack position its predicate covers, while an
/// unconditional binding competes at the root.
///
/// A conditional match therefore strictly outranks an unconditional one no
/// matter which was registered first. Without this, an unconditional binding
/// claimed the whole stack's depth and conditional bindings could never win by
/// depth, only by registration order.
pub(crate) fn binding_depth(
    binding: &KeyBinding,
    contexts: &[crate::KeyContext],
) -> Option<usize> {
    if let Some(predicate) = &binding.context_predicate {
        predicate.depth_of(contexts)
    } else {
        Some(0)
    }
}
