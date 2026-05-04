use crate::api::ApiError;
use reqwest::blocking::{Client, ClientBuilder};
use reqwest::cookie::Jar;
use std::sync::Arc;

const LAST_VERSION: &str = "1.0.9234";
const CHROME_VERSION: &str = "138.0.7204.251";
const ELECTRON_VERSION: &str = "37.6.0";
const APPLE_VERSION: &str = "537.36";

pub const API_VERSION: u8 = 9;
pub const DISCORD_API: &str = "https://discord.com/api";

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
        let ua = format!(
            "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/{APPLE_VERSION} (KHTML, like Gecko) discord/{LAST_VERSION} Chrome/{CHROME_VERSION} Electron/{ELECTRON_VERSION} Safari/{APPLE_VERSION}"
        );

        ClientBuilder::new()
            .user_agent(ua)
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
