use crate::command::{CommandSender, CommandSpec};
use crate::error::{SdkError, SdkResult};
use crate::types::{Capabilities, Capability, PlatformKind, PlayerId, PlayerInfo, TextComponent};

pub trait HostContext: Send + Sync {
    fn platform(&self) -> PlatformKind;

    fn capabilities(&self) -> Capabilities;

    fn log_info(&self, message: &str);

    fn log_warn(&self, message: &str);

    fn log_error(&self, message: &str);

    fn online_players(&self) -> Vec<PlayerInfo> {
        Vec::new()
    }

    fn player_info(&self, _id: PlayerId) -> Option<PlayerInfo> {
        None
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

    fn reply(&self, sender: &CommandSender, message: TextComponent) -> SdkResult<()> {
        match sender {
            CommandSender::Console => {
                self.log_info(&message.plain);
                Ok(())
            }
            CommandSender::Player(id) => self.send_message(*id, message),
        }
    }

    fn kick_player(&self, _player: PlayerId, _reason: TextComponent) -> SdkResult<()> {
        Err(SdkError::Unsupported(Capability::PlayerKick))
    }

    fn transfer_player(&self, _player: PlayerId, _server_name: &str) -> SdkResult<()> {
        Err(SdkError::Unsupported(Capability::ProxyForwarding))
    }

    fn send_plugin_message(
        &self,
        _player: PlayerId,
        _channel: &str,
        _payload: &[u8],
    ) -> SdkResult<()> {
        Err(SdkError::Unsupported(Capability::PluginChannels))
    }

    fn set_tab_header_footer(
        &self,
        _player: PlayerId,
        _header: TextComponent,
        _footer: TextComponent,
    ) -> SdkResult<()> {
        Err(SdkError::Unsupported(Capability::TabList))
    }
}
