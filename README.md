# rmc-sdk

Stable, engine-agnostic Rust plugin SDK for **Noncity**, **Melon MC**, and **Pumpkin MC**.

## Design Principles

1. **Zero engine dependencies**: `rmc-sdk` never depends on `noncity`, `melon`, or `pumpkin` internals.
2. **Frozen core, additive evolution**: Public enums and structs are `#[non_exhaustive]`. New traits/methods always provide default implementations.
3. **Capability negotiation**: Plugins query `host.capabilities()` at runtime instead of hardcoding server-specific behavior.
4. **Pure Rust**: No required proc-macros or heavy transitive dependencies.

## Quick Example

```rust
use rmc_sdk::{
    CommandContext, Event, EventOutcome, HostContext, PluginMeta, RmcPlugin, SdkResult,
};

pub struct HelloPlugin;

impl RmcPlugin for HelloPlugin {
    fn meta(&self) -> PluginMeta {
        PluginMeta::new("rmc-hello", "1.0.0")
            .with_author("RaytolfasMC")
            .with_description("Example RMC plugin")
    }

    fn on_enable(&mut self, host: &dyn HostContext) -> SdkResult<()> {
        host.log_info(&format!("Enabled on {:?}", host.platform()));
        Ok(())
    }

    fn on_event(&mut self, host: &dyn HostContext, event: &Event) -> SdkResult<EventOutcome> {
        if let Event::PlayerJoin(join) = event {
            host.send_message(join.player.id, "Welcome!")?;
        }
        Ok(EventOutcome::Continue)
    }

    fn on_command(&mut self, host: &dyn HostContext, ctx: &CommandContext) -> SdkResult<bool> {
        if ctx.label.eq_ignore_ascii_case("ping") {
            host.reply(&ctx.sender, "Pong!")?;
            return Ok(true);
        }
        Ok(false)
    }
}
```
