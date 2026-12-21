use core_common::color::Color;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct DmgColor(u8);

impl DmgColor {
    pub const DMG_SYSTEM_DEFAULT: Self = Self::from_id(0);

    pub const DMG_GREEN_PALETTE: [Color; 4] = [
        Color::from_u32(0x9A9E3F),
        Color::from_u32(0x496B22),
        Color::from_u32(0x0E450B),
        Color::from_u32(0x1B2A09),
    ];

    pub const DMG_GREY_PALETTE: [Color; 4] = [
        Color::from_u8(0xFF),
        Color::from_u8(0xAA),
        Color::from_u8(0x55),
        Color::from_u8(0x00),
    ];

    #[must_use]
    pub const fn from_id(color_id: u8) -> Self {
        Self(color_id & 0b11)
    }

    #[must_use]
    pub const fn value(self) -> u8 {
        self.0
    }

    #[must_use]
    pub const fn to_color(self) -> Color {
        Self::DMG_GREEN_PALETTE[self.value() as usize]
    }

    #[must_use]
    pub const fn to_color_with_grey_palette(self) -> Color {
        Self::DMG_GREY_PALETTE[self.value() as usize]
    }

    #[must_use]
    pub const fn with_palette(self, palette: u8) -> Self {
        let result = match self.value() {
            0 => palette,
            1 => palette >> 2,
            2 => palette >> 4,
            3 => palette >> 6,

            _ => unreachable!(),
        };

        Self::from_id(result)
    }
}
