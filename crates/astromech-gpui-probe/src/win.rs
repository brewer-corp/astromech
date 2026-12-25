//! Windows GPUI 0.3 + `tray-icon` probe implementation.

use crate::Mode;
use astromech_input::listen::model::SampleData;
use astromech_input::listen::source::{self, Msg};
use gpui::prelude::*;
use gpui::{
    div, point, px, rgba, size, App, Bounds, Font, FontFeatures, FontWeight, GraphicalEnvironment, MouseButton,
    QuitMode, SharedString, TextRun, Window, WindowBackgroundAppearance, WindowBounds, WindowHandle, WindowKind,
    WindowOptions, WindowingRequest,
};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use serde::{Deserialize, Serialize};
use std::borrow::Cow;
use std::cell::RefCell;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::Receiver;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};
use tray_icon::menu::{Menu, MenuEvent, MenuItem};
use tray_icon::{Icon, TrayIcon, TrayIconBuilder};
use windows_sys::Win32::Foundation::{HWND, POINT, RECT};
use windows_sys::Win32::Graphics::Gdi::{
    BitBlt, ClientToScreen, CreateCompatibleDC, CreateDIBSection, DeleteDC, DeleteObject, GetDC, GetMonitorInfoW,
    MonitorFromWindow, ReleaseDC, SelectObject, BITMAPINFO, BITMAPINFOHEADER, BI_RGB, CAPTUREBLT, DIB_RGB_COLORS,
    HMONITOR, MONITORINFO, MONITOR_DEFAULTTOPRIMARY, SRCCOPY,
};
use windows_sys::Win32::System::ProcessStatus::{
    K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS, PROCESS_MEMORY_COUNTERS_EX, PROCESS_MEMORY_COUNTERS_EX2,
};
use windows_sys::Win32::System::Threading::GetCurrentProcess;
use windows_sys::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    MapVirtualKeyW, SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, INPUT_MOUSE, KEYBDINPUT, KEYEVENTF_KEYUP,
    MAPVK_VK_TO_VSC, MOUSEEVENTF_ABSOLUTE, MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP, MOUSEEVENTF_MOVE,
    MOUSEEVENTF_VIRTUALDESK, MOUSEINPUT,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    FindWindowW, GetClientRect, GetForegroundWindow, GetSystemMetrics, GetWindowLongPtrW, GetWindowRect,
    IsWindowVisible, SetCursorPos, SetForegroundWindow, SetWindowLongPtrW, SetWindowPos, WindowFromPoint, GWL_EXSTYLE,
    HWND_TOPMOST, SM_CXVIRTUALSCREEN, SM_CYVIRTUALSCREEN, SM_XVIRTUALSCREEN, SM_YVIRTUALSCREEN, SWP_FRAMECHANGED,
    SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_NOREDIRECTIONBITMAP, WS_EX_TOPMOST,
    WS_EX_TRANSPARENT,
};

const SAIRA_FAMILY: &str = "Saira Semi Condensed";
const SAIRA_REGULAR: &[u8] = include_bytes!("../assets/fonts/SairaSemiCondensed-Regular.ttf");
const SAIRA_MEDIUM: &[u8] = include_bytes!("../assets/fonts/SairaSemiCondensed-Medium.ttf");
const SAIRA_SEMIBOLD: &[u8] = include_bytes!("../assets/fonts/SairaSemiCondensed-SemiBold.ttf");

/// F24: not present on physical keyboards, unbound by default.
const VK_F24: u16 = 0x87;

const REPORT_PREFIX: &str = "REPORT_JSON:";

// ---- Captured log sink (records GPUI's selected GPU adapter & D3D11 feature level) ----

struct ProbeLogger {
    gpu_adapter: Mutex<Option<String>>,
    d3d_feature_level: Mutex<Option<String>>,
}

static LOGGER: OnceLock<ProbeLogger> = OnceLock::new();

impl log::Log for ProbeLogger {
    fn enabled(&self, metadata: &log::Metadata<'_>) -> bool {
        metadata.level() <= log::Level::Info
    }

    fn log(&self, record: &log::Record<'_>) {
        if !self.enabled(record.metadata()) {
            return;
        }
        let msg = format!("{}", record.args());
        if let Some(rest) = msg.strip_prefix("Using GPU: ") {
            *self.gpu_adapter.lock().unwrap() = Some(rest.trim().to_string());
        } else if msg.contains("Direct3D") && msg.contains("feature level") {
            *self.d3d_feature_level.lock().unwrap() = Some(msg.clone());
        }
    }

    fn flush(&self) {}
}

fn init_logger() {
    let logger =
        LOGGER.get_or_init(|| ProbeLogger { gpu_adapter: Mutex::new(None), d3d_feature_level: Mutex::new(None) });
    let _ = log::set_logger(logger);
    log::set_max_level(log::LevelFilter::Info);
}

fn logged_gpu_info() -> (Option<String>, Option<String>) {
    let Some(logger) = LOGGER.get() else {
        return (None, None);
    };
    (logger.gpu_adapter.lock().unwrap().clone(), logger.d3d_feature_level.lock().unwrap().clone())
}

// ---- Process memory telemetry ----

#[derive(Debug, Clone, Serialize, Deserialize)]
struct MemSample {
    private_working_set_mb: Option<f64>,
    working_set_mb: f64,
    private_bytes_mb: f64,
}

fn sample_memory() -> MemSample {
    let mb = |bytes: usize| ((bytes as f64) / (1024.0 * 1024.0) * 100.0).round() / 100.0;
    unsafe {
        let proc = GetCurrentProcess();
        let mut ex2: PROCESS_MEMORY_COUNTERS_EX2 = std::mem::zeroed();
        ex2.cb = std::mem::size_of::<PROCESS_MEMORY_COUNTERS_EX2>() as u32;
        if K32GetProcessMemoryInfo(
            proc,
            (&mut ex2 as *mut PROCESS_MEMORY_COUNTERS_EX2).cast::<PROCESS_MEMORY_COUNTERS>(),
            ex2.cb,
        ) != 0
        {
            return MemSample {
                private_working_set_mb: Some(mb(ex2.PrivateWorkingSetSize)),
                working_set_mb: mb(ex2.WorkingSetSize),
                private_bytes_mb: mb(ex2.PrivateUsage),
            };
        }
        let mut ex: PROCESS_MEMORY_COUNTERS_EX = std::mem::zeroed();
        ex.cb = std::mem::size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32;
        let _ = K32GetProcessMemoryInfo(
            proc,
            (&mut ex as *mut PROCESS_MEMORY_COUNTERS_EX).cast::<PROCESS_MEMORY_COUNTERS>(),
            ex.cb,
        );
        MemSample {
            private_working_set_mb: None,
            working_set_mb: mb(ex.WorkingSetSize),
            private_bytes_mb: mb(ex.PrivateUsage),
        }
    }
}

