use std::rc::Rc;

use gpui::{Hsla, px};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::Colorize;

use super::{colors::try_parse_color, schema::ThemeConfig};

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct ThemeColor {
    pub background: Hsla,
    pub foreground: Hsla,
    pub border: Hsla,
    pub caret: Hsla,
    pub overlay: Hsla,

    pub red: Hsla,
    pub red_light: Hsla,
    pub green: Hsla,
    pub green_light: Hsla,
    pub yellow: Hsla,
    pub yellow_light: Hsla,
    pub blue: Hsla,
    pub blue_light: Hsla,
    pub magenta: Hsla,
    pub magenta_light: Hsla,
    pub cyan: Hsla,
    pub cyan_light: Hsla,

    pub accent: Hsla,
    pub accent_foreground: Hsla,

    pub primary: Hsla,
    pub primary_foreground: Hsla,
    pub primary_hover: Hsla,
    pub primary_active: Hsla,

    pub button_primary: Hsla,
    pub button_primary_foreground: Hsla,
    pub button_primary_hover: Hsla,
    pub button_primary_active: Hsla,

    pub secondary: Hsla,
    pub secondary_foreground: Hsla,
    pub secondary_hover: Hsla,
    pub secondary_active: Hsla,

    pub muted: Hsla,
    pub muted_foreground: Hsla,

    pub input: Hsla,

    pub link: Hsla,
    pub link_hover: Hsla,
    pub link_active: Hsla,

    pub scrollbar: Hsla,
    pub scrollbar_thumb: Hsla,
    pub scrollbar_thumb_hover: Hsla,

    pub selection: Hsla,

    pub sidebar: Hsla,
    pub sidebar_foreground: Hsla,
    pub sidebar_border: Hsla,
    pub sidebar_accent: Hsla,
    pub sidebar_accent_foreground: Hsla,
    pub sidebar_primary: Hsla,
    pub sidebar_primary_foreground: Hsla,

    pub tab: Hsla,
    pub tab_foreground: Hsla,
    pub tab_active: Hsla,
    pub tab_active_foreground: Hsla,
    pub tab_bar: Hsla,
    pub tab_bar_segmented: Hsla,

    pub title_bar: Hsla,
    pub title_bar_border: Hsla,

    pub window_border: Hsla,

    pub skeleton: Hsla,

    pub danger: Hsla,
    pub danger_foreground: Hsla,
    pub danger_hover: Hsla,
    pub danger_active: Hsla,

    pub info: Hsla,
    pub info_foreground: Hsla,
    pub info_hover: Hsla,
    pub info_active: Hsla,

    pub success: Hsla,
    pub success_foreground: Hsla,
    pub success_hover: Hsla,
    pub success_active: Hsla,

    pub warning: Hsla,
    pub warning_foreground: Hsla,
    pub warning_hover: Hsla,
    pub warning_active: Hsla,

    pub chart_1: Hsla,
    pub chart_2: Hsla,
    pub chart_3: Hsla,
    pub chart_4: Hsla,
    pub chart_5: Hsla,
    pub chart_bullish: Hsla,
    pub chart_bearish: Hsla,

    pub list: Hsla,
    pub list_active: Hsla,
    pub list_active_border: Hsla,
    pub list_even: Hsla,
    pub list_head: Hsla,
    pub list_hover: Hsla,

    pub table: Hsla,
    pub table_active: Hsla,
    pub table_active_border: Hsla,
    pub table_even: Hsla,
    pub table_head: Hsla,
    pub table_head_foreground: Hsla,
    pub table_foot: Hsla,
    pub table_foot_foreground: Hsla,
    pub table_hover: Hsla,
    pub table_row_border: Hsla,

    pub popover: Hsla,
    pub popover_foreground: Hsla,

    pub accordion: Hsla,
    pub accordion_hover: Hsla,

    pub group_box: Hsla,
    pub group_box_foreground: Hsla,
    pub group_box_title_foreground: Hsla,

    pub description_list_label: Hsla,
    pub description_list_label_foreground: Hsla,

    pub drag_border: Hsla,
    pub drop_target: Hsla,

    pub progress_bar: Hsla,
    pub ring: Hsla,

    pub slider_bar: Hsla,
    pub slider_thumb: Hsla,

    pub switch: Hsla,
    pub switch_thumb: Hsla,

    pub tiles: Hsla,
}

