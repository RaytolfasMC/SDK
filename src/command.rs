use crate::types::PlayerId;

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum CommandSender {
    Console,
    Player(PlayerId),
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct CommandSpec {
    pub name: String,
    pub aliases: Vec<String>,
    pub permission: Option<String>,
    pub description: Option<String>,
}

impl CommandSpec {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            aliases: Vec::new(),
            permission: None,
            description: None,
        }
    }

    pub fn with_alias(mut self, alias: impl Into<String>) -> Self {
        self.aliases.push(alias.into());
        self
    }

    pub fn with_permission(mut self, permission: impl Into<String>) -> Self {
        self.permission = Some(permission.into());
        self
    }

    pub fn with_description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct CommandContext {
    pub sender: CommandSender,
    pub label: String,
    pub args: Vec<String>,
}

impl CommandContext {
    pub fn new(sender: CommandSender, label: impl Into<String>, args: Vec<String>) -> Self {
        Self {
            sender,
            label: label.into(),
            args,
        }
    }
}
