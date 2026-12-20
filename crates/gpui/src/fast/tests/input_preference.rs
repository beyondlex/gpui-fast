//! Contract tests for `fast::input_preference` (P-C): an unmodified printable
//! key belongs to the focused text input, unless a multi-stroke sequence is
//! pending — that continuation must still complete its binding.

use std::cell::{Cell, RefCell};
use std::panic;
use std::rc::Rc;

use crate::{
    App, Bounds, Context, Element, ElementId, FocusHandle, GlobalElementId, InputHandler,
    InspectorElementId, InteractiveElement as _, IntoElement, KeyBinding, KeyContext, LayoutId,
    ParentElement as _, Pixels, Point, Render, Style, Styled as _, TestAppContext, UTF16Selection,
    VisualTestContext, Window,
};

#[derive(Clone)]
struct TextInputKeyView {
    focus_handle: FocusHandle,
    text: Rc<RefCell<String>>,
    action_count: Rc<Cell<usize>>,
    accepts_text_input: Rc<Cell<bool>>,
}

impl TextInputKeyView {
    fn new(cx: &mut Context<Self>) -> Self {
        Self {
            focus_handle: cx.focus_handle(),
            text: Rc::default(),
            action_count: Rc::default(),
            accepts_text_input: Rc::new(Cell::new(true)),
        }
    }
}

impl Element for TextInputKeyView {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        Some("text-input-key-view".into())
    }

    fn source_location(&self) -> Option<&'static panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        (window.request_layout(Style::default(), [], cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        window.set_focus_handle(&self.focus_handle, cx);
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        let mut key_context = KeyContext::default();
        key_context.add("Terminal");
        window.set_key_context(key_context);
        window.handle_input(&self.focus_handle, self.clone(), cx);
        let action_count = self.action_count.clone();
        window.on_action(
            std::any::TypeId::of::<TestAction>(),
            move |_, phase, _, _| {
                if phase == crate::DispatchPhase::Bubble {
                    action_count.set(action_count.get() + 1);
                }
            },
        );
    }
}

impl InputHandler for TextInputKeyView {
    fn accepts_text_input(&mut self, _: &mut Window, _: &mut App) -> bool {
        self.accepts_text_input.get()
    }

    fn selected_text_range(
        &mut self,
        _: bool,
        _: &mut Window,
        _: &mut App,
    ) -> Option<UTF16Selection> {
        None
    }

    fn marked_text_range(&mut self, _: &mut Window, _: &mut App) -> Option<std::ops::Range<usize>> {
        None
    }

    fn text_for_range(
        &mut self,
        _: std::ops::Range<usize>,
        _: &mut Option<std::ops::Range<usize>>,
        _: &mut Window,
        _: &mut App,
    ) -> Option<String> {
        None
    }

    fn replace_text_in_range(
        &mut self,
        _: Option<std::ops::Range<usize>>,
        text: &str,
        _: &mut Window,
        _: &mut App,
    ) {
        self.text.borrow_mut().push_str(text);
    }

    fn replace_and_mark_text_in_range(
        &mut self,
        _: Option<std::ops::Range<usize>>,
        text: &str,
        _: Option<std::ops::Range<usize>>,
        _: &mut Window,
        _: &mut App,
    ) {
        self.text.borrow_mut().push_str(text);
    }

    fn unmark_text(&mut self, _: &mut Window, _: &mut App) {}

    fn bounds_for_range(
        &mut self,
        _: std::ops::Range<usize>,
        _: &mut Window,
        _: &mut App,
    ) -> Option<Bounds<Pixels>> {
        None
    }

    fn character_index_for_point(
        &mut self,
        _: Point<Pixels>,
        _: &mut Window,
        _: &mut App,
    ) -> Option<usize> {
        None
    }
}

impl Render for TextInputKeyView {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        self.clone()
    }
}

