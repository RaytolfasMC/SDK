use crate::command::CommandContext;
use crate::error::{SdkError, SdkResult};
use crate::event::{Event, EventOutcome};
use crate::host::HostContext;
use crate::types::PluginMeta;

pub trait RmcPlugin: Send + Sync {
    fn meta(&self) -> PluginMeta;

    fn on_load(&mut self, _host: &dyn HostContext) -> SdkResult<()> {
        Ok(())
    }

    fn on_enable(&mut self, _host: &dyn HostContext) -> SdkResult<()> {
        Ok(())
    }

    fn on_disable(&mut self, _host: &dyn HostContext) -> SdkResult<()> {
        Ok(())
    }

    fn on_event(&mut self, _host: &dyn HostContext, _event: &Event) -> SdkResult<EventOutcome> {
        Ok(EventOutcome::Continue)
    }

    fn on_command(&mut self, _host: &dyn HostContext, _ctx: &CommandContext) -> SdkResult<bool> {
        Ok(false)
    }
}

#[derive(Default)]
pub struct PluginManager {
    plugins: Vec<Box<dyn RmcPlugin>>,
}

impl PluginManager {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register<P: RmcPlugin + 'static>(
        &mut self,
        mut plugin: P,
        host: &dyn HostContext,
    ) -> SdkResult<()> {
        let meta = plugin.meta();
        let caps = host.capabilities();
        if let Some(missing) = caps.missing_for(&meta.required_capabilities).next() {
            return Err(SdkError::Unsupported(missing));
        }
        plugin.on_load(host)?;
        plugin.on_enable(host)?;
        self.plugins.push(Box::new(plugin));
        Ok(())
    }

    pub fn dispatch_event(
        &mut self,
        host: &dyn HostContext,
        event: &Event,
    ) -> SdkResult<EventOutcome> {
        for plugin in &mut self.plugins {
            if plugin.on_event(host, event)? == EventOutcome::Cancel {
                return Ok(EventOutcome::Cancel);
            }
        }
        Ok(EventOutcome::Continue)
    }

    pub fn dispatch_command(
        &mut self,
        host: &dyn HostContext,
        ctx: &CommandContext,
    ) -> SdkResult<bool> {
        for plugin in &mut self.plugins {
            if plugin.on_command(host, ctx)? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    pub fn disable_all(&mut self, host: &dyn HostContext) -> SdkResult<()> {
        for plugin in self.plugins.iter_mut().rev() {
            plugin.on_disable(host)?;
        }
        self.plugins.clear();
        Ok(())
    }

    pub fn len(&self) -> usize {
        self.plugins.len()
    }

    pub fn is_empty(&self) -> bool {
        self.plugins.is_empty()
    }
}
