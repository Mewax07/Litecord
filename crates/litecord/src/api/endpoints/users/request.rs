use crate::api::{ApiError, DiscordSession, request::DiscordRequest};

use super::schema::DiscordUser;

pub fn get_me(session: &DiscordSession) -> Result<DiscordUser, ApiError> {
    DiscordRequest::get(session, "users/@me")?.send()
}
