use crate::GameBoy;
// use crate::constants::TileBankDataPixels;
use crate::types::{DeviceModel, TileBankDataPixels};

pub struct Tiles {
    pub data_0_frame: Box<TileBankDataPixels>,
    pub data_1_frame: Option<Box<TileBankDataPixels>>,
}

impl Tiles {
    #[must_use]
    pub fn new(gb: &GameBoy) -> Self {
        let vram = &gb.memory().ppu.vram;

        let data_0_frame = vram.as_tile_data_0_frame();
        let data_1_frame = if gb.device_model == DeviceModel::Cgb {
            Some(vram.as_tile_data_1_frame())
        } else {
            None
        };

        Self {
            data_0_frame,
            data_1_frame,
        }
    }
}
