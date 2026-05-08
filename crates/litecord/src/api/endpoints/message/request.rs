use crate::api::{ApiError, DiscordMessage, DiscordSession, request::DiscordRequest};

pub const HISTORY_PAGE: u8 = 20;

pub fn get_messages(
    session: &DiscordSession,
    channel_id: &str,
    limit: u8,
    before: Option<&str>,
) -> Result<Vec<DiscordMessage>, ApiError> {
    let mut path = format!("channels/{channel_id}/messages?limit={limit}");
    if let Some(id) = before {
        path.push_str(&format!("&before={id}"));
    }
    let messages: Vec<DiscordMessage> = DiscordRequest::get(session, &path)?.send()?;
    Ok(messages)
}
