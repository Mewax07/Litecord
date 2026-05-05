use std::sync::Arc;

use anyhow::Result;
use gpui::{Image, ImageFormat};

pub fn fetch_image(url: &str) -> Result<Arc<Image>> {
    let response = reqwest::blocking::get(url)?;
    let content_type = response
        .headers()
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_lowercase();

    let format = detect_format_from_content_type(&content_type)
        .or_else(|| detect_format_from_url(url))
        .unwrap_or(ImageFormat::Png);

    let bytes = response.bytes()?.to_vec();
    Ok(Arc::new(Image::from_bytes(format, bytes)))
}

fn detect_format_from_content_type(ct: &str) -> Option<ImageFormat> {
    if ct.contains("png") {
        Some(ImageFormat::Png)
    } else if ct.contains("jpeg") || ct.contains("jpg") {
        Some(ImageFormat::Jpeg)
    } else if ct.contains("gif") {
        Some(ImageFormat::Gif)
    } else if ct.contains("webp") {
        Some(ImageFormat::Webp)
    } else if ct.contains("svg") {
        Some(ImageFormat::Svg)
    } else {
        None
    }
}

fn detect_format_from_url(url: &str) -> Option<ImageFormat> {
    let lower = url.split('?').next().unwrap_or(url).to_lowercase();
    if lower.ends_with(".png") {
        Some(ImageFormat::Png)
    } else if lower.ends_with(".jpg") || lower.ends_with(".jpeg") {
        Some(ImageFormat::Jpeg)
    } else if lower.ends_with(".gif") {
        Some(ImageFormat::Gif)
    } else if lower.ends_with(".webp") {
        Some(ImageFormat::Webp)
    } else if lower.ends_with(".svg") {
        Some(ImageFormat::Svg)
    } else {
        None
    }
}

#[derive(Clone)]
pub enum CachedImage {
    Loading,
    Loaded(Arc<Image>),
    Failed,
}
