use gpui::SharedString;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
#[serde(default)]
pub struct ThemeFile {
    #[serde(rename = "$schema", skip_serializing_if = "Option::is_none")]
    pub schema: Option<String>,
    pub name: SharedString,
    pub author: Option<SharedString>,
    pub url: Option<SharedString>,
    #[serde(rename = "themes")]
    pub themes: Vec<ThemeConfig>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
#[serde(default)]
pub struct ThemeConfig {
    pub is_default: bool,
    pub name: SharedString,
    pub mode: ThemeMode,

    #[serde(rename = "font.size")]
    pub font_size: Option<f32>,
    #[serde(rename = "font.family")]
    pub font_family: Option<SharedString>,
    #[serde(rename = "mono_font.family")]
    pub mono_font_family: Option<SharedString>,
    #[serde(rename = "mono_font.size")]
    pub mono_font_size: Option<f32>,

    #[serde(rename = "radius")]
    pub radius: Option<usize>,
    #[serde(rename = "radius.lg")]
    pub radius_lg: Option<usize>,
    #[serde(rename = "shadow")]
    pub shadow: Option<bool>,

    pub colors: ThemeConfigColors,
}

#[derive(Debug, Default, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(default)]
pub struct ThemeConfigColors {
    #[serde(rename = "background")]
    pub background: Option<SharedString>,
    #[serde(rename = "foreground")]
    pub foreground: Option<SharedString>,
    #[serde(rename = "border")]
    pub border: Option<SharedString>,
    #[serde(rename = "caret")]
    pub caret: Option<SharedString>,
    #[serde(rename = "overlay")]
    pub overlay: Option<SharedString>,

    #[serde(rename = "accent.background")]
    pub accent: Option<SharedString>,
    #[serde(rename = "accent.foreground")]
    pub accent_foreground: Option<SharedString>,

    #[serde(rename = "primary.background")]
    pub primary: Option<SharedString>,
    #[serde(rename = "primary.foreground")]
    pub primary_foreground: Option<SharedString>,
    #[serde(rename = "primary.hover.background")]
    pub primary_hover: Option<SharedString>,
    #[serde(rename = "primary.active.background")]
    pub primary_active: Option<SharedString>,

    #[serde(rename = "button.primary.background")]
    pub button_primary: Option<SharedString>,
    #[serde(rename = "button.primary.foreground")]
    pub button_primary_foreground: Option<SharedString>,
    #[serde(rename = "button.primary.hover.background")]
    pub button_primary_hover: Option<SharedString>,
    #[serde(rename = "button.primary.active.background")]
    pub button_primary_active: Option<SharedString>,

    #[serde(rename = "secondary.background")]
    pub secondary: Option<SharedString>,
    #[serde(rename = "secondary.foreground")]
    pub secondary_foreground: Option<SharedString>,
    #[serde(rename = "secondary.hover.background")]
    pub secondary_hover: Option<SharedString>,
    #[serde(rename = "secondary.active.background")]
    pub secondary_active: Option<SharedString>,

    #[serde(rename = "muted.background")]
    pub muted: Option<SharedString>,
    #[serde(rename = "muted.foreground")]
    pub muted_foreground: Option<SharedString>,

    #[serde(rename = "input.border")]
    pub input: Option<SharedString>,

    #[serde(rename = "link")]
    pub link: Option<SharedString>,
    #[serde(rename = "link.hover")]
    pub link_hover: Option<SharedString>,
    #[serde(rename = "link.active")]
    pub link_active: Option<SharedString>,

    #[serde(rename = "scrollbar.background")]
    pub scrollbar: Option<SharedString>,
    #[serde(rename = "scrollbar.thumb.background")]
    pub scrollbar_thumb: Option<SharedString>,
    #[serde(rename = "scrollbar.thumb.hover.background")]
    pub scrollbar_thumb_hover: Option<SharedString>,

    #[serde(rename = "selection.background")]
    pub selection: Option<SharedString>,

    #[serde(rename = "sidebar.background")]
    pub sidebar: Option<SharedString>,
    #[serde(rename = "sidebar.foreground")]
    pub sidebar_foreground: Option<SharedString>,
    #[serde(rename = "sidebar.border")]
    pub sidebar_border: Option<SharedString>,
    #[serde(rename = "sidebar.accent.background")]
    pub sidebar_accent: Option<SharedString>,
    #[serde(rename = "sidebar.accent.foreground")]
    pub sidebar_accent_foreground: Option<SharedString>,
    #[serde(rename = "sidebar.primary.background")]
    pub sidebar_primary: Option<SharedString>,
    #[serde(rename = "sidebar.primary.foreground")]
    pub sidebar_primary_foreground: Option<SharedString>,

