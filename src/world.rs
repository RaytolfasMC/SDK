use std::collections::BTreeMap;

use crate::types::{Location, TextComponent};

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct BlockState {
    pub id: String,
    pub properties: BTreeMap<String, String>,
}

impl BlockState {
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            properties: BTreeMap::new(),
        }
    }

    pub fn with_property(
        mut self,
        key: impl Into<String>,
        value: impl Into<String>,
    ) -> Self {
        self.properties.insert(key.into(), value.into());
        self
    }
}

#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct NpcSpec {
    pub name: TextComponent,
    pub location: Location,
    pub skin_texture: Option<String>,
    pub skin_signature: Option<String>,
    pub look_at_player: bool,
}

impl NpcSpec {
    pub fn new(name: impl Into<TextComponent>, location: Location) -> Self {
        Self {
            name: name.into(),
            location,
            skin_texture: None,
            skin_signature: None,
            look_at_player: true,
        }
    }

    pub fn with_skin(
        mut self,
        texture: impl Into<String>,
        signature: Option<String>,
    ) -> Self {
        self.skin_texture = Some(texture.into());
        self.skin_signature = signature;
        self
    }

    pub fn with_look_at_player(mut self, enabled: bool) -> Self {
        self.look_at_player = enabled;
        self
    }
}

#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct HologramSpec {
    pub location: Location,
    pub lines: Vec<TextComponent>,
    pub line_spacing: f32,
}

impl HologramSpec {
    pub fn new(location: Location, lines: Vec<TextComponent>) -> Self {
        Self {
            location,
            lines,
            line_spacing: 0.28,
        }
    }

    pub fn with_line_spacing(mut self, spacing: f32) -> Self {
        self.line_spacing = spacing;
        self
    }
}
