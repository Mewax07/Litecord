use crate::api::{ChannelType, DmChannel};

pub struct ChannelGroups<'a> {
    pub direct_messages: Vec<&'a DmChannel>,
    pub group_dms: Vec<&'a DmChannel>,
    pub lobbies: Vec<&'a DmChannel>,
    pub guild_channels: Vec<&'a DmChannel>,
}

impl<'a> ChannelGroups<'a> {
    pub fn from_channels(channels: &'a [DmChannel]) -> Self {
        let mut groups = Self {
            direct_messages: vec![],
            group_dms: vec![],
            lobbies: vec![],
            guild_channels: vec![],
        };

        for ch in channels {
            match ch.kind {
                ChannelType::Dm => groups.direct_messages.push(ch),
                ChannelType::GroupDm => groups.group_dms.push(ch),
                ChannelType::Lobby => groups.lobbies.push(ch),
                _ => groups.guild_channels.push(ch),
            }
        }

        groups
    }
}
