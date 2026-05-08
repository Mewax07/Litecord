use crate::api::ApiError;
use base64::Engine;
use reqwest::blocking::{Client, ClientBuilder};
use reqwest::cookie::Jar;
use reqwest::header::{HeaderMap, HeaderValue};
use std::sync::Arc;

pub const LAST_VERSION: &str = "1.0.9234";
pub const CHROME_VERSION: &str = "138.0.7204.251";
pub const ELECTRON_VERSION: &str = "37.6.0";
pub const APPLE_VERSION: &str = "537.36";
pub const CLIENT_BUILD_NUMBER: u32 = 396858;

pub const API_VERSION: u8 = 9;
pub const DISCORD_API: &str = "https://discord.com/api";
pub const CDN: &str = "https://cdn.discordapp.com";

pub fn build_ua() -> String {
    format!(
        "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/{APPLE_VERSION} \
         (KHTML, like Gecko) discord/{LAST_VERSION} Chrome/{CHROME_VERSION} \
         Electron/{ELECTRON_VERSION} Safari/{APPLE_VERSION}"
    )
}

pub fn super_properties() -> String {
    let ua = build_ua();
    let json = serde_json::json!({
        "os": "Windows",
        "browser": "Discord Client",
        "release_channel": "stable",
        "client_version": LAST_VERSION,
        "os_version": "10.0.26200",
        "os_arch": "x64",
        "app_arch": "x64",
        "system_locale": "en-US",
        "has_client_mods": false,
        "browser_user_agent": ua,
        "browser_version": CHROME_VERSION,
        "os_sdk_version": "26200",
        "client_build_number": CLIENT_BUILD_NUMBER,
        "native_build_number": null,
        "client_event_source": null,
        "design_id": 0
    });
    base64::engine::general_purpose::STANDARD.encode(json.to_string())
}

pub fn default_headers() -> HeaderMap {
    let mut map = HeaderMap::new();
    let sp = super_properties();
    if let Ok(v) = HeaderValue::from_str(&sp) {
        map.insert("X-Super-Properties", v);
    }
    map.insert("X-Discord-Locale", HeaderValue::from_static("en-US"));
    map.insert("X-Discord-Timezone", HeaderValue::from_static("Etc/UTC"));
    map
}

#[derive(Clone)]
pub struct DiscordSession {
    pub user_id: String,
    pub email: String,
    token: String,
    client: Client,
    cookie_jar: Arc<Jar>,
}

impl DiscordSession {
    pub fn new(token: String, user_id: String, email: String) -> Result<Self, ApiError> {
        let cookie_jar = Arc::new(Jar::default());
        let client = Self::build_client(Arc::clone(&cookie_jar))?;

        Ok(Self {
            token,
            user_id,
            email,
            client,
            cookie_jar,
        })
    }

    pub fn token(&self) -> &str {
        &self.token
    }

    pub fn client(&self) -> &Client {
        &self.client
    }

    fn build_client(jar: Arc<Jar>) -> Result<Client, ApiError> {
        ClientBuilder::new()
            .user_agent(build_ua())
            .default_headers(default_headers())
            .cookie_provider(jar)
            .cookie_store(true)
            .build()
            .map_err(ApiError::Http)
    }
}

impl std::fmt::Debug for DiscordSession {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DiscordSession")
            .field("user_id", &self.user_id)
            .field("email", &self.email)
            .field("token", &"[redacted]")
            .finish()
    }
}
