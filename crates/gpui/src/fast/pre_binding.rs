//! Focus-path key claims that run before binding dispatch.
//!
//! Upstream consults `App::intercept_keystrokes` ahead of the keymap, which
//! means an application with several text-input modes has to enumerate every
//! window root type in one global chain. A vim engine's dynamic chords make
//! that worse: they must see the raw key before `dispatch_key` can put a
//! `g g`-style binding into pending.
//!
//! A dispatch node now carries a pre-binding key handler, declared through
//! [`InteractiveElement::on_pre_binding_key`] or
//! [`Window::set_pre_binding_key_handler`]. `dispatch_key_event` asks the
//! nodes on the focus dispatch path deepest-first, after the App interceptors
//! and before the keymap; a `true` return stops propagation without starting a
//! pending sequence. Nodes off the focus path are never consulted.

use std::any::Any;
use std::rc::Rc;

use smallvec::SmallVec;

use crate::key_dispatch::DispatchNodeId;
use crate::{App, InputPreference, KeyDownEvent, Keystroke, Window};

/// A hook attached to a node on the focus dispatch path. It runs after the App
/// keystroke interceptors but *before* the keymap is consulted, so the node can
/// claim every key of an input mode (text entry, a vim engine's dynamic chords,
/// a modal dialog) without a binding eating it first. Returning `true` consumes
/// the keystroke; no pending multi-stroke sequence is started for it.
#[derive(Clone, Default)]
pub(crate) struct Handler(Option<Rc<dyn Fn(&Keystroke, &mut Window, &mut App) -> bool>>);

impl Handler {
    /// A handler that claims nothing (the default for every node).
    pub(crate) fn none() -> Self {
        Self(None)
    }

    /// Wraps a claim function.
    pub(crate) fn new(f: impl Fn(&Keystroke, &mut Window, &mut App) -> bool + 'static) -> Self {
        Self(Some(Rc::new(f)))
    }

    /// Takes the handler out, leaving `None`, so it paints only once per frame.
    pub(crate) fn take(&mut self) -> Self {
        std::mem::take(self)
    }

    /// Runs the handler, if any. `true` means the keystroke was claimed.
    pub(crate) fn call(&self, keystroke: &Keystroke, window: &mut Window, cx: &mut App) -> bool {
        match &self.0 {
            Some(f) => f(keystroke, window, cx),
            None => false,
        }
    }
}

impl Window {
    /// Claims keys before any binding is matched, for the element currently
    /// being painted. The handler only runs when that element is on the focus
    /// dispatch path, and it is consulted deepest-first (the focused node wins
    /// over its ancestors). See
    /// [`InteractiveElement::on_pre_binding_key`](crate::InteractiveElement::on_pre_binding_key)
    /// for the fluent API.
    ///
    /// This is the focus-scoped counterpart of [`App::intercept_keystrokes`]:
    /// an input mode declares its claim on its own element instead of a global
    /// interceptor having to enumerate every window's root type. Returning
    /// `true` consumes the keystroke before bindings and before a pending
    /// multi-stroke sequence can be started.
    pub fn set_pre_binding_key_handler(
        &mut self,
        handler: impl Fn(&Keystroke, &mut Window, &mut App) -> bool + 'static,
    ) {
        self.invalidator.debug_assert_paint();
        crate::fast::pre_binding::set_handler(self, Handler::new(handler));
    }

    /// Asks the nodes on the focus dispatch path, deepest first, whether they
    /// claim this keystroke before bindings are consulted, and finishes the
    /// event if one does. Modifier-release events are not real key presses and
    /// never reach these handlers.
    pub(crate) fn claim_pre_binding_key(
        &mut self,
        event: &dyn Any,
        keystroke: &Keystroke,
        input_preference: InputPreference,
        dispatch_path: &SmallVec<[DispatchNodeId; 32]>,
        cx: &mut App,
    ) -> bool {
        if event.downcast_ref::<KeyDownEvent>().is_none() {
            return false;
        }
        for node_id in dispatch_path.iter().rev() {
            let handler = self
                .rendered_frame
                .dispatch_tree
                .node(*node_id)
                .pre_binding_key_handler
                .clone();
            if handler.call(keystroke, self, cx) {
                cx.stop_propagation();
                self.finish_dispatch_key_event(
                    event,
                    Some(keystroke),
                    input_preference,
                    dispatch_path.clone(),
                    self.context_stack(),
                    cx,
                );
                return true;
            }
        }
        false
    }
}

/// Attaches `handler` to the element currently being painted, for dispatch
/// time. Called from the one-line hook in `Interactivity`'s keyboard painting.
pub(crate) fn set_handler(window: &mut Window, handler: Handler) {
    crate::key_dispatch::DispatchTree::set_pre_binding_key_handler(
        &mut window.next_frame.dispatch_tree,
        handler,
    );
}

/// Hands the element's pending handler (if any) to the window, clearing it so
/// it paints once per frame.
pub(crate) fn paint_handler(window: &mut Window, handler: &mut Handler) {
    set_handler(window, handler.take());
}

impl crate::key_dispatch::DispatchTree {
    /// Attaches a pre-binding key claim to the element currently being
    /// painted. Only elements on the focus dispatch path are consulted at
    /// dispatch time.
    pub(crate) fn set_pre_binding_key_handler(&mut self, handler: Handler) {
        self.active_node().pre_binding_key_handler = handler;
    }
}
