use gpui::{App, AppContext, Bounds, WindowBounds, WindowOptions, px, size};
use litecord_assets::{Assets, FontAssets};

mod gateway;
mod shell;
mod view;

mod api;
mod session;

use litecord_comp::{Root, TitleBar};
use shell::*;

use crate::session::has_active_session;

fn main() {
    let app = gpui_platform::application().with_assets(Assets);

    app.run(move |cx: &mut App| {
        litecord_comp::init(cx);
        FontAssets::load_all(cx);
        let has_session = has_active_session().unwrap_or(false);

        let window_options = WindowOptions {
            titlebar: Some(TitleBar::title_bar_options()),
            window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                None,
                size(px(1280.), px(800.)),
                cx,
            ))),
            ..Default::default()
        };

        cx.open_window(window_options, |window, cx| {
            let shell = cx.new(|cx| {
                if has_session {
                    AppShell::new_with_pin_prompt(window, cx)
                } else {
                    AppShell::new(window, cx)
                }
            });
            cx.new(|cx| Root::new(shell, window, cx))
        })
        .expect("Failed to open window");

        cx.activate(true);
    });
}
