//! Opening a window from code that already holds the app.
//!
//! Upstream's `App::open_window` spawns the request on the foreground executor
//! and returns a task. The spawned future takes a mutable borrow of the app
//! through `AsyncApp::update`, and the caller's own update holds that borrow
//! for as long as it runs. So a caller inside a window update — a listener that
//! opens a popup, a test driving a view — can never complete the task on its
//! first poll: it waits for an executor that cannot run until the caller
//! returns, and a caller that polls once and unwraps panics.
//!
//! [`open`] is the same request with the executor hop removed. Inside an app
//! borrow the window is built in place and the handle comes back; outside one
//! the request still goes through the executor, where the task completes on its
//! first poll.

use anyhow::Result;

use crate::{App, Entity, Render, Window, WindowHandle, WindowOptions};
use gpui_util::ResultExt as _;

/// Opens a window and returns its handle without waiting for the executor.
///
/// This is upstream's `open_window_sync`, public. It is safe to call from
/// anywhere the app is held: a window update, a listener, a test.
///
/// Callers that must not build the window re-entrantly keep using
/// `App::open_window` and await its task.
pub fn open<V: 'static + Render>(
    cx: &mut App,
    options: WindowOptions,
    build_root_view: impl FnOnce(&mut Window, &mut App) -> Entity<V>,
) -> Result<WindowHandle<V>> {
    open_sync(cx, options, build_root_view)
}

/// The body of upstream's `open_window_sync`, moved here whole: build the root
/// view, draw the window once, and hand it to the app.
pub(crate) fn open_sync<V: 'static + Render>(
    cx: &mut App,
    options: WindowOptions,
    build_root_view: impl FnOnce(&mut Window, &mut App) -> Entity<V>,
) -> Result<WindowHandle<V>> {
    cx.update(|cx| {
        // The request may have waited in the executor while the app quit.
        if cx.quitting {
            anyhow::bail!("app is quitting");
        }
        let id = cx.windows.insert(None);
        let handle = WindowHandle::new(id);
        match Window::new(handle.into(), options, cx) {
            Ok(mut window) => {
                cx.window_update_stack.push(crate::WindowUpdateEntry {
                    window_id: id,
                    display_id: window.display_id(),
                    pending_image_drops: Vec::new(),
                });
                let root_view = build_root_view(&mut window, cx);
                if let Some(entry) = cx.window_update_stack.pop() {
                    for image in entry.pending_image_drops {
                        window.drop_image(image).log_err();
                    }
                }
                window.root.replace(root_view.into());
                window.defer(cx, |window: &mut Window, cx| window.appearance_changed(cx));

                // allow a window to draw at least once before returning
                // this didn't cause any issues on non windows platforms as it seems we always won the race to on_request_frame
                // on windows we quite frequently lose the race and return a window that has never rendered, which leads to a crash
                // where DispatchTree::root_node_id asserts on empty nodes
                let clear = window.draw(cx);
                clear.clear(cx);

                cx.window_handles.insert(id, window.handle);
                cx.windows.get_mut(id).unwrap().replace(Box::new(window));
                Ok(handle)
            }
            Err(e) => {
                cx.windows.remove(id);
                Err(e)
            }
        }
    })
}
