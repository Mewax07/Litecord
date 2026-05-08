use crate::api::{CDN, default_false};
use serde::Deserialize;
use serde_repr::Deserialize_repr;

/// Schema model of https://docs.discord.food/resources/user#user-object
#[derive(Debug, Clone, Deserialize)]
pub struct DiscordUser {
    pub id: String,
    pub username: String,
    pub discriminator: String,
    pub global_name: Option<String>,
    pub avatar: Option<String>,
    pub avatar_decoration_data: Option<DiscordAvatarDecoration>,
    // pub collectibles: Option<> [REASON: Not today]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_name_styles: Option<DiscordDisplayNameStyle>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub primary_guild: Option<DiscordPrimaryGuild>,
    pub linked_users: Vec<DiscordLinkedUser>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bot: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub system: Option<bool>,
    pub mfa_enabled: Option<bool>,
    #[serde(default = "default_false")]
    pub nsfw_allowed: bool,
    pub age_verification_status: u8,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pronouns: Option<String>,
    pub bio: String,
    // other... Not today
}

impl DiscordUser {
    pub fn display_name(&self) -> &str {
        self.global_name.as_deref().unwrap_or(&self.username)
    }

    pub fn avatar_url(&self, size: u32) -> Option<String> {
        self.avatar
            .as_ref()
            .map(|hash| format!("{CDN}/avatars/{}/{hash}.png?size={size}", self.id))
    }

    pub fn age_verification_status(&self) -> String {
        match self.age_verification_status {
            1_u8 => {
                format!("Unverified")
            }
            2_u8 => {
                format!("Verified Teen")
            }
            3_u8 => {
                format!("Verified Adult")
            }
            4_u8 => {
                format!("Inferred Adult")
            }
            _ => {
                format!("Unknown result")
            }
        }
    }
}

/// Schema model of https://docs.discord.food/resources/user#partial-user-structure
#[derive(Debug, Clone, Deserialize)]
pub struct PartialDiscordUser {
    pub id: String,
    pub username: String,
    pub discriminator: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub global_name: Option<String>,
    pub avatar: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub avatar_decoration_data: Option<DiscordAvatarDecoration>,
    // pub collectibles: Option<> [REASON: Not today]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_name_styles: Option<DiscordDisplayNameStyle>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub primary_guild: Option<DiscordPrimaryGuild>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bot: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub system: Option<bool>,
    // other... Not today
}

impl PartialDiscordUser {
    pub fn display_name(&self) -> &str {
        self.global_name.as_deref().unwrap_or(&self.username)
    }

    pub fn avatar_url(&self, size: u32) -> Option<String> {
        self.avatar
            .as_ref()
            .map(|hash| format!("{CDN}/avatars/{}/{hash}.png?size={size}", self.id))
    }
}

/// Schema model of https://docs.discord.food/resources/user#avatar-decoration-data-object
#[derive(Debug, Clone, Deserialize)]
pub struct DiscordAvatarDecoration {
    pub asset: String,
    pub sku_id: String,
    pub expires_at: Option<u32>,
}

impl DiscordAvatarDecoration {
    pub fn asset_url(&self, size: u32) -> String {
        format!("{CDN}/avatar-decoration-presets/{}.png?size={size}", self.asset)
    }
}

/// Schema model of https://docs.discord.food/resources/user#display-name-style-structure
#[derive(Debug, Clone, Deserialize)]
pub struct DiscordDisplayNameStyle {
    pub font_id: u8,
    pub effect_id: u8,
    pub colors: Vec<u32>,
}

impl DiscordDisplayNameStyle {
    pub fn get_font_name_by_id(id: u8) -> String {
        match id {
            1_u8 => {
                format!("Bangers")
            }
            2_u8 => {
                format!("BioRhyme")
            }
            3_u8 => {
                format!("Cherry Bomb One")
            }
            4_u8 => {
                format!("Chicle")
            }
            // 5_u8: Not google fonts
            6_u8 => {
                format!("MuseoModerno")
            }
            // 7_u8: Not google fonts
            8_u8 => {
                format!("Pixelify Sans")
            }
            // 9_u8: Not google fonts
            // 10_u8: Not google fonts
            11_u8 => {
                format!("Zilla Slab")
            }
            _ => {
                format!("")
            }
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct DiscordPrimaryGuild {
    pub identity_enabled: Option<bool>,
    pub identity_guild_id: Option<String>,
    pub tag: Option<String>,
    // pub badge: Option<String> [REASON: Not today]
}

#[derive(Debug, Clone, Deserialize)]
pub struct DiscordLinkedUser {
    pub created_at: String,
    pub updated_at: String,
    pub link_status: u8,
    pub link_type: u8,
    pub requestor_id: String,
    pub user_id: String,
}

#[derive(Debug, Clone, Deserialize_repr, PartialEq)]
#[repr(u8)]
pub enum DiscordLinkStatus {
    Pending = 1,
    Active = 2,
    Disconnected = 3,
    Rejected = 4,
}

#[derive(Debug, Clone, Deserialize_repr, PartialEq)]
#[repr(u8)]
pub enum DiscordLinkRole {
    Receiver = 1,
    Requester = 2,
}

impl DiscordLinkedUser {
    pub fn is_pending(&self) -> bool {
        self.link_status == DiscordLinkStatus::Pending as u8
    }

    pub fn is_active(&self) -> bool {
        self.link_status == DiscordLinkStatus::Active as u8
    }

    pub fn is_disconnected(&self) -> bool {
        self.link_status == DiscordLinkStatus::Disconnected as u8
    }

    pub fn is_rejected(&self) -> bool {
        self.link_status == DiscordLinkStatus::Rejected as u8
    }

    pub fn is_requester(&self) -> bool {
        self.link_type == DiscordLinkRole::Requester as u8
    }

    pub fn is_receiver(&self) -> bool {
        self.link_type == DiscordLinkRole::Receiver as u8
    }
}
