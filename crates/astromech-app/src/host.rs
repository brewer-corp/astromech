//! The Windows host: the app's run on a Win32 message loop, with its tray icon, its supervised
//! GPUI HUD helper (`astromech-hud.exe`, isolated so GPU device loss can never abort this
//! process), and its [`Ui`] for the core.
//!
//! [`run`] is the installed app's run, built on `astromech_core::app`: [`app::begin`] (logging,
//! the crash hook, the single-instance mutex), a message-only window for the main thread,
//! [`app::boot`] (the core), the GPUI HUD supervisor (`astromech_core::hud`), the tray icon
//! (routing right-clicks to the GPUI tray popover when available, or falling back seamlessly to
//! the native Win32 menu), the window unless `--background`, and the message loop until Quit;
//! then the HUD helper and window close cleanly and [`app::shutdown`] runs.

use crate::tray::{self, Tray};
use astromech_core::app::{self, Core, Opts, Ui, UiState, WindowState};
use astromech_core::hud::{HudConfig, HudSupervisor};
use astromech_core::logging::log;
use astromech_core::tray::Id;
use astromech_core::window::{Shell, Supervisor};
use astromech_hud::PopoverAnchor;
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use tray_icon::menu::MenuEvent;
use tray_icon::{MouseButton, MouseButtonState, TrayIconEvent};
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetMessageW, PostMessageW, PostQuitMessage,
    RegisterClassW, SendMessageTimeoutW, TranslateMessage, HWND_MESSAGE, MSG, SMTO_ABORTIFHUNG, WM_APP, WNDCLASSW,
};

/// The core's state changed: show it in the tray and any open popover.
const REFRESH: u32 = WM_APP + 1;
/// Quit was asked for: end the message loop.
const QUIT: u32 = WM_APP + 2;
/// Is the tray icon in the notification area? Answers 1 when it is.
const TRAY_SHOWN: u32 = WM_APP + 3;
/// The GPUI tray popover sent a tray action (`wparam` = index in `Id::ALL`).
const HUD_ACTION: u32 = WM_APP + 4;
/// The GPUI HUD helper became unavailable (GPU init failure or crash): switch tray to native menu.
const HUD_UNAVAILABLE: u32 = WM_APP + 5;

/// How long [`Ui::state`] waits for the main thread to say whether the tray icon is shown.
const STATE_WAIT_MS: u32 = 2000;

/// A [`REFRESH`] is waiting in the main thread's queue: the core's changes that arrive
/// meanwhile are shown by that one.
static REFRESH_QUEUED: AtomicBool = AtomicBool::new(false);

/// What the main thread's handlers work with, once the core and the tray are built.
struct State {
    core: Arc<Core>,
    /// None when the icon couldn't be made: the app then runs without it.
    tray: Option<Tray>,
    /// Supervised GPUI 0.3 helper (`astromech-hud.exe`).
    hud: Arc<HudSupervisor>,
}

thread_local! {
    /// The main thread's [`State`]. Handlers take their own reference and let go of the cell,
    /// so a handler that runs inside another (Windows delivers a sent message while a call into
    /// the shell waits) never finds it borrowed.
    static STATE: RefCell<Option<Rc<State>>> = const { RefCell::new(None) };
}

fn state() -> Option<Rc<State>> {
    STATE.with(|s| s.try_borrow().ok().and_then(|s| s.clone()))
}

fn post_hwnd(hwnd: isize, message: u32, wparam: WPARAM) -> bool {
    // SAFETY: posting to a window handle is sound whatever the handle; a window that has gone
    // fails the call.
    unsafe { PostMessageW(hwnd as HWND, message, wparam, 0) != 0 }
}

/// The core's [`Ui`] on Windows: the tray icon, through the main thread's message window, and
/// the window in its Electron shell.
struct TrayUi {
    /// The message window, as a number: a window handle is a pointer, which isn't `Send`.
    hwnd: isize,
    window: Supervisor,
    /// The GPUI helper, which draws the in-flight corner callout card.
    hud: Arc<HudSupervisor>,
}

impl TrayUi {
    fn post(&self, message: u32) -> bool {
        post_hwnd(self.hwnd, message, 0)
    }
}

impl Ui for TrayUi {
    fn refresh(&self) {
        if REFRESH_QUEUED.swap(true, Ordering::SeqCst) {
            return;
        }
        if !self.post(REFRESH) {
            REFRESH_QUEUED.store(false, Ordering::SeqCst);
        }
    }

    fn open_window(&self, route: Option<&str>) -> Result<(), String> {
        self.window.open(route)
    }

