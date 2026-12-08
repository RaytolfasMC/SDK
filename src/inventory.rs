use crate::types::TextComponent;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum EquipmentSlot {
    MainHand,
    OffHand,
    Helmet,
    Chestplate,
    Leggings,
    Boots,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum InventoryType {
    Chest,
    Hopper,
    Dropper,
    Anvil,
    Crafting,
    Player,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ClickType {
    Left,
    Right,
    ShiftLeft,
    ShiftRight,
    Middle,
    Drop,
    DoubleClick,
    NumberKey(u8),
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct ItemStack {
    pub material: String,
    pub amount: u8,
    pub display_name: Option<TextComponent>,
    pub lore: Vec<TextComponent>,
    pub custom_model_data: Option<i32>,
    pub glinting: bool,
}

impl ItemStack {
    pub fn new(material: impl Into<String>, amount: u8) -> Self {
        Self {
            material: material.into(),
            amount,
            display_name: None,
            lore: Vec::new(),
            custom_model_data: None,
            glinting: false,
        }
    }

    pub fn with_name(mut self, name: impl Into<TextComponent>) -> Self {
        self.display_name = Some(name.into());
        self
    }

    pub fn with_lore(mut self, lore: Vec<TextComponent>) -> Self {
        self.lore = lore;
        self
    }

    pub fn with_custom_model_data(mut self, data: i32) -> Self {
        self.custom_model_data = Some(data);
        self
    }

    pub fn with_glint(mut self, glinting: bool) -> Self {
        self.glinting = glinting;
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct InventorySlot {
    pub slot: u16,
    pub item: ItemStack,
}

impl InventorySlot {
    pub fn new(slot: u16, item: ItemStack) -> Self {
        Self { slot, item }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct InventoryViewSpec {
    pub id: String,
    pub title: TextComponent,
    pub kind: InventoryType,
    pub size: u16,
    pub items: Vec<InventorySlot>,
}

impl InventoryViewSpec {
    pub fn new(
        id: impl Into<String>,
        title: impl Into<TextComponent>,
        kind: InventoryType,
        size: u16,
    ) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            kind,
            size,
            items: Vec::new(),
        }
    }

    pub fn with_item(mut self, slot: u16, item: ItemStack) -> Self {
        self.items.push(InventorySlot::new(slot, item));
        self
    }
}