// ---- Structured verification report ----

#[derive(Debug, Clone, Serialize, Deserialize)]
struct WorkerGpuiReport {
    gpu_adapter: Option<String>,
    d3d_feature_level: Option<String>,
    tray_icon_created: bool,
    quit_mode_explicit_survived_close: bool,
    add_fonts_error: Option<String>,
    saira_matching_names: Vec<String>,
    saira_loaded: bool,
    saira_resolved_distinct_from_fallback: bool,
    saira_weights_distinct: bool,
    tnum_11111_px: f32,
    tnum_88888_px: f32,
    prop_11111_px: f32,
    prop_88888_px: f32,
    tnum_equal_width: bool,
    popup_visible: bool,
    popup_has_noredirectionbitmap: bool,
    popup_has_layered_transparent: bool,
    used_set_layered_window_attributes: bool,
    popup_covers_click_point: bool,
    screen_capture_ok: bool,
    mock_bg_rgb: Option<[u8; 3]>,
    accent_bar_scan_rgb: Vec<[u8; 3]>,
    accent_bar_is_orange: bool,
    card_body_rgb: Option<[u8; 3]>,
    card_body_differs_from_mock_bg: bool,
    foreground_before_open_is_mock: bool,
    foreground_after_open_is_mock: bool,
    foreground_after_click_is_mock: bool,
    window_from_point_is_mock: bool,
    mockgame_received_click: bool,
    gpui_popup_click_count: usize,
    raw_input_status: String,
    raw_input_delivered_with_gpui: bool,
    mem_before_gpui: MemSample,
    mem_idle_headless: MemSample,
    mem_idle_gpu_attached: MemSample,
    mem_popup_open: MemSample,
    mem_post_close_gpu_attached: MemSample,
    mem_post_close_gpu_detached: MemSample,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct FullCiReport {
    containment_child_aborted_cleanly: bool,
    containment_child_exit_code: Option<i32>,
    containment_parent_raw_input_survived: bool,
    gpui: WorkerGpuiReport,
}

// ---- Corner callout card view (styled to DESIGN.md / design.md §2) ----

struct CalloutCardView {
    stop_line: String,
    next_system: String,
    detail_line: String,
    note_line: String,
    clicks: Arc<AtomicUsize>,
}

impl Render for CalloutCardView {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let tnum = FontFeatures(Arc::new(vec![("tnum".to_string(), 1)]));
        let clicks = self.clicks.clone();
        div()
            .w_full()
            .h_full()
            .flex()
            .flex_row()
            .bg(rgba(0x0c0d_0feb)) // Void #0c0d0f at ~92% opacity
            .border_1()
            .border_color(rgba(0x3a27_16ff)) // Seam #3a2716
            .font_family(SAIRA_FAMILY)
            .font_features(tnum)
            .on_mouse_down(MouseButton::Left, move |_, _, _| {
                clicks.fetch_add(1, Ordering::SeqCst);
            })
            // 2 px Orange left accent bar (DESIGN.md / design.md §2)
            .child(div().w(px(2.0)).h_full().bg(rgba(0xff71_00ff)))
            .child(
                div()
                    .flex_1()
                    .h_full()
                    .flex()
                    .flex_col()
                    .justify_center()
                    .gap(px(3.0))
                    .px(px(12.0))
                    .py(px(10.0))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .text_size(px(11.0))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgba(0x8c8c_8cff)) // Label Grey
                                    .child(self.stop_line.clone()),
                            )
                            .child(
                                div()
                                    .text_size(px(11.0))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgba(0xff71_00ff)) // Orange #ff7100
                                    .child("GPUI 0.3"),
                            ),
                    )
                    .child(
                        div()
                            .text_size(px(18.0))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgba(0xffff_ffff)) // White
                            .child(self.next_system.clone()),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(rgba(0xd97a_34ff)) // Orange Mid #d97a34
                                    .child(self.detail_line.clone()),
                            )
                            .child(
                                div()
                                    .text_size(px(12.0))
                                    .font_weight(FontWeight::NORMAL)
                                    .text_color(rgba(0xc4c4_c4ff)) // Prose Grey
                                    .child(self.note_line.clone()),
                            ),
                    ),
            )
    }
}

// ---- Win32 helpers ----

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn hwnd_from_window(window: &Window) -> Result<HWND, String> {
    let handle = HasWindowHandle::window_handle(window).map_err(|e| format!("HasWindowHandle failed: {e}"))?;
    match handle.as_raw() {
        RawWindowHandle::Win32(h) => Ok(h.hwnd.get() as HWND),
        other => Err(format!("unexpected raw window handle: {other:?}")),
    }
}

/// Applies Win32 click-through, non-activating, topmost extended styles to a GPUI popup HWND,
/// preserving `WS_EX_NOREDIRECTIONBITMAP` for DirectComposition transparency.
fn make_click_through_popup(hwnd: HWND) -> (isize, isize) {
    unsafe {
        let before = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
        let desired = before | (WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_NOACTIVATE | WS_EX_TOPMOST) as isize;
        SetWindowLongPtrW(hwnd, GWL_EXSTYLE, desired);
        SetWindowPos(hwnd, HWND_TOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_FRAMECHANGED);
        let after = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
        (before, after)
    }
}

fn send_key(vk: u16, up: bool) -> Result<(), String> {
    let input = INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: vk,
                wScan: unsafe { MapVirtualKeyW(vk as u32, MAPVK_VK_TO_VSC) } as u16,
                dwFlags: if up { KEYEVENTF_KEYUP } else { 0 },
                time: 0,
                dwExtraInfo: 0,
            },
        },
    };
    let sent = unsafe { SendInput(1, &input, std::mem::size_of::<INPUT>() as i32) };
    if sent != 1 {
        return Err(format!("SendInput(keyboard) returned {sent}"));
    }
    Ok(())
}

fn press_f24() -> Result<(), String> {
    send_key(VK_F24, false)?;
    std::thread::sleep(Duration::from_millis(30));
    send_key(VK_F24, true)?;
    Ok(())
}

fn saw_f24(rx: &Receiver<Msg>, wait: Duration) -> bool {
    let end = Instant::now() + wait;
    while let Some(left) = end.checked_duration_since(Instant::now()) {
        match rx.recv_timeout(left) {
            Ok(Msg::Sample(s)) => {
                if let SampleData::Key { vkey: VK_F24, down: true, .. } = s.data {
                    return true;
                }
            }
            Ok(Msg::Device(_)) => {}
            Err(_) => return false,
        }
    }
    false
}

fn drain_raw_input(rx: &Receiver<Msg>) {
    while rx.recv_timeout(Duration::from_millis(80)).is_ok() {}
}

