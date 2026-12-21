pub use palettes::Palettes;
pub use tiles::Tiles;

use crate::GameBoy;
use crate::components::memory::MemoryInterface as _;
use crate::types::{CpuInterrupts, CpuRegisters, Framebuffer};

pub trait Views {
    #[must_use]
    fn palettes(&self) -> Palettes;

    #[must_use]
    fn tiles(&self) -> Tiles;

    #[must_use]
    fn cpu_registers(&self) -> CpuRegisters;

    #[must_use]
    fn cpu_interrupts(&self) -> CpuInterrupts;

    #[must_use]
    fn framebuffer(&self) -> Framebuffer;
}

impl Views for GameBoy {
    #[inline]
    fn palettes(&self) -> Palettes {
        Palettes::new(self)
    }

    #[inline]
    fn tiles(&self) -> Tiles {
        Tiles::new(self)
    }

    #[inline]
    fn cpu_registers(&self) -> CpuRegisters {
        self.cpu.registers().clone()
    }

    #[inline]
    fn cpu_interrupts(&self) -> CpuInterrupts {
        self.memory().interrupts().clone()
    }

    #[inline]
    fn framebuffer(&self) -> Framebuffer {
        self.memory.ppu.screen().clone()
    }
}

pub trait RefViews {
    #[must_use]
    fn cpu_registers(&self) -> &CpuRegisters;

    #[must_use]
    fn cpu_interrupts(&self) -> &CpuInterrupts;

    #[must_use]
    fn framebuffer(&self) -> &Framebuffer;
}

impl RefViews for GameBoy {
    #[inline]
    fn cpu_registers(&self) -> &CpuRegisters {
        self.cpu.registers()
    }

    #[inline]
    fn cpu_interrupts(&self) -> &CpuInterrupts {
        self.memory.interrupts()
    }

    #[inline]
    fn framebuffer(&self) -> &Framebuffer {
        self.memory.ppu.screen()
    }
}

mod palettes;
mod tiles;
