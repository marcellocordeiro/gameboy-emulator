use std::sync::{Arc, RwLock};

use eframe::Storage;
use egui::ViewportCommand;
use gb_core::{GameBoy, constants::DeviceModel, utils::button::Button};
use muda::{
    Menu,
    MenuEvent,
    MenuItem,
    PredefinedMenuItem,
    Submenu,
    accelerator::{Accelerator, Code, Modifiers},
};
use tracing::info;

use crate::{
    app_menu::AppMenu,
    audio::Audio,
    file_manager::{BatteryStorage as _, FileInfo, FileManager},
    gameboy_task::GameBoyTask,
    gui::{Event, Gui},
    key_mappings::EguiKeyMappings,
};

pub struct App {
    gb_task: GameBoyTask,
    file_manager: FileManager,

    audio: Option<Audio>,
    gui: Gui,

    app_menu: AppMenu,
    // menu: Option<Menu>,
    // menu_rx: Option<std::sync::mpsc::Receiver<MenuEvent>>,
}

impl App {
    #[must_use]
    pub fn new(
        cc: &eframe::CreationContext,
        device_model: DeviceModel,
        file_manager: Option<FileManager>,
    ) -> Self {
        let gb_task = GameBoyTask::new(Arc::new(RwLock::new(GameBoy::new(device_model))));
        let running = gb_task.running.clone();

        let mut app = Self {
            gb_task,
            file_manager: file_manager.unwrap_or_default(),
            audio: None,
            gui: Gui::new(&cc.egui_ctx, running),
            app_menu: AppMenu::new(),
        };

        if let Some(rom_file) = &app.file_manager.rom {
            app.load_from_file(cc.storage, rom_file.clone());
        }

        app
    }

    fn handle_events(&mut self, storage: Option<&dyn Storage>, ui: &egui::Context) {
        ui.input(|i| {
            use egui::Key;

            if i.key_pressed(Key::Escape) {
                ui.send_viewport_cmd(ViewportCommand::Close);
            }

            let mut gb = self.gb_task.gb.write().unwrap();
            for button in Button::ALL_CASES {
                let key = button.mapped_to();

                if i.key_pressed(key) {
                    gb.joypad_button_down(button);
                } else if i.key_released(key) || !i.key_down(key) {
                    gb.joypad_button_up(button);
                }
            }
        });

        while let Ok(event) = self.gui.event_receiver.try_recv() {
            match event {
                Event::BootromSelected(file) => {
                    self.file_manager.bootrom = Some(file);
                }

                Event::RomSelected(file) => self.load_from_file(storage, file),
            }
        }
    }

    fn load_from_file(&mut self, storage: Option<&dyn Storage>, file: FileInfo) {
        let bootrom = self.file_manager.bootrom.as_ref().map(|b| b.data.clone());

        let rom = file.data.clone();
        let battery = FileManager::load_battery(storage, &file).unwrap();

        let audio = Audio::new();

        self.file_manager.rom = Some(file);

        let mut gb = self.gb_task.gb.write().unwrap();

        gb.add_audio_callback(audio.get_callback());
        self.audio = Some(audio);

        gb.load(bootrom, rom).unwrap();

        if let Some(battery) = battery {
            gb.load_battery(battery);
        }
    }

    fn handle_menu_event(&mut self, event: MenuEvent) {
        // Get the menu item ID
        let id = event.id;

        // You'll need to store menu item IDs to identify which was clicked
        // For now, you can print to see what's being clicked
        println!("Menu event received: {id:?}");

        // Handle specific menu items
        // Example:
        // if id == self.save_item_id {
        //     // Handle save
        // }
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, eframe_frame: &mut eframe::Frame) {
        // Poll menu events
        // Take the receiver temporarily
        if let Some(rx) = self.app_menu.menu_rx.take() {
            while let Ok(event) = rx.try_recv() {
                self.handle_menu_event(event);
            }
            // Put it back
            self.app_menu.menu_rx = Some(rx);
        }

        self.handle_events(eframe_frame.storage(), ui);

        self.gui.render(ui, &mut self.gb_task.gb.write().unwrap());

        ui.request_repaint();
    }

    fn save(&mut self, storage: &mut dyn Storage) {
        info!("Attempting to save");
        FileManager::save_battery(
            &self.gb_task.gb.read().unwrap(),
            Some(storage),
            self.file_manager.rom.as_ref(),
        )
        .unwrap();
    }
}
