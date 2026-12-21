use thiserror::Error;

pub use crate::components::cartridge::error::CartridgeError;
pub use crate::components::memory::bootrom::BootromError;

#[derive(Debug, Error)]
pub enum GameBoyError {
    #[error("Failed to load the bootrom: {0}.")]
    BootromError(#[from] BootromError),

    #[error("Failed to load the cartridge: {0}.")]
    CartridgeError(#[from] CartridgeError),
}
