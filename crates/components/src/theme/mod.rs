use std::{
    ops::{Deref, DerefMut},
    rc::Rc,
};

use gpui::{App, Global, Hsla, Pixels, SharedString, Window, WindowAppearance, px};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

pub mod colors;
pub mod registry;
pub mod schema;
pub mod theme_color;

pub use colors::*;
pub use registry::*;
pub use schema::*;
pub use theme_color::*;

pub fn init(cx: &mut App) {
    ThemeRegistry::init(cx);
    Theme::change(ThemeMode::Dark, None, cx);
    Theme::sync_scrollbar_appearance(cx);
}

pub trait ActiveTheme {
    fn theme(&self) -> &Theme;
}

impl ActiveTheme for App {
    #[inline(always)]
    fn theme(&self) -> &Theme {
        Theme::global(self)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct Theme {
    pub colors: ThemeColor,
    #[serde(skip)]
    pub light_theme: Rc<ThemeConfig>,
    #[serde(skip)]
    pub dark_theme: Rc<ThemeConfig>,
    pub mode: ThemeMode,
    pub font_family: SharedString,
    pub font_size: Pixels,
    pub mono_font_family: SharedString,
    pub mono_font_size: Pixels,
    pub radius: Pixels,
    pub radius_lg: Pixels,
    pub shadow: bool,
    pub transparent: Hsla,
}

impl Default for Theme {
    fn default() -> Self {
        Self::from_colors(&ThemeColor::default())
    }
}

impl Deref for Theme {
    type Target = ThemeColor;
    fn deref(&self) -> &Self::Target {
        &self.colors
    }
}

impl DerefMut for Theme {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.colors
    }
}

impl Global for Theme {}

impl Theme {
    fn from_colors(colors: &ThemeColor) -> Self {
        Self {
            mode: ThemeMode::default(),
            transparent: Hsla {
                h: 0.0,
                s: 0.0,
                l: 0.0,
                a: 0.0,
            },
            font_family: ".SystemUIFont".into(),
            font_size: px(16.),
            mono_font_family: if cfg!(target_os = "macos") {
                "Menlo".into()
            } else if cfg!(target_os = "windows") {
                "Consolas".into()
            } else {
                "DejaVu Sans Mono".into()
            },
            mono_font_size: px(13.),
            radius: px(6.),
            radius_lg: px(8.),
            shadow: true,
            colors: colors.clone(),
            light_theme: Rc::new(ThemeConfig::default()),
            dark_theme: Rc::new(ThemeConfig::default()),
        }
    }

    #[inline(always)]
    pub fn global(cx: &App) -> &Theme {
        cx.global::<Theme>()
    }

    #[inline(always)]
    pub fn global_mut(cx: &mut App) -> &mut Theme {
        cx.global_mut::<Theme>()
    }

    #[inline(always)]
    pub fn is_dark(&self) -> bool {
        self.mode.is_dark()
    }

    pub fn theme_name(&self) -> SharedString {
        if self.is_dark() {
            self.dark_theme.name.clone().into()
        } else {
            self.light_theme.name.clone().into()
        }
    }

    pub fn change(mode: impl Into<ThemeMode>, window: Option<&mut Window>, cx: &mut App) {
        let mode = mode.into();

        if !cx.has_global::<Theme>() {
            let registry = ThemeRegistry::global(cx);

            let light = registry
                .default_light_entry()
                .map(|e| e.config.clone())
                .unwrap_or_default();

            let dark = registry
                .default_dark_entry()
                .map(|e| e.config.clone())
                .unwrap_or_default();

            let mut theme = Theme::default();
            theme.light_theme = light;
            theme.dark_theme = dark;
            cx.set_global(theme);
        }

        let theme = cx.global_mut::<Theme>();
        theme.mode = mode;

        if mode.is_dark() {
            theme.apply_config(&theme.dark_theme.clone());
        } else {
            theme.apply_config(&theme.light_theme.clone());
        }

        if let Some(window) = window {
            window.refresh();
        }
    }

    pub fn set_named(name: &str, window: Option<&mut Window>, cx: &mut App) -> bool {
        let entry = ThemeRegistry::global(cx).get(name).cloned();

        let Some(entry) = entry else {
            eprintln!("[theme] unknown theme: {name}");
            return false;
        };

        let mode = entry.config.mode;
        let config = entry.config.clone();

        let theme = cx.global_mut::<Theme>();
        theme.mode = mode;

        if mode.is_dark() {
            theme.dark_theme = config.clone();
        } else {
            theme.light_theme = config.clone();
        }

        theme.apply_config(&config);

        if let Some(window) = window {
            window.refresh();
        }

        true
    }

    pub fn sync_system_appearance(window: Option<&mut Window>, cx: &mut App) {
        let appearance = window
            .as_ref()
            .map(|w| w.appearance())
            .unwrap_or_else(|| cx.window_appearance());

        Self::change(appearance, window, cx);
    }

    pub fn sync_scrollbar_appearance(_cx: &mut App) {}

    #[inline]
    pub fn input_background(&self) -> Hsla {
        if self.is_dark() {
            self.input.mix_oklab(self.transparent, 0.3)
        } else {
            self.background
        }
    }
}

impl From<WindowAppearance> for ThemeMode {
    fn from(appearance: WindowAppearance) -> Self {
        match appearance {
            WindowAppearance::Dark | WindowAppearance::VibrantDark => Self::Dark,
            WindowAppearance::Light | WindowAppearance::VibrantLight => Self::Light,
        }
    }
}