fn send_left_click_at(x: i32, y: i32) -> Result<(), String> {
    unsafe {
        let _ = SetCursorPos(x, y);
        let vx = GetSystemMetrics(SM_XVIRTUALSCREEN);
        let vy = GetSystemMetrics(SM_YVIRTUALSCREEN);
        let vw = GetSystemMetrics(SM_CXVIRTUALSCREEN).max(1);
        let vh = GetSystemMetrics(SM_CYVIRTUALSCREEN).max(1);
        let dx = (((x - vx) as i64 * 65536 + (vw as i64 / 2)) / vw as i64) as i32;
        let dy = (((y - vy) as i64 * 65536 + (vh as i64 / 2)) / vh as i64) as i32;
        let inputs = [
            INPUT {
                r#type: INPUT_MOUSE,
                Anonymous: INPUT_0 {
                    mi: MOUSEINPUT {
                        dx,
                        dy,
                        mouseData: 0,
                        dwFlags: MOUSEEVENTF_MOVE | MOUSEEVENTF_ABSOLUTE | MOUSEEVENTF_VIRTUALDESK,
                        time: 0,
                        dwExtraInfo: 0,
                    },
                },
            },
            INPUT {
                r#type: INPUT_MOUSE,
                Anonymous: INPUT_0 {
                    mi: MOUSEINPUT { dx, dy, mouseData: 0, dwFlags: MOUSEEVENTF_LEFTDOWN, time: 0, dwExtraInfo: 0 },
                },
            },
            INPUT {
                r#type: INPUT_MOUSE,
                Anonymous: INPUT_0 {
                    mi: MOUSEINPUT { dx, dy, mouseData: 0, dwFlags: MOUSEEVENTF_LEFTUP, time: 0, dwExtraInfo: 0 },
                },
            },
        ];
        let sent = SendInput(inputs.len() as u32, inputs.as_ptr(), std::mem::size_of::<INPUT>() as i32);
        if sent != inputs.len() as u32 {
            return Err(format!("SendInput(mouse) sent {sent}/{}", inputs.len()));
        }
    }
    Ok(())
}

fn load_saira_fonts(cx: &App) -> Result<(), String> {
    cx.text_system()
        .add_fonts(vec![Cow::Borrowed(SAIRA_REGULAR), Cow::Borrowed(SAIRA_MEDIUM), Cow::Borrowed(SAIRA_SEMIBOLD)])
        .map_err(|e| format!("add_fonts failed: {e:#}"))
}

fn build_orange_tray_icon(menu: Menu) -> Result<TrayIcon, String> {
    // 16x16 solid Elite Orange (#ff7100) icon with 1 px Void border.
    let mut rgba_bytes = Vec::with_capacity(16 * 16 * 4);
    for y in 0..16 {
        for x in 0..16 {
            let border = x == 0 || y == 0 || x == 15 || y == 15;
            if border {
                rgba_bytes.extend_from_slice(&[0x0c, 0x0d, 0x0f, 0xff]);
            } else {
                rgba_bytes.extend_from_slice(&[0xff, 0x71, 0x00, 0xff]);
            }
        }
    }
    let icon = Icon::from_rgba(rgba_bytes, 16, 16).map_err(|e| format!("Icon::from_rgba: {e}"))?;
    TrayIconBuilder::new()
        .with_tooltip("astromech GPUI 0.3 probe")
        .with_icon(icon)
        .with_menu(Box::new(menu))
        .build()
        .map_err(|e| format!("TrayIconBuilder::build: {e}"))
}

fn monitor_scale(monitor: HMONITOR) -> f32 {
    let mut dpi_x = 96u32;
    let mut dpi_y = 96u32;
    let hr = unsafe { GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut dpi_x, &mut dpi_y) };
    if hr >= 0 && dpi_x > 0 {
        dpi_x as f32 / 96.0
    } else {
        1.0
    }
}

fn primary_work_area_and_scale() -> (RECT, f32) {
    unsafe {
        let monitor = MonitorFromWindow(std::ptr::null_mut(), MONITOR_DEFAULTTOPRIMARY);
        let scale = monitor_scale(monitor);
        let mut info: MONITORINFO = std::mem::zeroed();
        info.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
        if GetMonitorInfoW(monitor, &mut info) != 0 {
            return (info.rcWork, scale);
        }
        (RECT { left: 0, top: 0, right: 1280, bottom: 720 }, scale)
    }
}

fn monitor_scale_for_hwnd(hwnd: HWND) -> f32 {
    unsafe {
        let monitor = MonitorFromWindow(hwnd, MONITOR_DEFAULTTOPRIMARY);
        monitor_scale(monitor)
    }
}

struct ScreenCapture {
    origin_x: i32,
    origin_y: i32,
    width: i32,
    height: i32,
    rgb: Vec<[u8; 3]>,
}

impl ScreenCapture {
    fn pixel(&self, screen_x: i32, screen_y: i32) -> Option<[u8; 3]> {
        let lx = screen_x - self.origin_x;
        let ly = screen_y - self.origin_y;
        if lx < 0 || ly < 0 || lx >= self.width || ly >= self.height {
            return None;
        }
        self.rgb.get((ly * self.width + lx) as usize).copied()
    }
}

/// Captures a screen rectangle via `BitBlt(SRCCOPY | CAPTUREBLT)` into a top-down 32-bit BGRA
/// DIB section so `WS_EX_LAYERED` / DirectComposition popups are included in the readback.
fn capture_screen_rgb(rect: RECT) -> Result<ScreenCapture, String> {
    let width = rect.right - rect.left;
    let height = rect.bottom - rect.top;
    if width <= 0 || height <= 0 {
        return Err(format!("invalid capture rect {}x{}", width, height));
    }
    unsafe {
        let screen_dc = GetDC(std::ptr::null_mut());
        if screen_dc.is_null() {
            return Err("GetDC(NULL) returned null".into());
        }
        let mem_dc = CreateCompatibleDC(screen_dc);
        if mem_dc.is_null() {
            ReleaseDC(std::ptr::null_mut(), screen_dc);
            return Err("CreateCompatibleDC failed".into());
        }
        let mut bmi: BITMAPINFO = std::mem::zeroed();
        bmi.bmiHeader = BITMAPINFOHEADER {
            biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: width,
            biHeight: -height, // top-down DIB
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB,
            ..std::mem::zeroed()
        };
        let mut bits: *mut core::ffi::c_void = std::ptr::null_mut();
        let bmp = CreateDIBSection(mem_dc, &bmi, DIB_RGB_COLORS, &mut bits, std::ptr::null_mut(), 0);
        if bmp.is_null() || bits.is_null() {
            DeleteDC(mem_dc);
            ReleaseDC(std::ptr::null_mut(), screen_dc);
            return Err("CreateDIBSection failed".into());
        }
        let old = SelectObject(mem_dc, bmp);
        let blt_ok = BitBlt(mem_dc, 0, 0, width, height, screen_dc, rect.left, rect.top, SRCCOPY | CAPTUREBLT);
        let count = (width as usize) * (height as usize);
        let mut rgb = Vec::with_capacity(count);
        if blt_ok != 0 {
            let slice = std::slice::from_raw_parts(bits.cast::<u8>(), count * 4);
            for px_bgra in slice.as_chunks::<4>().0 {
                rgb.push([px_bgra[2], px_bgra[1], px_bgra[0]]);
            }
        }
        SelectObject(mem_dc, old);
        DeleteObject(bmp);
        DeleteDC(mem_dc);
        ReleaseDC(std::ptr::null_mut(), screen_dc);
        if blt_ok == 0 {
            return Err("BitBlt(SRCCOPY | CAPTUREBLT) failed".into());
        }
        Ok(ScreenCapture { origin_x: rect.left, origin_y: rect.top, width, height, rgb })
    }
}

