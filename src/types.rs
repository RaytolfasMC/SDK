use std::collections::BTreeSet;
use std::fmt;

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

    pub const fn nil() -> Self {
        Self([0; 16])
    }

    pub const fn as_bytes(&self) -> &[u8; 16] {
        &self.0
    }
}

impl fmt::Display for PlayerId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let b = &self.0;
        write!(
            f,
            "{:02x}{:02x}{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}",
            b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7], b[8], b[9], b[10], b[11], b[12], b[13], b[14], b[15]
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct EntityId(pub u64);

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct WorldId(pub String);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct TaskId(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum GameMode {
    Survival,
    Creative,
    Adventure,
    Spectator,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Dimension {
    Overworld,
    Nether,
    End,
    Custom(String),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vector3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

impl Vector3 {
    pub const ZERO: Self = Self {
        x: 0.0,
        y: 0.0,
        z: 0.0,
    };

    pub const fn new(x: f64, y: f64, z: f64) -> Self {
        Self { x, y, z }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct BlockPos {
    pub x: i32,
    pub y: i32,
    pub z: i32,
}

impl BlockPos {
    pub const fn new(x: i32, y: i32, z: i32) -> Self {
        Self { x, y, z }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ChunkCoord {
    pub x: i32,
    pub z: i32,
}

impl ChunkCoord {
    pub const fn new(x: i32, z: i32) -> Self {
        Self { x, z }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum BlockFace {
    Up,
    Down,
    North,
    South,
    East,
    West,
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct RegionBounds {
    pub world: String,
    pub min: BlockPos,
    pub max: BlockPos,
}

impl RegionBounds {
    pub fn new(world: impl Into<String>, a: BlockPos, b: BlockPos) -> Self {
        Self {
            world: world.into(),
            min: BlockPos::new(a.x.min(b.x), a.y.min(b.y), a.z.min(b.z)),
            max: BlockPos::new(a.x.max(b.x), a.y.max(b.y), a.z.max(b.z)),
        }
    }

    pub fn contains(&self, world: &str, pos: BlockPos) -> bool {
        self.world == world
            && pos.x >= self.min.x
            && pos.x <= self.max.x
            && pos.y >= self.min.y
            && pos.y <= self.max.y
            && pos.z >= self.min.z
            && pos.z <= self.max.z
    }
}

#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct Location {
    pub world: Option<String>,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub yaw: f32,
    pub pitch: f32,
}

impl Location {
    pub const fn new(x: f64, y: f64, z: f64, yaw: f32, pitch: f32) -> Self {
        Self {
            world: None,
            x,
            y,
            z,
            yaw,
            pitch,
        }
    }

    pub fn in_world(mut self, world: impl Into<String>) -> Self {
        self.world = Some(world.into());
        self
    }

    pub fn to_block_pos(&self) -> BlockPos {
        BlockPos::new(
            self.x.floor() as i32,
            self.y.floor() as i32,
            self.z.floor() as i32,
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct PlayerInfo {
    pub id: PlayerId,
    pub name: String,
    pub protocol_version: i32,
    pub server_name: Option<String>,
    pub address: Option<String>,
    pub locale: Option<String>,
}

impl PlayerInfo {
    pub fn new(id: PlayerId, name: impl Into<String>, protocol_version: i32) -> Self {
        Self {
            id,
            name: name.into(),
            protocol_version,
            server_name: None,
            address: None,
            locale: None,
        }
    }

    pub fn with_server_name(mut self, server_name: impl Into<String>) -> Self {
        self.server_name = Some(server_name.into());
        self
    }

    pub fn with_address(mut self, address: impl Into<String>) -> Self {
        self.address = Some(address.into());
        self
    }

    pub fn with_locale(mut self, locale: impl Into<String>) -> Self {
        self.locale = Some(locale.into());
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
    pub dependencies: Vec<String>,
    pub soft_dependencies: Vec<String>,
}

impl PluginMeta {
    pub fn new(id: impl Into<String>, version: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            version: version.into(),
            authors: Vec::new(),
            description: None,
            required_capabilities: Vec::new(),
            dependencies: Vec::new(),
            soft_dependencies: Vec::new(),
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

    pub fn depend(mut self, plugin_id: impl Into<String>) -> Self {
        self.dependencies.push(plugin_id.into());
        self
    }

    pub fn soft_depend(mut self, plugin_id: impl Into<String>) -> Self {
        self.soft_dependencies.push(plugin_id.into());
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
    BossBar,
    Title,
    Permissions,
    WorldBlocks,
    Entities,
    Inventory,
    Holograms,
    Npcs,
    Particles,
    Sounds,
    VoiceRelay,
    Scheduler,
    DataStorage,
    ServiceRegistry,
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
