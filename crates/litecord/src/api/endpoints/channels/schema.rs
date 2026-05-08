use crate::api::{CDN, PartialDiscordUser, default_false};
use serde::Deserialize;
use serde_repr::Deserialize_repr;

/// Schema model of https://docs.discord.food/resources/channel
#[derive(Debug, Clone, Deserialize)]
pub struct DmChannel {
    pub id: String,
    #[serde(rename = "type")]
    pub kind: ChannelType,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guild_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub position: Option<u8>,
    // permission_overwrites: Option<> [REASON: Not today]
    pub name: Option<String>,
    pub topic: Option<String>,
    #[serde(default = "default_false")]
    pub nsfw: bool,
    pub last_message_id: Option<String>,
    // last_pin_timestamp: Option<> [REASON: Just why using this ?]
    // bitrate: Option<> [REASON: Not today]
    // user_limit: Option<> [REASON: Not today]
    // rate_limit_per_user: Option<> [REASON: Not today]
    pub recipients: Option<Vec<PartialDiscordUser>>,
    // recipient_flags: Option<> [REASON: Not today]
    pub icon: Option<String>,
    // other... Not today
}

impl DmChannel {
    pub fn display_name(&self) -> String {
        if let Some(name) = &self.name {
            if !name.is_empty() {
                return name.clone();
            }
        }
        self.recipients
            .as_ref()
            .and_then(|r| r.first())
            .map(|u| u.display_name().to_string())
            .unwrap_or_else(|| "DM".to_string())
    }

    pub fn avatar_url(&self, size: u32) -> Option<String> {
        if self.kind == ChannelType::GroupDm {
            self.icon
                .as_ref()
                .map(|hash| format!("{CDN}/channel-icons/{}/{hash}.png?size={size}", self.id))
        } else {
            self.recipients
                .as_ref()
                .and_then(|r| r.first())
                .and_then(|u| u.avatar_url(size))
        }
    }

    pub fn is_dm(&self) -> bool {
        matches!(self.kind, ChannelType::Dm)
    }

    pub fn is_group_dm(&self) -> bool {
        matches!(self.kind, ChannelType::GroupDm)
    }

    pub fn is_lobby(&self) -> bool {
        matches!(self.kind, ChannelType::Lobby)
    }

    pub fn is_private(&self) -> bool {
        matches!(self.kind, ChannelType::Dm | ChannelType::GroupDm | ChannelType::Lobby)
    }

    pub fn is_guild(&self) -> bool {
        !self.is_private()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize_repr)]
#[repr(u8)]
pub enum ChannelType {
    GuildText = 0,
    Dm = 1,
    GuildVoice = 2,
    GroupDm = 3,
    GuildCategory = 4,
    GuildAnnouncement = 5,
    GuildStore = 6,
    AnnouncementThread = 10,
    PublicThread = 11,
    PrivateThread = 12,
    GuildStageVoice = 13,
    GuildDirectory = 14,
    GuildForum = 15,
    GuildMedia = 16,
    Lobby = 17,
}