impl ThemeColor {
    pub fn dark() -> Self {
        let bg = hsla(0.0, 0.0, 0.08, 1.0);
        let fg = hsla(0.0, 0.0, 0.86, 1.0);
        let border = hsla(0.0, 0.0, 0.20, 1.0);
        let mid = hsla(0.0, 0.0, 0.16, 1.0);
        let accent = hsla(0.0, 0.0, 0.18, 1.0);

        let red = hsla(0.04, 0.50, 0.52, 1.0);
        let green = hsla(0.26, 0.40, 0.58, 1.0);
        let yellow = hsla(0.11, 0.45, 0.58, 1.0);
        let blue = hsla(0.60, 0.40, 0.55, 1.0);
        let magenta = hsla(0.83, 0.40, 0.60, 1.0);
        let cyan = hsla(0.50, 0.30, 0.52, 1.0);

        Self::build(bg, fg, border, mid, accent, red, green, yellow, blue, magenta, cyan)
    }

    pub fn light() -> Self {
        let bg = hsla(0.0, 0.0, 0.98, 1.0);
        let fg = hsla(0.0, 0.0, 0.10, 1.0);
        let border = hsla(0.0, 0.0, 0.80, 1.0);
        let mid = hsla(0.0, 0.0, 0.90, 1.0);
        let accent = hsla(0.0, 0.0, 0.92, 1.0);

        let red = hsla(0.04, 0.65, 0.48, 1.0);
        let green = hsla(0.26, 0.55, 0.38, 1.0);
        let yellow = hsla(0.11, 0.65, 0.45, 1.0);
        let blue = hsla(0.60, 0.60, 0.45, 1.0);
        let magenta = hsla(0.83, 0.55, 0.45, 1.0);
        let cyan = hsla(0.50, 0.55, 0.40, 1.0);

        Self::build(bg, fg, border, mid, accent, red, green, yellow, blue, magenta, cyan)
    }

