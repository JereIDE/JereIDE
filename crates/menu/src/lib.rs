use crossbeam_channel::{Receiver, Sender, unbounded};
use muda::{
    Menu, MenuEvent, MenuId, MenuItem, PredefinedMenuItem, Submenu, accelerator::Accelerator,
};
use raw_window_handle::RawWindowHandle;

/// A struct about the menu.
pub struct AppMenu {
    menu: Menu,
    events_tx: Sender<MenuId>,
    events_rx: Receiver<MenuId>,
    initialized: bool,
}

impl AppMenu {
    /// Creates all these stuff
    pub fn new() -> Self {
        let app_menu = Submenu::with_id("JereIDE", "JereIDE", true);
        // Add lots of predefined items and a Star on GitHub
        app_menu
            .append_items(&[
                &MenuItem::with_id("jereide: about", "About JereIDE", true, None),
                &PredefinedMenuItem::separator(),
                &MenuItem::with_id("jereide: open settings", "Open Settings…", true, None),
                &MenuItem::with_id(
                    "jereide: open settings file",
                    "Open Settings File…",
                    true,
                    None,
                ),
                &PredefinedMenuItem::separator(),
                #[cfg(target_os = "macos")]
                &PredefinedMenuItem::services(None),
                #[cfg(target_os = "macos")]
                &PredefinedMenuItem::separator(),
                #[cfg(target_os = "macos")]
                &PredefinedMenuItem::hide(None),
                #[cfg(target_os = "macos")]
                &PredefinedMenuItem::hide_others(None),
                #[cfg(target_os = "macos")]
                &PredefinedMenuItem::show_all(None),
                #[cfg(target_os = "macos")]
                &PredefinedMenuItem::separator(),
                &MenuItem::with_id(
                    "jereide: quit",
                    "Quit",
                    true,
                    "CmdOrCtrl+Q".parse::<Accelerator>().ok(),
                ),
            ])
            .ok();

        let file_menu = Submenu::with_id("file", "File", true);
        // The file menu
        file_menu
            .append_items(&[
                &MenuItem::with_id("file: new", "New", true, None),
                &MenuItem::with_id("file: open", "Open File…", true, None),
                &MenuItem::with_id("file: open project", "Open Project…", true, None),
                &MenuItem::with_id("file: save", "Save", true, None),
                &MenuItem::with_id("file: save as", "Save As…", true, None),
                &PredefinedMenuItem::separator(),
                &MenuItem::with_id("file: close tab", "Close Tab", true, None),
            ])
            .ok();

        // The edit menu
        let edit_menu = Submenu::with_id("edit", "Edit", true);
        edit_menu
            .append_items(&[
                &MenuItem::with_id("editor: undo", "Undo", true, None),
                &MenuItem::with_id("editor: redo", "Redo", true, None),
                &PredefinedMenuItem::separator(),
                &MenuItem::with_id("editor: cut", "Cut", true, None),
                &MenuItem::with_id("editor: copy", "Copy", true, None),
                &MenuItem::with_id("editor: paste", "Paste", true, None),
                &PredefinedMenuItem::separator(),
                &MenuItem::with_id(
                    "editor: find replace",
                    "Find / Replace…",
                    true,
                    "CmdOrCtrl+F".parse::<Accelerator>().ok(),
                ),
                &PredefinedMenuItem::separator(),
                &MenuItem::with_id("editor: select all", "Select All", true, None),
            ])
            .ok();

        // The go menu
        let go_menu = Submenu::with_id("go", "Go", true);
        go_menu
            .append_items(&[&MenuItem::with_id(
                "editor: go to line",
                "Go to Line…",
                true,
                "CmdOrCtrl+G".parse::<Accelerator>().ok(),
            )])
            .ok();

        // The view menu
        let view_menu = Submenu::with_id("view", "View", true);
        view_menu
            .append_items(&[
                &MenuItem::with_id("command palette: toggle", "Command Palette…", true, None),
                &PredefinedMenuItem::separator(),
                &MenuItem::with_id("view: toggle sidebar", "Toggle Sidebar", true, None),
                &PredefinedMenuItem::separator(),
                #[cfg(target_os = "macos")]
                &PredefinedMenuItem::fullscreen(None),
                #[cfg(target_os = "windows")]
                &MenuItem::with_id(
                    "jereide: toggle fullscreen",
                    "Toggle Fullscreen",
                    true,
                    "F11".parse::<Accelerator>().ok(),
                ),
            ])
            .ok();

        let help_menu = Submenu::with_id("help", "Help", true);
        help_menu
            .append_items(&[
                &MenuItem::with_id("jereide: star on github", "Star on GitHub", true, None),
                &MenuItem::with_id("jereide: view log", "View Log", true, None),
                &MenuItem::with_id("jereide: open docs", "Documentation", true, None),
            ])
            .ok();

        // Put everything together
        let menu = Menu::new();
        menu.append(&app_menu).ok();
        menu.append(&file_menu).ok();
        menu.append(&edit_menu).ok();
        menu.append(&go_menu).ok();
        menu.append(&view_menu).ok();
        menu.append(&help_menu).ok();

        let (events_tx, events_rx) = unbounded();
        Self {
            menu,
            events_tx,
            events_rx,
            initialized: false,
        }
    }

    pub fn init(&self, _raw: Option<RawWindowHandle>, wake: impl Fn() + Send + Sync + 'static) {
        let events_tx = self.events_tx.clone();
        MenuEvent::set_event_handler(Some(move |event: MenuEvent| {
            let _ = events_tx.send(event.id);
            wake();
        }));

        #[cfg(target_os = "macos")]
        self.menu.init_for_nsapp();

        #[cfg(target_os = "windows")]
        if let Some(RawWindowHandle::Win32(win32)) = _raw {
            unsafe { self.menu.init_for_hwnd(win32.hwnd.get()) };
        }
    }

    pub fn poll_events(&self) -> Vec<MenuId> {
        let mut events = Vec::new();
        while let Ok(id) = self.events_rx.try_recv() {
            events.push(id);
        }
        events
    }

    pub fn is_initialized(&self) -> bool {
        self.initialized
    }

    pub fn set_initialized(&mut self) {
        self.initialized = true;
    }
}
