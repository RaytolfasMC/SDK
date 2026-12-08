use crate::inventory::ClickType;
use crate::types::{BlockFace, BlockPos, EntityId, Location, PlayerId, PlayerInfo, TextComponent};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum EventOutcome {
    Continue,
    Cancel,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum InteractAction {
    LeftClickBlock,
    RightClickBlock,
    LeftClickAir,
    RightClickAir,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum DamageCause {
    EntityAttack,
    Projectile,
    Fall,
    Fire,
    Lava,
    Drowning,
    Void,
    Explosion,
    Custom(String),
}

#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum Event {
    PlayerPreLogin(PlayerPreLoginEvent),
    PlayerJoin(PlayerJoinEvent),
    PlayerQuit(PlayerQuitEvent),
    PlayerChat(PlayerChatEvent),
    PlayerMove(PlayerMoveEvent),
    PlayerTeleport(PlayerTeleportEvent),
    PlayerToggleSneak(PlayerToggleSneakEvent),
    PlayerToggleSprint(PlayerToggleSprintEvent),
    PlayerToggleFlight(PlayerToggleFlightEvent),
    PlayerInteract(PlayerInteractEvent),
    PlayerInteractEntity(PlayerInteractEntityEvent),
    BlockBreak(BlockBreakEvent),
    BlockPlace(BlockPlaceEvent),
    EntityDamage(EntityDamageEvent),
    InventoryClick(InventoryClickEvent),
    InventoryClose(InventoryCloseEvent),
    PluginMessage(PluginMessageEvent),
    Command(CommandEvent),
    ServerTick(ServerTickEvent),
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct PlayerPreLoginEvent {
    pub name: String,
    pub player_id: PlayerId,
    pub address: Option<String>,
    pub disallow_reason: Option<TextComponent>,
}

impl PlayerPreLoginEvent {
    pub fn new(name: impl Into<String>, player_id: PlayerId) -> Self {
        Self {
            name: name.into(),
            player_id,
            address: None,
            disallow_reason: None,
        }
    }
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
    pub on_ground: bool,
}

impl PlayerMoveEvent {
    pub fn new(player_id: PlayerId, from: Location, to: Location, on_ground: bool) -> Self {
        Self {
            player_id,
            from,
            to,
            on_ground,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct PlayerTeleportEvent {
    pub player_id: PlayerId,
    pub from: Location,
    pub to: Location,
}

impl PlayerTeleportEvent {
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
pub struct PlayerToggleSneakEvent {
    pub player_id: PlayerId,
    pub sneaking: bool,
}

impl PlayerToggleSneakEvent {
    pub fn new(player_id: PlayerId, sneaking: bool) -> Self {
        Self {
            player_id,
            sneaking,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct PlayerToggleSprintEvent {
    pub player_id: PlayerId,
    pub sprinting: bool,
}

impl PlayerToggleSprintEvent {
    pub fn new(player_id: PlayerId, sprinting: bool) -> Self {
        Self {
            player_id,
            sprinting,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct PlayerToggleFlightEvent {
    pub player_id: PlayerId,
    pub flying: bool,
}

impl PlayerToggleFlightEvent {
    pub fn new(player_id: PlayerId, flying: bool) -> Self {
        Self { player_id, flying }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct PlayerInteractEvent {
    pub player_id: PlayerId,
    pub action: InteractAction,
    pub block_pos: Option<BlockPos>,
    pub face: Option<BlockFace>,
}

impl PlayerInteractEvent {
    pub fn new(
        player_id: PlayerId,
        action: InteractAction,
        block_pos: Option<BlockPos>,
        face: Option<BlockFace>,
    ) -> Self {
        Self {
            player_id,
            action,
            block_pos,
            face,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct PlayerInteractEntityEvent {
    pub player_id: PlayerId,
    pub entity_id: EntityId,
    pub is_attack: bool,
}

impl PlayerInteractEntityEvent {
    pub fn new(player_id: PlayerId, entity_id: EntityId, is_attack: bool) -> Self {
        Self {
            player_id,
            entity_id,
            is_attack,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct BlockBreakEvent {
    pub player_id: PlayerId,
    pub world: String,
    pub pos: BlockPos,
    pub block_id: String,
}

impl BlockBreakEvent {
    pub fn new(
        player_id: PlayerId,
        world: impl Into<String>,
        pos: BlockPos,
        block_id: impl Into<String>,
    ) -> Self {
        Self {
            player_id,
            world: world.into(),
            pos,
            block_id: block_id.into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct BlockPlaceEvent {
    pub player_id: PlayerId,
    pub world: String,
    pub pos: BlockPos,
    pub block_id: String,
}

impl BlockPlaceEvent {
    pub fn new(
        player_id: PlayerId,
        world: impl Into<String>,
        pos: BlockPos,
        block_id: impl Into<String>,
    ) -> Self {
        Self {
            player_id,
            world: world.into(),
            pos,
            block_id: block_id.into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct EntityDamageEvent {
    pub entity_id: EntityId,
    pub attacker_player: Option<PlayerId>,
    pub cause: DamageCause,
    pub amount: f32,
}

impl EntityDamageEvent {
    pub fn new(
        entity_id: EntityId,
        attacker_player: Option<PlayerId>,
        cause: DamageCause,
        amount: f32,
    ) -> Self {
        Self {
            entity_id,
            attacker_player,
            cause,
            amount,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct InventoryClickEvent {
    pub player_id: PlayerId,
    pub inventory_id: String,
    pub slot: u16,
    pub click: ClickType,
}

impl InventoryClickEvent {
    pub fn new(
        player_id: PlayerId,
        inventory_id: impl Into<String>,
        slot: u16,
        click: ClickType,
    ) -> Self {
        Self {
            player_id,
            inventory_id: inventory_id.into(),
            slot,
            click,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct InventoryCloseEvent {
    pub player_id: PlayerId,
    pub inventory_id: String,
}

impl InventoryCloseEvent {
    pub fn new(player_id: PlayerId, inventory_id: impl Into<String>) -> Self {
        Self {
            player_id,
            inventory_id: inventory_id.into(),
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct ServerTickEvent {
    pub tick: u64,
}

impl ServerTickEvent {
    pub const fn new(tick: u64) -> Self {
        Self { tick }
    }
}
