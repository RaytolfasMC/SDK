use crate::error::{SdkError, SdkResult};

pub const ABI_MAGIC: [u8; 4] = *b"RMCS";
pub const ABI_VERSION: u32 = 1;

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AbiHeader {
    pub magic: [u8; 4],
    pub abi_version: u32,
}

impl AbiHeader {
    pub const CURRENT: Self = Self {
        magic: ABI_MAGIC,
        abi_version: ABI_VERSION,
    };
}

pub fn check_abi_compatibility(header: AbiHeader) -> SdkResult<()> {
    if header.magic != ABI_MAGIC {
        return Err(SdkError::PluginLoadFailed("invalid RMC ABI magic".to_string()));
    }
    if header.abi_version != ABI_VERSION {
        return Err(SdkError::AbiMismatch {
            expected: ABI_VERSION,
            found: header.abi_version,
        });
    }
    Ok(())
}
