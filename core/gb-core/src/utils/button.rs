#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Button {
    A = 0,
    B = 1,
    Select = 2,
    Start = 3,
    Right = 4,
    Left = 5,
    Up = 6,
    Down = 7,
}

impl Button {
    pub const ALL_CASES: [Self; 8] = [
        Self::A,
        Self::B,
        Self::Select,
        Self::Start,
        Self::Right,
        Self::Left,
        Self::Up,
        Self::Down,
    ];

    pub(crate) fn as_bitmask(self) -> u8 {
        1 << (self as u8)
    }
}

// pub enum Button {
//     A = 1 << 0,
//     B = 1 << 1,
//     Select = 1 << 2,
//     Start = 1 << 3,
//     Right = 1 << 4,
//     Left = 1 << 5,
//     Up = 1 << 6,
//     Down = 1 << 7,
// }
