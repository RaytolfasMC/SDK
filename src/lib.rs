pub mod abi;
pub mod command;
pub mod error;
pub mod event;
pub mod host;
pub mod plugin;
pub mod types;

pub use abi::{check_abi_compatibility, AbiHeader, ABI_MAGIC, ABI_VERSION};
pub use command::{CommandContext, CommandSender, CommandSpec};
pub use error::{SdkError, SdkResult};
pub use event::{
    CommandEvent, Event, EventOutcome, PlayerChatEvent, PlayerJoinEvent, PlayerMoveEvent,
    PlayerQuitEvent, PluginMessageEvent,
};
pub use host::HostContext;
pub use plugin::{PluginManager, RmcPlugin};
pub use types::{
    Capabilities, Capability, GameMode, Location, PlatformKind, PlayerId, PlayerInfo, PluginMeta,
    TextComponent,
};