    fn window_open(&self) -> bool {
        self.window.window().is_some()
    }

    fn state(&self) -> UiState {
        // The icon is the main thread's, so this asks it, and gives up on a main thread that
        // is busy (the tray then reads as not shown).
        let mut shown = 0usize;
        // SAFETY: `shown` outlives the call, which writes the window procedure's answer to it.
        let answered = unsafe {
            SendMessageTimeoutW(self.hwnd as HWND, TRAY_SHOWN, 0, 0, SMTO_ABORTIFHUNG, STATE_WAIT_MS, &mut shown)
        };
        let w = self.window.window();
        UiState {
            window: if w.is_some() { WindowState::Open } else { WindowState::Closed },
            tray: answered != 0 && shown == 1,
            window_pid: w.as_ref().map(|w| w.pid),
            page: w.and_then(|w| w.page),
        }
    }

    fn quit(&self) {
        log("quit: ending the message loop");
        if !self.post(QUIT) {
            log("quit: the message loop has already ended");
        }
    }

    fn show_callout(&self, card: &astromech_hud::CalloutCard) -> bool {
        self.hud.show_callout(card)
    }

    fn hide_callout(&self) {
        self.hud.hide_callout();
    }
}

/// The message window's procedure, on the main thread.
unsafe extern "system" fn handle(hwnd: HWND, message: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match message {
        REFRESH => {
            REFRESH_QUEUED.store(false, Ordering::SeqCst);
            if let Some(s) = state() {
                refresh_tray(&s);
            }
            0
        }
        QUIT => {
            // SAFETY: ends this thread's message loop, which is the one running this procedure.
            unsafe { PostQuitMessage(0) };
            0
        }
        TRAY_SHOWN => state().is_some_and(|s| s.tray.as_ref().is_some_and(Tray::shown)) as LRESULT,
        HUD_ACTION => {
            if let (Some(s), Some(&id)) = (state(), Id::ALL.get(wparam)) {
                if let Some(t) = &s.tray {
                    t.execute(&s.core, id, false);
                }
            }
            0
        }
        HUD_UNAVAILABLE => {
            if let Some(s) = state() {
                enable_native_fallback(&s);
            }
            0
        }
        // SAFETY: the arguments are the ones this procedure was called with.
        _ => unsafe { DefWindowProcW(hwnd, message, wparam, lparam) },
    }
}

/// Show the core's state in the tray (and refresh the GPUI popover if it is currently open).
/// The menu/popover state is read first, so no UI call runs while a core lock is held.
fn refresh_tray(s: &State) {
    if let Some(t) = &s.tray {
        let m = astromech_core::tray::read(&s.core);
        if let Err(e) = t.show(&m) {
            log(&format!("tray menu update failed: {e}"));
        }
    }
    if s.hud.popover_open() {
        let pop = astromech_core::tray::read_popover(&s.core);
        s.hud.update_popover(pop);
    }
}

fn enable_native_fallback(s: &State) {
    let Some(t) = &s.tray else { return };
    let m = astromech_core::tray::read(&s.core);
    if let Err(e) = t.enable_native_fallback(&m) {
        log(&format!("tray native menu fallback failed: {e}"));
    }
}

/// A click on a native fallback menu item; `tray-icon` calls this on the main thread.
fn menu_clicked(e: &MenuEvent) {
    let (Some(s), Some(id)) = (state(), Id::parse(e.id().0.as_str())) else { return };
    if let Some(t) = &s.tray {
        t.execute(&s.core, id, true);
    }
}

/// A click on the icon itself; `tray-icon` calls this on the main thread.
/// Left-click opens/focuses the Electron window; right-click opens the branded GPUI tray
/// popover (unless the native Win32 menu fallback is active, in which case `tray-icon` handles
/// the right-click directly).
fn icon_clicked(e: &TrayIconEvent) {
    let TrayIconEvent::Click { button, button_state: MouseButtonState::Up, position, .. } = e else { return };
    let Some(s) = state() else { return };
    match button {
        MouseButton::Left => {
            s.hud.hide_popover();
            let _ = s.core.open_window(None);
        }
        MouseButton::Right => {
            if s.tray.as_ref().is_some_and(Tray::native_menu_active) {
                return;
            }
            let pop = astromech_core::tray::read_popover(&s.core);
            let anchor = PopoverAnchor { x: position.x.round() as i32, y: position.y.round() as i32 };
            if let Err(err) = s.hud.show_popover(anchor, pop) {
                log(&format!("tray: GPUI popover failed ({err}); switching to native menu fallback"));
                enable_native_fallback(&s);
            }
        }
        MouseButton::Middle => {}
    }
}

