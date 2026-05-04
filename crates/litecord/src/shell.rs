use gpui::{AnyView, AppContext, Context, Entity, IntoElement, ParentElement, Render, Styled, Window, div};

use crate::{
    api::SessionManager,
    view::{FallbackView, LoginView},
};

enum Screen {
    Login(Entity<LoginView>),
    PinPrompt(Entity<LoginView>),
    None,
}

pub struct AppShell {
    screen: Screen,
    session_manager: SessionManager,
}

impl AppShell {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let login_view = cx.new(|cx| LoginView::new(window, cx));

        Self {
            screen: Screen::Login(login_view),
            session_manager: SessionManager::new(),
        }
    }

    pub fn new_with_pin_prompt(window: &mut Window, cx: &mut Context<Self>) -> Self {
        // let prompt_view = cx.new(|cx| LoginView::new(window, cx));

        Self {
            // screen: Screen::PinPrompt(prompt_view),
            screen: Screen::None,
            session_manager: SessionManager::new(),
        }
    }
}

impl Render for AppShell {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().w_full().h_full().child(match &self.screen {
            Screen::Login(view) => AnyView::from(view.clone()),
            Screen::PinPrompt(view) => AnyView::from(view.clone()),
            Screen::None => AnyView::from(cx.new(|_| FallbackView {})),
        })
    }
}
