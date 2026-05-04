use gpui::{
    AnyView, App, Context, Entity, InteractiveElement, IntoElement, KeyBinding, ParentElement, Render, StyleRefinement,
    Styled, WeakFocusHandle, Window, actions, div,
};

use crate::{ActiveTheme as _, InputState, StyledExt as _};

actions!(root, [TabFocus, TabFocusPrev]);

pub fn init(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("tab", TabFocus, None),
        KeyBinding::new("shift-tab", TabFocusPrev, None),
    ]);
}

pub struct Root {
    style: StyleRefinement,
    view: AnyView,
    pub(super) focused_input: Option<Entity<InputState>>,
    pending_focus_restore: Option<WeakFocusHandle>,
}

impl Root {
    pub fn new(view: impl Into<AnyView>, _window: &mut Window, _cx: &mut Context<Self>) -> Self {
        Self {
            style: StyleRefinement::default(),
            view: view.into(),
            focused_input: None,
            pending_focus_restore: None,
        }
    }

    pub fn update<F, R>(window: &mut Window, cx: &mut App, f: F) -> R
    where
        F: FnOnce(&mut Self, &mut Window, &mut Context<Self>) -> R,
    {
        let root = window
            .root::<Root>()
            .flatten()
            .expect("BUG: window root should be Root");
        root.update(cx, |root, cx| f(root, window, cx))
    }

    pub fn read<'a>(window: &'a Window, cx: &'a App) -> &'a Self {
        window
            .root::<Root>()
            .expect("window root should be Root")
            .unwrap()
            .read(cx)
    }

    fn on_tab(&mut self, _: &TabFocus, window: &mut Window, cx: &mut Context<Self>) {
        window.focus_next(cx);
    }

    fn on_tab_prev(&mut self, _: &TabFocusPrev, window: &mut Window, cx: &mut Context<Self>) {
        window.focus_prev(cx);
    }
}

impl Styled for Root {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl Render for Root {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        window.set_rem_size(cx.theme().font_size);
        div()
            .id("root")
            .on_action(cx.listener(Self::on_tab))
            .on_action(cx.listener(Self::on_tab_prev))
            .relative()
            .size_full()
            .font_family(cx.theme().font_family.clone())
            .bg(cx.theme().background)
            .text_color(cx.theme().foreground)
            .refine_style(&self.style)
            .child(self.view.clone())
    }
}
