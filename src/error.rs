use std::fmt;

use crate::types::{Capability, EntityId};

pub type SdkResult<T> = Result<T, SdkError>;

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum SdkError {
    Unsupported(Capability),
    PlayerNotFound(String),
    EntityNotFound(EntityId),
    WorldNotFound(String),
    PermissionDenied(String),
    InvalidArgument(String),
    ServiceNotFound(String),
    MissingDependency(String),
    AbiMismatch { expected: u32, found: u32 },
    PluginLoadFailed(String),
    Io(String),
    Internal(String),
}

impl From<std::io::Error> for SdkError {
    fn from(err: std::io::Error) -> Self {
        Self::Io(err.to_string())
    }
}

impl fmt::Display for SdkError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unsupported(cap) => write!(f, "host does not support capability: {cap:?}"),
            Self::PlayerNotFound(id) => write!(f, "player not found: {id}"),
            Self::EntityNotFound(id) => write!(f, "entity not found: {}", id.0),
            Self::WorldNotFound(name) => write!(f, "world not found: {name}"),
            Self::PermissionDenied(perm) => write!(f, "permission denied: {perm}"),
            Self::InvalidArgument(msg) => write!(f, "invalid argument: {msg}"),
            Self::ServiceNotFound(name) => write!(f, "service not found: {name}"),
            Self::MissingDependency(dep) => write!(f, "missing plugin dependency: {dep}"),
            Self::AbiMismatch { expected, found } => {
                write!(f, "ABI version mismatch: expected {expected}, found {found}")
            }
            Self::PluginLoadFailed(msg) => write!(f, "plugin load failed: {msg}"),
            Self::Io(msg) => write!(f, "I/O error: {msg}"),
            Self::Internal(msg) => write!(f, "internal host error: {msg}"),
        }
    }
}

impl std::error::Error for SdkError {}
