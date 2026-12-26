use std::ops::{Index, IndexMut};
use std::slice::SliceIndex;

use core_common::box_utils::zeroed_boxed_array;
use core_common::color::Color;

use crate::constants::{SCREEN_HEIGHT, SCREEN_WIDTH};

pub const FRAMEBUFFER_SIZE: usize = SCREEN_WIDTH * SCREEN_HEIGHT;
pub const FRAMEBUFFER_BYTES_SIZE: usize = SCREEN_WIDTH * SCREEN_HEIGHT * size_of::<Color>();

pub type FramebufferPixels = [Color; FRAMEBUFFER_SIZE];
pub type FramebufferBytes = [u8; FRAMEBUFFER_BYTES_SIZE];

const _: () = {
    assert!(FRAMEBUFFER_BYTES_SIZE == (FRAMEBUFFER_SIZE * std::mem::size_of::<u32>()));
};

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
    pub fn as_casted_ref<T: bytemuck::Pod, const N: usize>(&self) -> &[T; N] {
        bytemuck::must_cast_ref(self.data.as_ref())
    }

    #[must_use]
    pub fn as_bytes_ref(&self) -> &FramebufferBytes {
        bytemuck::must_cast_ref(self.data.as_ref())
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
