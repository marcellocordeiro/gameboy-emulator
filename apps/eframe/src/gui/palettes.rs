use egui::Window;
use egui::epaint::Color32;
use gb_core::types::ColorPalettes;
use gb_core::{GameBoy, Views as _};

use super::components::color_rect::color_rect;
use crate::gui::Gui;

#[derive(Debug, Default)]
pub struct Palettes {
    opened: bool,
}

impl Palettes {
    pub fn draw_widget_toggle_button(ctx: &mut Gui, ui: &mut egui::Ui) {
        if ui.button("Palettes").clicked() {
            ctx.palettes.opened = !ctx.palettes.opened;
        }
    }

    pub fn draw(ctx: &mut Gui, ui: &egui::Ui, gb_ctx: &GameBoy) {
        if !ctx.palettes.opened {
            return;
        }

        Window::new("Palettes")
            .open(&mut ctx.palettes.opened)
            .show(ui, |ui| {
                let palettes = gb_ctx.palettes();

                ui.horizontal(|ui| {
                    Self::draw_ram(ui, "Background", &palettes.bg);
                    ui.separator();
                    Self::draw_ram(ui, "Objects", &palettes.obj);
                });
            });
    }

    fn draw_ram(ui: &mut egui::Ui, label: &str, palettes: &ColorPalettes) {
        ui.vertical(|ui| {
            ui.label(label);

            for palette in palettes {
                ui.horizontal(|ui| {
                    for cgb_color in palette {
                        let color = cgb_color.to_accurate_color();
                        let raw_value = cgb_color.value();

                        let fill_color = Color32::from_rgb(color.red(), color.green(), color.blue());
                        let tooltip = format!(
                            "Raw: {raw_value:#06x}\n\nRGB555: {:#06x}\n\nR: {:#04x}\nG: {:#04x}\nB: {:#04x}",
                            color.to_rgb555(),
                            color.red(),
                            color.green(),
                            color.blue()
                        );

                        color_rect(ui, fill_color).on_hover_text(tooltip);
                    }
                });
            }
        });
    }
}
