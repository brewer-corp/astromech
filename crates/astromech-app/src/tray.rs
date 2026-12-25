//! The tray icon (`tray-icon` 0.29): left-click opens the Electron window, right-click opens
//! the branded GPUI tray popover via `astromech-hud.exe` when available, or falls back to the
//! native Win32 menu (`astromech_core::tray`) whenever the HUD helper is unavailable or aborts.
//! Everything here runs on the host's main thread, which made the icon: the icon and its native
//! fallback menu belong to it, and Windows delivers their clicks there.

use astromech_core::app::Core;
use astromech_core::logging::log;
use astromech_core::session::VOICE_PAUSED;
use astromech_core::tray::{self as menu, Id, Item, Menu, Shape};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::sync::atomic::Ordering;
use std::sync::Arc;
use tray_icon::menu::{CheckMenuItem, Menu as NativeMenu, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, TrayIcon, TrayIconBuilder};

/// The executable's icon among its resources (build.rs).
const ICON_RESOURCE: u16 = 1;

/// The native fallback menu's items, made once; the menu is rebuilt from them when its [`Shape`]
/// changes.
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

/// The tray icon and its native fallback menu.
pub struct Tray {
    icon: TrayIcon,
    items: Items,
    shape: RefCell<Shape>,
    /// True when the native Win32 menu is attached (HUD helper unavailable/crashed); false when
    /// right-clicks are routed to the branded GPUI tray popover in `astromech-hud.exe`.
    native_menu: Cell<bool>,
}

impl Tray {
    /// Build the tray icon showing `m`. When `attach_native_menu` is false, right-clicks arrive
    /// as `TrayIconEvent::Click` for the GPUI popover instead of opening a Win32 `HMENU`.
    pub fn build(m: &Menu, attach_native_menu: bool) -> Result<Tray, String> {
        let items = Items::new(m);
        let mut builder = TrayIconBuilder::new()
            .with_tooltip(menu::tooltip(&m.status))
            // At the notification area's own size, so Windows picks the sharpest image of the icon.
            .with_icon(Icon::from_resource(ICON_RESOURCE, None).map_err(|e| format!("loading the icon: {e}"))?)
            .with_menu_on_left_click(false);
        if attach_native_menu {
            builder = builder.with_menu(Box::new(items.menu(m)?));
        }
        let icon = builder.build().map_err(|e| e.to_string())?;
        Ok(Tray { icon, items, shape: RefCell::new(m.shape.clone()), native_menu: Cell::new(attach_native_menu) })
    }

    /// True while the native Win32 fallback menu is attached to the tray icon.
    pub fn native_menu_active(&self) -> bool {
        self.native_menu.get()
    }

    /// Attach the native Win32 fallback menu so right-clicking the tray icon stays operable
    /// after a GPUI HUD init failure or GPU device-loss abort.
    pub fn enable_native_fallback(&self, m: &Menu) -> Result<(), String> {
        self.items.set(m);
        if !self.native_menu.replace(true) {
            self.icon.set_menu(Some(Box::new(self.items.menu(m)?)));
            *self.shape.borrow_mut() = m.shape.clone();
            log("tray: native Win32 menu fallback active");
        }
        Ok(())
    }

    /// Show `m`: the texts, states and tooltip, and a new native menu if its shape changed
    /// while the native fallback menu is attached.
    pub fn show(&self, m: &Menu) -> Result<(), String> {
        self.items.set(m);
        self.icon.set_tooltip(Some(menu::tooltip(&m.status))).map_err(|e| format!("setting the tooltip: {e}"))?;
        if self.native_menu.get() && *self.shape.borrow() != m.shape {
            self.icon.set_menu(Some(Box::new(self.items.menu(m)?)));
            *self.shape.borrow_mut() = m.shape.clone();
        }
        Ok(())
    }

    /// Whether the icon is in the notification area: Windows has a rectangle for it.
    pub fn shown(&self) -> bool {
        self.icon.rect().is_some()
    }

    /// Execute tray action `id`, whether triggered by the native Win32 menu (`from_native_menu =
    /// true`) or by the branded GPUI popover (`from_native_menu = false`).
    pub fn execute(&self, core: &Arc<Core>, id: Id, from_native_menu: bool) {
        match id {
            Id::Open => {
                let _ = core.open_window(None);
            }
            Id::Setup => {
                let _ = core.open_window(Some("settings"));
            }
            Id::Pause => {
                let on = if from_native_menu {
                    // The native CheckMenuItem already flipped its checked state before firing.
                    self.items.pause.is_checked()
                } else {
                    let next = !VOICE_PAUSED.load(Ordering::SeqCst);
                    self.items.pause.set_checked(next);
                    next
                };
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

/// Dark context menus, to match the window (used when the native Win32 menu fallback is active).
/// Windows has no public API for this; uxtheme's `SetPreferredAppMode` (ordinal 135, Windows 10
/// 1903+) and `FlushMenuThemes` (136) are what Explorer and most apps use. Called before the
/// menu is made.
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
