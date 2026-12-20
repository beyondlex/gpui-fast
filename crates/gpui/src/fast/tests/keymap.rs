//! Tests of `fast::keymap`'s depth model, moved here because the contract
//! replaces upstream's `test_keymap`.

use crate::keymap::Keymap;
use crate::{KeyBinding, KeyContext, Keystroke};

actions!(
    fast_keymap_tests,
    [ActionAlpha, ActionBeta, ActionGamma, ActionDelta,]
);

/// Moved from upstream's `test_keymap`: an unconditional binding competes at
/// the root (`Some(0)`), while a conditional one keeps its predicate depth.
#[test]
fn test_keymap_depth_model() {
    let bindings = [
        KeyBinding::new("ctrl-a", ActionAlpha {}, None),
        KeyBinding::new("ctrl-a", ActionBeta {}, Some("pane")),
        KeyBinding::new("ctrl-a", ActionGamma {}, Some("editor && mode==full")),
    ];

    let mut keymap = Keymap::default();
    keymap.add_bindings(bindings.clone());

    // global bindings are enabled in all contexts, at the root depth
    assert_eq!(keymap.binding_enabled(&bindings[0], &[]), Some(0));
    assert_eq!(
        keymap.binding_enabled(&bindings[0], &[KeyContext::parse("terminal").unwrap()]),
        Some(0)
    );

    // contextual bindings are enabled in contexts that match their predicate
    assert_eq!(
        keymap.binding_enabled(&bindings[1], &[KeyContext::parse("barf x=y").unwrap()]),
        None
    );
    assert_eq!(
        keymap.binding_enabled(&bindings[1], &[KeyContext::parse("pane x=y").unwrap()]),
        Some(1)
    );

    assert_eq!(
        keymap.binding_enabled(&bindings[2], &[KeyContext::parse("editor").unwrap()]),
        None
    );
    assert_eq!(
        keymap.binding_enabled(
            &bindings[2],
            &[KeyContext::parse("editor mode=full").unwrap()]
        ),
        Some(1)
    );
}

/// A conditional binding whose predicate matches the focused context must
/// strictly outrank an unconditional binding on the same keystroke, even when
/// the conditional was registered first. Depth decides, not registration
/// order: the unconditional binding competes at the root.
#[test]
fn test_conditional_strictly_outranks_unconditional() {
    let bindings = [
        KeyBinding::new("ctrl-a", ActionBeta {}, Some("pane")),
        KeyBinding::new("ctrl-a", ActionAlpha {}, None),
    ];

    let mut keymap = Keymap::default();
    keymap.add_bindings(bindings);

    // Inside the `pane` context the conditional wins despite registering first.
    let (result, pending) = keymap.bindings_for_input(
        &[Keystroke::parse("ctrl-a").unwrap()],
        &[KeyContext::parse("pane").unwrap()],
    );
    assert!(!pending);
    assert_eq!(result.len(), 2);
    assert!(
        result[0].action.partial_eq(&ActionBeta {}),
        "the conditional binding must outrank the unconditional one"
    );

    // Outside it the unconditional binding still fires.
    let (result, pending) = keymap.bindings_for_input(
        &[Keystroke::parse("ctrl-a").unwrap()],
        &[KeyContext::parse("barf").unwrap()],
    );
    assert!(!pending);
    assert_eq!(result.len(), 1);
    assert!(result[0].action.partial_eq(&ActionAlpha {}));
}
