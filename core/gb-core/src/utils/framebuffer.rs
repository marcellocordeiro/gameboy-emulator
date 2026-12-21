use std::ops::{Index, IndexMut};
use std::slice::SliceIndex;

use core_common::box_utils::zeroed_boxed_array;
use core_common::color::Color;

use crate::constants::{SCREEN_HEIGHT, SCREEN_WIDTH};

pub const FRAMEBUFFER_SIZE: usize = SCREEN_WIDTH * SCREEN_HEIGHT;
pub const FRAMEBUFFER_BYTES_SIZE: usize = SCREEN_WIDTH * SCREEN_HEIGHT * size_of::<u32>();

pub type FramebufferPixels = [Color; FRAMEBUFFER_SIZE];
pub type FramebufferBytes = [u8; FRAMEBUFFER_BYTES_SIZE];

#[derive(Clone)]
pub struct Framebuffer {
    data: Box<[Color; SCREEN_WIDTH * SCREEN_HEIGHT]>,
}

impl Default for Framebuffer {
    fn default() -> Self {
        Self::new()
    }
}

impl Framebuffer {
    #[must_use]
    pub fn new() -> Self {
        Self {
            data: zeroed_boxed_array(),
        }
    }

    pub fn fill(&mut self, color: Color) {
        self.data.fill(color);
    }

    pub fn draw_into_frame_bgra8888(&self, frame: &mut FramebufferBytes) {
        for (dst, bytes) in frame
            .as_chunks_mut::<4>()
            .0
            .iter_mut()
            .zip(self.data.iter())
        {
            *dst = bytes.as_bgra_bytes();
        }
    }

    #[must_use]
    pub fn into_bytes(self) -> Box<FramebufferBytes> {
        self.to_transmuted_boxed_array()
    }

    #[must_use]
    pub fn to_transmuted_boxed_array<T: bytemuck::Pod, const N: usize>(self) -> Box<[T; N]> {
        bytemuck::cast_box(self.data)
    }
}

impl<Idx> Index<Idx> for Framebuffer
where
    Idx: SliceIndex<[Color]>,
{
    type Output = Idx::Output;

    fn index(&self, index: Idx) -> &Self::Output {
        &self.data[index]
    }
}

impl<Idx> IndexMut<Idx> for Framebuffer
where
    Idx: SliceIndex<[Color]>,
{
    fn index_mut(&mut self, index: Idx) -> &mut Self::Output {
        &mut self.data[index]
    }
}
