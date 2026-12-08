use std::path::PathBuf;

use crate::command::{CommandSender, CommandSpec};
use crate::error::{SdkError, SdkResult};
use crate::inventory::{InventoryViewSpec, ItemStack};
use crate::service::ServiceRegistry;
use crate::types::{
    BlockPos, Capabilities, Capability, EntityId, GameMode, Location, PlatformKind, PlayerId,
    PlayerInfo, TaskId, TextComponent,
};
use crate::ui::{BossBarSpec, ParticleSpec, ScoreboardSpec, SoundSpec, TabListSpec, TitleSpec};
use crate::world::{BlockState, HologramSpec, NpcSpec};

pub trait HostContext: Send + Sync {
    fn platform(&self) -> PlatformKind;

    fn capabilities(&self) -> Capabilities;

    fn log_info(&self, message: &str);

    fn log_warn(&self, message: &str);

    fn log_error(&self, message: &str);

    fn data_dir(&self, _plugin_id: &str) -> SdkResult<PathBuf> {
        Err(SdkError::Unsupported(Capability::DataStorage))
    }

    fn services(&self) -> SdkResult<&ServiceRegistry> {
        Err(SdkError::Unsupported(Capability::ServiceRegistry))
    }

    fn online_players(&self) -> Vec<PlayerInfo> {
        Vec::new()
    }

    fn player_info(&self, _id: PlayerId) -> Option<PlayerInfo> {
        None
    }

    fn player_location(&self, _id: PlayerId) -> SdkResult<Location> {
        Err(SdkError::Unsupported(Capability::Entities))
    }

    fn has_permission(&self, _sender: &CommandSender, _permission: &str) -> bool {
        true
    }

    fn register_command(&self, _spec: CommandSpec) -> SdkResult<()> {
        Err(SdkError::Unsupported(Capability::Commands))
    }

    fn send_message(&self, _player: PlayerId, _message: TextComponent) -> SdkResult<()> {
        Err(SdkError::Unsupported(Capability::PlayerMessaging))
    }

    fn send_action_bar(&self, _player: PlayerId, _message: TextComponent) -> SdkResult<()> {
        Err(SdkError::Unsupported(Capability::PlayerMessaging))
    }

    fn broadcast(&self, message: TextComponent) -> SdkResult<()> {
        for player in self.online_players() {
            let _ = self.send_message(player.id, message.clone());
        }
        Ok(())
    }

    fn reply(&self, sender: &CommandSender, message: TextComponent) -> SdkResult<()> {
        match sender {
            CommandSender::Console => {
                self.log_info(&message.plain);
                Ok(())
            }
            CommandSender::Player(id) => self.send_message(*id, message),
        }
    }

    fn send_title(&self, _player: PlayerId, _spec: TitleSpec) -> SdkResult<()> {
        Err(SdkError::Unsupported(Capability::Title))
    }

    fn clear_title(&self, _player: PlayerId) -> SdkResult<()> {
        Err(SdkError::Unsupported(Capability::Title))
    }

    fn show_boss_bar(&self, _player: PlayerId, _spec: BossBarSpec) -> SdkResult<()> {
        Err(SdkError::Unsupported(Capability::BossBar))
    }

    fn hide_boss_bar(&self, _player: PlayerId, _id: &str) -> SdkResult<()> {
        Err(SdkError::Unsupported(Capability::BossBar))
    }

    fn set_scoreboard(&self, _player: PlayerId, _spec: ScoreboardSpec) -> SdkResult<()> {
        Err(SdkError::Unsupported(Capability::Scoreboard))
    }

    fn remove_scoreboard(&self, _player: PlayerId, _objective: &str) -> SdkResult<()> {
        Err(SdkError::Unsupported(Capability::Scoreboard))
    }

    fn set_tab_list(&self, _player: PlayerId, _spec: TabListSpec) -> SdkResult<()> {
        Err(SdkError::Unsupported(Capability::TabList))
    }

