use egui::epaint::{ColorImage, TextureHandle};
use egui::{Color32, TextureOptions};
use gb_core::constants::{FRAMEBUFFER_SIZE, SCREEN_HEIGHT, SCREEN_WIDTH};
use gb_core::types::Framebuffer;

use crate::gui::Gui;
use crate::utils::scaling::integer_scaling_size;

pub struct ScreenArea {
    texture: TextureHandle,
}

impl ScreenArea {
    const FILTER: TextureOptions = TextureOptions::NEAREST;

    pub fn new(egui_ctx: &egui::Context) -> Self {
        let image = ColorImage::new(
            [SCREEN_WIDTH, SCREEN_HEIGHT],
            vec![Color32::BLACK; FRAMEBUFFER_SIZE],
        );

        let texture = egui_ctx.load_texture("main", image, Self::FILTER);

        Self { texture }
    }

    pub fn draw(ctx: &Gui, ui: &mut egui::Ui) {
        ui.centered_and_justified(|ui| {
            let size = integer_scaling_size(
                ui.available_size(),
                ctx.screen_area.texture.resolution_vec2(),
            );

            ui.image((ctx.screen_area.texture.id(), size));
        });
    }

    pub fn update(ctx: &mut Gui, framebuffer: &Framebuffer) {
        let image = {
            let pixels = framebuffer.as_casted_ref::<Color32, FRAMEBUFFER_SIZE>();

            ColorImage::new([SCREEN_WIDTH, SCREEN_HEIGHT], pixels.to_vec())
        };

        ctx.screen_area.texture.set(image, Self::FILTER);
    }
}
