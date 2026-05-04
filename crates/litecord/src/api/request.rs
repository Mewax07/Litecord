use reqwest::blocking::RequestBuilder;
use serde::{Serialize, de::DeserializeOwned};

use crate::api::*;

pub struct DiscordRequest {
    builder: RequestBuilder,
}

#[allow(unused)]
impl DiscordRequest {
    pub fn get(session: &DiscordSession, path: &str) -> Result<Self, ApiError> {
        Ok(Self {
            builder: session
                .client()
                .get(Self::url(path))
                .header("Authorization", session.token()),
        })
    }

    pub fn post(session: &DiscordSession, path: &str) -> Result<Self, ApiError> {
        Ok(Self {
            builder: session
                .client()
                .post(Self::url(path))
                .header("Authorization", session.token()),
        })
    }

    pub fn put(session: &DiscordSession, path: &str) -> Result<Self, ApiError> {
        Ok(Self {
            builder: session
                .client()
                .put(Self::url(path))
                .header("Authorization", session.token()),
        })
    }

    pub fn patch(session: &DiscordSession, path: &str) -> Result<Self, ApiError> {
        Ok(Self {
            builder: session
                .client()
                .patch(Self::url(path))
                .header("Authorization", session.token()),
        })
    }

    pub fn delete(session: &DiscordSession, path: &str) -> Result<Self, ApiError> {
        Ok(Self {
            builder: session
                .client()
                .delete(Self::url(path))
                .header("Authorization", session.token()),
        })
    }

    pub fn body<T: Serialize>(mut self, payload: &T) -> Self {
        self.builder = self.builder.json(payload);
        self
    }

    pub fn header(mut self, key: &str, value: &str) -> Self {
        self.builder = self.builder.header(key, value);
        self
    }

    pub fn send<T: DeserializeOwned>(self) -> Result<T, ApiError> {
        let response = self.builder.send()?;
        let status = response.status();
        let body = response.text()?;

        if !status.is_success() {
            let message = serde_json::from_str::<serde_json::Value>(&body)
                .ok()
                .and_then(|v| v["message"].as_str().map(str::to_owned))
                .unwrap_or_else(|| body.clone());
            return Err(ApiError::Discord {
                status: status.as_u16(),
                message,
            });
        }

        serde_json::from_str(&body).map_err(ApiError::Parse)
    }

    fn url(path: &str) -> String {
        format!("{}/v{}/{}", DISCORD_API, API_VERSION, path)
    }
}