    #[serde(rename = "tab.background")]
    pub tab: Option<SharedString>,
    #[serde(rename = "tab.foreground")]
    pub tab_foreground: Option<SharedString>,
    #[serde(rename = "tab.active.background")]
    pub tab_active: Option<SharedString>,
    #[serde(rename = "tab.active.foreground")]
    pub tab_active_foreground: Option<SharedString>,
    #[serde(rename = "tab_bar.background")]
    pub tab_bar: Option<SharedString>,
    #[serde(rename = "tab_bar.segmented.background")]
    pub tab_bar_segmented: Option<SharedString>,

    #[serde(rename = "title_bar.background")]
    pub title_bar: Option<SharedString>,
    #[serde(rename = "title_bar.border")]
    pub title_bar_border: Option<SharedString>,

    #[serde(rename = "window.border")]
    pub window_border: Option<SharedString>,

    #[serde(rename = "skeleton.background")]
    pub skeleton: Option<SharedString>,

    #[serde(rename = "danger.background")]
    pub danger: Option<SharedString>,
    #[serde(rename = "danger.foreground")]
    pub danger_foreground: Option<SharedString>,
    #[serde(rename = "danger.hover.background")]
    pub danger_hover: Option<SharedString>,
    #[serde(rename = "danger.active.background")]
    pub danger_active: Option<SharedString>,

    #[serde(rename = "info.background")]
    pub info: Option<SharedString>,
    #[serde(rename = "info.foreground")]
    pub info_foreground: Option<SharedString>,
    #[serde(rename = "info.hover.background")]
    pub info_hover: Option<SharedString>,
    #[serde(rename = "info.active.background")]
    pub info_active: Option<SharedString>,

    #[serde(rename = "success.background")]
    pub success: Option<SharedString>,
    #[serde(rename = "success.foreground")]
    pub success_foreground: Option<SharedString>,
    #[serde(rename = "success.hover.background")]
    pub success_hover: Option<SharedString>,
    #[serde(rename = "success.active.background")]
    pub success_active: Option<SharedString>,

    #[serde(rename = "warning.background")]
    pub warning: Option<SharedString>,
    #[serde(rename = "warning.foreground")]
    pub warning_foreground: Option<SharedString>,
    #[serde(rename = "warning.hover.background")]
    pub warning_hover: Option<SharedString>,
    #[serde(rename = "warning.active.background")]
    pub warning_active: Option<SharedString>,

    #[serde(rename = "chart.1")]
    pub chart_1: Option<SharedString>,
    #[serde(rename = "chart.2")]
    pub chart_2: Option<SharedString>,
    #[serde(rename = "chart.3")]
    pub chart_3: Option<SharedString>,
    #[serde(rename = "chart.4")]
    pub chart_4: Option<SharedString>,
    #[serde(rename = "chart.5")]
    pub chart_5: Option<SharedString>,
    #[serde(rename = "chart.bullish")]
    pub chart_bullish: Option<SharedString>,
    #[serde(rename = "chart.bearish")]
    pub chart_bearish: Option<SharedString>,

    #[serde(rename = "popover.background")]
    pub popover: Option<SharedString>,
    #[serde(rename = "popover.foreground")]
    pub popover_foreground: Option<SharedString>,

    #[serde(rename = "base.red")]
    pub red: Option<SharedString>,
    #[serde(rename = "base.red.light")]
    pub red_light: Option<SharedString>,
    #[serde(rename = "base.green")]
    pub green: Option<SharedString>,
    #[serde(rename = "base.green.light")]
    pub green_light: Option<SharedString>,
    #[serde(rename = "base.yellow")]
    pub yellow: Option<SharedString>,
    #[serde(rename = "base.yellow.light")]
    pub yellow_light: Option<SharedString>,
    #[serde(rename = "base.blue")]
    pub blue: Option<SharedString>,
    #[serde(rename = "base.blue.light")]
    pub blue_light: Option<SharedString>,
    #[serde(rename = "base.magenta")]
    pub magenta: Option<SharedString>,
    #[serde(rename = "base.magenta.light")]
    pub magenta_light: Option<SharedString>,
    #[serde(rename = "base.cyan")]
    pub cyan: Option<SharedString>,
    #[serde(rename = "base.cyan.light")]
    pub cyan_light: Option<SharedString>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ThemeMode {
    Light,
    #[default]
    Dark,
}

impl ThemeMode {
    #[inline(always)]
    pub fn is_dark(self) -> bool {
        matches!(self, Self::Dark)
    }

    pub fn name(self) -> &'static str {
        match self {
            ThemeMode::Light => "light",
            ThemeMode::Dark => "dark",
        }
    }
}
