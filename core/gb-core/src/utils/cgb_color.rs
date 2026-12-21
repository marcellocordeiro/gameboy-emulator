use core_common::color::Color;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct CgbColor(u16);

impl CgbColor {
    pub const CGB_SYSTEM_DEFAULT: Self = Self::new((0x7F << 10) | (0x7F << 5) | 0x7F);

    #[must_use]
    pub const fn new(value: u16) -> Self {
        Self(value)
    }

    #[must_use]
    pub const fn value(self) -> u16 {
        self.0
    }

    #[must_use]
    pub const fn to_color(self) -> Color {
        let (red, green, blue) = self.components();

        Color::new(Self::scale(red), Self::scale(green), Self::scale(blue))
    }

    #[must_use]
    pub const fn to_accurate_color(self) -> Color {
        let (red, green, blue) = self.components();
        let (red, green, blue) = (red as u16, green as u16, blue as u16);

        let mut adjusted_red = (red * 26) + (green * 4) + (blue * 2);
        let mut adjusted_green = (green * 24) + (blue * 8);
        let mut adjusted_blue = (red * 6) + (green * 4) + (blue * 22);

        adjusted_red >>= 2;
        adjusted_green >>= 2;
        adjusted_blue >>= 2;

        Color::new(
            adjusted_red as u8,
            adjusted_green as u8,
            adjusted_blue as u8,
        )
    }

    #[must_use]
    const fn components(self) -> (u8, u8, u8) {
        let value = self.0;

        let red = value & 0b1_1111;
        let green = (value >> 5) & 0b1_1111;
        let blue = (value >> 10) & 0b1_1111;

        (red as u8, green as u8, blue as u8)
    }

    // Naive scaling from 5-bit to 8-bit
    #[must_use]
    const fn scale(value: u8) -> u8 {
        Self::NAIVE_SCALE_LOOKUP_TABLE[value as usize]
    }

    const NAIVE_SCALE_LOOKUP_TABLE: [u8; 32] = {
        #[must_use]
        const fn scale(value: u8) -> u8 {
            #[expect(clippy::cast_sign_loss)]
            return (((value as u16) * 255) as f64 / 31.0).round() as u8;
        }

        let mut table = [0u8; 32];
        let mut i = 0;

        while i < 32 {
            table[i] = scale(i as u8);
            i += 1;
        }

        table
    };
}