fn setup_text_input_key_test(
    cx: &mut TestAppContext,
    bindings: impl IntoIterator<Item = KeyBinding>,
) -> (crate::Entity<TextInputKeyView>, &mut VisualTestContext) {
    cx.update(|cx| cx.bind_keys(bindings));
    let (view, cx) = cx.add_window_view(|_, cx| TextInputKeyView::new(cx));
    let focus_handle = cx.update(|_, cx| view.read(cx).focus_handle.clone());
    cx.update(|window, cx| {
        window.focus(&focus_handle, cx);
        window.activate_window();
    });
    cx.run_until_parked();
    (view, cx)
}

#[crate::test]
fn test_printable_key_reaches_the_focused_text_input_instead_of_its_binding(
    cx: &mut TestAppContext,
) {
    let (view, cx) =
        setup_text_input_key_test(cx, [KeyBinding::new("j", TestAction, Some("Terminal"))]);

    // The preferring-input path: a plain `j` is a character, not a binding.
    cx.dispatch_keystroke_preferring_input(crate::Keystroke::parse("j").expect("valid keystroke"));
    cx.run_until_parked();
    view.update(cx, |view, _| {
        assert_eq!(view.text.borrow().as_str(), "j");
        assert_eq!(view.action_count.get(), 0);
    });

    // Shift alone keeps it printable: capitals type.
    view.update(cx, |view, _| view.text.borrow_mut().clear());
    cx.simulate_keystrokes("shift-j");
    view.update(cx, |view, _| {
        assert_eq!(view.text.borrow().as_str(), "J");
        assert_eq!(view.action_count.get(), 0);
    });

    // The rule also covers the plain dispatch path: a platform keydown
    // carries `prefer_character_input: false`, and the character still
    // belongs to the focused input.
    cx.simulate_keystrokes("j");
    view.update(cx, |view, _| {
        assert_eq!(view.text.borrow().as_str(), "Jj");
        assert_eq!(view.action_count.get(), 0);
    });
}

#[crate::test]
fn test_non_printable_keys_stay_with_bindings(cx: &mut TestAppContext) {
    let (view, cx) = setup_text_input_key_test(
        cx,
        [
            KeyBinding::new("enter", TestAction, Some("Terminal")),
            KeyBinding::new("tab", TestAction, Some("Terminal")),
            KeyBinding::new("ctrl-j", TestAction, Some("Terminal")),
        ],
    );

    // `enter` and `tab` carry control characters: not printable.
    cx.simulate_keystrokes("enter tab");
    // A control-modified key is never a typed character.
    cx.simulate_keystrokes("ctrl-j");
    view.update(cx, |view, _| {
        assert_eq!(view.text.borrow().as_str(), "");
        assert_eq!(view.action_count.get(), 3);
    });
}

#[crate::test]
fn test_pending_chord_outranks_a_printable_key(cx: &mut TestAppContext) {
    let (view, cx) = setup_text_input_key_test(
        cx,
        [KeyBinding::new("ctrl-x k", TestAction, Some("Terminal"))],
    );

    // `ctrl-x` starts a chord; the trailing `k` must complete the binding
    // rather than type into the focused input.
    cx.simulate_keystrokes("ctrl-x");
    cx.simulate_keystrokes("k");
    view.update(cx, |view, _| {
        assert_eq!(view.text.borrow().as_str(), "");
        assert_eq!(view.action_count.get(), 1);
    });
    cx.update(|window, _| assert!(!window.has_pending_keystrokes()));

    // With no chord pending the same `k` is a character again.
    cx.simulate_keystrokes("k");
    view.update(cx, |view, _| {
        assert_eq!(view.text.borrow().as_str(), "k");
        assert_eq!(view.action_count.get(), 1);
    });
}

#[crate::test]
fn test_printable_key_falls_back_to_bindings_without_a_text_input(cx: &mut TestAppContext) {
    let (view, cx) =
        setup_text_input_key_test(cx, [KeyBinding::new("j", TestAction, Some("Terminal"))]);

    view.update(cx, |view, _| view.accepts_text_input.set(false));
    cx.simulate_keystrokes("j");
    view.update(cx, |view, _| {
        assert_eq!(view.text.borrow().as_str(), "");
        assert_eq!(view.action_count.get(), 1);
    });
}

actions!(input_preference_test, [TestAction]);
