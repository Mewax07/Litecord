use gpui::{Context, IntoElement, ParentElement, Render, Styled, Window, div};
use litecord_comp::body;

pub struct FallbackView;

impl Render for FallbackView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let arch = div()
            .flex()
            .size_full()
            .items_center()
            .justify_center()
            .text_xl()
            .child("View not implemented.");

        body(arch, "Litecord - Discord alternative low RAM", cx)
    }
}