/// Make the main thread's message window: a message-only one, which is never shown and takes
/// no part in the desktop.
fn message_window() -> Result<HWND, String> {
    let class: Vec<u16> = "astromech-host\0".encode_utf16().collect();
    // SAFETY: the class and its name outlive the two calls, and the procedure is `handle`,
    // which has the signature Windows calls.
    unsafe {
        let instance = GetModuleHandleW(std::ptr::null());
        let wc = WNDCLASSW {
            lpfnWndProc: Some(handle),
            hInstance: instance,
            lpszClassName: class.as_ptr(),
            ..std::mem::zeroed()
        };
        if RegisterClassW(&wc) == 0 {
            return Err(format!("registering its class: {}", std::io::Error::last_os_error()));
        }
        let hwnd = CreateWindowExW(
            0,
            class.as_ptr(),
            std::ptr::null(),
            0,
            0,
            0,
            0,
            0,
            HWND_MESSAGE,
            std::ptr::null_mut(),
            instance,
            std::ptr::null(),
        );
        if hwnd.is_null() {
            return Err(format!("creating it: {}", std::io::Error::last_os_error()));
        }
        Ok(hwnd)
    }
}

/// Run the installed app until Quit. Returns the exit code.
pub fn run(opts: Opts) -> i32 {
    let Some(begun) = app::begin(&opts) else { return 0 };
    let hwnd = match message_window() {
        Ok(h) => h,
        Err(e) => {
            log(&format!("no tray: the main thread's message window failed ({e})"));
            return app::run_headless(&opts, begun);
        }
    };
    let hwnd_raw = hwnd as isize;
    // Before any native fallback menu is made, so it is dark if fallback activates.
    tray::dark_menus();
    // Made before the core, whose corner cards go through it; started once the core is up.
    let hud = Arc::new(HudSupervisor::new(HudConfig::installed(
        &begun.paths,
        Arc::new(move |id: Id| {
            if let Some(idx) = Id::ALL.iter().position(|&candidate| candidate == id) {
                post_hwnd(hwnd_raw, HUD_ACTION, idx);
            }
        }),
        Arc::new(move |_reason: String| {
            post_hwnd(hwnd_raw, HUD_UNAVAILABLE, 0);
        }),
    )));
    let ui = Arc::new(TrayUi {
        hwnd: hwnd_raw,
        window: Supervisor::new(Shell::installed(&begun.paths, opts.webview_debug_port)),
        hud: hud.clone(),
    });
    let booted = app::boot(&opts, &begun, ui.clone());
    // Start the GPU-isolated GPUI helper in Headless mode (~2.5 MB PWS, 0% CPU). If missing or
    // failing handshake, fall back immediately to the native Win32 tray menu.
    let use_native_menu = hud.start().is_err();

    let tray = match Tray::build(&astromech_core::tray::read(&booted.core), use_native_menu) {
        Ok(t) => {
            log(if use_native_menu {
                "tray icon ready (native Win32 menu fallback)"
            } else {
                "tray icon ready (GPUI popover)"
            });
            Some(t)
        }
        Err(e) => {
            log(&format!("tray icon failed: {e}; running without it until Quit (via the app window)"));
            None
        }
    };
    STATE.with(|s| *s.borrow_mut() = Some(Rc::new(State { core: booted.core.clone(), tray, hud: hud.clone() })));
    MenuEvent::set_event_handler(Some(Arc::new(|e: MenuEvent| menu_clicked(&e))));
    TrayIconEvent::set_event_handler(Some(|e: TrayIconEvent| icon_clicked(&e)));
    // What changed while the tray was being made.
    ui.refresh();
    app::open_at_start(&opts, &booted.core);

    // SAFETY: a message loop on the thread that made the windows it serves; `msg` is written
    // by GetMessageW before it is read.
    unsafe {
        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }

    // Quit (the tray, the `quit` command, an update's restart). Clear handlers and drop the
    // icon first so nothing can be clicked while shutdown runs.
    MenuEvent::set_event_handler(None);
    TrayIconEvent::set_event_handler::<fn(TrayIconEvent)>(None);
    let state = STATE.with(|s| s.borrow_mut().take());
    drop(state);
    // Stop the HUD helper and window cleanly before a staged update replaces executables.
    hud.close();
    ui.window.close();
    // The session ends and held keys are released, then the control API's endpoint file goes
    // and the mutex with it.
    app::shutdown(&booted.core);
    // SAFETY: the window is this thread's own, and a message posted to it from here on is
    // refused, which `TrayUi` allows for.
    unsafe { DestroyWindow(hwnd) };
    0
}
