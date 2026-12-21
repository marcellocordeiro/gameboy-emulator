use std::fmt::Debug;

#[inline]
#[must_use]
pub fn boxed_array<T: Debug + Default + Clone, const N: usize>() -> Box<[T; N]> {
    vec![T::default(); N].into_boxed_slice().try_into().unwrap()
}

#[inline]
#[must_use]
pub fn zeroed_boxed_array<T: bytemuck::Zeroable, const N: usize>() -> Box<[T; N]> {
    bytemuck::zeroed_box()
}

#[inline]
#[must_use]
pub fn boxed_slice<T: Default + Clone>(length: usize) -> Box<[T]> {
    vec![T::default(); length].into_boxed_slice()
}

#[inline]
#[must_use]
pub fn zeroed_boxed_slice<T: bytemuck::Zeroable>(length: usize) -> Box<[T]> {
    bytemuck::zeroed_slice_box(length)
}
