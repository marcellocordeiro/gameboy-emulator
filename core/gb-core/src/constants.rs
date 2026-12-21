pub use crate::components::apu::{AUDIO_BUFFER_SIZE, AUDIO_SAMPLE_RATE};
pub use crate::components::ppu::constants::{
    TILE_BANK_DATA_HEIGHT,
    TILE_BANK_DATA_SIZE,
    TILE_BANK_DATA_WIDTH,
};
pub use crate::utils::framebuffer::{FRAMEBUFFER_BYTES_SIZE, FRAMEBUFFER_SIZE};

pub const ONE_KIB: usize = 0x400;
pub const ONE_MIB_TO_KIB: usize = 1024;

pub const CPU_CLOCK_RATE: usize = 4194304;
pub const CPU_APPROX_M_CYCLES_PER_FRAME: usize = 70224;

pub const SCREEN_WIDTH: usize = 160;
pub const SCREEN_HEIGHT: usize = 144;

pub const BOOTROM_EXTENSIONS_DESCRIPTION: &str = "Game Boy bootrom";
pub const BOOTROM_EXTENSIONS: [&str; 2] = ["gb", "gbc"];

pub const ROM_EXTENSIONS_DESCRIPTION: &str = "Game Boy/Game Boy Color ROM";
pub const ROM_EXTENSIONS: [&str; 2] = ["gb", "gbc"];

pub const BATTERY_EXTENSIONS_DESCRIPTION: &str = "Game Boy/Game Boy Color Battery";
pub const BATTERY_EXTENSIONS: [&str; 1] = ["srm"];
