pub use crate::components::apu::{
    AudioBuffer,
    AudioBufferSender,
    Channels as ApuChannels,
    StereoSample,
};
pub use crate::components::cpu::registers::Registers as CpuRegisters;
pub use crate::components::memory::MemoryInterface;
pub use crate::components::memory::interrupts::Interrupts as CpuInterrupts;
pub use crate::components::ppu::types::{ColorPalettes, TileBankDataPixels};
pub use crate::utils::button::Button;
pub use crate::utils::framebuffer::{Framebuffer, FramebufferBytes, FramebufferPixels};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum DeviceModel {
    #[default]
    Dmg,
    Cgb,
}

impl DeviceModel {
    #[must_use]
    pub fn is_cgb(self) -> bool {
        self == Self::Cgb
    }
}
