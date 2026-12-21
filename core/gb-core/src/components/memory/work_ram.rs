use core_common::box_utils::zeroed_boxed_slice;

use crate::DeviceModel;
use crate::constants::ONE_KIB;
use crate::utils::macros::in_cgb_mode_or_bootrom;

const DMG_WRAM_BANKS: usize = 2;
const CGB_WRAM_BANKS: usize = 8;

/// 4KiB each, 4096 (0x1000)
const WRAM_BANK_SIZE: usize = 4 * ONE_KIB;

/// DMG: 8192 (0x2000)
const DMG_WRAM_SIZE: usize = DMG_WRAM_BANKS * WRAM_BANK_SIZE;

/// CGB: 32768 (0x8000)
const CGB_WRAM_SIZE: usize = CGB_WRAM_BANKS * WRAM_BANK_SIZE;

pub struct WorkRam {
    data: Box<[u8]>,
    svbk: u8, // (CGB) WRAM Bank Select

    locked_bootrom: bool,
    cgb_mode: bool,
    device_model: DeviceModel,
}

impl WorkRam {
    // 0xC000 ~ 0xDFFF

    // 0xC000 ~ 0xCFFF: bank 0
    // 0xD000 ~ 0xDFFF: Bank 1. In CGB mode, switchable bank 1~7
    // 0xE000 ~ 0xFDFF: ECHO RAM (prohibited area, but mirrors 0xC000 ~ 0xDDFF)

    pub fn with_device_model(device_model: DeviceModel) -> Self {
        let size = match device_model {
            DeviceModel::Dmg => DMG_WRAM_SIZE,
            DeviceModel::Cgb => CGB_WRAM_SIZE,
        };

        Self {
            data: zeroed_boxed_slice(size),
            svbk: 0,
            locked_bootrom: false,
            cgb_mode: device_model.is_cgb(),
            device_model,
        }
    }

    pub fn set_cgb_mode(&mut self, value: bool) {
        self.cgb_mode = value;
    }

    pub fn handle_locked_bootrom(&mut self) {
        self.locked_bootrom = true;
    }

    pub fn read(&self, address: u16) -> u8 {
        match address {
            0xC000..=0xCFFF => self.data[address as usize - 0xC000],
            0xD000..=0xDFFF => self.data[address as usize - 0xC000 + self.bank_offset()], // Bank selection in CGB mode only

            // ECHO RAM
            0xE000..=0xEFFF => self.data[address as usize - 0xE000],
            0xF000..=0xFDFF => self.data[address as usize - 0xE000 + self.bank_offset()], // Bank selection in CGB mode only

            _ => unreachable!("Read out of bounds: {address:#06x}"),
        }
    }

    pub fn write(&mut self, address: u16, value: u8) {
        match address {
            0xC000..=0xCFFF => self.data[address as usize - 0xC000] = value,
            0xD000..=0xDFFF => self.data[address as usize - 0xC000 + self.bank_offset()] = value, // Bank selection in CGB mode only

            // ECHO RAM
            0xE000..=0xEFFF => self.data[address as usize - 0xE000] = value,
            0xF000..=0xFDFF => self.data[address as usize - 0xE000 + self.bank_offset()] = value, // Bank selection in CGB mode only

            _ => unreachable!("Write out of bounds: ({address:#06x}) = {value:#04x}"),
        }
    }

    /// Warning: CGB model only
    pub fn read_svbk(&self) -> u8 {
        if !in_cgb_mode_or_bootrom!(self) {
            return 0xFF;
        }

        self.svbk | 0b1111_1000
    }

    /// Warning: CGB model only
    pub fn write_svbk(&mut self, value: u8) {
        if !in_cgb_mode_or_bootrom!(self) {
            return;
        }

        self.svbk = value & 0b111;
    }

