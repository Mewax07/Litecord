use crate::{
    api::SessionManager,
    view::{FallbackView, LoginEvent, LoginView, MainView},
};
use gpui::{AnyView, AppContext, Context, Entity, IntoElement, ParentElement, Render, Styled, Window, div};

enum Screen {
    Login(Entity<LoginView>),
    Main(Entity<MainView>),
    None,
}

pub struct AppShell {
    screen: Screen,
    session_manager: SessionManager,
}

impl AppShell {
    fn subscribe_login(login_view: &Entity<LoginView>, cx: &mut Context<Self>) {
        cx.subscribe(login_view, |shell: &mut AppShell, _view, event, cx| {
            let LoginEvent::Authenticated { session, pin: _ } = event;
            shell.session_manager.add(session.clone());
            let main_view = cx.new(|cx| MainView::new(shell.session_manager.clone(), cx));
            shell.screen = Screen::Main(main_view);
            cx.notify();
        })
        .detach();
    }

    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let session_manager = SessionManager::new();
        let login_view = cx.new(|cx| LoginView::new(window, cx));
        Self::subscribe_login(&login_view, cx);
        Self {
            screen: Screen::Login(login_view),
            session_manager,
        }
    }

    pub fn new_with_pin_prompt(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let session_manager = SessionManager::new();
        let login_view = cx.new(|cx| LoginView::new_with_active_session(window, cx));
        Self::subscribe_login(&login_view, cx);
        Self {
            screen: Screen::Login(login_view),
            session_manager,
        }
    }
}

impl Render for AppShell {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().w_full().h_full().child(match &self.screen {
            Screen::Login(view) => AnyView::from(view.clone()),
            Screen::Main(view) => AnyView::from(view.clone()),
            Screen::None => AnyView::from(cx.new(|_| FallbackView {})),
        })
    }
}
