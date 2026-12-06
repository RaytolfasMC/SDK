use crate::types::{Location, PlayerId, PlayerInfo};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum EventOutcome {
    Continue,
    Cancel,
}

#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum Event {
    PlayerJoin(PlayerJoinEvent),
    PlayerQuit(PlayerQuitEvent),
    PlayerChat(PlayerChatEvent),
    PlayerMove(PlayerMoveEvent),
    PluginMessage(PluginMessageEvent),
    Command(CommandEvent),
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct PlayerJoinEvent {
    pub player: PlayerInfo,
}

impl PlayerJoinEvent {
    pub fn new(player: PlayerInfo) -> Self {
        Self { player }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct PlayerQuitEvent {
    pub player: PlayerInfo,
    pub reason: Option<String>,
}

impl PlayerQuitEvent {
    pub fn new(player: PlayerInfo, reason: Option<String>) -> Self {
        Self { player, reason }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct PlayerChatEvent {
    pub player_id: PlayerId,
    pub message: String,
}

impl PlayerChatEvent {
    pub fn new(player_id: PlayerId, message: impl Into<String>) -> Self {
        Self {
            player_id,
            message: message.into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct PlayerMoveEvent {
    pub player_id: PlayerId,
    pub from: Location,
    pub to: Location,
}

impl PlayerMoveEvent {
    pub fn new(player_id: PlayerId, from: Location, to: Location) -> Self {
        Self {
            player_id,
            from,
            to,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct PluginMessageEvent {
    pub player_id: PlayerId,
    pub channel: String,
    pub payload: Vec<u8>,
}

impl PluginMessageEvent {
    pub fn new(player_id: PlayerId, channel: impl Into<String>, payload: Vec<u8>) -> Self {
        Self {
            player_id,
            channel: channel.into(),
            payload,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct CommandEvent {
    pub sender_id: Option<PlayerId>,
    pub raw_command: String,
}

impl CommandEvent {
    pub fn new(sender_id: Option<PlayerId>, raw_command: impl Into<String>) -> Self {
        Self {
            sender_id,
            raw_command: raw_command.into(),
        }
    }
}
