#[cfg(not(target_endian = "little"))]
compile_error!("Only little-endian is supported.");

use std::sync::{Arc, mpsc};

use components::cartridge::error::CartridgeError;
use components::cpu::Cpu;
use components::memory::Memory;
use types::DeviceModel;
use utils::button::Button;
pub use views::{RefViews, Views};

pub struct GameBoy {
    cpu: Cpu,
    memory: Memory,

    rom: Option<Arc<[u8]>>,
    bootrom: Option<Arc<[u8]>>,

    pub device_model: DeviceModel,
}

impl GameBoy {
    #[must_use]
    pub fn new(device_model: DeviceModel) -> Self {
        let cpu = Cpu::with_device_model(device_model);
        let memory = Memory::with_device_model(device_model);

        Self {
            cpu,
            memory,
            rom: None,
            bootrom: None,
            device_model,
        }
    }

    pub fn reset(&mut self) {
        let audio_callback = self.memory.apu.take_callback();

        self.cpu = Cpu::with_device_model(self.device_model);
        self.memory = Memory::with_device_model(self.device_model);

        let Some(rom) = &self.rom else {
            return;
        };

        self.memory.load(rom.clone(), self.bootrom.clone()).unwrap();

        if self.bootrom.is_none() {
            self.cpu.skip_bootrom();
        }

        if let Some(callback) = audio_callback {
            self.add_audio_callback(callback);
        }
    }

    pub fn load(
        &mut self,
        bootrom: Option<Arc<[u8]>>,
        rom: Arc<[u8]>,
    ) -> Result<(), CartridgeError> {
        self.rom = Some(rom);

        #[cfg(feature = "bundled-bootrom")]
        {
            // Use the provided bootrom by the frontend
            self.bootrom = bootrom.or_else(|| {
                // Or use the bundled bootrom if the feature is enabled
                let bootrom = match self.device_model {
                    DeviceModel::Dmg => {
                        include_bytes!("../../../roms/bootrom/dmg_boot.bin").as_slice()
                    }
                    DeviceModel::Cgb => {
                        include_bytes!("../../../roms/bootrom/cgb_boot.bin").as_slice()
                    }
                };

                Some(bootrom.into())
            });
        }

        #[cfg(not(feature = "bundled-bootrom"))]
        {
            self.bootrom = bootrom;
        }

        self.reset();

        Ok(())
    }

    #[must_use]
    pub fn cpu(&self) -> &Cpu {
        &self.cpu
    }

    #[must_use]
    pub fn memory(&self) -> &Memory {
        &self.memory
    }

    #[must_use]
    pub fn memory_mut(&mut self) -> &mut Memory {
        &mut self.memory
    }

    #[must_use]
    pub fn cartridge_inserted(&self) -> bool {
        self.memory.cartridge.is_some()
    }

    #[must_use]
    pub fn get_battery(&self) -> Option<&[u8]> {
        if let Some(cartridge) = self.memory.cartridge.as_ref() {
            let battery = cartridge.get_battery();

            if !battery.is_empty() {
                return Some(battery);
            }
        }

        None
    }

    pub fn load_battery(&mut self, file: Vec<u8>) {
        if let Some(cartridge) = self.memory.cartridge.as_mut() {
            cartridge.load_battery(file);
        }
    }

    #[inline]
    pub fn step(&mut self) {
        self.cpu.step(&mut self.memory);
    }

    #[inline]
    pub fn run_frame(&mut self) {
        self.cpu.run_frame(&mut self.memory);
    }

    #[inline]
    pub fn set_joypad_button(&mut self, button: Button, value: bool) {
        self.memory.joypad.set_joypad_button(button, value);
    }

    #[inline]
    pub fn joypad_button_down(&mut self, key: Button) {
        self.memory.joypad.joypad_button_down(key);
    }

    #[inline]
    pub fn joypad_button_up(&mut self, key: Button) {
        self.memory.joypad.joypad_button_up(key);
    }

    pub fn add_serial_channel(&mut self, channel: mpsc::Sender<u8>) {
        self.memory.serial.add_sender(channel);
    }

    pub fn add_audio_callback(&mut self, callback: Box<components::apu::AudioBufferSender>) {
        self.memory.apu.add_callback(callback);
    }
}

mod components;
pub mod constants;
pub mod error;
pub mod types;
mod utils;
mod views;
