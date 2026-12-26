use std::sync::mpsc::{Receiver, Sender};
use std::sync::{Arc, Mutex};

use egui::{CentralPanel, MenuBar, Panel, ViewportCommand};
use gb_core::{GameBoy, Views as _};

use self::control::Control;
use self::palettes::Palettes;
use self::screen_area::ScreenArea;
use self::state::State;
use self::tiles::Tiles;
use crate::file_manager::{FileInfo, FileType, file_picker_async};
use crate::gui::audio::Audio;
use crate::gui::browser_first_click::BrowserFirstClick;
use crate::gui::rom_drop_area::RomDropArea;

pub enum Event {
    BootromSelected(FileInfo),
    RomSelected(FileInfo),
}

pub struct Gui {
    pub event_receiver: Receiver<Event>,
    pub event_sender: Sender<Event>,

    pub audio: Audio,
    pub control: Control,
    pub palettes: Palettes,
    pub state: State,
    pub tiles: Tiles,
    pub screen_area: ScreenArea,

    browser_first_click: BrowserFirstClick,
    //pub error: Option<Box<dyn Error>>,
    //pub message: Option<String>,
}

impl Gui {
    pub fn new(egui_ctx: &egui::Context, running: Arc<Mutex<bool>>) -> Self {
        let (event_sender, event_receiver) = std::sync::mpsc::channel();

        Self {
            event_receiver,
            event_sender,
            audio: Audio::default(),
            control: Control::new(running),
            palettes: Palettes::default(),
            state: State::default(),
            tiles: Tiles::new(egui_ctx),
            screen_area: ScreenArea::new(egui_ctx),

            browser_first_click: BrowserFirstClick::default(),
            //error: None,
            //message: None,
        }
    }

    pub fn render(&mut self, ui: &mut egui::Ui, gb_ctx: &mut GameBoy) {
        self.render_ui(ui, gb_ctx);
        self.render_main_area(ui, gb_ctx);
    }

    fn render_ui(&mut self, ui: &mut egui::Ui, gb_ctx: &mut GameBoy) {
        Panel::top("top_panel").show(ui, |ui| {
            MenuBar::new().ui(ui, |ui| {
                ui.menu_button("File", |ui| {
                    if ui.button("Load ROM").clicked() {
                        file_picker_async(FileType::Rom, self.event_sender.clone());
                    }

                    if ui.button("Load bootrom").clicked() {
                        file_picker_async(FileType::Bootrom, self.event_sender.clone());
                    }

                    if ui.button("Reset").clicked() {
                        gb_ctx.reset();
                    }

                    if ui.button("Quit").clicked() {
                        ui.send_viewport_cmd(ViewportCommand::Close);
                    }
                });

                Control::draw_manual_control_button(self, ui);
                Control::draw_widget_toggle_button(self, ui);
                State::draw_widget_toggle_button(self, ui);
                Tiles::draw_widget_toggle_button(self, ui);
                Palettes::draw_widget_toggle_button(self, ui);
                Audio::draw_widget_toggle_button(self, ui);
            });
        });

        Control::draw(self, ui, gb_ctx);
        State::draw(self, ui, gb_ctx);
        Tiles::draw(self, ui, gb_ctx);
        Palettes::draw(self, ui, gb_ctx);
        Audio::draw(self, ui, gb_ctx);

        if cfg!(target_arch = "wasm32") {
            BrowserFirstClick::draw(self, ui);
        }
    }

    fn render_main_area(&mut self, ui: &mut egui::Ui, gb_ctx: &GameBoy) {
        CentralPanel::default().show(ui, |ui| {
            if gb_ctx.cartridge_inserted() {
                ScreenArea::update(self, &gb_ctx.framebuffer());
                ScreenArea::draw(self, ui);
            } else {
                RomDropArea::draw(self, ui);
            }
        });
    }
}

mod audio;
mod browser_first_click;
mod components;
mod control;
mod palettes;
mod rom_drop_area;
mod screen_area;
mod state;
mod tiles;
