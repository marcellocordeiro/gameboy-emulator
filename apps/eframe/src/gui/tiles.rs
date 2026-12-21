use egui::epaint::{ColorImage, TextureHandle, Vec2};
use egui::{Color32, Image, TextureOptions, Window};
use gb_core::constants::{TILE_BANK_DATA_HEIGHT, TILE_BANK_DATA_SIZE, TILE_BANK_DATA_WIDTH};
use gb_core::{GameBoy, Views as _};

use crate::gui::Gui;
use crate::utils::scaling::integer_scaling_size;

pub struct Tiles {
    opened: bool,

    data_0_texture: TextureHandle,
    data_1_texture: TextureHandle,
}

impl Tiles {
    #[expect(clippy::cast_precision_loss)]
    const DEFAULT_SIZE: Vec2 = Vec2 {
        x: (TILE_BANK_DATA_WIDTH * 2) as f32,
        y: TILE_BANK_DATA_HEIGHT as f32,
    };
    const FILTER: TextureOptions = TextureOptions::NEAREST;

    pub fn new(egui_ctx: &egui::Context) -> Self {
        let image = ColorImage::new(
            [TILE_BANK_DATA_WIDTH, TILE_BANK_DATA_HEIGHT],
            vec![Color32::BLACK; TILE_BANK_DATA_SIZE],
        );

        let data_0_texture = egui_ctx.load_texture("tile_data_0", image.clone(), Self::FILTER);
        let data_1_texture = egui_ctx.load_texture("tile_data_1", image, Self::FILTER);

        Self {
            opened: false,
            data_0_texture,
            data_1_texture,
        }
    }

    pub fn draw_widget_toggle_button(ctx: &mut Gui, ui: &mut egui::Ui) {
        if ui.button("Tiles").clicked() {
            ctx.tiles.opened = !ctx.tiles.opened;
        }
    }

    pub fn draw(ctx: &mut Gui, ui: &egui::Ui, gb_ctx: &GameBoy) {
        if !ctx.tiles.opened {
            return;
        }

        ctx.tiles.update_texture(gb_ctx);

        Window::new("Tiles")
            .open(&mut ctx.tiles.opened)
            .min_size(Self::DEFAULT_SIZE)
            .default_size(Self::DEFAULT_SIZE)
            .show(ui, |ui| {
                // let size = integer_scaling_size(
                //     ui.available_size(),
                //     ctx.tiles.data_0_texture.resolution_vec2(),
                // );

                ui.horizontal_centered(|ui| {
                    ui.spacing_mut().item_spacing.x = 0.0;
                    let half = ui.available_width() / 2.0;
                    let size = egui::vec2(half, f32::INFINITY);

                    ui.add(Image::from_texture(&ctx.tiles.data_0_texture).fit_to_exact_size(size));
                    ui.add(Image::from_texture(&ctx.tiles.data_1_texture).fit_to_exact_size(size));
                });
            });
    }

    fn update_texture(&mut self, gb_ctx: &GameBoy) {
        let tiles = gb_ctx.tiles();

        let data_0_pixels = bytemuck::pod_collect_to_vec(tiles.data_0_frame.as_ref());

        let image = ColorImage::new([TILE_BANK_DATA_WIDTH, TILE_BANK_DATA_HEIGHT], data_0_pixels);

        self.data_0_texture.set(image, Self::FILTER);

        if let Some(data_1_frame) = tiles.data_1_frame {
            let data_1_pixels = bytemuck::pod_collect_to_vec(data_1_frame.as_ref());

            let image =
                ColorImage::new([TILE_BANK_DATA_WIDTH, TILE_BANK_DATA_HEIGHT], data_1_pixels);

            self.data_1_texture.set(image, Self::FILTER);
        }
    }
}
