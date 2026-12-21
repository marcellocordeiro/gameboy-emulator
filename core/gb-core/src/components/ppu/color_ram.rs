use tracing::error;

use crate::utils::cgb_color::CgbColor;

const CRAM_SIZE: usize = 64;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ColorRam {
    data: [u8; CRAM_SIZE],
}

impl Default for ColorRam {
    fn default() -> Self {
        Self {
            data: [0; CRAM_SIZE],
        }
    }
}

// inherent associated items are unstable :(
// pub type ColorPalettes =
//     [[CgbColor; ColorRam::COLORS_PER_PALETTE as usize]; ColorRam::COLOR_PALETTES_COUNT as usize];

impl ColorRam {
    // pub const COLORS_PER_PALETTE: u8 = 4;
    // pub const COLOR_PALETTES_COUNT: u8 = 8;

    #[must_use]
    pub fn read(&self, address: u8) -> u8 {
        self.data[address as usize]
    }

    pub fn write(&mut self, address: u8, value: u8) {
        self.data[address as usize] = value;
    }

    #[must_use]
    pub fn get_cgb_color(&self, palette_number: u8, color_id: u8) -> CgbColor {
        let palette_address = palette_number * 8;
        let color_index = color_id * 2;
        let base_address = palette_address + color_index;

        let lo = self.read(base_address) as u16;
        let hi = self.read(base_address + 1) as u16;

        CgbColor::new((hi << 8) | lo)
    }

    pub fn set_palette(&mut self, palette_number: u8, colors: [u16; 4]) {
        let palette_address = palette_number * 8;

        for (color_index, color) in colors.into_iter().enumerate() {
            if color > 0x7FFF {
                error!(
                    "Color value is higher than 0x7FFF: [{palette_number}][{color_index}] = {color:#06X}."
                );
            }

            let lo = (color & 0xFF) as u8;
            let hi = (color >> 8) as u8;

            let offset = (color_index * 2) as u8;
            let base_address = palette_address + offset;

            self.write(base_address, lo);
            self.write(base_address + 1, hi);
        }
    }
}

const COLORS_PER_PALETTE: u8 = 4;
const COLOR_PALETTES_COUNT: u8 = 8;

type ColorPalette = [CgbColor; COLORS_PER_PALETTE as usize];
pub type ColorPalettes = [ColorPalette; COLOR_PALETTES_COUNT as usize];

impl ColorRam {
    #[must_use]
    pub fn as_color_palettes(&self) -> ColorPalettes {
        let mut buffer = ColorPalettes::default();

        for palette_number in 0..COLOR_PALETTES_COUNT {
            for color_id in 0..COLORS_PER_PALETTE {
                buffer[palette_number as usize][color_id as usize] =
                    self.get_cgb_color(palette_number, color_id);
            }
        }

        buffer
    }
}
