use crate::GameBoy;
use crate::types::ColorPalettes;

pub struct Palettes {
    pub bg: ColorPalettes,
    pub obj: ColorPalettes,
}

impl Palettes {
    #[must_use]
    pub fn new(gb: &GameBoy) -> Self {
        let bg_cram = &gb.memory().ppu.bg_cram;
        let obj_cram = &gb.memory().ppu.obj_cram;

        Self {
            bg: bg_cram.as_color_palettes(),
            obj: obj_cram.as_color_palettes(),
        }
    }
}
