use gpui::{Context, IntoElement, ParentElement, Render, Window, div};

pub struct FallbackView;

impl Render for FallbackView {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div().child("View not implemented.")
    }
}
