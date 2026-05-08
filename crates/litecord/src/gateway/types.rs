use serde::{Deserialize, Serialize};
use serde_json::Value;

pub const GATEWAY_URL: &str = "wss://gateway.discord.gg/?v=9&encoding=json&compress=zlib-stream";

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum UserStatus {
    Online,
    Idle,
    Dnd,
    #[default]
    Offline,
}

impl UserStatus {
    pub fn from_str(s: &str) -> Self {
        match s {
            "online" => Self::Online,
            "idle" => Self::Idle,
            "dnd" => Self::Dnd,
            _ => Self::Offline,
        }
    }
}

#[derive(Debug, Clone)]
pub struct FriendPresence {
    pub user_id: String,
    pub status: UserStatus,
    pub last_active_ms: u64,
}

#[derive(Debug, Clone)]
pub enum GatewayEvent {
    Ready {
        session_id: String,
    },
    FriendPresences(Vec<FriendPresence>),
    PresenceUpdate(FriendPresence),
    MessageCreate(GatewayMessage),
    MessageUpdate {
        id: String,
        channel_id: String,
        content: Option<String>,
    },
    MessageDelete {
        id: String,
        channel_id: String,
    },
    TypingStart {
        channel_id: String,
        user_id: String,
    },
    Reconnect,
    InvalidSession(bool),
    Error(String),
}

#[derive(Debug, Clone, Deserialize)]
pub struct GatewayMessage {
    pub id: String,
    pub channel_id: String,
    #[serde(default)]
    pub content: String,
    pub author: GatewayAuthor,
}

#[derive(Debug, Clone, Deserialize)]
pub struct GatewayAuthor {
    pub id: String,
    pub username: String,
    pub global_name: Option<String>,
}

impl GatewayAuthor {
    pub fn display_name(&self) -> &str {
        self.global_name.as_deref().unwrap_or(&self.username)
    }
}

#[derive(Debug, Deserialize)]
pub struct GatewayPayload {
    pub op: u8,
    pub d: Option<Value>,
    pub s: Option<u64>,
    pub t: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct IdentifyPayload {
    pub op: u8,
    pub d: IdentifyData,
}

#[derive(Debug, Serialize)]
pub struct IdentifyData {
    pub token: String,
    pub capabilities: u32,
    pub compress: bool,
    pub client_state: ClientState,
    pub presence: InitialPresence,
    pub properties: ClientProperties,
}

#[derive(Debug, Serialize)]
pub struct ClientState {
    pub guild_versions: serde_json::Map<String, Value>,
}

#[derive(Debug, Serialize)]
pub struct InitialPresence {
    pub status: String,
    pub since: u64,
    pub activities: Vec<Value>,
    pub afk: bool,
}

#[derive(Debug, Serialize)]
pub struct ClientProperties {
    pub os: String,
    pub browser: String,
    pub device: String,
    pub system_locale: String,
    pub browser_user_agent: String,
    pub browser_version: String,
    pub os_version: String,
    pub referrer: String,
    pub referring_domain: String,
    pub referrer_current: String,
    pub referring_domain_current: String,
    pub release_channel: String,
    pub client_build_number: u32,
    pub client_event_source: Option<String>,
}
