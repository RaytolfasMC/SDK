use std::collections::BTreeSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum PlatformKind {
    Noncity,
    MelonMc,
    PumpkinMc,
    Custom(&'static str),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PlayerId(pub [u8; 16]);

impl PlayerId {
    pub const fn from_bytes(bytes: [u8; 16]) -> Self {
        Self(bytes)
    }

    pub const fn as_bytes(&self) -> &[u8; 16] {
        &self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum GameMode {
    Survival,
    Creative,
    Adventure,
    Spectator,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct Location {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub yaw: f32,
    pub pitch: f32,
}

impl Location {
    pub const fn new(x: f64, y: f64, z: f64, yaw: f32, pitch: f32) -> Self {
        Self {
            x,
            y,
            z,
            yaw,
            pitch,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct PlayerInfo {
    pub id: PlayerId,
    pub name: String,
    pub protocol_version: i32,
    pub server_name: Option<String>,
}

impl PlayerInfo {
    pub fn new(id: PlayerId, name: impl Into<String>, protocol_version: i32) -> Self {
        Self {
            id,
            name: name.into(),
            protocol_version,
            server_name: None,
        }
    }

    pub fn with_server_name(mut self, server_name: impl Into<String>) -> Self {
        self.server_name = Some(server_name.into());
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct TextComponent {
    pub plain: String,
    pub mini_message: Option<String>,
}

impl TextComponent {
    pub fn plain(text: impl Into<String>) -> Self {
        Self {
            plain: text.into(),
            mini_message: None,
        }
    }

    pub fn mini(text: impl Into<String>) -> Self {
        let s = text.into();
        Self {
            plain: s.clone(),
            mini_message: Some(s),
        }
    }
}

impl From<&str> for TextComponent {
    fn from(value: &str) -> Self {
        Self::plain(value)
    }
}

impl From<String> for TextComponent {
    fn from(value: String) -> Self {
        Self::plain(value)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct PluginMeta {
    pub id: String,
    pub version: String,
    pub authors: Vec<String>,
    pub description: Option<String>,
    pub required_capabilities: Vec<Capability>,
}

impl PluginMeta {
    pub fn new(id: impl Into<String>, version: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            version: version.into(),
            authors: Vec::new(),
            description: None,
            required_capabilities: Vec::new(),
        }
    }

    pub fn with_author(mut self, author: impl Into<String>) -> Self {
        self.authors.push(author.into());
        self
    }

    pub fn with_description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn require_capability(mut self, capability: Capability) -> Self {
        self.required_capabilities.push(capability);
        self
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum Capability {
    Commands,
    PlayerMessaging,
    PlayerKick,
    ProxyForwarding,
    PluginChannels,
    Scoreboard,
    TabList,
    Permissions,
    WorldBlocks,
    Entities,
    Inventory,
    VoiceRelay,
    Scheduler,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Capabilities {
    set: BTreeSet<Capability>,
}

impl Capabilities {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with(mut self, capability: Capability) -> Self {
        self.set.insert(capability);
        self
    }

    pub fn insert(&mut self, capability: Capability) {
        self.set.insert(capability);
    }

    pub fn supports(&self, capability: Capability) -> bool {
        self.set.contains(&capability)
    }

    pub fn missing_for<'a>(
        &self,
        required: &'a [Capability],
    ) -> impl Iterator<Item = Capability> + 'a {
        let supported = self.set.clone();
        required
            .iter()
            .copied()
            .filter(move |cap| !supported.contains(cap))
    }
}