    fn build(
        bg: Hsla,
        fg: Hsla,
        border: Hsla,
        mid: Hsla,
        accent_color: Hsla,
        red: Hsla,
        green: Hsla,
        yellow: Hsla,
        blue: Hsla,
        magenta: Hsla,
        cyan: Hsla,
    ) -> Self {
        let transparent = hsla(0.0, 0.0, 0.0, 0.0);
        let primary = blue;

        Self {
            background: bg,
            foreground: fg,
            border,
            caret: primary,
            overlay: hsla(0.0, 0.0, 0.0, 0.05),

            red,
            red_light: bg.blend(red.opacity(0.8)),
            green,
            green_light: bg.blend(green.opacity(0.8)),
            yellow,
            yellow_light: bg.blend(yellow.opacity(0.8)),
            blue,
            blue_light: bg.blend(blue.opacity(0.8)),
            magenta,
            magenta_light: bg.blend(magenta.opacity(0.8)),
            cyan,
            cyan_light: bg.blend(cyan.opacity(0.8)),

            accent: accent_color,
            accent_foreground: fg,

            primary,
            primary_foreground: fg,
            primary_hover: bg.blend(primary.opacity(0.9)),
            primary_active: primary.darken(0.15),

            button_primary: primary,
            button_primary_foreground: fg,
            button_primary_hover: bg.blend(primary.opacity(0.9)),
            button_primary_active: primary.darken(0.15),

            secondary: mid,
            secondary_foreground: fg,
            secondary_hover: bg.blend(mid.opacity(0.9)),
            secondary_active: mid.darken(0.15),

            muted: mid,
            muted_foreground: mid.blend(fg.opacity(0.7)),

            input: border,

            link: primary,
            link_hover: primary,
            link_active: primary,

            scrollbar: transparent,
            scrollbar_thumb: accent_color,
            scrollbar_thumb_hover: accent_color,

            selection: primary.opacity(0.3),

            sidebar: bg.blend(border.opacity(0.15)),
            sidebar_foreground: fg,
            sidebar_border: border,
            sidebar_accent: accent_color,
            sidebar_accent_foreground: fg,
            sidebar_primary: primary,
            sidebar_primary_foreground: fg,

            tab: bg,
            tab_foreground: fg,
            tab_active: bg,
            tab_active_foreground: fg,
            tab_bar: bg,
            tab_bar_segmented: mid,

            title_bar: bg,
            title_bar_border: border,

            window_border: border,
            skeleton: mid,

            danger: red,
            danger_foreground: fg,
            danger_hover: bg.blend(red.opacity(0.9)),
            danger_active: red.darken(0.15),

            info: cyan,
            info_foreground: fg,
            info_hover: bg.blend(cyan.opacity(0.9)),
            info_active: cyan.darken(0.15),

            success: green,
            success_foreground: fg,
            success_hover: bg.blend(green.opacity(0.9)),
            success_active: green.darken(0.15),

            warning: yellow,
            warning_foreground: fg,
            warning_hover: bg.blend(yellow.opacity(0.9)),
            warning_active: bg.blend(yellow.darken(0.15)),

            chart_1: blue.lighten(0.4),
            chart_2: blue.lighten(0.2),
            chart_3: blue,
            chart_4: blue.darken(0.2),
            chart_5: blue.darken(0.4),
            chart_bullish: green,
            chart_bearish: red,

            list: bg,
            list_active: bg.blend(primary.opacity(0.1)),
            list_active_border: bg.blend(primary.opacity(0.6)),
            list_even: bg,
            list_head: bg,
            list_hover: accent_color.opacity(0.6),

            table: bg,
            table_active: bg.blend(primary.opacity(0.1)),
            table_active_border: bg.blend(primary.opacity(0.6)),
            table_even: bg,
            table_head: bg,
            table_head_foreground: mid.blend(fg.opacity(0.7)),
            table_foot: bg,
            table_foot_foreground: mid.blend(fg.opacity(0.7)),
            table_hover: accent_color.opacity(0.6),
            table_row_border: border,

            popover: bg,
            popover_foreground: fg,

            accordion: bg,
            accordion_hover: accent_color.opacity(0.8),

            group_box: bg.blend(mid.opacity(0.35)),
            group_box_foreground: fg,
            group_box_title_foreground: fg,

            description_list_label: bg.blend(border.opacity(0.2)),
            description_list_label_foreground: mid.blend(fg.opacity(0.7)),

            drag_border: primary.opacity(0.65),
            drop_target: primary.opacity(0.2),

            progress_bar: primary,
            ring: blue,

            slider_bar: primary,
            slider_thumb: fg,

            switch: mid.darken(0.15),
            switch_thumb: bg,

            tiles: bg,
        }
    }
}

impl Default for ThemeColor {
    fn default() -> Self {
        Self::dark()
    }
}

