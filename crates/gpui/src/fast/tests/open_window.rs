//! Opening a window from inside an app update (P-G): the executor task cannot
//! complete its first poll there, and `open_window_now` can.

use futures::FutureExt as _;

use crate::{
    AppContext as _, Context, IntoElement, Render, Styled as _, TestAppContext, Window,
    WindowOptions, div, px,
};

struct Empty;

impl Render for Empty {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().w(px(100.)).h(px(100.))
    }
}

/// Inside a window update the app is borrowed, so the spawned task cannot run:
/// polling it once returns `None`. That is the panic this entry removes.
#[crate::test]
fn the_executor_task_stays_pending_inside_an_update(cx: &mut TestAppContext) {
    let window = cx.add_window(|_, _| Empty);
    let mut pending = false;
    cx.update(|cx| {
        window
            .update(cx, |_, _, cx| {
                let task = cx.open_window(WindowOptions::default(), |_, cx| cx.new(|_| Empty));
                pending = task.now_or_never().is_none();
            })
            .unwrap();
    });
    assert!(pending, "a spawned open cannot complete inside an update");
}

/// The sync entry builds the window in place and returns its handle.
#[crate::test]
fn open_window_now_opens_inside_an_update(cx: &mut TestAppContext) {
    let window = cx.add_window(|_, _| Empty);
    let before = cx.update(|cx| cx.windows().len());
    let opened = cx.update(|cx| {
        window
            .update(cx, |_, _, cx| {
                cx.open_window_now(WindowOptions::default(), |_, cx| cx.new(|_| Empty))
            })
            .unwrap()
    });
    let opened = opened.expect("the window opens");
    assert_ne!(opened.window_id(), window.window_id());
    assert_eq!(
        cx.update(|cx| cx.windows().len()),
        before + 1,
        "the new window is in the app"
    );
}