    fn kick_player(&self, _player: PlayerId, _reason: TextComponent) -> SdkResult<()> {
        Err(SdkError::Unsupported(Capability::PlayerKick))
    }

    fn transfer_player(&self, _player: PlayerId, _server_name: &str) -> SdkResult<()> {
        Err(SdkError::Unsupported(Capability::ProxyForwarding))
    }

    fn teleport_player(&self, _player: PlayerId, _location: Location) -> SdkResult<()> {
        Err(SdkError::Unsupported(Capability::Entities))
    }

    fn set_game_mode(&self, _player: PlayerId, _mode: GameMode) -> SdkResult<()> {
        Err(SdkError::Unsupported(Capability::Entities))
    }

    fn set_allow_flight(&self, _player: PlayerId, _allowed: bool) -> SdkResult<()> {
        Err(SdkError::Unsupported(Capability::Entities))
    }

    fn open_inventory(&self, _player: PlayerId, _spec: InventoryViewSpec) -> SdkResult<()> {
        Err(SdkError::Unsupported(Capability::Inventory))
    }

    fn close_inventory(&self, _player: PlayerId) -> SdkResult<()> {
        Err(SdkError::Unsupported(Capability::Inventory))
    }

    fn give_item(&self, _player: PlayerId, _item: ItemStack) -> SdkResult<()> {
        Err(SdkError::Unsupported(Capability::Inventory))
    }

    fn clear_inventory(&self, _player: PlayerId) -> SdkResult<()> {
        Err(SdkError::Unsupported(Capability::Inventory))
    }

    fn get_block(&self, _world: &str, _pos: BlockPos) -> SdkResult<BlockState> {
        Err(SdkError::Unsupported(Capability::WorldBlocks))
    }

    fn set_block(&self, _world: &str, _pos: BlockPos, _state: BlockState) -> SdkResult<()> {
        Err(SdkError::Unsupported(Capability::WorldBlocks))
    }

    fn play_sound(&self, _player: PlayerId, _location: Location, _spec: SoundSpec) -> SdkResult<()> {
        Err(SdkError::Unsupported(Capability::Sounds))
    }

    fn spawn_particle(
        &self,
        _player: PlayerId,
        _location: Location,
        _spec: ParticleSpec,
    ) -> SdkResult<()> {
        Err(SdkError::Unsupported(Capability::Particles))
    }

    fn spawn_npc(&self, _spec: NpcSpec) -> SdkResult<EntityId> {
        Err(SdkError::Unsupported(Capability::Npcs))
    }

    fn spawn_hologram(&self, _spec: HologramSpec) -> SdkResult<EntityId> {
        Err(SdkError::Unsupported(Capability::Holograms))
    }

    fn update_hologram(&self, _entity: EntityId, _lines: Vec<TextComponent>) -> SdkResult<()> {
        Err(SdkError::Unsupported(Capability::Holograms))
    }

    fn despawn_entity(&self, _entity: EntityId) -> SdkResult<()> {
        Err(SdkError::Unsupported(Capability::Entities))
    }

    fn send_plugin_message(
        &self,
        _player: PlayerId,
        _channel: &str,
        _payload: &[u8],
    ) -> SdkResult<()> {
        Err(SdkError::Unsupported(Capability::PluginChannels))
    }

    fn send_voice_packet(&self, _player: PlayerId, _payload: &[u8]) -> SdkResult<()> {
        Err(SdkError::Unsupported(Capability::VoiceRelay))
    }

    fn schedule_once(&self, _plugin_id: &str, _delay_ticks: u64) -> SdkResult<TaskId> {
        Err(SdkError::Unsupported(Capability::Scheduler))
    }

    fn schedule_repeating(
        &self,
        _plugin_id: &str,
        _delay_ticks: u64,
        _period_ticks: u64,
    ) -> SdkResult<TaskId> {
        Err(SdkError::Unsupported(Capability::Scheduler))
    }

    fn cancel_task(&self, _task_id: TaskId) -> SdkResult<()> {
        Err(SdkError::Unsupported(Capability::Scheduler))
    }
}
