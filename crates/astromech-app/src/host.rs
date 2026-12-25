//! The Windows host: the app's run on a Win32 message loop, with its tray icon and its [`Ui`]
//! for the core.
//!
//! [`run`] is the installed app's run, built on `astromech_core::app`: [`app::begin`] (logging,
//! the crash hook, the single-instance mutex), a message-only window for the main thread,
//! [`app::boot`] (the core), the tray icon, the window unless `--background`, and the message
//! loop until Quit; then the window is closed and [`app::shutdown`] runs.
//!
//! The window is not this process's: it is the Electron shell, which the core's
//! [`Supervisor`] starts when the window is asked for and which exits when the window is
//! closed. So this process holds no browser, and none of its threads waits on one. The tray
//! icon and its menu belong to the main thread; the core asks for them from any thread through
//! the message window ([`TrayUi`]).

use crate::tray::{self, Tray};
use astromech_core::app::{self, Core, Opts, Ui, UiState, WindowState};
use astromech_core::logging::log;
use astromech_core::tray::Id;
use astromech_core::window::{Shell, Supervisor};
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

/// The core's state changed: show it in the tray.
const REFRESH: u32 = WM_APP + 1;
/// Quit was asked for: end the message loop.
const QUIT: u32 = WM_APP + 2;
/// Is the tray icon in the notification area? Answers 1 when it is.
const TRAY_SHOWN: u32 = WM_APP + 3;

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

/// The core's [`Ui`] on Windows: the tray icon, through the main thread's message window, and
/// the window in its Electron shell.
struct TrayUi {
    /// The message window, as a number: a window handle is a pointer, which isn't `Send`.
    hwnd: isize,
    window: Supervisor,
}

impl TrayUi {
    fn post(&self, message: u32) -> bool {
        // SAFETY: posting to a window handle is sound whatever the handle; a window that has
        // gone fails the call.
        unsafe { PostMessageW(self.hwnd as HWND, message, 0, 0) != 0 }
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
        // SAFETY: the arguments are the ones this procedure was called with.
        _ => unsafe { DefWindowProcW(hwnd, message, wparam, lparam) },
    }
}

/// Show the core's state in the tray. The menu is read first, so no menu call runs while one of
/// the core's locks is held.
fn refresh_tray(s: &State) {
    let Some(t) = &s.tray else { return };
    let m = astromech_core::tray::read(&s.core);
    if let Err(e) = t.show(&m) {
        log(&format!("tray menu update failed: {e}"));
    }
}

/// A click on a menu item; `tray-icon` calls this on the main thread.
fn menu_clicked(e: &MenuEvent) {
    let (Some(s), Some(id)) = (state(), Id::parse(e.id().0.as_str())) else { return };
    if let Some(t) = &s.tray {
        t.clicked(&s.core, id);
    }
}

/// A click on the icon itself; `tray-icon` calls this on the main thread.
fn icon_clicked(e: &TrayIconEvent) {
    if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = e {
        if let Some(s) = state() {
            let _ = s.core.open_window(None);
        }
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
    // Before the menu is made, so it is dark from its first showing.
    tray::dark_menus();
    let ui = Arc::new(TrayUi {
        hwnd: hwnd as isize,
        window: Supervisor::new(Shell::installed(&begun.paths, opts.webview_debug_port)),
    });
    let booted = app::boot(&opts, &begun, ui.clone());
    let tray = match Tray::build(&astromech_core::tray::read(&booted.core)) {
        Ok(t) => {
            log("tray icon ready");
            Some(t)
        }
        Err(e) => {
            log(&format!("tray icon failed: {e}; running without it until Quit (via the app window)"));
            None
        }
    };
    STATE.with(|s| *s.borrow_mut() = Some(Rc::new(State { core: booted.core.clone(), tray })));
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

    // Quit (the tray, the `quit` command, an update's restart). The icon goes first, so
    // nothing can be clicked while the rest ends. Taken out of the cell before it is dropped:
    // removing the icon calls into the shell, and a handler may run meanwhile.
    MenuEvent::set_event_handler(None);
    let state = STATE.with(|s| s.borrow_mut().take());
    drop(state);
    // The window closes before a staged update is applied: that replaces the shell's files.
    ui.window.close();
    // The session ends and held keys are released, then the control API's endpoint file goes
    // and the mutex with it.
    app::shutdown(&booted.core);
    // SAFETY: the window is this thread's own, and a message posted to it from here on is
    // refused, which `TrayUi` allows for.
    unsafe { DestroyWindow(hwnd) };
    0
}
