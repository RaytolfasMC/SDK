use std::sync::{Arc, Mutex};

use rmc_sdk::{
    check_abi_compatibility, AbiHeader, Capabilities, Capability, CommandContext, CommandSender,
    CommandSpec, Event, EventOutcome, HostContext, PlatformKind, PlayerId, PlayerInfo,
    PlayerJoinEvent, PluginManager, PluginMeta, RmcPlugin, SdkError, SdkResult, TextComponent,
};

#[derive(Default)]
struct MockHost {
    platform: Option<PlatformKind>,
    caps: Capabilities,
    logs: Mutex<Vec<String>>,
    sent_messages: Mutex<Vec<(PlayerId, String)>>,
    commands: Mutex<Vec<CommandSpec>>,
}

impl MockHost {
    fn noncity() -> Self {
        Self {
            platform: Some(PlatformKind::Noncity),
            caps: Capabilities::new()
                .with(Capability::Commands)
                .with(Capability::PlayerMessaging)
                .with(Capability::ProxyForwarding),
            ..Self::default()
        }
    }

    fn melon() -> Self {
        Self {
            platform: Some(PlatformKind::MelonMc),
            caps: Capabilities::new()
                .with(Capability::Commands)
                .with(Capability::PlayerMessaging)
                .with(Capability::WorldBlocks),
            ..Self::default()
        }
    }
}

impl HostContext for MockHost {
    fn platform(&self) -> PlatformKind {
        self.platform.unwrap_or(PlatformKind::Noncity)
    }

    fn capabilities(&self) -> Capabilities {
        self.caps.clone()
    }

    fn log_info(&self, message: &str) {
        self.logs.lock().unwrap().push(message.to_string());
    }

    fn log_warn(&self, message: &str) {
        self.logs.lock().unwrap().push(format!("WARN: {message}"));
    }

    fn log_error(&self, message: &str) {
        self.logs.lock().unwrap().push(format!("ERROR: {message}"));
    }

    fn register_command(&self, spec: CommandSpec) -> SdkResult<()> {
        self.commands.lock().unwrap().push(spec);
        Ok(())
    }

    fn send_message(&self, player: PlayerId, message: TextComponent) -> SdkResult<()> {
        self.sent_messages
            .lock()
            .unwrap()
            .push((player, message.plain));
        Ok(())
    }
}

struct WelcomePlugin;

impl RmcPlugin for WelcomePlugin {
    fn meta(&self) -> PluginMeta {
        PluginMeta::new("rmc-welcome", "1.0.0")
            .with_author("RaytolfasMC")
            .require_capability(Capability::Commands)
            .require_capability(Capability::PlayerMessaging)
    }

    fn on_enable(&mut self, host: &dyn HostContext) -> SdkResult<()> {
        host.register_command(CommandSpec::new("ping").with_description("Ping command"))?;
        Ok(())
    }

    fn on_event(&mut self, host: &dyn HostContext, event: &Event) -> SdkResult<EventOutcome> {
        if let Event::PlayerJoin(join) = event {
            host.send_message(join.player.id, TextComponent::plain("Welcome!"))?;
        }
        Ok(EventOutcome::Continue)
    }

    fn on_command(&mut self, host: &dyn HostContext, ctx: &CommandContext) -> SdkResult<bool> {
        if ctx.label == "ping" {
            host.reply(&ctx.sender, TextComponent::plain("Pong!"))?;
            return Ok(true);
        }
        Ok(false)
    }
}

struct WorldOnlyPlugin;

impl RmcPlugin for WorldOnlyPlugin {
    fn meta(&self) -> PluginMeta {
        PluginMeta::new("rmc-world-only", "1.0.0").require_capability(Capability::WorldBlocks)
    }
}

#[test]
fn plugin_runs_identically_on_noncity_and_melon() {
    let player_id = PlayerId::from_bytes([7; 16]);
    for host in [Arc::new(MockHost::noncity()), Arc::new(MockHost::melon())] {
        let mut manager = PluginManager::new();
        manager.register(WelcomePlugin, host.as_ref()).unwrap();

        let join = Event::PlayerJoin(PlayerJoinEvent::new(PlayerInfo::new(
            player_id, "Alex", 774,
        )));
        assert_eq!(
            manager.dispatch_event(host.as_ref(), &join).unwrap(),
            EventOutcome::Continue
        );

        let cmd = CommandContext::new(CommandSender::Player(player_id), "ping", vec![]);
        assert!(manager.dispatch_command(host.as_ref(), &cmd).unwrap());

        let msgs = host.sent_messages.lock().unwrap();
        assert_eq!(msgs.len(), 2);
        assert_eq!(msgs[0].1, "Welcome!");
        assert_eq!(msgs[1].1, "Pong!");

        manager.disable_all(host.as_ref()).unwrap();
    }
}

#[test]
fn capability_check_rejects_unsupported_platform() {
    let noncity = MockHost::noncity();
    let mut manager = PluginManager::new();
    let err = manager.register(WorldOnlyPlugin, &noncity).unwrap_err();
    assert_eq!(err, SdkError::Unsupported(Capability::WorldBlocks));
}

#[test]
fn abi_header_validation_works() {
    assert!(check_abi_compatibility(AbiHeader::CURRENT).is_ok());
    assert_eq!(
        check_abi_compatibility(AbiHeader {
            magic: *b"RMCS",
            abi_version: 99,
        })
        .unwrap_err(),
        SdkError::AbiMismatch {
            expected: 1,
            found: 99
        }
    );
}
