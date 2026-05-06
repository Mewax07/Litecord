use anyhow::anyhow;
use gpui::{App, AssetSource, Result, SharedString};
use rust_embed::{Embed, RustEmbed};
use std::borrow::Cow;

#[derive(Embed)]
#[folder = "assets/themes/"]
#[include = "*.json"]
pub struct ThemeAssets;

impl ThemeAssets {
    pub fn theme_files() -> impl Iterator<Item = String> {
        Self::iter().filter(|f| f.ends_with(".json")).map(|f| f.into_owned())
    }

    pub fn get_theme(file_name: &str) -> Option<Vec<u8>> {
        Self::get(file_name).map(|f| f.data.into_owned())
    }
}

#[derive(RustEmbed)]
#[folder = "assets/fonts/"]
#[include = "*.ttf"]
#[include = "*.otf"]
#[include = "*.woff"]
#[include = "*.woff2"]
pub struct FontAssets;

impl FontAssets {
    pub fn load_all(cx: &mut App) {
        let font_data: Vec<Cow<'static, [u8]>> = Self::iter()
            .filter_map(|name| Self::get(&name).map(|f| f.data))
            .collect();

        if font_data.is_empty() {
            return;
        }

        if let Err(e) = cx.text_system().add_fonts(font_data) {
            eprintln!("[fonts] failed to load embedded fonts: {e}");
        }
    }
}

#[derive(RustEmbed)]
#[folder = "assets"]
#[include = "icons/**/*.svg"]
pub struct Assets;

impl Assets {
    pub fn new(_endpoint: impl Into<SharedString>) -> Self {
        Self
    }
}

impl AssetSource for Assets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        if path.is_empty() {
            return Ok(None);
        }

        Self::get(path)
            .map(|f| Some(f.data))
            .ok_or_else(|| anyhow!("could not find asset at path \"{}\"", path))
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        Ok(Self::iter()
            .filter_map(|p| p.starts_with(path).then(|| p.into()))
            .collect())
    }
}
