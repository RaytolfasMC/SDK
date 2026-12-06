use std::fmt;

use crate::types::Capability;

pub type SdkResult<T> = Result<T, SdkError>;

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum SdkError {
    Unsupported(Capability),
    PlayerNotFound(String),
    PermissionDenied(String),
    InvalidArgument(String),
    AbiMismatch { expected: u32, found: u32 },
    PluginLoadFailed(String),
    Internal(String),
}

impl fmt::Display for SdkError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unsupported(cap) => write!(f, "host does not support capability: {cap:?}"),
            Self::PlayerNotFound(id) => write!(f, "player not found: {id}"),
            Self::PermissionDenied(perm) => write!(f, "permission denied: {perm}"),
            Self::InvalidArgument(msg) => write!(f, "invalid argument: {msg}"),
            Self::AbiMismatch { expected, found } => {
                write!(f, "ABI version mismatch: expected {expected}, found {found}")
            }
            Self::PluginLoadFailed(msg) => write!(f, "plugin load failed: {msg}"),
            Self::Internal(msg) => write!(f, "internal host error: {msg}"),
        }
    }
}

impl std::error::Error for SdkError {}
