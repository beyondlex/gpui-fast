//! A test builds its selector at runtime (P-F): `debug_bounds` takes any
//! `&str`, so a `format!` of the item under test needs no `Box::leak`.

use crate::{
    Context, InteractiveElement as _, IntoElement, ParentElement as _, Render, Styled as _,
    TestAppContext, Window, div, px,
};

struct SelectorView {
    index: usize,
}

impl Render for SelectorView {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let selector = format!("row-{}", self.index);
        div()
            .w(px(120.))
            .h(px(40.))
            .debug_selector(move || selector)
    }
}

#[crate::test]
fn a_formatted_selector_finds_the_element(cx: &mut TestAppContext) {
    let index = 7;
    let (_, cx) = cx.add_window_view(|_, _| SelectorView { index });
    cx.update(|window, _| window.refresh());
    cx.run_until_parked();

    let selector = format!("row-{index}");
    let bounds = cx
        .debug_bounds(&selector)
        .expect("the formatted selector is recorded");
    assert_eq!(bounds.size.width, px(120.));
    assert_eq!(bounds.size.height, px(40.));

    // A selector nothing drew stays absent, rather than panicking.
    assert!(cx.debug_bounds(&format!("row-{}", index + 1)).is_none());
}
