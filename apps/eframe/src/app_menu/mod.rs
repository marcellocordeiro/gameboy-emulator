use muda::{
    Menu,
    MenuEvent,
    MenuItem,
    PredefinedMenuItem,
    Submenu,
    accelerator::{Accelerator, Code, Modifiers},
};

pub struct AppMenu {
    menu: Option<Menu>,
    pub menu_rx: Option<std::sync::mpsc::Receiver<MenuEvent>>,
}

impl AppMenu {
    pub fn new() -> Self {
        let (menu, menu_rx) = create_menu();

        menu.init_for_nsapp(); // <-- now safe: NSApp is ready

        Self {
            menu: Some(menu),
            menu_rx: Some(menu_rx),
        }
    }
}

#[cfg(target_os = "macos")]
fn create_menu() -> (Menu, std::sync::mpsc::Receiver<MenuEvent>) {
    use std::sync::Arc;

    use muda::MenuEvent;

    let menu = Menu::new();

    // Set up menu event channel
    let (tx, rx) = std::sync::mpsc::channel();
    MenuEvent::set_event_handler(Some(Arc::new(move |event| {
        let _ = tx.send(event);
    })));

    // App menu (first menu with app name)
    let app_menu = Submenu::new("App", true);
    app_menu
        .append(&PredefinedMenuItem::about(None, None))
        .unwrap();
    app_menu.append(&PredefinedMenuItem::separator()).unwrap();
    app_menu
        .append(&PredefinedMenuItem::services(None))
        .unwrap();
    app_menu.append(&PredefinedMenuItem::separator()).unwrap();
    app_menu.append(&PredefinedMenuItem::hide(None)).unwrap();
    app_menu
        .append(&PredefinedMenuItem::hide_others(None))
        .unwrap();
    app_menu
        .append(&PredefinedMenuItem::show_all(None))
        .unwrap();
    app_menu.append(&PredefinedMenuItem::separator()).unwrap();
    app_menu.append(&PredefinedMenuItem::quit(None)).unwrap();
    menu.append(&app_menu).unwrap();

    // File menu
    let file_menu = Submenu::new("File", true);
    let new_item = MenuItem::new("New", true, None);
    let open_item = MenuItem::new("Open", true, None);
    let save_item = MenuItem::new(
        "Save",
        true,
        Some(Accelerator::new(Modifiers::CONTROL, Code::KeyS)),
    );
    file_menu.append(&new_item).unwrap();
    file_menu.append(&open_item).unwrap();
    file_menu.append(&save_item).unwrap();
    file_menu.append(&PredefinedMenuItem::separator()).unwrap();
    file_menu
        .append(&PredefinedMenuItem::close_window(None))
        .unwrap();
    menu.append(&file_menu).unwrap();

    // Edit menu
    let edit_menu = Submenu::new("Edit", true);
    edit_menu.append(&PredefinedMenuItem::undo(None)).unwrap();
    edit_menu.append(&PredefinedMenuItem::redo(None)).unwrap();
    edit_menu.append(&PredefinedMenuItem::separator()).unwrap();
    edit_menu.append(&PredefinedMenuItem::cut(None)).unwrap();
    edit_menu.append(&PredefinedMenuItem::copy(None)).unwrap();
    edit_menu.append(&PredefinedMenuItem::paste(None)).unwrap();
    edit_menu
        .append(&PredefinedMenuItem::select_all(None))
        .unwrap();
    menu.append(&edit_menu).unwrap();

    // Window menu
    let window_menu = Submenu::new("Window", true);
    window_menu
        .append(&PredefinedMenuItem::minimize(None))
        .unwrap();
    window_menu
        .append(&PredefinedMenuItem::maximize(None))
        .unwrap();
    window_menu
        .append(&PredefinedMenuItem::separator())
        .unwrap();
    window_menu
        .append(&PredefinedMenuItem::fullscreen(None))
        .unwrap();
    menu.append(&window_menu).unwrap();

    (menu, rx)
}
