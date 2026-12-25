//! The tray icon (the `tray-icon` crate): the menu `astromech_core::tray` describes, as a native
//! Win32 menu, with its actions. Left-click opens the window. Everything here runs on the
//! host's main thread, which made the icon: the icon and the menu belong to it, and Windows
//! delivers their clicks there.

use astromech_core::app::Core;
use astromech_core::logging::log;
use astromech_core::session::VOICE_PAUSED;
use astromech_core::tray::{self as menu, Id, Item, Menu, Shape};
use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::atomic::Ordering;
use std::sync::Arc;
use tray_icon::menu::{CheckMenuItem, Menu as NativeMenu, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, TrayIcon, TrayIconBuilder};

/// The executable's icon among its resources (build.rs).
const ICON_RESOURCE: u16 = 1;

/// The menu's items, made once; the menu is rebuilt from them when its [`Shape`] changes.
struct Items {
    text: HashMap<Id, MenuItem>,
    pause: CheckMenuItem,
}

impl Items {
    fn new(m: &Menu) -> Self {
        let text = Id::ALL
            .into_iter()
            .filter(|i| *i != Id::Pause)
            .map(|id| (id, MenuItem::with_id(id.as_str(), "", true, None)))
            .collect();
        let pause = CheckMenuItem::with_id(Id::Pause.as_str(), menu::PAUSE, true, m.paused, None);
        let items = Self { text, pause };
        items.set(m);
        items
    }

    /// Give each item of `m` its text and state.
    fn set(&self, m: &Menu) {
        for item in menu::items(m) {
            match item {
                Item::Separator => {}
                Item::Text { id, text, enabled } => {
                    let h = &self.text[&id];
                    h.set_text(text);
                    h.set_enabled(enabled);
                }
                Item::Check { checked, .. } => self.pause.set_checked(checked),
            }
        }
    }

    /// The menu for `m`'s shape.
    fn menu(&self, m: &Menu) -> Result<NativeMenu, String> {
        let built = NativeMenu::new();
        for item in menu::items(m) {
            match item {
                Item::Separator => built.append(&PredefinedMenuItem::separator()),
                Item::Text { id, .. } => built.append(&self.text[&id]),
                Item::Check { .. } => built.append(&self.pause),
            }
            .map_err(|e| format!("building the menu: {e}"))?;
        }
        Ok(built)
    }
}

/// The tray icon and its menu.
pub struct Tray {
    icon: TrayIcon,
    items: Items,
    shape: RefCell<Shape>,
}

impl Tray {
    /// Build the tray icon showing `m`. Its clicks arrive through `tray-icon`'s event handlers,
    /// which the host sets.
    pub fn build(m: &Menu) -> Result<Tray, String> {
        let items = Items::new(m);
        let icon = TrayIconBuilder::new()
            .with_tooltip(menu::tooltip(&m.status))
            // At the notification area's own size, so Windows picks the sharpest image of the icon.
            .with_icon(Icon::from_resource(ICON_RESOURCE, None).map_err(|e| format!("loading the icon: {e}"))?)
            .with_menu(Box::new(items.menu(m)?))
            .with_menu_on_left_click(false)
            .build()
            .map_err(|e| e.to_string())?;
        Ok(Tray { icon, items, shape: RefCell::new(m.shape.clone()) })
    }

    /// Show `m`: the texts, states and tooltip, and a new menu if its shape changed.
    pub fn show(&self, m: &Menu) -> Result<(), String> {
        self.items.set(m);
        self.icon.set_tooltip(Some(menu::tooltip(&m.status))).map_err(|e| format!("setting the tooltip: {e}"))?;
        if *self.shape.borrow() != m.shape {
            self.icon.set_menu(Some(Box::new(self.items.menu(m)?)));
            *self.shape.borrow_mut() = m.shape.clone();
        }
        Ok(())
    }

    /// Whether the icon is in the notification area: Windows has a rectangle for it.
    pub fn shown(&self) -> bool {
        self.icon.rect().is_some()
    }

    /// The menu item `id` was clicked. What may take a while runs on its own thread, so the
    /// menu and the message loop stay responsive.
    pub fn clicked(&self, core: &Arc<Core>, id: Id) {
        match id {
            Id::Open => {
                let _ = core.open_window(None);
            }
            Id::Setup => {
                let _ = core.open_window(Some("settings"));
            }
            // The menu has already ticked or cleared the item.
            Id::Pause => {
                let on = self.items.pause.is_checked();
                VOICE_PAUSED.store(on, Ordering::SeqCst);
                log(if on { "voice paused (tray)" } else { "voice resumed (tray)" });
            }
            Id::Kill => core.kill_switch(),
            Id::Check => core.check_update_in_background(),
            Id::Install => {
                let c = core.clone();
                std::thread::spawn(move || {
                    let _ = c.install_update();
                });
            }
            Id::Crash => {
                let c = core.clone();
                std::thread::spawn(move || match c.save_diagnostics() {
                    Ok(p) => c.opener.reveal(&p),
                    Err(e) => log(&format!("couldn't save diagnostics: {e:#}")),
                });
            }
            Id::Quit => {
                log("quit (tray)");
                core.ui.quit();
                return;
            }
            Id::Status => {}
        }
        core.notify();
    }
}

/// Dark context menus, to match the window. Windows has no public API for this; uxtheme's
/// `SetPreferredAppMode` (ordinal 135, Windows 10 1903+) and `FlushMenuThemes` (136) are what
/// Explorer and most apps use. On older builds 135 is `AllowDarkModeForApp`, which also takes a
/// non-zero argument; without either the menu stays light. Called before the menu is made.
pub fn dark_menus() {
    use windows_sys::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};
    type Proc = unsafe extern "system" fn() -> isize;
    const FORCE_DARK: i32 = 2;
    let name: Vec<u16> = "uxtheme.dll".encode_utf16().chain(std::iter::once(0)).collect();
    // SAFETY: uxtheme.dll is a system library that stays loaded; the two ordinals are called
    // with the signatures they have had since Windows 10 1809, and only when they exist.
    unsafe {
        let h = LoadLibraryW(name.as_ptr());
        if h.is_null() {
            return;
        }
        if let Some(f) = GetProcAddress(h, 135usize as *const u8) {
            let set_mode = std::mem::transmute::<Proc, unsafe extern "system" fn(i32) -> i32>(f);
            set_mode(FORCE_DARK);
        }
        if let Some(f) = GetProcAddress(h, 136usize as *const u8) {
            let flush = std::mem::transmute::<Proc, unsafe extern "system" fn()>(f);
            flush();
        }
    }
}
