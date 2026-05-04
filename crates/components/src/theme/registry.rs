use super::{
    schema::{ThemeConfig, ThemeFile, ThemeMode},
    theme_color::ThemeColor,
};
use gpui::App;
use litecord_assets::ThemeAssets;
use std::{collections::HashMap, rc::Rc, sync::Arc};

#[derive(Debug, Clone)]
pub struct ThemeEntry {
    pub config: Rc<ThemeConfig>,
    pub colors: Arc<ThemeColor>,
}

#[derive(Debug, Default)]
pub struct ThemeRegistry {
    entries: HashMap<String, ThemeEntry>,
    default_light: Option<String>,
    default_dark: Option<String>,
}

impl gpui::Global for ThemeRegistry {}

impl ThemeRegistry {
    pub fn load() -> Self {
        let mut registry = Self::default();
        for file_name in ThemeAssets::theme_files() {
            let Some(bytes) = ThemeAssets::get_theme(&file_name) else {
                eprintln!("[theme] missing embedded file: {file_name}");
                continue;
            };
            match serde_json::from_slice::<ThemeFile>(&bytes) {
                Ok(theme_file) => registry.register_file(theme_file),
                Err(err) => eprintln!("[theme] failed to parse {file_name}: {err}"),
            }
        }
        registry
    }

    fn register_file(&mut self, file: ThemeFile) {
        for config in file.themes {
            let is_default = config.is_default;
            let mode = config.mode;
            let name: String = config.name.to_string();

            let mut colors = if mode.is_dark() {
                ThemeColor::dark()
            } else {
                ThemeColor::light()
            };
            let default_colors = if mode.is_dark() {
                ThemeColor::dark()
            } else {
                ThemeColor::light()
            };
            colors.apply_config(&config, &default_colors);

            let entry = ThemeEntry {
                config: Rc::new(config),
                colors: Arc::new(colors),
            };

            self.entries.insert(name.clone(), entry);

            if is_default {
                match mode {
                    ThemeMode::Light => {
                        self.default_light.get_or_insert(name.clone());
                    }
                    ThemeMode::Dark => {
                        self.default_dark.get_or_insert(name.clone());
                    }
                }
            }
        }
    }

    pub fn get(&self, name: &str) -> Option<&ThemeEntry> {
        self.entries.get(name)
    }

    pub fn iter(&self) -> impl Iterator<Item = (&str, &ThemeEntry)> {
        self.entries.iter().map(|(k, v)| (k.as_str(), v))
    }

    pub fn names(&self) -> Vec<&str> {
        let mut names: Vec<&str> = self.entries.keys().map(|s| s.as_str()).collect();
        names.sort_unstable();
        names
    }

    pub fn default_light_entry(&self) -> Option<&ThemeEntry> {
        self.default_light
            .as_deref()
            .and_then(|n| self.entries.get(n))
            .or_else(|| self.entries.values().find(|e| e.config.mode == ThemeMode::Light))
            .or_else(|| self.entries.values().next())
    }

    pub fn default_dark_entry(&self) -> Option<&ThemeEntry> {
        self.default_dark
            .as_deref()
            .and_then(|n| self.entries.get(n))
            .or_else(|| self.entries.values().find(|e| e.config.mode == ThemeMode::Dark))
            .or_else(|| self.entries.values().next())
    }

    pub fn global(cx: &App) -> &ThemeRegistry {
        cx.global::<ThemeRegistry>()
    }

    pub fn init(cx: &mut App) {
        cx.set_global(Self::load());
    }
}