fn is_elite_orange(rgb: [u8; 3]) -> bool {
    // Target: #ff7100 = (255, 113, 0), allowing small DWM/compositor rounding.
    rgb[0] >= 245 && (105..=121).contains(&rgb[1]) && rgb[2] <= 12
}

fn max_channel_diff(a: [u8; 3], b: [u8; 3]) -> u8 {
    a[0].abs_diff(b[0]).max(a[1].abs_diff(b[1])).max(a[2].abs_diff(b[2]))
}

fn measure_tnum(window: &Window) -> (f32, f32, f32, f32) {
    let make_font = |tnum: u32| Font {
        family: SharedString::from(SAIRA_FAMILY),
        features: FontFeatures(Arc::new(vec![("tnum".to_string(), tnum)])),
        fallbacks: None,
        weight: FontWeight::NORMAL,
        style: gpui::FontStyle::Normal,
    };
    let measure = |text: &'static str, tnum: u32| -> f32 {
        let run = TextRun {
            len: text.len(),
            font: make_font(tnum),
            color: rgba(0xffff_ffff).into(),
            background_color: None,
            underline: None,
            strikethrough: None,
        };
        let line = window.text_system().layout_line(text, px(16.0), &[run], None);
        line.width / px(1.0)
    };
    (measure("11111", 1), measure("88888", 1), measure("11111", 0), measure("88888", 0))
}

fn popup_window_options(x: f32, y: f32, w: f32, h: f32) -> WindowOptions {
    WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(Bounds { origin: point(px(x), px(y)), size: size(px(w), px(h)) })),
        titlebar: None,
        focus: false,
        show: true,
        kind: WindowKind::PopUp,
        is_movable: false,
        is_resizable: false,
        is_minimizable: false,
        window_background: WindowBackgroundAppearance::Transparent,
        ..WindowOptions::default()
    }
}

// ---- Entrypoint dispatch ----

pub(crate) fn run(mode: Mode) -> Result<(), String> {
    init_logger();
    match mode {
        Mode::Demo { persistent } => run_demo(persistent),
        Mode::Ci { mockgame } => run_ci(&mockgame),
        Mode::WorkerAbortCheck => run_worker_abort_check(),
        Mode::WorkerGpuiChecks { mock_hwnd, mock_log, click_x, click_y } => {
            run_worker_gpui_checks(mock_hwnd, &mock_log, click_x, click_y)
        }
    }
}

// ---- Mode 1: Interactive FreeSync / VRR check for Sumeet ----

fn run_demo(start_persistent: bool) -> Result<(), String> {
    println!("astromech GPUI 0.3 FreeSync/VRR probe");
    println!("  Right-click the orange tray icon to trigger/toggle the corner callout or Quit.");
    println!("  Start Elite Dangerous in Borderless mode and watch FreeSync/Hz + frame-time graphs.");

    let show_now = MenuItem::with_id("show_now", "Show corner popup (6 s)", true, None);
    let toggle_persist = MenuItem::with_id("toggle_persist", "Toggle persistent popup (VRR check)", true, None);
    let quit_item = MenuItem::with_id("quit", "Quit probe", true, None);
    let menu = Menu::new();
    let _ = menu.append(&show_now);
    let _ = menu.append(&toggle_persist);
    let _ = menu.append(&quit_item);

    let persistent = Arc::new(AtomicBool::new(start_persistent));
    let show_requested = Arc::new(AtomicBool::new(true));
    let quit_requested = Arc::new(AtomicBool::new(false));

    let persistent_ev = persistent.clone();
    let show_ev = show_requested.clone();
    let quit_ev = quit_requested.clone();
    MenuEvent::set_event_handler(Some(Arc::new(move |event: MenuEvent| match event.id.0.as_str() {
        "show_now" => show_ev.store(true, Ordering::SeqCst),
        "toggle_persist" => {
            let next = !persistent_ev.load(Ordering::SeqCst);
            persistent_ev.store(next, Ordering::SeqCst);
            println!("persistent popup: {next}");
        }
        "quit" => quit_ev.store(true, Ordering::SeqCst),
        _ => {}
    })));

    let tray_holder: Rc<RefCell<Option<TrayIcon>>> = Rc::new(RefCell::new(None));

    gpui_platform::application().with_quit_mode(QuitMode::Explicit).run(move |cx: &mut App| {
        if let Err(err) = load_saira_fonts(cx) {
            eprintln!("font load error: {err}");
        }
        match build_orange_tray_icon(menu) {
            Ok(tray) => *tray_holder.borrow_mut() = Some(tray),
            Err(err) => eprintln!("tray icon error: {err}"),
        }
        let (gpu, fl) = logged_gpu_info();
        let mem = sample_memory();
        println!(
            "GPUI initialized: gpu={gpu:?} feature_level={fl:?} idle_pws={:?} MB ws={:.2} MB",
            mem.private_working_set_mb, mem.working_set_mb
        );

        let tray_for_drop = tray_holder.clone();
        cx.spawn(async move |cx| {
            let mut active: Option<WindowHandle<CalloutCardView>> = None;
            let mut opened_at: Option<Instant> = None;
            let mut last_cycle = Instant::now();
            let mut stop_num: usize = 3;

            loop {
                cx.background_executor().timer(Duration::from_millis(100)).await;
                if quit_requested.load(Ordering::SeqCst) {
                    if let Some(win) = active.take() {
                        let _ = win.update(cx, |_, window, _| window.remove_window());
                    }
                    let _ = tray_for_drop.borrow_mut().take();
                    cx.update(|cx| cx.quit());
                    break;
                }

                let is_persistent = persistent.load(Ordering::SeqCst);
                let should_open = show_requested.swap(false, Ordering::SeqCst)
                    || (is_persistent && active.is_none())
                    || (!is_persistent && active.is_none() && last_cycle.elapsed() >= Duration::from_secs(9));

                if should_open && active.is_none() {
                    let (work, scale) = primary_work_area_and_scale();
                    let w = 340.0_f32;
                    let h = 104.0_f32;
                    let (x, y) = crate::top_right_logical_origin(
                        work.left,
                        work.top,
                        work.right,
                        work.bottom,
                        scale,
                        w,
                        h,
                        24.0,
                    );
                    let stop_line = format!("ROUTE · STOP {stop_num} OF 12 · 4 JUMPS LEFT");
                    stop_num = if stop_num >= 12 { 1 } else { stop_num + 1 };
                    let opts = popup_window_options(x, y, w, h);
                    match cx
                        .open_window(opts, move |window, cx| {
                            if let Ok(hwnd) = hwnd_from_window(window) {
                                let _ = make_click_through_popup(hwnd);
                            }
                            cx.new(|_| CalloutCardView {
                                stop_line,
                                next_system: "COL 285 SECTOR YF-M C8-8".to_string(),
                                detail_line: "KGBFOAM · 42.18 ly".to_string(),
                                note_line: "Copied to clipboard".to_string(),
                                clicks: Arc::new(AtomicUsize::new(0)),
                            })
                        })
                        .await
                    {
                        Ok(handle) => {
                            active = Some(handle);
                            opened_at = Some(Instant::now());
                            let m = sample_memory();
                            println!(
                                "popup opened: pws={:?} MB ws={:.2} MB",
                                m.private_working_set_mb, m.working_set_mb
                            );
                        }
                        Err(err) => eprintln!("open_window error: {err:#}"),
                    }
                }

                if !is_persistent {
                    if let (Some(win), Some(t)) = (active.as_ref(), opened_at) {
                        if t.elapsed() >= Duration::from_secs(6) {
                            let _ = win.update(cx, |_, window, _| window.remove_window());
                            active = None;
                            opened_at = None;
                            last_cycle = Instant::now();
                            cx.background_executor().timer(Duration::from_millis(200)).await;
                            let m = sample_memory();
                            println!(
                                "popup closed: pws={:?} MB ws={:.2} MB",
                                m.private_working_set_mb, m.working_set_mb
                            );
                        }
                    }
                }
            }
        })
        .detach();
    });

    Ok(())
}

