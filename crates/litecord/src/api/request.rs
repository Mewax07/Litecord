use std::{
    fs,
    time::{SystemTime, UNIX_EPOCH},
};

use reqwest::blocking::RequestBuilder;
use serde::{Serialize, de::DeserializeOwned};

use crate::api::*;

pub struct DiscordRequest {
    builder: RequestBuilder,
}

const DUMP_LOGS: bool = false;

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

        let timestamp = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis();

        if (DUMP_LOGS) {
            let raw_path = format!("debug/debug_raw_{}.json", timestamp);
            let _ = fs::write(&raw_path, &body);
        }

        if !status.is_success() {
            if (DUMP_LOGS) {
                let err_path = format!("debug/debug_error_{}.json", timestamp);
                let _ = fs::write(&err_path, &body);
            }

            let message = serde_json::from_str::<serde_json::Value>(&body)
                .ok()
                .and_then(|v| v["message"].as_str().map(str::to_owned))
                .unwrap_or_else(|| body.clone());

            return Err(ApiError::Discord {
                status: status.as_u16(),
                message,
            });
        }

        match serde_json::from_str::<T>(&body) {
            Ok(parsed) => Ok(parsed),
            Err(e) => {
                let parse_path = format!("debug/debug_parse_error_{}.txt", timestamp);

                let debug_info = format!(
                    "Error: {}\nLine: {}\nColumn: {}\n\nBody:\n{}",
                    e,
                    e.line(),
                    e.column(),
                    body
                );

                let _ = fs::write(&parse_path, debug_info);

                Err(ApiError::Parse(e))
            }
        }
    }

    fn url(path: &str) -> String {
        format!("{}/v{}/{}", DISCORD_API, API_VERSION, path)
    }
}
