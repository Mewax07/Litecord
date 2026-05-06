use gpui::App;

pub mod actions;
pub mod animation;
pub mod event;
pub mod history;
pub mod styled;
pub mod theme;

pub mod collapsible;
pub mod geometry;
pub mod root;

pub mod avatar;
pub mod button;
pub mod icon;
pub mod input;
pub mod label;
pub mod sidebar;
pub mod title_bar;

pub use actions::*;
pub use animation::*;
pub use event::*;
pub use history::*;
pub use styled::*;
pub use theme::*;

pub use geometry::*;
pub use root::*;

pub use avatar::*;
pub use button::*;
pub use icon::*;
pub use input::*;
pub use label::*;
pub use sidebar::*;
pub use title_bar::*;

pub fn init(cx: &mut App) {
    theme::init(cx);
    root::init(cx);
    input::state::init(cx);
}
