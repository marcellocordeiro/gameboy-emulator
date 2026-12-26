#[derive(Debug, Default, Clone, Copy)]
#[derive(bytemuck::Zeroable, bytemuck::Pod)]
#[repr(C)]
#[repr(align(4))]
pub struct Color {
    red: u8,
    green: u8,
    blue: u8,
    alpha: u8,
}

const _: () = {
    assert!(std::mem::size_of::<Color>() == std::mem::size_of::<u32>());
};

impl Color {
    #[inline]
    #[must_use]
    pub const fn new(red: u8, green: u8, blue: u8) -> Self {
        Self {
            red,
            green,
            blue,
            alpha: 0xFF,
        }
    }

    #[inline]
    #[must_use]
    pub const fn from_u8(value: u8) -> Self {
        Self::new(value, value, value)
    }

    #[inline]
    #[must_use]
    pub const fn from_u32(value: u32) -> Self {
        let red = (value >> 16) as u8;
        let green = (value >> 8) as u8;
        let blue = value as u8;

        Self::new(red, green, blue)
    }

    #[inline]
    #[must_use]
    pub const fn red(self) -> u8 {
        self.red
    }

    #[inline]
    #[must_use]
    pub const fn green(self) -> u8 {
        self.green
    }

    #[inline]
    #[must_use]
    pub const fn blue(self) -> u8 {
        self.blue
    }

    #[inline]
    #[must_use]
    pub const fn alpha(self) -> u8 {
        self.alpha
    }

    // #[must_use]
    // pub const fn as_bytes(&self) -> &[u8; 4] {
    //     bytemuck::must_cast_ref(self)
    // }

    #[inline]
    #[must_use]
    pub const fn as_bytes(self) -> [u8; 4] {
        [self.red(), self.green(), self.blue(), self.alpha()]
    }

    #[inline]
    #[must_use]
    pub const fn as_bgra_bytes(self) -> [u8; 4] {
        [self.blue(), self.green(), self.red(), self.alpha()]
    }

    #[inline]
    #[must_use]
    pub const fn to_rgb555(self) -> u16 {
        ((self.blue as u16) << 10) | ((self.green as u16) << 5) | (self.red as u16)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn conversions() {
        let color = Color::new(0xAA, 0xBB, 0xCC);
        let bytes = color.as_bytes(); //bytemuck::bytes_of(&color);
        let inu32 = bytemuck::cast::<Color, u32>(color);
        assert_eq!(inu32, 0xFFCCBBAA);
        assert_eq!(bytes, [0xAA, 0xBB, 0xCC, 0xFF]);
    }
}