// ---- Mode 2: Automated Windows CI orchestrator (GPU-free parent process) ----

struct ChildGuard(Child);
impl Drop for ChildGuard {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn wait_for_log_contains(path: &Path, needle: &str, timeout: Duration) -> bool {
    let end = Instant::now() + timeout;
    while Instant::now() < end {
        if let Ok(text) = std::fs::read_to_string(path) {
            if text.contains(needle) {
                return true;
            }
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    false
}

fn find_mockgame_hwnd(timeout: Duration) -> Option<HWND> {
    let title = wide("Elite - Dangerous (CLIENT)");
    let end = Instant::now() + timeout;
    while Instant::now() < end {
        let hwnd = unsafe { FindWindowW(std::ptr::null(), title.as_ptr()) };
        if !hwnd.is_null() {
            return Some(hwnd);
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    None
}

fn run_ci(mockgame: &Path) -> Result<(), String> {
    let self_exe = std::env::current_exe().map_err(|e| format!("current_exe: {e}"))?;
    let temp_dir = std::env::temp_dir().join(format!("astromech-gpui-probe-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&temp_dir);
    std::fs::create_dir_all(&temp_dir).map_err(|e| format!("create temp dir: {e}"))?;
    let keys_log = temp_dir.join("keys.log");

    // 1. Launch mockgame.exe and bring it to foreground at a predictable screen rect.
    let child = Command::new(mockgame)
        .args([temp_dir.to_string_lossy().as_ref(), "26", "0", "4", "10", "90"])
        .stdout(Stdio::null())
        .stderr(Stdio::inherit())
        .spawn()
        .map_err(|e| format!("spawning mockgame {}: {e}", mockgame.display()))?;
    let _mock_guard = ChildGuard(child);

    if !wait_for_log_contains(&keys_log, "ready", Duration::from_secs(10)) {
        return Err("mockgame did not log ready within 10 s".into());
    }
    let mock_hwnd = find_mockgame_hwnd(Duration::from_secs(10)).ok_or("could not find mockgame HWND")?;

    // Position mockgame at (80, 80, 640x420) so our 340x110 popup sits comfortably inside its client rect.
    let (click_x, click_y) = unsafe {
        SetWindowPos(mock_hwnd, std::ptr::null_mut(), 80, 80, 640, 420, 0);
        SetForegroundWindow(mock_hwnd);
        std::thread::sleep(Duration::from_millis(150));
        let mut client: RECT = std::mem::zeroed();
        GetClientRect(mock_hwnd, &mut client);
        let mut tl = POINT { x: client.left, y: client.top };
        let mut br = POINT { x: client.right, y: client.bottom };
        ClientToScreen(mock_hwnd, &mut tl);
        ClientToScreen(mock_hwnd, &mut br);
        ((tl.x + br.x) / 2, (tl.y + br.y) / 2)
    };
    println!("mockgame ready: hwnd={:?} click_target=({click_x}, {click_y})", mock_hwnd);

    // 2. Device-loss containment proof: GPU-free parent holds Raw Input while GPUI child aborts.
    let parent_sub = source::subscribe();
    if !parent_sub.status.starts_with("Raw Input: ok") {
        return Err(format!("parent Raw Input failed to start: {}", parent_sub.status));
    }

    let abort_status = Command::new(&self_exe)
        .arg("--worker-abort-check")
        .status()
        .map_err(|e| format!("spawn --worker-abort-check: {e}"))?;
    let containment_child_aborted_cleanly = !abort_status.success();
    let containment_child_exit_code = abort_status.code();
    println!(
        "containment check: child exited success={} code={:?}",
        abort_status.success(),
        containment_child_exit_code
    );

    // Ensure mockgame stays focused and parent Raw Input still receives VK_F24 after child abort.
    unsafe {
        SetForegroundWindow(mock_hwnd);
    }
    std::thread::sleep(Duration::from_millis(100));
    drain_raw_input(&parent_sub.rx);
    press_f24()?;
    let containment_parent_raw_input_survived = saw_f24(&parent_sub.rx, Duration::from_secs(2));
    drop(parent_sub);

    // 3. Run the clean GPUI worker for WARP, Saira + tnum, tray-icon, memory, Raw Input, focus & click-through.
    let output = Command::new(&self_exe)
        .args([
            "--worker-gpui-checks",
            "--mock-hwnd",
            &(mock_hwnd as isize).to_string(),
            "--mock-log",
            keys_log.to_string_lossy().as_ref(),
            "--click-x",
            &click_x.to_string(),
            "--click-y",
            &click_y.to_string(),
        ])
        .output()
        .map_err(|e| format!("spawn --worker-gpui-checks: {e}"))?;

    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    if !stderr.trim().is_empty() {
        eprintln!("--- worker stderr ---\n{stderr}");
    }
    if !output.status.success() {
        return Err(format!("--worker-gpui-checks exited with {:?}\nstdout:\n{stdout}", output.status.code()));
    }

    let json_line = stdout
        .lines()
        .find_map(|line| line.strip_prefix(REPORT_PREFIX))
        .ok_or_else(|| format!("missing {REPORT_PREFIX} line in worker stdout:\n{stdout}"))?;
    let gpui: WorkerGpuiReport =
        serde_json::from_str(json_line).map_err(|e| format!("parsing worker report JSON: {e}"))?;

    let full = FullCiReport {
        containment_child_aborted_cleanly,
        containment_child_exit_code,
        containment_parent_raw_input_survived,
        gpui,
    };

    println!("{}", serde_json::to_string_pretty(&full).unwrap());

    // Enforce every assertion strictly.
    let mut failures = Vec::new();
    if !full.containment_child_aborted_cleanly {
        failures.push("containment child did not abort as expected");
    }
    if !full.containment_parent_raw_input_survived {
        failures.push("parent Raw Input failed after GPUI child aborted");
    }
    let g = &full.gpui;
    if !g.tray_icon_created {
        failures.push("tray-icon failed to initialize alongside GPUI");
    }
    if !g.quit_mode_explicit_survived_close {
        failures.push("QuitMode::Explicit did not stay alive after closing popup");
    }
    if !g.saira_loaded {
        failures.push("Saira Semi Condensed font was not registered in DirectWrite");
    }
    if !g.saira_resolved_distinct_from_fallback {
        failures.push("Saira Semi Condensed fell back to .SystemUIFont instead of resolving bundled TTF");
    }
    if !g.saira_weights_distinct {
        failures.push("Saira Semi Condensed Regular/Medium/SemiBold did not resolve to distinct FontIds");
    }
    if !g.tnum_equal_width {
        failures.push("OpenType tnum did not produce equal digit widths for 11111 vs 88888");
    }
    if (g.prop_88888_px - g.prop_11111_px).abs() < 5.0 {
        failures.push("proportional Saira digits (tnum=0) did not differ from tabular (possible fallback font)");
    }
    if !g.popup_visible {
        failures.push("GPUI WindowKind::PopUp was not visible");
    }
    if !g.popup_has_layered_transparent {
        failures.push("GPUI popup missing WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_NOACTIVATE");
    }
    if !g.popup_covers_click_point {
        failures.push("GPUI popup screen rect did not cover the click target point");
    }
    if !g.screen_capture_ok {
        failures.push("BitBlt screen capture failed on Windows CI");
    }
    if !g.accent_bar_is_orange {
        failures.push("screen pixel readback did not find Orange #ff7100 2px accent bar inside click-through popup");
    }
    if !g.card_body_differs_from_mock_bg {
        failures.push("screen pixel readback showed card body identical to mockgame background (popup did not paint)");
    }
    if !g.foreground_before_open_is_mock {
        failures.push("mockgame was not foreground before popup open");
    }
    if !g.foreground_after_open_is_mock {
        failures.push("opening GPUI popup stole foreground focus from mockgame");
    }
    if !g.foreground_after_click_is_mock {
        failures.push("clicking over GPUI popup stole foreground focus from mockgame");
    }
    if !g.window_from_point_is_mock {
        failures.push("WindowFromPoint at popup coordinates did not pass through to mockgame");
    }
    if !g.mockgame_received_click {
        failures.push("synthetic mouse click at popup coordinates did not land in mockgame");
    }
    if g.gpui_popup_click_count != 0 {
        failures.push("GPUI popup intercepted mouse click instead of passing it through");
    }
    if !g.raw_input_delivered_with_gpui {
        failures.push("astromech-input Raw Input did not deliver VK_F24 alongside GPUI");
    }

    let _ = std::fs::remove_dir_all(&temp_dir);

    if failures.is_empty() {
        println!("ALL GPUI 0.3 WINDOWS PROBE CHECKS PASSED");
        Ok(())
    } else {
        Err(format!("probe assertions failed:\n  - {}", failures.join("\n  - ")))
    }
}

// ---- Mode 3: Containment child worker (initializes GPUI on WARP, opens popup, then aborts) ----

fn run_worker_abort_check() -> Result<(), String> {
    gpui_platform::application().with_quit_mode(QuitMode::Explicit).run(|cx: &mut App| {
        cx.spawn(async move |cx| {
            let opts = popup_window_options(100.0, 100.0, 240.0, 80.0);
            let _win = cx
                .open_window(opts, |_, cx| {
                    cx.new(|_| CalloutCardView {
                        stop_line: "CONTAINMENT CHECK".to_string(),
                        next_system: "SIMULATED DEVICE LOSS".to_string(),
                        detail_line: "Helper process abort".to_string(),
                        note_line: "Core stays alive".to_string(),
                        clicks: Arc::new(AtomicUsize::new(0)),
                    })
                })
                .await;
            cx.background_executor().timer(Duration::from_millis(150)).await;
            // Mirrors `gpui_platform_windows` `events.rs:1358` panicking inside `WndProc`
            // (extern "system" FFI abort) when `recover_renderer` fails after D3D11 device loss.
            std::process::abort();
        })
        .detach();
    });
    Ok(())
}

// ---- Mode 4: Full GPUI WARP / tray / Saira / memory / Raw Input / focus & click-through worker ----

fn run_worker_gpui_checks(mock_hwnd_raw: isize, mock_log: &Path, click_x: i32, click_y: i32) -> Result<(), String> {
    let mem_before_gpui = sample_memory();

    // Start Raw Input BEFORE GPUI initializes (the exact order tao broke).
    let raw_sub = source::subscribe();
    let raw_input_status = raw_sub.status.clone();

    let mock_hwnd = mock_hwnd_raw as HWND;
    let mock_log = mock_log.to_path_buf();
    let report_slot: Arc<Mutex<Option<WorkerGpuiReport>>> = Arc::new(Mutex::new(None));
    let report_out = report_slot.clone();
    let err_slot: Arc<Mutex<Option<String>>> = Arc::new(Mutex::new(None));
    let err_out = err_slot.clone();
    let tray_slot: Rc<RefCell<Option<TrayIcon>>> = Rc::new(RefCell::new(None));

    // Start in Headless windowing mode first so we prove non-panicking `request_windowing` GPU
    // attach/detach and measure both headless and GPU-attached idle working sets.
    gpui_platform::application().with_quit_mode(QuitMode::Explicit).with_windowing(WindowingRequest::Headless).run(
        move |cx: &mut App| {
            let font_res = load_saira_fonts(cx);
            let add_fonts_error = font_res.as_ref().err().cloned();
            let all_names = cx.text_system().all_font_names();
            let saira_matching_names: Vec<String> =
                all_names.iter().filter(|n| n.to_ascii_lowercase().contains("saira")).cloned().collect();
            let saira_loaded = font_res.is_ok() && all_names.iter().any(|n| n == SAIRA_FAMILY);

            let menu = Menu::new();
            let _ = menu.append(&MenuItem::new("Probe running", false, None));
            let tray_icon_created = match build_orange_tray_icon(menu) {
                Ok(t) => {
                    *tray_slot.borrow_mut() = Some(t);
                    true
                }
                Err(err) => {
                    eprintln!("tray icon error: {err}");
                    false
                }
            };

            let mem_idle_headless = sample_memory();
            let tray_drop = tray_slot.clone();

            cx.spawn(async move |cx| {
                let outcome: Result<WorkerGpuiReport, String> = async {
                    // Attach D3D11 + WARP via non-panicking Result API.
                    cx.update(|cx| cx.request_windowing(WindowingRequest::Windowed(GraphicalEnvironment::detect())))
                        .await
                        .map_err(|e| format!("request_windowing(Windowed) failed: {e:#}"))?;

                    cx.background_executor().timer(Duration::from_millis(200)).await;
                    let mem_idle_gpu_attached = sample_memory();
                    let (gpu_adapter, d3d_feature_level) = logged_gpu_info();

                    // Re-confirm mockgame is foreground before opening the GPUI popup.
                    unsafe {
                        SetForegroundWindow(mock_hwnd);
                    }
                    cx.background_executor().timer(Duration::from_millis(100)).await;
                    let foreground_before_open_is_mock = unsafe { GetForegroundWindow() == mock_hwnd };

                    // Open transparent WindowKind::PopUp directly over (click_x, click_y).
                    let clicks = Arc::new(AtomicUsize::new(0));
                    let popup_hwnd_cell = Arc::new(Mutex::new(0isize));
                    let ex_after_cell = Arc::new(Mutex::new(0isize));
                    let tnum_cell = Arc::new(Mutex::new((0.0f32, 0.0f32, 0.0f32, 0.0f32)));
                    let font_check_cell = Arc::new(Mutex::new((false, false)));

                    let clicks_view = clicks.clone();
                    let hwnd_cap = popup_hwnd_cell.clone();
                    let ex_cap = ex_after_cell.clone();
                    let tnum_cap = tnum_cell.clone();
                    let font_cap = font_check_cell.clone();

                    let popup_w = 340.0_f32;
                    let popup_h = 110.0_f32;
                    let mock_scale = monitor_scale_for_hwnd(mock_hwnd);
                    let (popup_x, popup_y) =
                        crate::centered_logical_origin(click_x, click_y, mock_scale, popup_w, popup_h);
                    let opts = popup_window_options(popup_x, popup_y, popup_w, popup_h);

                    let handle = cx
                        .open_window(opts, move |window, cx| {
                            if let Ok(hwnd) = hwnd_from_window(window) {
                                *hwnd_cap.lock().unwrap() = hwnd as isize;
                                let (_before, after) = make_click_through_popup(hwnd);
                                *ex_cap.lock().unwrap() = after;
                            }
                            *tnum_cap.lock().unwrap() = measure_tnum(window);
                            let ts = window.text_system();
                            let sys_id = ts.resolve_font(&gpui::font(".SystemUIFont"));
                            let reg_id = ts.resolve_font(&gpui::font(SAIRA_FAMILY));
                            let mut med_font = gpui::font(SAIRA_FAMILY);
                            med_font.weight = FontWeight::MEDIUM;
                            let med_id = ts.resolve_font(&med_font);
                            let mut sb_font = gpui::font(SAIRA_FAMILY);
                            sb_font.weight = FontWeight::SEMIBOLD;
                            let sb_id = ts.resolve_font(&sb_font);
                            *font_cap.lock().unwrap() = (reg_id != sys_id, reg_id != med_id && med_id != sb_id);
                            cx.new(|_| CalloutCardView {
                                stop_line: "ROUTE · STOP 3 OF 12 · 4 JUMPS LEFT".to_string(),
                                next_system: "COL 285 SECTOR YF-M C8-8".to_string(),
                                detail_line: "KGBFOAM · 42.18 ly".to_string(),
                                note_line: "Copied to clipboard".to_string(),
                                clicks: clicks_view,
                            })
                        })
                        .await
                        .map_err(|e| format!("open_window failed: {e:#}"))?;

                    // Allow WARP D3D11 + DirectComposition to paint at least one full frame.
                    cx.background_executor().timer(Duration::from_millis(300)).await;
                    let mem_popup_open = sample_memory();

                    let popup_hwnd = *popup_hwnd_cell.lock().unwrap() as HWND;
                    let ex_after = *ex_after_cell.lock().unwrap();
                    let (tnum_11111_px, tnum_88888_px, prop_11111_px, prop_88888_px) = *tnum_cell.lock().unwrap();
                    let (saira_resolved_distinct_from_fallback, saira_weights_distinct) =
                        *font_check_cell.lock().unwrap();
                    let tnum_equal_width = tnum_11111_px > 0.0 && (tnum_11111_px - tnum_88888_px).abs() < 0.05;

                    let popup_visible = !popup_hwnd.is_null() && unsafe { IsWindowVisible(popup_hwnd) != 0 };
                    let popup_has_noredirectionbitmap = (ex_after & WS_EX_NOREDIRECTIONBITMAP as isize) != 0;
                    let req_mask = (WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_NOACTIVATE) as isize;
                    let popup_has_layered_transparent = (ex_after & req_mask) == req_mask;

                    let mut popup_rect: RECT = unsafe { std::mem::zeroed() };
                    let popup_covers_click_point = !popup_hwnd.is_null()
                        && unsafe { GetWindowRect(popup_hwnd, &mut popup_rect) != 0 }
                        && click_x >= popup_rect.left
                        && click_x < popup_rect.right
                        && click_y >= popup_rect.top
                        && click_y < popup_rect.bottom;

                    // GPUI paints into the popup's client rect (GetWindowRect includes any invisible
                    // DWM border offset on Windows), so convert GetClientRect(popup_hwnd) to screen
                    // coordinates to sample the exact 1 px Seam border, 2 px Orange #ff7100 accent
                    // bar, and Void card body pixels.
                    let popup_client_screen = unsafe {
                        let mut cr: RECT = std::mem::zeroed();
                        GetClientRect(popup_hwnd, &mut cr);
                        let mut tl = POINT { x: cr.left, y: cr.top };
                        let mut br = POINT { x: cr.right, y: cr.bottom };
                        ClientToScreen(popup_hwnd, &mut tl);
                        ClientToScreen(popup_hwnd, &mut br);
                        RECT { left: tl.x, top: tl.y, right: br.x, bottom: br.y }
                    };

                    // Capture composited desktop pixels over mockgame's client area (which
                    // encloses popup_client_screen) to prove the click-through popup actually paints:
                    //   - mock_bg_rgb: mockgame client pixel outside popup_rect
                    //   - accent_bar_scan_rgb: x = popup_client_screen.left .. +8 at mid-height (2px #ff7100 bar)
                    //   - card_body_rgb: solid Void region inside the card away from text
                    let mock_client_screen = unsafe {
                        let mut cr: RECT = std::mem::zeroed();
                        GetClientRect(mock_hwnd, &mut cr);
                        let mut tl = POINT { x: cr.left, y: cr.top };
                        let mut br = POINT { x: cr.right, y: cr.bottom };
                        ClientToScreen(mock_hwnd, &mut tl);
                        ClientToScreen(mock_hwnd, &mut br);
                        RECT { left: tl.x, top: tl.y, right: br.x, bottom: br.y }
                    };
                    let mut screen_capture_ok = false;
                    let mut mock_bg_rgb = None;
                    let mut accent_bar_scan_rgb = Vec::new();
                    let mut accent_bar_is_orange = false;
                    let mut card_body_rgb = None;
                    let mut card_body_differs_from_mock_bg = false;
                    if let Ok(cap) = capture_screen_rgb(mock_client_screen) {
                        screen_capture_ok = true;
                        mock_bg_rgb = cap.pixel(mock_client_screen.left + 12, mock_client_screen.top + 12);
                        let mid_y = (popup_client_screen.top + popup_client_screen.bottom) / 2;
                        for dx in 0..8 {
                            if let Some(px_rgb) = cap.pixel(popup_client_screen.left + dx, mid_y) {
                                accent_bar_scan_rgb.push(px_rgb);
                            }
                        }
                        accent_bar_is_orange =
                            accent_bar_scan_rgb.windows(2).any(|w| is_elite_orange(w[0]) && is_elite_orange(w[1]));
                        card_body_rgb = cap.pixel(popup_client_screen.right - 20, popup_client_screen.bottom - 10);
                        if let (Some(bg), Some(body)) = (mock_bg_rgb, card_body_rgb) {
                            card_body_differs_from_mock_bg = max_channel_diff(bg, body) >= 15;
                        }
                    }

                    let foreground_after_open_is_mock = unsafe { GetForegroundWindow() == mock_hwnd };
                    let hit_hwnd = unsafe { WindowFromPoint(POINT { x: click_x, y: click_y }) };
                    let window_from_point_is_mock = hit_hwnd == mock_hwnd;

                    // Send a synthetic mouse click at (click_x, click_y) directly over the popup
                    // and assert it lands in mockgame.exe (not GPUI).
                    let before_clicks = std::fs::read_to_string(&mock_log)
                        .unwrap_or_default()
                        .lines()
                        .filter(|l| l.starts_with("click button=left"))
                        .count();
                    send_left_click_at(click_x, click_y)?;

                    let mut mockgame_received_click = false;
                    let click_deadline = Instant::now() + Duration::from_secs(2);
                    while Instant::now() < click_deadline {
                        cx.background_executor().timer(Duration::from_millis(50)).await;
                        let count = std::fs::read_to_string(&mock_log)
                            .unwrap_or_default()
                            .lines()
                            .filter(|l| l.starts_with("click button=left"))
                            .count();
                        if count > before_clicks {
                            mockgame_received_click = true;
                            break;
                        }
                    }

                    let foreground_after_click_is_mock = unsafe { GetForegroundWindow() == mock_hwnd };
                    let gpui_popup_click_count = clicks.load(Ordering::SeqCst);

                    // Raw Input coexistence while GPUI + popup are active and mockgame has focus.
                    drain_raw_input(&raw_sub.rx);
                    press_f24()?;
                    let raw_input_delivered_with_gpui = saw_f24(&raw_sub.rx, Duration::from_secs(2));

                    // Close popup and verify QuitMode::Explicit keeps the app running.
                    handle
                        .update(cx, |_, window, _| window.remove_window())
                        .map_err(|e| format!("remove_window failed: {e:#}"))?;
                    cx.background_executor().timer(Duration::from_millis(250)).await;
                    let quit_mode_explicit_survived_close = cx.update(|cx| cx.windows().is_empty());
                    let mem_post_close_gpu_attached = sample_memory();

                    // Detach GPU (Headless) and measure post-close detached memory.
                    cx.update(|cx| cx.request_windowing(WindowingRequest::Headless))
                        .await
                        .map_err(|e| format!("request_windowing(Headless) failed: {e:#}"))?;
                    cx.background_executor().timer(Duration::from_millis(250)).await;
                    let mem_post_close_gpu_detached = sample_memory();

                    Ok(WorkerGpuiReport {
                        gpu_adapter,
                        d3d_feature_level,
                        tray_icon_created,
                        quit_mode_explicit_survived_close,
                        add_fonts_error,
                        saira_matching_names,
                        saira_loaded,
                        saira_resolved_distinct_from_fallback,
                        saira_weights_distinct,
                        tnum_11111_px,
                        tnum_88888_px,
                        prop_11111_px,
                        prop_88888_px,
                        tnum_equal_width,
                        popup_visible,
                        popup_has_noredirectionbitmap,
                        popup_has_layered_transparent,
                        used_set_layered_window_attributes: false,
                        popup_covers_click_point,
                        screen_capture_ok,
                        mock_bg_rgb,
                        accent_bar_scan_rgb,
                        accent_bar_is_orange,
                        card_body_rgb,
                        card_body_differs_from_mock_bg,
                        foreground_before_open_is_mock,
                        foreground_after_open_is_mock,
                        foreground_after_click_is_mock,
                        window_from_point_is_mock,
                        mockgame_received_click,
                        gpui_popup_click_count,
                        raw_input_status,
                        raw_input_delivered_with_gpui,
                        mem_before_gpui,
                        mem_idle_headless,
                        mem_idle_gpu_attached,
                        mem_popup_open,
                        mem_post_close_gpu_attached,
                        mem_post_close_gpu_detached,
                    })
                }
                .await;

                match outcome {
                    Ok(report) => *report_out.lock().unwrap() = Some(report),
                    Err(err) => *err_out.lock().unwrap() = Some(err),
                }
                let _ = tray_drop.borrow_mut().take();
                cx.update(|cx| cx.quit());
            })
            .detach();
        },
    );

    if let Some(err) = err_slot.lock().unwrap().take() {
        return Err(err);
    }
    let report = report_slot.lock().unwrap().take().ok_or("GPUI worker exited before producing a report")?;
    println!("{REPORT_PREFIX}{}", serde_json::to_string(&report).unwrap());
    Ok(())
}
