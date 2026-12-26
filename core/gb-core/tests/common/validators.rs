use gb_core::constants::{SCREEN_HEIGHT, SCREEN_WIDTH};
use gb_core::{GameBoy, Views as _};
use image::EncodableLayout;

use super::error::Error;

pub fn validate_fibonacci(gb: &GameBoy) -> Result<(), Error> {
    let regs = gb.cpu().registers();

    let is_fibonacci = regs.a == 0
        && regs.b == 3
        && regs.c == 5
        && regs.d == 8
        && regs.e == 13
        && regs.h == 21
        && regs.l == 34;

    if is_fibonacci {
        Ok(())
    } else {
        Err(Error::FibonacciValidationFailure)
    }
}

pub fn validate_screenshot(gb: &GameBoy, name: &'static str) -> Result<(), Error> {
    let framebuffer = gb.framebuffer();
    let frame = framebuffer.as_bytes_ref();

    let expected_image = image::open(format!("./tests/expected/{name}.png")).inspect_err(|_| {
        dump_image(format!("./tests/actual/{name}.png"), frame.as_ref()).unwrap();
    })?;

    if frame.as_bytes() == expected_image.as_bytes() {
        Ok(())
    } else {
        dump_image(format!("./tests/actual/{name}.png"), frame.as_ref())?;
        Err(Error::SnapshotMismatch)
    }
}

fn dump_image(path: String, bytes: &[u8]) -> Result<(), Error> {
    image::save_buffer_with_format(
        path,
        bytes,
        SCREEN_WIDTH as u32,
        SCREEN_HEIGHT as u32,
        image::ColorType::Rgba8,
        image::ImageFormat::Png,
    )?;

    Ok(())
}