impl ThemeColor {
    pub fn apply_config(&mut self, config: &ThemeConfig, default_theme: &ThemeColor) {
        let c = &config.colors;

        macro_rules! apply {
            ($f:ident) => {
                self.$f =
                    c.$f.as_deref()
                        .and_then(|v| try_parse_color(v).ok())
                        .unwrap_or(default_theme.$f);
            };
            ($f:ident, $fallback:expr) => {
                self.$f =
                    c.$f.as_deref()
                        .and_then(|v| try_parse_color(v).ok())
                        .unwrap_or_else(|| $fallback);
            };
        }

        apply!(background);
        apply!(foreground);
        apply!(border);
        apply!(overlay);

        apply!(red);
        apply!(red_light, self.background.blend(self.red.opacity(0.8)));
        apply!(green);
        apply!(green_light, self.background.blend(self.green.opacity(0.8)));
        apply!(yellow);
        apply!(yellow_light, self.background.blend(self.yellow.opacity(0.8)));
        apply!(blue);
        apply!(blue_light, self.background.blend(self.blue.opacity(0.8)));
        apply!(magenta);
        apply!(magenta_light, self.background.blend(self.magenta.opacity(0.8)));
        apply!(cyan);
        apply!(cyan_light, self.background.blend(self.cyan.opacity(0.8)));

        apply!(muted);
        apply!(muted_foreground, self.muted.blend(self.foreground.opacity(0.7)));

        let darken = if config.mode.is_dark() { 0.2 } else { 0.1 };
        apply!(primary);
        apply!(primary_foreground, self.foreground);
        apply!(primary_hover, self.background.blend(self.primary.opacity(0.9)));
        apply!(primary_active, self.primary.darken(darken));

        apply!(button_primary, self.primary);
        apply!(button_primary_foreground, self.primary_foreground);
        apply!(button_primary_hover, self.primary_hover);
        apply!(button_primary_active, self.primary_active);

        apply!(secondary);
        apply!(secondary_foreground, self.foreground);
        apply!(secondary_hover, self.background.blend(self.secondary.opacity(0.9)));
        apply!(secondary_active, self.secondary.darken(darken));

        apply!(accent, self.secondary);
        apply!(accent_foreground, self.foreground);

        apply!(danger);
        apply!(danger_foreground, self.primary_foreground);
        apply!(danger_hover, self.background.blend(self.danger.opacity(0.9)));
        apply!(danger_active, self.danger.darken(darken));

        apply!(info);
        apply!(info_foreground, self.primary_foreground);
        apply!(info_hover, self.background.blend(self.info.opacity(0.9)));
        apply!(info_active, self.info.darken(darken));

        apply!(success);
        apply!(success_foreground, self.primary_foreground);
        apply!(success_hover, self.background.blend(self.success.opacity(0.9)));
        apply!(success_active, self.success.darken(darken));

        apply!(warning);
        apply!(warning_foreground, self.primary_foreground);
        apply!(warning_hover, self.background.blend(self.warning.opacity(0.9)));
        apply!(warning_active, self.background.blend(self.warning.darken(darken)));

        apply!(caret, self.primary);
        apply!(input, self.border);
        apply!(link, self.primary);
        apply!(link_hover, self.link);
        apply!(link_active, self.link);

        apply!(scrollbar, self.background);
        apply!(scrollbar_thumb, self.accent);
        apply!(scrollbar_thumb_hover, self.scrollbar_thumb);

        apply!(selection, self.primary);

        apply!(sidebar, self.background.blend(self.border.opacity(0.15)));
        apply!(sidebar_foreground, self.foreground);
        apply!(sidebar_border, self.border);
        apply!(sidebar_accent, self.accent);
        apply!(sidebar_accent_foreground, self.accent_foreground);
        apply!(sidebar_primary, self.primary);
        apply!(sidebar_primary_foreground, self.primary_foreground);

        apply!(tab, self.background);
        apply!(tab_foreground, self.foreground);
        apply!(tab_active, self.background);
        apply!(tab_active_foreground, self.foreground);
        apply!(tab_bar, self.background);
        apply!(tab_bar_segmented, self.secondary);

        apply!(title_bar, self.background);
        apply!(title_bar_border, self.border);
        apply!(window_border, self.border);
        apply!(skeleton, self.secondary);

        apply!(chart_1, self.blue.lighten(0.4));
        apply!(chart_2, self.blue.lighten(0.2));
        apply!(chart_3, self.blue);
        apply!(chart_4, self.blue.darken(0.2));
        apply!(chart_5, self.blue.darken(0.4));
        apply!(chart_bullish, self.green);
        apply!(chart_bearish, self.red);

        apply!(popover, self.background);
        apply!(popover_foreground, self.foreground);

        self.selection = self.selection.alpha(self.selection.a.min(0.3));
    }
}

use super::Theme;

impl Theme {
    pub fn apply_config(&mut self, config: &Rc<ThemeConfig>) {
        if config.mode.is_dark() {
            self.dark_theme = config.clone();
        } else {
            self.light_theme = config.clone();
        }

        if let Some(v) = config.font_size {
            self.font_size = px(v);
        }
        if let Some(v) = &config.font_family {
            self.font_family = v.clone();
        }
        if let Some(v) = &config.mono_font_family {
            self.mono_font_family = v.clone();
        }
        if let Some(v) = config.mono_font_size {
            self.mono_font_size = px(v);
        }
        if let Some(v) = config.radius {
            self.radius = px(v as f32);
        }
        if let Some(v) = config.radius_lg {
            self.radius_lg = px(v as f32);
        }
        if let Some(v) = config.shadow {
            self.shadow = v;
        }

        let default_colors = if config.mode.is_dark() {
            ThemeColor::dark()
        } else {
            ThemeColor::light()
        };

        self.colors.apply_config(config, &default_colors);
        self.mode = config.mode;
    }
}

fn hsla(h: f32, s: f32, l: f32, a: f32) -> Hsla {
    Hsla { h, s, l, a }
}
