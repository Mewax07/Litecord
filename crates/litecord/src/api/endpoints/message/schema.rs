use serde::Deserialize;

use crate::api::PartialDiscordUser;

/// Schema model of https://docs.discord.food/resources/message#message-object
#[derive(Debug, Clone, Deserialize)]
pub struct DiscordMessage {
    pub id: String,
    pub channel_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lobby_id: Option<String>,
    pub author: PartialDiscordUser,
    #[serde(default)]
    pub content: String,
    pub timestamp: String,
    pub edited_timestamp: Option<String>,
    #[serde(default)]
    pub tts: bool,
    #[serde(default)]
    pub mention_everyone: bool,
    #[serde(default)]
    pub mentions: Vec<PartialDiscordUser>,
    #[serde(default)]
    pub mention_roles: Vec<String>,
    #[serde(default)]
    pub attachments: Vec<DiscordAttachment>,
    #[serde(default)]
    pub embeds: Vec<DiscordEmbed>,
}

impl DiscordMessage {
    /// Builds the display text for this message, including placeholders for
    /// non-text content (images, videos, files, embeds).
    pub fn display_content(&self) -> String {
        let mut parts: Vec<String> = Vec::new();

        if !self.content.is_empty() {
            parts.push(self.content.clone());
        }

        for att in &self.attachments {
            let label = att.type_label();
            parts.push(format!("[{label}: {}]", att.filename));
        }

        for embed in &self.embeds {
            let label = embed.type_label();
            if let Some(title) = &embed.title {
                parts.push(format!("[{label}: {title}]"));
            } else if let Some(url) = &embed.url {
                parts.push(format!("[{label}: {url}]"));
            } else {
                parts.push(format!("[{label}]"));
            }
        }

        if parts.is_empty() {
            "[message vide]".to_string()
        } else {
            parts.join("\n")
        }
    }
}

/// Minimal representation of a message attachment.
#[derive(Debug, Clone, Deserialize)]
pub struct DiscordAttachment {
    pub id: String,
    pub filename: String,
    #[serde(default)]
    pub size: u64,
    pub url: String,
    pub content_type: Option<String>,
}

impl DiscordAttachment {
    pub fn type_label(&self) -> &str {
        match self.content_type.as_deref() {
            Some(ct) if ct.starts_with("image/") => "image",
            Some(ct) if ct.starts_with("video/") => "vidéo",
            Some(ct) if ct.starts_with("audio/") => "audio",
            Some(ct) if ct.starts_with("text/") => "texte",
            _ => "fichier",
        }
    }
}

/// Minimal representation of a message embed.
#[derive(Debug, Clone, Deserialize)]
pub struct DiscordEmbed {
    #[serde(rename = "type", default)]
    pub kind: String,
    pub title: Option<String>,
    pub url: Option<String>,
}

impl DiscordEmbed {
    pub fn type_label(&self) -> &str {
        match self.kind.as_str() {
            "image" => "image",
            "video" | "gifv" => "vidéo",
            "article" => "article",
            _ => "lien",
        }
    }
}
