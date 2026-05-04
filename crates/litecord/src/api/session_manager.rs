use crate::api::{ApiError, DiscordSession};
use std::collections::HashMap;

#[derive(Default, Debug, Clone)]
pub struct SessionManager {
    sessions: HashMap<String, DiscordSession>,
    active_id: Option<String>,
}

#[allow(unused)]
impl SessionManager {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add(&mut self, session: DiscordSession) {
        let id = session.user_id.clone();
        if self.active_id.is_none() {
            self.active_id = Some(id.clone());
        }
        self.sessions.insert(id, session);
    }

    pub fn remove(&mut self, user_id: &str) {
        self.sessions.remove(user_id);
        if self.active_id.as_deref() == Some(user_id) {
            self.active_id = self.sessions.keys().next().cloned();
        }
    }

    pub fn set_active(&mut self, user_id: &str) -> Result<(), ApiError> {
        if self.sessions.contains_key(user_id) {
            self.active_id = Some(user_id.to_string());
            Ok(())
        } else {
            Err(ApiError::Discord {
                status: 0,
                message: format!("No session found for user_id: {user_id}"),
            })
        }
    }

    pub fn active(&self) -> Result<&DiscordSession, ApiError> {
        let id = self.active_id.as_deref().ok_or_else(|| ApiError::Discord {
            status: 0,
            message: "No active session.".to_string(),
        })?;
        self.sessions.get(id).ok_or_else(|| ApiError::Discord {
            status: 0,
            message: "Active session not found.".to_string(),
        })
    }

    pub fn get(&self, user_id: &str) -> Option<&DiscordSession> {
        self.sessions.get(user_id)
    }

    pub fn all(&self) -> impl Iterator<Item = &DiscordSession> {
        self.sessions.values()
    }

    pub fn len(&self) -> usize {
        self.sessions.len()
    }

    pub fn is_empty(&self) -> bool {
        self.sessions.is_empty()
    }

    pub fn active_id(&self) -> Option<&str> {
        self.active_id.as_deref()
    }
}
