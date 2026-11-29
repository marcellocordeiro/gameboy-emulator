use egui::Window;
use gb_core::GameBoy;
use gb_core::components::apu::Channels;
use gb_core::components::memory::MemoryInterface;

use crate::gui::Gui;

#[derive(Debug, Default)]
pub struct Audio {
    opened: bool,
}

impl Audio {
    pub fn draw_widget_toggle_button(ctx: &mut Gui, ui: &mut egui::Ui) {
        if ui.button("Audio").clicked() {
            ctx.audio.opened = !ctx.audio.opened;
        }
    }

    pub fn draw(ctx: &mut Gui, ui: &egui::Ui, gb_ctx: &mut GameBoy) {
        if !ctx.audio.opened {
            return;
        }

        Window::new("Audio")
            .open(&mut ctx.audio.opened)
            .show(ui, |ui| {
                let apu = gb_ctx.memory_mut().apu_mut();
                let channels = &mut apu.ui_channel_overrides;

                for (index, flag) in Channels::all().iter().enumerate() {
                    let current_value = channels.contains(flag);
                    let mut value = current_value;

                    ui.checkbox(&mut value, format!("Channel {}", index + 1));

                    if value != current_value {
                        channels.set(flag, value);
                    }
                }
            });
    }
}
