use std::sync::Arc;

use thiserror::Error;

use self::bootrom::{Bootrom, BootromError};
use self::high_ram::HighRam;
use self::interrupts::Interrupts;
use self::key1::Key1;
use self::undocumented_registers::UndocumentedRegisters;
use self::work_ram::WorkRam;
use super::cartridge::Cartridge;
use super::cartridge::error::CartridgeError;
use crate::DeviceModel;
use crate::components::apu::Apu;
use crate::components::joypad::Joypad;
use crate::components::memory::key0::Key0;
use crate::components::ppu::Ppu;
use crate::components::serial::Serial;
use crate::components::timer::Timer;
use crate::utils::events::Events;
use crate::utils::macros::{device_is_cgb, in_cgb_mode};

#[derive(Debug, Error)]
pub enum Error {
    #[error("Unable to load the bootrom: {0}.")]
    BootromError(#[from] BootromError),

    #[error("Unable to load the cartridge: {0}.")]
    CartridgeError(#[from] CartridgeError),
}

pub trait MemoryInterface {
    fn cycle(&mut self);

    fn read(&self, address: u16) -> u8;
    fn write(&mut self, address: u16, value: u8);

    fn read_cycle(&mut self, address: u16) -> u8;
    fn write_cycle(&mut self, address: u16, value: u8);

    fn events(&self) -> &Events;
    fn events_mut(&mut self) -> &mut Events;

    fn process_speed_switch(&mut self);

    fn apu(&self) -> &Apu;
    fn apu_mut(&mut self) -> &mut Apu;

    fn key1(&self) -> &Key1;
    fn key1_mut(&mut self) -> &mut Key1;

    fn interrupts(&self) -> &Interrupts;
    fn interrupts_mut(&mut self) -> &mut Interrupts;
}

pub struct Memory {
    events: Events,

    bootrom: Bootrom,

    wram: WorkRam,
    hram: HighRam,

    pub(crate) cartridge: Option<Cartridge>,
    pub ppu: Ppu,
    pub(crate) apu: Apu,

    pub(crate) joypad: Joypad,
    pub serial: Serial,
    timer: Timer,

    key0: Key0,
    key1: Key1,
    undocumented_registers: UndocumentedRegisters,

    pub interrupts: Interrupts,

    cgb_mode: bool,
    device_model: DeviceModel,
}

impl MemoryInterface for Memory {
    fn cycle(&mut self) {
        self.cycle();
    }

    fn read(&self, address: u16) -> u8 {
        match address {
            0x0000..=0x00FF if self.bootrom.mapped() => self.bootrom.read(address),

            0x0200..=0x08FF if self.bootrom.mapped() && device_is_cgb!(self) => {
                self.bootrom.read(address)
            }

            0x0000..=0x3FFF => {
                self.cartridge
                    .as_ref()
                    .map_or(0xFF, |c| c.read_rom_bank_0(address))
            }

            0x4000..=0x7FFF => {
                self.cartridge
                    .as_ref()
                    .map_or(0xFF, |c| c.read_rom_bank_x(address))
            }

            0x8000..=0x9FFF => self.ppu.read_vram(address),

            0xA000..=0xBFFF => {
                self.cartridge
                    .as_ref()
                    .expect("Cartridge should be loaded")
                    .read_ram(address)
            }

            0xC000..=0xFDFF => self.wram.read(address),
            0xFE00..=0xFE9F => self.ppu.read_oam(address),

            0xFEA0..=0xFEFF => unreachable!("Accessing prohibited area: {address:#06x}"),

            // I/O registers
            0xFF00 => self.joypad.read(),

            0xFF01 => self.serial.read_sb(),
            0xFF02 => self.serial.read_sc(),

            0xFF04..=0xFF07 => self.timer.read(address),

            0xFF0F => self.interrupts.read_flags(),

            0xFF10..=0xFF14 => self.apu.read(address),
            0xFF16..=0xFF1E => self.apu.read(address),
            0xFF20..=0xFF26 => self.apu.read(address),
            0xFF30..=0xFF3F => self.apu.read(address),

            0xFF40 => self.ppu.read_lcdc(),
            0xFF41 => self.ppu.read_stat(),
            0xFF42 => self.ppu.read_scy(),
            0xFF43 => self.ppu.read_scx(),
            0xFF44 => self.ppu.read_ly(),
            0xFF45 => self.ppu.read_lyc(),
            0xFF46 => self.ppu.oam_dma.read(),
            0xFF47 => self.ppu.read_bgp(),
            0xFF48 => self.ppu.read_obp0(),
            0xFF49 => self.ppu.read_obp1(),
            0xFF4A => self.ppu.read_wy(),
            0xFF4B => self.ppu.read_wx(),

            0xFF4C => self.key0.read(), // (CGB) KEY0: CGB mode

            0xFF4D => self.key1.read(), // (CGB) KEY1: Prepare speed switch

            0xFF4F => self.ppu.vram.read_vbk(), // (CGB) VRAM bank selection

            0xFF50 => self.bootrom.read_status(),

            // (CGB) VRAM DMA
            0xFF51 => self.ppu.vram_dma.read_hdma1(),
            0xFF52 => self.ppu.vram_dma.read_hdma2(),
            0xFF53 => self.ppu.vram_dma.read_hdma3(),
            0xFF54 => self.ppu.vram_dma.read_hdma4(),
            0xFF55 => self.ppu.vram_dma.read_hdma5(),

            0xFF56 => 0xFF, // (CGB) RP: Infrared

            // (CGB) BG / OBJ Palettes
            0xFF68 => self.ppu.read_bcps(),
            0xFF69 => self.ppu.read_bcpd(),
            0xFF6A => self.ppu.read_ocps(),
            0xFF6B => self.ppu.read_ocpd(),

            0xFF6C => self.ppu.read_opri(),

            0xFF70 => self.wram.read_svbk(), // (CGB) WRAM bank selection

            0xFF72 => self.undocumented_registers.read_0xff72(),
            0xFF73 => self.undocumented_registers.read_0xff73(),
            0xFF74 => self.undocumented_registers.read_0xff74(),
            0xFF75 => self.undocumented_registers.read_0xff75(),

            0xFF76 | 0xFF77 => self.apu.read(address),

            0xFF80..=0xFFFE => self.hram.read(address),

            0xFFFF => self.interrupts.read_enable(),

            // Unused
            0xFF03
            | 0xFF08..=0xFF0E
            | 0xFF15
            | 0xFF1F
            | 0xFF27..=0xFF2F
            | 0xFF4E
            | 0xFF57..=0xFF67
            | 0xFF6D..=0xFF6F
            | 0xFF71
            | 0xFF78..=0xFF7F => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8) {
        match address {
            0x0000..=0x00FF if self.bootrom.mapped() => (),
            0x0200..=0x08FF if self.bootrom.mapped() && device_is_cgb!(self) => (),

            0x0000..=0x7FFF => {
                self.cartridge
                    .as_mut()
                    .expect("Cartridge should be loaded")
                    .write_rom(address, value);
            }

            0x8000..=0x9FFF => self.ppu.write_vram(address, value),

            0xA000..=0xBFFF => {
                self.cartridge
                    .as_mut()
                    .expect("Cartridge should be loaded")
                    .write_ram(address, value);
            }

            0xC000..=0xFDFF => self.wram.write(address, value),
            0xFE00..=0xFE9F => self.ppu.write_oam(address, value),

            0xFEA0..=0xFEFF => (), // Prohibited area, but some games will attempt to write here

            // I/O registers
            0xFF00 => self.joypad.write(value),

            0xFF01 => self.serial.write_sb(value),
            0xFF02 => self.serial.write_sc(value),

            0xFF04..=0xFF07 => self.timer.write(address, value),

            0xFF0F => self.interrupts.write_flags(value),

            0xFF10..=0xFF14 => self.apu.write(address, value),
            0xFF16..=0xFF1E => self.apu.write(address, value),
            0xFF20..=0xFF26 => self.apu.write(address, value),
            0xFF30..=0xFF3F => self.apu.write(address, value),

            0xFF40 => self.ppu.write_lcdc(value),
            0xFF41 => self.ppu.write_stat(value),
            0xFF42 => self.ppu.write_scy(value),
            0xFF43 => self.ppu.write_scx(value),
            0xFF44 => (), // LY
            0xFF45 => self.ppu.write_lyc(value),
            0xFF46 => self.ppu.oam_dma.write(value),
            0xFF47 => self.ppu.write_bgp(value),
            0xFF48 => self.ppu.write_obp0(value),
            0xFF49 => self.ppu.write_obp1(value),
            0xFF4A => self.ppu.write_wy(value),
            0xFF4B => self.ppu.write_wx(value),

            // (CGB) KEY0: CGB mode
            0xFF4C => {
                self.key0.write(value);
                self.set_cgb_mode(self.key0.cgb_mode);
            }

            0xFF4D => self.key1.write(value), // (CGB) KEY1: Prepare speed switch

            0xFF4F => self.ppu.vram.write_vbk(value), // (CGB) VRAM bank selection

            0xFF50 => self.write_bootrom_bank(value),

            // (CGB) VRAM DMA.
            0xFF51 => self.ppu.vram_dma.write_hdma1(value),
            0xFF52 => self.ppu.vram_dma.write_hdma2(value),
            0xFF53 => self.ppu.vram_dma.write_hdma3(value),
            0xFF54 => self.ppu.vram_dma.write_hdma4(value),
            0xFF55 => self.ppu.vram_dma.write_hdma5(value),

            0xFF56 => (), // (CGB) RP: Infrared

            // (CGB) BG / OBJ Palettes
            0xFF68 => self.ppu.write_bcps(value),
            0xFF69 => self.ppu.write_bcpd(value),
            0xFF6A => self.ppu.write_ocps(value),
            0xFF6B => self.ppu.write_ocpd(value),

            0xFF6C => self.ppu.write_opri(value),

            0xFF70 => self.wram.write_svbk(value), // (CGB) WRAM bank selection

            0xFF72 => self.undocumented_registers.write_0xff72(value),
            0xFF73 => self.undocumented_registers.write_0xff73(value),
            0xFF74 => self.undocumented_registers.write_0xff74(value),
            0xFF75 => self.undocumented_registers.write_0xff75(value),

            0xFF76 | 0xFF77 => self.apu.write(address, value),

            0xFF80..=0xFFFE => self.hram.write(address, value),

            0xFFFF => self.interrupts.write_enable(value),

            // Unused
            0xFF03
            | 0xFF08..=0xFF0E
            | 0xFF15
            | 0xFF1F
            | 0xFF27..=0xFF2F
            | 0xFF4E
            | 0xFF57..=0xFF67
            | 0xFF6D..=0xFF6F
            | 0xFF71
            | 0xFF78..=0xFF7F => (),
        }
    }

    fn read_cycle(&mut self, address: u16) -> u8 {
        // Reading/writing before cycling fixes `timer/rapid_toggle`
        let value = self.read(address);
        self.cycle();
        value
    }

    fn write_cycle(&mut self, address: u16, value: u8) {
        // Reading/writing before cycling fixes `timer/rapid_toggle`
        self.write(address, value);
        self.cycle();
    }

    fn events(&self) -> &Events {
        &self.events
    }

    fn events_mut(&mut self) -> &mut Events {
        &mut self.events
    }

    fn process_speed_switch(&mut self) {
        self.key1.process();
        self.apu.set_double_speed(self.key1.double_speed());
    }

    fn apu(&self) -> &Apu {
        &self.apu
    }

    fn apu_mut(&mut self) -> &mut Apu {
        &mut self.apu
    }

    fn key1(&self) -> &Key1 {
        &self.key1
    }

    fn key1_mut(&mut self) -> &mut Key1 {
        &mut self.key1
    }

    fn interrupts(&self) -> &Interrupts {
        &self.interrupts
    }

    fn interrupts_mut(&mut self) -> &mut Interrupts {
        &mut self.interrupts
    }
}

impl Memory {
    #[must_use]
    pub fn with_device_model(device_model: DeviceModel) -> Self {
        Self {
            events: Events::default(),
            bootrom: Bootrom::default(),
            wram: WorkRam::with_device_model(device_model),
            hram: HighRam::default(),
            cartridge: Option::default(),
            ppu: Ppu::with_device_model(device_model),
            apu: Apu::with_device_model(device_model),
            joypad: Joypad::default(),
            serial: Serial::with_device_model(device_model),
            timer: Timer::default(),
            key1: Key1::with_device_model(device_model),
            interrupts: Interrupts::default(),
            undocumented_registers: UndocumentedRegisters::with_device_model(device_model),
            key0: Key0::with_device_model(device_model),
            cgb_mode: device_model.is_cgb(),
            device_model,
        }
    }

    pub fn set_cgb_mode(&mut self, value: bool) {
        if value == self.cgb_mode {
            return;
        }

        assert!(device_is_cgb!(self));

        self.wram.set_cgb_mode(value);
        self.ppu.set_cgb_mode(value);
        self.key1.set_cgb_mode(value);
        self.undocumented_registers.set_cgb_mode(value);
        self.apu.set_cgb_mode(value);
        self.serial.set_cgb_mode(value);

        self.cgb_mode = value;
    }

    pub fn write_bootrom_bank(&mut self, value: u8) {
        if !self.bootrom.mapped() {
            return;
        }

        let lock = (value & 0b1) != 0;
        // Unclear whether it's possible to lock with any value besides the first bit being 1
        assert!(lock, "Writing to BANK register with value {value}");

        if lock {
            self.bootrom.unmap();
            self.key0.handle_locked_bootrom();
            self.ppu.handle_locked_bootrom();
            self.wram.handle_locked_bootrom();
        }
    }

    fn cycle(&mut self) {
        self.perform_oam_dma();
        self.perform_vram_dma();

        for i in 0..4 {
            self.timer.tick();

            if !self.key1.double_speed() || i & 0b1 == 0 {
                self.apu.tick(self.timer.read_div());
                self.ppu.tick(&mut self.events);
            }
        }

        self.check_interrupts();
    }

    fn check_interrupts(&mut self) {
        if self.ppu.vblank_irq {
            self.interrupts.request_vblank();
            self.ppu.vblank_irq = false;
        }

        if self.ppu.stat_irq {
            self.interrupts.request_lcd_stat();
            self.ppu.stat_irq = false;
        }

        if self.timer.irq {
            self.interrupts.request_timer();
            self.timer.irq = false;
        }

        if self.serial.irq {
            self.interrupts.request_serial();
            self.serial.irq = false;
        }

        if self.joypad.irq {
            self.interrupts.request_joypad();
            self.joypad.irq = false;
        }
    }

    pub(crate) fn load(&mut self, rom: Arc<[u8]>, bootrom: Option<Arc<[u8]>>) -> Result<(), Error> {
        let cartridge = Cartridge::new(rom)?;

        if let Some(bootrom) = bootrom {
            self.bootrom = Bootrom::try_new(self.device_model, bootrom)?;
        } else {
            self.skip_bootrom(&cartridge);
        }

        self.cartridge = Some(cartridge);

        Ok(())
    }

    pub(crate) fn skip_bootrom(&mut self, cartridge: &Cartridge) {
        if device_is_cgb!(self) {
            self.key0
                .set_cgb_mode(cartridge.info.cgb_flag.has_cgb_support());
            self.set_cgb_mode(self.key0.cgb_mode);
        }

        self.bootrom.unmap();
        self.key0.handle_locked_bootrom();
        self.ppu.handle_locked_bootrom();
        self.wram.handle_locked_bootrom();

        self.apu.skip_bootrom();
        self.ppu.skip_bootrom(cartridge);
        self.joypad.skip_bootrom(self.device_model.is_cgb());
        self.timer.skip_bootrom();
        self.interrupts.skip_bootrom();
    }

    fn perform_oam_dma(&mut self) {
        if let Some((source, destination)) = self.ppu.oam_dma.perform_dma() {
            let value = self.read(source);
            self.ppu.oam.write(destination, value);
        }
    }

    fn perform_vram_dma(&mut self) {
        if !in_cgb_mode!(self) {
            return;
        }

        if let Some(offsets) = self.ppu.vram_dma.perform_gdma() {
            let source = self.ppu.vram_dma.source();
            let destination = self.ppu.vram_dma.destination();

            for offset in offsets {
                let value = self.read(source + offset);
                self.ppu.vram.write(destination + offset, value);
            }
        }

        if self.ppu.in_hblank() {
            if let Some(offsets) = self.ppu.vram_dma.perform_hdma() {
                let source = self.ppu.vram_dma.source();
                let destination = self.ppu.vram_dma.destination();

                for offset in offsets {
                    let value = self.read(source + offset);
                    self.ppu.vram.write(destination + offset, value);
                }
            }
        }
    }
}

pub(crate) mod bootrom;
pub(crate) mod high_ram;
pub(crate) mod interrupts;
pub(crate) mod key0;
pub(crate) mod key1;
pub(crate) mod undocumented_registers;
pub(crate) mod work_ram;