    /// Warning: CGB model only
    fn bank_offset(&self) -> usize {
        if !in_cgb_mode_or_bootrom!(self) {
            return 0;
        }

        let bank = self.svbk.max(0b001);
        WRAM_BANK_SIZE * (bank as usize - 1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::utils::macros::in_cgb_mode;

    #[test]
    fn test_my_sanity_dmg() {
        let wram = WorkRam::with_device_model(DeviceModel::Dmg);
        assert_eq!(wram.data.len(), 0x2000);
    }

    #[test]
    fn test_my_sanity_cgb() {
        let wram = WorkRam::with_device_model(DeviceModel::Cgb);
        assert_eq!(wram.data.len(), 0x8000);
    }

    #[test]
    fn test_read_banks() {
        let mut wram = WorkRam::with_device_model(DeviceModel::Cgb);
        wram.set_cgb_mode(true);

        let (chunks, _) = wram.data.as_chunks_mut::<WRAM_BANK_SIZE>();

        assert_eq!(chunks.len(), CGB_WRAM_BANKS); // 8 banks

        for (bank, chunk) in chunks.iter_mut().enumerate() {
            let chunk_iter = chunk.iter_mut();

            assert_eq!(chunk_iter.len(), WRAM_BANK_SIZE);

            for element in chunk_iter {
                *element = bank as u8;
            }
        }

        verify_banks(&mut wram);
    }

    #[expect(clippy::identity_op)]
    #[test]
    fn test_write_banks() {
        let mut wram = WorkRam::with_device_model(DeviceModel::Cgb);
        wram.set_cgb_mode(true);

        // Bank 0
        for address in 0xC000..=0xCFFF {
            wram.write(address, 0);
        }

        // Bank 1
        wram.write_svbk(0b1111_1000 | 0b000);
        assert_eq!(wram.svbk, 0b000, "Should ignore bits 3-7");

        for address in 0xD000..=0xDFFF {
            wram.write(address, 1);
        }

        // Bank 1
        wram.write_svbk(0b1111_1000 | 0b001);
        assert_eq!(wram.svbk, 0b001, "Should ignore bits 3-7");

        for address in 0xD000..=0xDFFF {
            assert_eq!(wram.read(address), 1);
        }

        // Bank 2
        wram.write_svbk(0b1111_1000 | 0b010);
        assert_eq!(wram.svbk, 0b010, "Should ignore bits 3-7");

        for address in 0xD000..=0xDFFF {
            wram.write(address, 2);
        }

        // Banks 3-7
        for bank in 3..=7 {
            wram.write_svbk(0b1111_1000 | bank);
            assert_eq!(wram.svbk, bank, "Should ignore bits 3-7");

            for address in 0xD000..=0xDFFF {
                wram.write(address, bank);
            }
        }

        verify_banks(&mut wram);
    }

    #[expect(clippy::identity_op)]
    fn verify_banks(wram: &mut WorkRam) {
        assert!(in_cgb_mode!(wram));

        // Bank 0
        for address in 0xC000..=0xCFFF {
            assert_eq!(wram.read(address), 0);
        }

        // Bank 1 with svkb == 0
        wram.write_svbk(0b1111_1000 | 0b000);
        assert_eq!(wram.read_svbk() & 0b111, 0b000, "Should ignore bits 3-7");
        assert_eq!(wram.svbk, 0b000, "Should ignore bits 3-7");

        for address in 0xD000..=0xDFFF {
            assert_eq!(wram.read(address), 1);
        }

        // Bank 1 with svbk == 1 (both svbk == 0 and svkb == 1 should select bank 1)
        wram.write_svbk(0b1111_1000 | 0b001);
        assert_eq!(wram.read_svbk() & 0b111, 0b001, "Should ignore bits 3-7");
        assert_eq!(wram.svbk, 0b001, "Should ignore bits 3-7");

        for address in 0xD000..=0xDFFF {
            assert_eq!(wram.read(address), 1);
        }

        // Bank 2
        wram.write_svbk(0b1111_1000 | 0b0010);
        assert_eq!(wram.svbk, 0b010, "Should ignore bits 3-7");

        for address in 0xD000..=0xDFFF {
            assert_eq!(wram.read(address), 2);
        }

        // Banks 3-7
        for bank in 3..=7 {
            wram.write_svbk(0b1111_1000 | bank);
            assert_eq!(wram.svbk, bank, "Should ignore bits 3-7");

            for address in 0xD000..=0xDFFF {
                let svbk = wram.svbk;
                let actual = wram.read(address);

                assert_eq!(
                    actual, bank,
                    "At ({address:#06x}) with svkb = {svbk}, expected {bank}, found {actual}"
                );
            }
        }
    }
}
