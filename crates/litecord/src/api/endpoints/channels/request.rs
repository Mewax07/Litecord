use crate::api::{ApiError, DiscordSession, request::DiscordRequest};

use super::schema::DmChannel;

pub fn get_dms(session: &DiscordSession) -> Result<Vec<DmChannel>, ApiError> {
    let mut channels: Vec<DmChannel> = DiscordRequest::get(session, "users/@me/channels")?.send()?;
    channels.sort_by(|a, b| {
        let a_id = a
            .last_message_id
            .as_deref()
            .and_then(|s| s.parse::<u64>().ok())
            .unwrap_or(0);
        let b_id = b
            .last_message_id
            .as_deref()
            .and_then(|s| s.parse::<u64>().ok())
            .unwrap_or(0);
        b_id.cmp(&a_id)
    });
    Ok(channels)
}
