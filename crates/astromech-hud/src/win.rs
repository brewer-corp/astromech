//! Windows GPUI 0.3 daemon: the tray popover (`astromech-swgv`) and the in-flight corner callout
//! card (`astromech-4kli`), with their Windows CI checks (`--ci-self-test`, and
//! `--ci-callout-test`, which shows the real card over `mockgame.exe`).

use crate::Mode;
use astromech_hud::protocol::{
    callout_height, callout_layout, callout_logical_origin, layout, popover_height, popover_logical_origin,
};
use astromech_hud::theme::{
    ALARM_RED, HULL, HULL_RAISED, LABEL_GREY, ON_ORANGE, OPTIONS_GREY, ORANGE, ORANGE_DIM, ORANGE_LIT, ORANGE_MID,
    PROSE_GREY, ROW_HOVER, SAIRA_FAMILY, SEAM, VOID, VOID_92, WHITE,
};
use astromech_hud::{
    CalloutCard, CalloutCategory, DismissReason, HudCmd, HudEvent, PopoverAnchor, PopoverState, RouteSummary,
    StatusIndicator, CALLOUT_INSET, CALLOUT_WIDTH, POPOVER_WIDTH,
};
use gpui::prelude::*;
use gpui::{
    div, point, px, rgba, size, App, Bounds, Context, DisplayId, FocusHandle, Focusable, FontFeatures, FontWeight,
    GraphicalEnvironment, KeyDownEvent, QuitMode, Subscription, Window, WindowBackgroundAppearance, WindowBounds,
    WindowHandle, WindowKind, WindowOptions, WindowingRequest,
};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use std::borrow::Cow;
use std::io::{BufRead, Write};
use std::path::Path;
use std::sync::atomic::{AtomicIsize, AtomicU32, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use windows_sys::Win32::Foundation::{FILETIME, HANDLE, HWND, LPARAM, POINT, RECT};
use windows_sys::Win32::Graphics::Gdi::{
    BitBlt, ClientToScreen, CreateCompatibleDC, CreateDIBSection, DeleteDC, DeleteObject, GetDC, GetMonitorInfoW,
    MonitorFromPoint, MonitorFromWindow, ReleaseDC, SelectObject, BITMAPINFO, BITMAPINFOHEADER, BI_RGB, CAPTUREBLT,
    DIB_RGB_COLORS, HMONITOR, MONITORINFO, MONITOR_DEFAULTTONEAREST, MONITOR_DEFAULTTOPRIMARY, SRCCOPY,
};
use windows_sys::Win32::System::Threading::GetProcessTimes;
use windows_sys::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    MapVirtualKeyW, SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, INPUT_MOUSE, KEYBDINPUT, KEYEVENTF_KEYUP,
    MAPVK_VK_TO_VSC, MOUSEEVENTF_ABSOLUTE, MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP, MOUSEEVENTF_MOVE,
    MOUSEEVENTF_VIRTUALDESK, MOUSEINPUT,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    AllowSetForegroundWindow, EnumWindows, FindWindowW, GetAncestor, GetClientRect, GetCursorPos, GetForegroundWindow,
    GetSystemMetrics, GetWindowLongPtrW, GetWindowRect, GetWindowThreadProcessId, IsWindowVisible, SetCursorPos,
    SetForegroundWindow, SetWindowLongPtrW, SetWindowPos, WindowFromPoint, GA_ROOT, GWL_EXSTYLE, HWND_TOPMOST,
    SM_CXVIRTUALSCREEN, SM_CYVIRTUALSCREEN, SM_XVIRTUALSCREEN, SM_YVIRTUALSCREEN, SWP_FRAMECHANGED, SWP_NOACTIVATE,
    SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER, WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_NOREDIRECTIONBITMAP, WS_EX_TOOLWINDOW,
    WS_EX_TOPMOST, WS_EX_TRANSPARENT,
};

const SAIRA_REGULAR: &[u8] = include_bytes!("../assets/fonts/SairaSemiCondensed-Regular.ttf");
const SAIRA_MEDIUM: &[u8] = include_bytes!("../assets/fonts/SairaSemiCondensed-Medium.ttf");
const SAIRA_SEMIBOLD: &[u8] = include_bytes!("../assets/fonts/SairaSemiCondensed-SemiBold.ttf");

/// Brief idle delay after the last window closes before detaching D3D11 back to `Headless`.
const GPU_DETACH_DELAY: Duration = Duration::from_millis(400);

fn emit(event: &HudEvent) {
    if let Ok(line) = serde_json::to_string(event) {
        let mut out = std::io::stdout().lock();
        let _ = writeln!(out, "{line}");
        let _ = out.flush();
    }
}

fn load_saira_fonts(cx: &App) -> Result<(), String> {
    cx.text_system()
        .add_fonts(vec![Cow::Borrowed(SAIRA_REGULAR), Cow::Borrowed(SAIRA_MEDIUM), Cow::Borrowed(SAIRA_SEMIBOLD)])
        .map_err(|e| format!("add_fonts failed: {e:#}"))
}

fn hwnd_from_window(window: &Window) -> Result<HWND, String> {
    let handle = HasWindowHandle::window_handle(window).map_err(|e| format!("HasWindowHandle failed: {e}"))?;
    match handle.as_raw() {
        RawWindowHandle::Win32(h) => Ok(h.hwnd.get() as HWND),
        other => Err(format!("unexpected raw window handle: {other:?}")),
    }
}

/// Keeps the tray popover above the taskbar and out of Alt+Tab / taskbar buttons, then
/// activates it (permitted because `astromech-core.exe` called `AllowSetForegroundWindow`).
fn prepare_popover_hwnd(hwnd: HWND) {
    unsafe {
        let ex = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
        let desired = ex | (WS_EX_TOPMOST | WS_EX_TOOLWINDOW) as isize;
        SetWindowLongPtrW(hwnd, GWL_EXSTYLE, desired);
        SetWindowPos(hwnd, HWND_TOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_FRAMECHANGED);
        SetForegroundWindow(hwnd);
    }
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

fn monitor_work_area_and_scale(anchor: PopoverAnchor) -> (Option<DisplayId>, RECT, f32) {
    monitor_place(unsafe { MonitorFromPoint(POINT { x: anchor.x, y: anchor.y }, MONITOR_DEFAULTTONEAREST) })
}

/// `monitor`'s GPUI display id, physical work area and DPI scale.
fn monitor_place(monitor: HMONITOR) -> (Option<DisplayId>, RECT, f32) {
    unsafe {
        // Matches `gpui_platform_windows::display::WindowsDisplay::display_id_for_monitor`:
        // `DisplayId::new(monitor.0 as u64)`. Passing this in `WindowOptions::display_id` ensures
        // GPUI validates and scales the bounds against that monitor rather than falling back to
        // a centred 1536x1095 window on the primary monitor.
        let display_id = (!monitor.is_null()).then(|| DisplayId::new(monitor as usize as u64));
        let scale = monitor_scale(monitor);
        let mut info: MONITORINFO = std::mem::zeroed();
        info.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
        if GetMonitorInfoW(monitor, &mut info) != 0 {
            return (display_id, info.rcWork, scale);
        }
        (display_id, RECT { left: 0, top: 0, right: 1280, bottom: 720 }, scale)
    }
}

fn popover_window_options(x: f32, y: f32, w: f32, h: f32, display_id: Option<DisplayId>) -> WindowOptions {
    WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(Bounds { origin: point(px(x), px(y)), size: size(px(w), px(h)) })),
        display_id,
        titlebar: None,
        focus: true,
        show: true,
        kind: WindowKind::PopUp,
        is_movable: false,
        is_resizable: false,
        is_minimizable: false,
        window_background: WindowBackgroundAppearance::Transparent,
        ..WindowOptions::default()
    }
}

// ---- In-flight corner callout card (`design.md §2`) ----

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

/// The monitor the corner card goes on: the one the game's window (titled `game_window`) is
/// on, or the primary monitor while no such window is open.
fn game_monitor(game_window: Option<&str>) -> HMONITOR {
    unsafe {
        let game = game_window.map_or(std::ptr::null_mut(), |t| FindWindowW(std::ptr::null(), wide(t).as_ptr()));
        if game.is_null() {
            MonitorFromPoint(POINT { x: 0, y: 0 }, MONITOR_DEFAULTTOPRIMARY)
        } else {
            MonitorFromWindow(game, MONITOR_DEFAULTTOPRIMARY)
        }
    }
}

/// Makes the card's window one the game never notices: it takes no activation
/// (`WS_EX_NOACTIVATE`), every click falls through to the window under it (`WS_EX_LAYERED |
/// WS_EX_TRANSPARENT`), and it stays above the game (`WS_EX_TOPMOST`). The styles GPUI set stay,
/// `WS_EX_NOREDIRECTIONBITMAP` among them, which DirectComposition's per-pixel alpha needs. No
/// `SetLayeredWindowAttributes`: that would make it a GDI layered window and DirectComposition
/// would stop presenting into it.
fn make_click_through(hwnd: HWND) {
    unsafe {
        let ex = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
        let wanted = ex | (WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_NOACTIVATE | WS_EX_TOPMOST) as isize;
        SetWindowLongPtrW(hwnd, GWL_EXSTYLE, wanted);
        SetWindowPos(hwnd, HWND_TOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_FRAMECHANGED);
    }
}

fn callout_window_options(x: f32, y: f32, h: f32, display_id: Option<DisplayId>) -> WindowOptions {
    WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(Bounds {
            origin: point(px(x), px(y)),
            size: size(px(CALLOUT_WIDTH), px(h)),
        })),
        display_id,
        titlebar: None,
        // Shown without activation, so the game keeps the foreground.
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

/// Where the open card is: a newer card for the same place replaces it in the same window.
#[derive(Clone, Copy, PartialEq)]
struct CalloutPlace {
    monitor: isize,
    x: f32,
    y: f32,
    scale: f32,
}

/// The corner callout popup while it is open.
struct CalloutWindow {
    handle: WindowHandle<CalloutView>,
    hwnd: isize,
    place: CalloutPlace,
}

/// Put the card's client area exactly at logical `(x, y)`, [`CALLOUT_WIDTH`] wide and `h` tall,
/// on a monitor at `scale`. GPUI alone gets this wrong: its popup keeps an unseen frame on the
/// left, right and bottom, and GPUI splits that frame's height evenly above and below the
/// bounds it was given, so the card lands half a frame (4 px at 100%) too high. So the frame is
/// measured here and the window set around the client area. Not `Window::resize` either, whose
/// `SetWindowPos` has no `SWP_NOACTIVATE` and would take the foreground from the game.
fn place_callout(hwnd: HWND, place: CalloutPlace, h: f32) {
    let px = |logical: f32| (logical * place.scale).round() as i32;
    let (x, y, w, h) = (px(place.x), px(place.y), px(CALLOUT_WIDTH), px(h));
    unsafe {
        let mut outer: RECT = std::mem::zeroed();
        if GetWindowRect(hwnd, &mut outer) == 0 {
            return;
        }
        let client = client_rect_on_screen(hwnd);
        let (left, top) = (client.left - outer.left, client.top - outer.top);
        let (right, bottom) = (outer.right - client.right, outer.bottom - client.bottom);
        SetWindowPos(
            hwnd,
            std::ptr::null_mut(),
            x - left,
            y - top,
            w + left + right,
            h + top + bottom,
            SWP_NOACTIVATE | SWP_NOZORDER,
        );
    }
}

/// `hwnd`'s client area in physical screen pixels.
fn client_rect_on_screen(hwnd: HWND) -> RECT {
    unsafe {
        let mut cr: RECT = std::mem::zeroed();
        GetClientRect(hwnd, &mut cr);
        let mut tl = POINT { x: cr.left, y: cr.top };
        let mut br = POINT { x: cr.right, y: cr.bottom };
        ClientToScreen(hwnd, &mut tl);
        ClientToScreen(hwnd, &mut br);
        RECT { left: tl.x, top: tl.y, right: br.x, bottom: br.y }
    }
}

struct CalloutView {
    card: CalloutCard,
}

/// A small caps label: the card's top line, and the marks beside the next stop.
fn caps(text: impl Into<gpui::SharedString>, colour: u32) -> gpui::Div {
    div()
        .flex_shrink_0()
        .text_size(px(11.0))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(rgba(colour))
        .child(text.into())
}

impl CalloutView {
    /// The card's lines, top to bottom.
    fn lines(&self) -> Vec<gpui::Div> {
        use callout_layout::{LINE_H, MAIN_H, NOTICE_LINES, TOP_H};
        let row = |h: f32| div().h(px(h)).w_full().flex().flex_row().items_center().gap(px(8.0));
        match &self.card {
            CalloutCard::RouteArrival {
                stop_index,
                total_stops,
                remaining_jumps,
                next_system,
                scoopable,
                neutron,
                refuel,
                off_route,
                copied,
                leg_ly,
            } => {
                let jumps =
                    remaining_jumps.map(|n| if n == 1 { "1 JUMP LEFT".into() } else { format!("{n} JUMPS LEFT") });
                let top = row(TOP_H)
                    .justify_between()
                    .child(caps(format!("ROUTE · STOP {stop_index} OF {total_stops}"), LABEL_GREY))
                    .children(jumps.map(|j| caps(j, LABEL_GREY)));
                // The last stop is the destination: the one name in Orange Lit.
                let name_colour = if stop_index >= total_stops { ORANGE_LIT } else { WHITE };
                let star = if *neutron {
                    Some(caps("NEUTRON", WHITE))
                } else {
                    (*scoopable == Some(true)).then(|| caps("SCOOPABLE", ORANGE_MID))
                };
                let tag =
                    if *off_route { Some(caps("OFF ROUTE", ORANGE)) } else { refuel.then(|| caps("REFUEL", ORANGE)) };
                let main = row(MAIN_H)
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .text_size(px(18.0))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgba(name_colour))
                            .truncate()
                            .child(next_system.clone()),
                    )
                    .children(star)
                    .children(tag);
                let mut lines = vec![top, main];
                if self.card.has_secondary_line() {
                    let note = |text: String| {
                        div().flex_shrink_0().text_size(px(12.0)).text_color(rgba(PROSE_GREY)).child(text)
                    };
                    lines.push(
                        row(LINE_H)
                            .justify_between()
                            .child(note(if *copied { "Copied to clipboard".into() } else { String::new() }))
                            .children(leg_ly.map(|ly| note(format!("{ly:.1} ly")))),
                    );
                }
                lines
            }
            CalloutCard::Notice { category, text } => {
                let category: CalloutCategory = *category;
                vec![
                    row(TOP_H).child(caps(category.label(), LABEL_GREY)),
                    // Room for two lines; one line sits in the middle of it.
                    row(NOTICE_LINES as f32 * LINE_H).child(
                        div()
                            .w_full()
                            .text_size(px(13.0))
                            .line_height(px(LINE_H))
                            .text_color(rgba(OPTIONS_GREY))
                            .line_clamp(NOTICE_LINES)
                            .child(text.clone()),
                    ),
                ]
            }
        }
    }
}

impl Render for CalloutView {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        use callout_layout::{ACCENT, GAP, PAD_X, PAD_Y};
        let tnum = FontFeatures(Arc::new(vec![("tnum".to_string(), 1)]));
        div()
            .size_full()
            .flex()
            .flex_row()
            .bg(rgba(VOID_92))
            .border_1()
            .border_color(rgba(SEAM))
            .font_family(SAIRA_FAMILY)
            .font_features(tnum)
            .child(div().w(px(ACCENT)).h_full().flex_shrink_0().bg(rgba(ORANGE)))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .flex()
                    .flex_col()
                    .gap(px(GAP))
                    .px(px(PAD_X))
                    .py(px(PAD_Y))
                    .children(self.lines()),
            )
    }
}

// ---- Branded GPUI Tray Popover View (`design.md §1` + `DESIGN.md`) ----

enum LoopMsg {
    Cmd(HudCmd),
    StdinClosed,
    PopoverClosed {
        generation: u64,
        reason: DismissReason,
    },
    /// Detach the GPU if no window was shown since `epoch` and none is open.
    DetachGpuIfIdle {
        epoch: u64,
    },
}

struct TrayPopoverView {
    state: PopoverState,
    focus_handle: FocusHandle,
    generation: u64,
    tx: Sender<LoopMsg>,
    action_sink: Arc<dyn Fn(&str) + Send + Sync>,
    was_active: bool,
    dismissed: bool,
    _activation_sub: Subscription,
}

impl TrayPopoverView {
    fn new(
        state: PopoverState,
        generation: u64,
        tx: Sender<LoopMsg>,
        action_sink: Arc<dyn Fn(&str) + Send + Sync>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let focus_handle = cx.focus_handle();
        let was_active = window.is_window_active();
        window.focus(&focus_handle, cx);

        let activation_sub = cx.observe_window_activation(window, |view, window, _cx| {
            if window.is_window_active() {
                view.was_active = true;
            } else if view.was_active {
                view.dismiss(DismissReason::Blur, window);
            }
        });

        Self {
            state,
            focus_handle,
            generation,
            tx,
            action_sink,
            was_active,
            dismissed: false,
            _activation_sub: activation_sub,
        }
    }

    fn update_state(&mut self, state: PopoverState, window: &mut Window, cx: &mut Context<Self>) {
        let old_h = popover_height(&self.state);
        let new_h = popover_height(&state);
        self.state = state;
        if (old_h - new_h).abs() > 0.5 {
            window.resize(size(px(POPOVER_WIDTH), px(new_h)));
        }
        cx.notify();
    }

    fn dismiss(&mut self, reason: DismissReason, window: &mut Window) {
        if self.dismissed {
            return;
        }
        self.dismissed = true;
        let _ = self.tx.send(LoopMsg::PopoverClosed { generation: self.generation, reason });
        window.remove_window();
    }

    fn trigger_action(&mut self, id: &'static str, window: &mut Window) {
        if self.dismissed {
            return;
        }
        (self.action_sink)(id);
        self.dismiss(DismissReason::Action, window);
    }

    fn render_status_badge(&self) -> impl IntoElement {
        match &self.state.status {
            StatusIndicator::Waiting => div()
                .text_size(px(12.0))
                .font_weight(FontWeight::NORMAL)
                .text_color(rgba(LABEL_GREY))
                .child("Waiting for Elite"),
            StatusIndicator::Starting => div()
                .text_size(px(12.0))
                .font_weight(FontWeight::NORMAL)
                .text_color(rgba(OPTIONS_GREY))
                .child("Starting voice…"),
            StatusIndicator::Active { detail } => {
                let label = match detail.as_deref() {
                    Some(d) if !d.is_empty() => format!("Active · {d}"),
                    _ => "Active · Voice ready".into(),
                };
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(6.0))
                    // Square 6x6 indicator dot (0 px corners per DESIGN.md)
                    .child(div().w(px(6.0)).h(px(6.0)).bg(rgba(ORANGE_LIT)).flex_shrink_0())
                    .child(
                        div()
                            .text_size(px(12.0))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(rgba(OPTIONS_GREY))
                            .truncate()
                            .child(label),
                    )
            }
            StatusIndicator::Paused => {
                div().text_size(px(12.0)).font_weight(FontWeight::MEDIUM).text_color(rgba(ORANGE_MID)).child("Paused")
            }
            StatusIndicator::Killed => div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(4.0))
                .text_size(px(12.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgba(ORANGE))
                .child("!")
                .child("Kill switch on"),
            StatusIndicator::Testing => div()
                .text_size(px(12.0))
                .font_weight(FontWeight::MEDIUM)
                .text_color(rgba(ORANGE_MID))
                .child("Voice tester"),
            StatusIndicator::Error { text } => div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(4.0))
                .text_size(px(12.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgba(ALARM_RED))
                .child("!")
                .child(text.clone()),
        }
    }

    fn render_context_strip(&self) -> Option<impl IntoElement> {
        if !self.state.has_context() {
            return None;
        }
        let mut col =
            div().w_full().bg(rgba(HULL)).px(px(12.0)).py(px(8.0)).flex().flex_col().gap(px(layout::CONTEXT_GAP));

        if self.state.has_ship_line() {
            let line = match (&self.state.system, &self.state.ship) {
                (Some(sys), Some(ship)) => format!("{sys} · {ship}"),
                (Some(sys), None) => sys.clone(),
                (None, Some(ship)) => ship.clone(),
                (None, None) => String::new(),
            };
            col = col.child(
                div()
                    .h(px(layout::CONTEXT_LINE_H))
                    .flex()
                    .items_center()
                    .text_size(px(13.0))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(rgba(OPTIONS_GREY))
                    .truncate()
                    .child(line),
            );
        }

        if let Some(RouteSummary { next_system, stop_number, total_stops }) = &self.state.route {
            col = col.child(
                div()
                    .h(px(layout::CONTEXT_LINE_H))
                    .w_full()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .gap(px(8.0))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .text_size(px(13.0))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(rgba(ORANGE_LIT))
                            .truncate()
                            .child(format!("Next: {next_system}")),
                    )
                    .child(
                        div()
                            .flex_shrink_0()
                            .text_size(px(12.0))
                            .font_weight(FontWeight::NORMAL)
                            .text_color(rgba(LABEL_GREY))
                            .child(format!("{stop_number} of {total_stops}")),
                    ),
            );
        }

        Some(div().w_full().flex().flex_col().child(col).child(div().w_full().h(px(layout::DIVIDER)).bg(rgba(SEAM))))
    }

    fn render_attention_block(&self, cx: &mut Context<Self>) -> Option<impl IntoElement> {
        if self.state.attention_count() == 0 {
            return None;
        }
        let mut block = div().w_full().py(px(4.0)).flex().flex_col();

        if self.state.crash {
            block = block.child(
                div()
                    .id("row-crash")
                    .w_full()
                    .h(px(layout::ROW_H))
                    .px(px(12.0))
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(8.0))
                    .cursor_pointer()
                    .hover(|s| s.bg(rgba(HULL_RAISED)))
                    .on_click(cx.listener(|view, _, window, _| view.trigger_action("crash", window)))
                    .child(
                        div()
                            .w(px(12.0))
                            .flex_shrink_0()
                            .text_size(px(13.0))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgba(ALARM_RED))
                            .child("!"),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .text_size(px(13.0))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(rgba(OPTIONS_GREY))
                            .truncate()
                            .child("Save diagnostics…"),
                    ),
            );
        }

        if let Some(setup) = &self.state.setup {
            block = block.child(
                div()
                    .id("row-setup")
                    .w_full()
                    .h(px(layout::ROW_H))
                    .px(px(12.0))
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(8.0))
                    .cursor_pointer()
                    .hover(|s| s.bg(rgba(HULL_RAISED)))
                    .on_click(cx.listener(|view, _, window, _| view.trigger_action("setup", window)))
                    .child(
                        div()
                            .w(px(12.0))
                            .flex_shrink_0()
                            .text_size(px(13.0))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgba(ORANGE))
                            .child("!"),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .text_size(px(13.0))
                            .font_weight(FontWeight::NORMAL)
                            .text_color(rgba(OPTIONS_GREY))
                            .truncate()
                            .child(setup.clone()),
                    ),
            );
        }

        if let Some(update) = &self.state.update_ready {
            block = block.child(
                div()
                    .id("row-install")
                    .w_full()
                    .h(px(layout::ROW_H))
                    .px(px(12.0))
                    .flex()
                    .flex_row()
                    .items_center()
                    .cursor_pointer()
                    .hover(|s| s.bg(rgba(HULL_RAISED)))
                    .on_click(cx.listener(|view, _, window, _| view.trigger_action("install", window)))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .text_size(px(13.0))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(rgba(ORANGE))
                            .truncate()
                            .child(update.clone()),
                    ),
            );
        }

        Some(div().w_full().flex().flex_col().child(block).child(div().w_full().h(px(layout::DIVIDER)).bg(rgba(SEAM))))
    }
}

impl Focusable for TrayPopoverView {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl Render for TrayPopoverView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tnum = FontFeatures(Arc::new(vec![("tnum".to_string(), 1)]));

        // 1. Header strip: Hull background, 1 px Orange bottom hairline
        let header = div()
            .w_full()
            .flex()
            .flex_col()
            .child(
                div()
                    .w_full()
                    .h(px(layout::HEADER_H))
                    .bg(rgba(HULL))
                    .px(px(12.0))
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .gap(px(8.0))
                    .child(
                        div()
                            .flex_shrink_0()
                            .text_size(px(15.0))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgba(WHITE))
                            .child("ASTROMECH"),
                    )
                    .child(self.render_status_badge()),
            )
            .child(div().w_full().h(px(layout::DIVIDER)).bg(rgba(ORANGE)));

        // 4. Primary action: full-width filled Orange `OPEN ASTROMECH` (the one solid fill)
        let primary = div().w_full().px(px(12.0)).py(px(10.0)).child(
            div()
                .id("btn-open")
                .w_full()
                .h(px(layout::PRIMARY_BTN_H))
                .bg(rgba(ORANGE))
                .hover(|s| s.bg(rgba(ORANGE_LIT)))
                .cursor_pointer()
                .flex()
                .items_center()
                .justify_center()
                .text_size(px(13.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgba(ON_ORANGE))
                .on_click(cx.listener(|view, _, window, _| view.trigger_action("open", window)))
                .child("OPEN ASTROMECH"),
        );

        // 5. Controls section: Pause / Resume voice + optional Kill switch / Re-arm
        let (pause_label, pause_color, pause_badge, pause_badge_color) = if self.state.paused {
            ("Resume voice", ORANGE_MID, "Paused", ORANGE_MID)
        } else {
            ("Pause voice", OPTIONS_GREY, "On", LABEL_GREY)
        };
        let mut controls = div().w_full().py(px(4.0)).flex().flex_col().child(
            div()
                .id("row-pause")
                .w_full()
                .h(px(layout::ROW_H))
                .px(px(12.0))
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .cursor_pointer()
                .hover(|s| s.bg(rgba(ROW_HOVER)))
                .on_click(cx.listener(|view, _, window, _| view.trigger_action("pause", window)))
                .child(
                    div()
                        .text_size(px(14.0))
                        .font_weight(if self.state.paused { FontWeight::MEDIUM } else { FontWeight::NORMAL })
                        .text_color(rgba(pause_color))
                        .child(pause_label),
                )
                .child(
                    div()
                        .text_size(px(12.0))
                        .font_weight(FontWeight::NORMAL)
                        .text_color(rgba(pause_badge_color))
                        .child(pause_badge),
                ),
        );

        if self.state.active {
            let (kill_label, kill_color, kill_weight, kill_right, kill_hover) = if self.state.killed {
                ("Re-arm", ORANGE, FontWeight::SEMIBOLD, "Kill switch on", HULL_RAISED)
            } else {
                ("Kill switch", OPTIONS_GREY, FontWeight::NORMAL, "Stop all", ROW_HOVER)
            };
            controls = controls.child(
                div()
                    .id("row-kill")
                    .w_full()
                    .h(px(layout::ROW_H))
                    .px(px(12.0))
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .cursor_pointer()
                    .hover(move |s| s.bg(rgba(kill_hover)))
                    .on_click(cx.listener(|view, _, window, _| view.trigger_action("kill", window)))
                    .child(
                        div()
                            .text_size(px(14.0))
                            .font_weight(kill_weight)
                            .text_color(rgba(kill_color))
                            .child(kill_label),
                    )
                    .child(
                        div()
                            .text_size(px(12.0))
                            .font_weight(FontWeight::NORMAL)
                            .text_color(rgba(if self.state.killed { ORANGE } else { LABEL_GREY }))
                            .child(kill_right),
                    ),
            );
        }

        // 6. Footer section: Check for updates (disabled while busy) + Quit astromech
        let check_row = if self.state.check_enabled {
            div()
                .id("row-check")
                .w_full()
                .h(px(layout::ROW_H))
                .px(px(12.0))
                .flex()
                .items_center()
                .cursor_pointer()
                .hover(|s| s.bg(rgba(ROW_HOVER)).text_color(rgba(OPTIONS_GREY)))
                .text_size(px(13.0))
                .font_weight(FontWeight::NORMAL)
                .text_color(rgba(PROSE_GREY))
                .on_click(cx.listener(|view, _, window, _| view.trigger_action("check", window)))
                .child(self.state.check_label.clone())
        } else {
            div()
                .id("row-check")
                .w_full()
                .h(px(layout::ROW_H))
                .px(px(12.0))
                .flex()
                .items_center()
                .text_size(px(13.0))
                .font_weight(FontWeight::NORMAL)
                .text_color(rgba(ORANGE_DIM))
                .child(self.state.check_label.clone())
        };

        let quit_row = div()
            .id("row-quit")
            .w_full()
            .h(px(layout::ROW_H))
            .px(px(12.0))
            .flex()
            .items_center()
            .cursor_pointer()
            .hover(|s| s.bg(rgba(ROW_HOVER)).text_color(rgba(WHITE)))
            .text_size(px(13.0))
            .font_weight(FontWeight::NORMAL)
            .text_color(rgba(PROSE_GREY))
            .on_click(cx.listener(|view, _, window, _| view.trigger_action("quit", window)))
            .child("Quit astromech");

        let footer = div().w_full().py(px(4.0)).flex().flex_col().child(check_row).child(quit_row);

        let mut root = div()
            .id("tray-popover-root")
            .track_focus(&self.focus_handle)
            .w_full()
            .h_full()
            .flex()
            .flex_col()
            .bg(rgba(VOID))
            .border_1()
            .border_color(rgba(SEAM))
            .font_family(SAIRA_FAMILY)
            .font_features(tnum)
            .on_key_down(cx.listener(|view, ev: &KeyDownEvent, window, _| {
                if ev.keystroke.key.eq_ignore_ascii_case("escape") {
                    view.dismiss(DismissReason::Escape, window);
                }
            }))
            .child(header);

        if let Some(ctx_strip) = self.render_context_strip() {
            root = root.child(ctx_strip);
        }
        if let Some(attn) = self.render_attention_block(cx) {
            root = root.child(attn);
        }

        root.child(primary)
            .child(div().w_full().h(px(layout::DIVIDER)).bg(rgba(SEAM)))
            .child(controls)
            .child(div().w_full().h(px(layout::DIVIDER)).bg(rgba(SEAM)))
            .child(footer)
    }
}

// ---- Daemon entrypoint ----

pub(crate) fn run(mode: Mode) -> Result<(), String> {
    match mode {
        Mode::Daemon { abort_on_show } => run_daemon(abort_on_show),
        Mode::CiSelfTest => run_ci_self_test(),
        Mode::CiCalloutTest { mockgame } => run_ci_callout_test(Path::new(&mockgame)),
    }
}

/// Attach D3D11 if it isn't attached. False when it failed, which the core is told.
async fn attach_gpu(cx: &mut gpui::AsyncApp, attached: &mut bool) -> bool {
    if *attached {
        return true;
    }
    match cx.update(|cx| cx.request_windowing(WindowingRequest::Windowed(GraphicalEnvironment::detect()))).await {
        Ok(()) => {
            *attached = true;
            true
        }
        Err(err) => {
            eprintln!("astromech-hud: D3D11 init failed: {err:#}");
            emit(&HudEvent::Unavailable { reason: format!("D3D11 init failed: {err:#}") });
            false
        }
    }
}

fn spawn_stdin_reader(tx: Sender<LoopMsg>) {
    std::thread::Builder::new()
        .name("hud-stdin".into())
        .spawn(move || {
            let stdin = std::io::stdin();
            for line in stdin.lock().lines() {
                let Ok(line) = line else { break };
                let trimmed = line.trim();
                if trimmed.is_empty() {
                    continue;
                }
                if let Ok(cmd) = serde_json::from_str::<HudCmd>(trimmed) {
                    if tx.send(LoopMsg::Cmd(cmd)).is_err() {
                        return;
                    }
                }
            }
            let _ = tx.send(LoopMsg::StdinClosed);
        })
        .expect("spawn hud-stdin thread");
}

fn run_daemon(abort_on_show: bool) -> Result<(), String> {
    let (tx, rx) = mpsc::channel::<LoopMsg>();
    spawn_stdin_reader(tx.clone());
    let rx: Arc<Mutex<Receiver<LoopMsg>>> = Arc::new(Mutex::new(rx));

    // Start in Headless mode: ~2.5 MB PWS, 0% CPU, zero D3D11 device until the first popover or
    // corner card opens.
    gpui_platform::application().with_quit_mode(QuitMode::Explicit).with_windowing(WindowingRequest::Headless).run(
        move |cx: &mut App| {
            if let Err(err) = load_saira_fonts(cx) {
                eprintln!("astromech-hud: font load warning: {err}");
            }

            let core_pid = Arc::new(AtomicU32::new(0));
            let core_pid_action = core_pid.clone();
            let action_sink: Arc<dyn Fn(&str) + Send + Sync> = Arc::new(move |id: &str| {
                // Pass foreground activation rights back to `astromech-core.exe` while this
                // process still holds them from the click, so `OPEN ASTROMECH` / `Finish setup`
                // can forward them to `shell/astromech-window.exe`.
                let pid = core_pid_action.load(Ordering::SeqCst);
                if pid != 0 {
                    unsafe {
                        AllowSetForegroundWindow(pid);
                    }
                }
                emit(&HudEvent::Action { id: id.to_string() });
            });

            cx.spawn(async move |cx| {
                let mut active: Option<WindowHandle<TrayPopoverView>> = None;
                let mut callout: Option<CalloutWindow> = None;
                let mut game_window: Option<String> = None;
                let mut generation: u64 = 0;
                // Counts the windows shown, so a detach scheduled before a newer show does nothing.
                let mut epoch: u64 = 0;
                let mut gpu_attached = false;

                loop {
                    let rx_bg = rx.clone();
                    let msg = cx.background_executor().spawn(async move { rx_bg.lock().unwrap().recv() }).await;
                    let Ok(msg) = msg else { break };

                    match msg {
                        LoopMsg::Cmd(HudCmd::Init { core_pid: pid, game_window: title }) => {
                            if let Some(pid) = pid {
                                core_pid.store(pid, Ordering::SeqCst);
                            }
                            game_window = title;
                            emit(&HudEvent::Ready { pid: std::process::id() });
                        }
                        LoopMsg::Cmd(HudCmd::ShowCallout { card }) => {
                            epoch += 1;
                            if !attach_gpu(cx, &mut gpu_attached).await {
                                continue;
                            }
                            let monitor = game_monitor(game_window.as_deref());
                            let (display_id, work, scale) = monitor_place(monitor);
                            let (x, y) = callout_logical_origin(work.left, work.top, work.right, scale);
                            let place = CalloutPlace { monitor: monitor as isize, x, y, scale };
                            let h = callout_height(&card);

                            // A card already up in the same place takes the new card in its own
                            // window: nothing stacks, and nothing flickers.
                            let mut shown: Option<isize> = None;
                            if let Some(open) = callout.as_ref().filter(|open| open.place == place) {
                                let next = card.clone();
                                let updated = open.handle.update(cx, |view, _window, cx| {
                                    view.card = next;
                                    cx.notify();
                                });
                                if updated.is_ok() {
                                    place_callout(open.hwnd as HWND, place, h);
                                    shown = Some(open.hwnd);
                                }
                            }
                            if shown.is_none() {
                                if let Some(old) = callout.take() {
                                    let _ = old.handle.update(cx, |_, window, _| window.remove_window());
                                }
                                let hwnd_cell = Arc::new(AtomicIsize::new(0));
                                let hwnd_set = hwnd_cell.clone();
                                let opened = cx
                                    .open_window(callout_window_options(x, y, h, display_id), move |window, cx| {
                                        if let Ok(hwnd) = hwnd_from_window(window) {
                                            make_click_through(hwnd);
                                            place_callout(hwnd, place, h);
                                            hwnd_set.store(hwnd as isize, Ordering::SeqCst);
                                        }
                                        cx.new(|_| CalloutView { card })
                                    })
                                    .await;
                                match opened {
                                    Ok(handle) => {
                                        let hwnd = hwnd_cell.load(Ordering::SeqCst);
                                        callout = Some(CalloutWindow { handle, hwnd, place });
                                        shown = Some(hwnd);
                                    }
                                    Err(err) => {
                                        eprintln!("astromech-hud: open_window failed for the corner card: {err:#}");
                                        emit(&HudEvent::Unavailable { reason: format!("open_window failed: {err:#}") });
                                    }
                                }
                            }
                            if let Some(hwnd) = shown {
                                let r = client_rect_on_screen(hwnd as HWND);
                                emit(&HudEvent::CalloutShown {
                                    x: r.left,
                                    y: r.top,
                                    width: r.right - r.left,
                                    height: r.bottom - r.top,
                                });
                            }
                        }
                        LoopMsg::Cmd(HudCmd::HideCallout) => {
                            if let Some(open) = callout.take() {
                                let _ = open.handle.update(cx, |_, window, _| window.remove_window());
                                emit(&HudEvent::CalloutHidden);
                                schedule_gpu_detach(cx, tx.clone(), epoch);
                            }
                        }
                        LoopMsg::Cmd(HudCmd::ShowPopover { anchor, state }) => {
                            generation += 1;
                            epoch += 1;
                            let my_gen = generation;

                            if !attach_gpu(cx, &mut gpu_attached).await {
                                continue;
                            }

                            if let Some(old) = active.take() {
                                let _ = old.update(cx, |view, window, _| {
                                    view.dismissed = true;
                                    window.remove_window();
                                });
                            }

                            let (display_id, work, scale) = monitor_work_area_and_scale(anchor);
                            let h = popover_height(&state);
                            let (x, y) = popover_logical_origin(
                                anchor.x,
                                anchor.y,
                                work.left,
                                work.top,
                                work.right,
                                work.bottom,
                                scale,
                                POPOVER_WIDTH,
                                h,
                            );

                            let opts = popover_window_options(x, y, POPOVER_WIDTH, h, display_id);
                            let tx_view = tx.clone();
                            let sink_view = action_sink.clone();
                            match cx
                                .open_window(opts, move |window, cx| {
                                    if let Ok(hwnd) = hwnd_from_window(window) {
                                        prepare_popover_hwnd(hwnd);
                                    }
                                    cx.new(|cx| TrayPopoverView::new(state, my_gen, tx_view, sink_view, window, cx))
                                })
                                .await
                            {
                                Ok(handle) => {
                                    active = Some(handle);
                                    emit(&HudEvent::PopoverShown { x, y, width: POPOVER_WIDTH, height: h });
                                    if abort_on_show {
                                        // Wait briefly for WARP paint, then simulate uncatchable
                                        // D3D11 WndProc FFI abort (Fork 6 containment proof).
                                        cx.background_executor().timer(Duration::from_millis(120)).await;
                                        std::process::abort();
                                    }
                                }
                                Err(err) => {
                                    eprintln!("astromech-hud: open_window failed: {err:#}");
                                    emit(&HudEvent::Unavailable { reason: format!("open_window failed: {err:#}") });
                                }
                            }
                        }
                        LoopMsg::Cmd(HudCmd::UpdatePopover { state }) => {
                            if let Some(handle) = &active {
                                let _ = handle.update(cx, |view, window, cx| view.update_state(state, window, cx));
                            }
                        }
                        LoopMsg::Cmd(HudCmd::HidePopover) => {
                            if let Some(handle) = active.take() {
                                let _ = handle.update(cx, |view, window, _| {
                                    view.dismissed = true;
                                    window.remove_window();
                                });
                                emit(&HudEvent::PopoverHidden { reason: DismissReason::Requested });
                                schedule_gpu_detach(cx, tx.clone(), epoch);
                            }
                        }
                        LoopMsg::PopoverClosed { generation: closed_gen, reason } => {
                            if closed_gen == generation {
                                active = None;
                                emit(&HudEvent::PopoverHidden { reason });
                                schedule_gpu_detach(cx, tx.clone(), epoch);
                            }
                        }
                        LoopMsg::DetachGpuIfIdle { epoch: since } => {
                            // Only with neither the popover nor the corner card open.
                            if active.is_none() && callout.is_none() && since == epoch && gpu_attached {
                                if let Err(err) = cx.update(|cx| cx.request_windowing(WindowingRequest::Headless)).await
                                {
                                    eprintln!("astromech-hud: headless detach warning: {err:#}");
                                } else {
                                    gpu_attached = false;
                                }
                            }
                        }
                        LoopMsg::Cmd(HudCmd::Quit) | LoopMsg::StdinClosed => {
                            if let Some(handle) = active.take() {
                                let _ = handle.update(cx, |view, window, _| {
                                    view.dismissed = true;
                                    window.remove_window();
                                });
                            }
                            if let Some(open) = callout.take() {
                                let _ = open.handle.update(cx, |_, window, _| window.remove_window());
                            }
                            cx.update(|cx| cx.quit());
                            break;
                        }
                    }
                }
            })
            .detach();
        },
    );

    Ok(())
}

fn schedule_gpu_detach(cx: &mut gpui::AsyncApp, tx: Sender<LoopMsg>, epoch: u64) {
    cx.spawn(async move |cx| {
        cx.background_executor().timer(GPU_DETACH_DELAY).await;
        let _ = tx.send(LoopMsg::DetachGpuIfIdle { epoch });
    })
    .detach();
}

// ---- Windows CI WARP Self-Test (`astromech-hud --ci-self-test`) ----

fn capture_rect_rgb(rect: RECT) -> Result<(i32, i32, Vec<[u8; 3]>), String> {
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
            biHeight: -height,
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
        let ok = BitBlt(mem_dc, 0, 0, width, height, screen_dc, rect.left, rect.top, SRCCOPY | CAPTUREBLT);
        let count = (width as usize) * (height as usize);
        let mut rgb = Vec::with_capacity(count);
        if ok != 0 {
            let slice = std::slice::from_raw_parts(bits.cast::<u8>(), count * 4);
            for bgra in slice.as_chunks::<4>().0 {
                rgb.push([bgra[2], bgra[1], bgra[0]]);
            }
        }
        SelectObject(mem_dc, old);
        DeleteObject(bmp);
        DeleteDC(mem_dc);
        ReleaseDC(std::ptr::null_mut(), screen_dc);
        if ok == 0 {
            return Err("BitBlt(SRCCOPY | CAPTUREBLT) failed".into());
        }
        Ok((width, height, rgb))
    }
}

fn near_rgb(got: [u8; 3], want: [u8; 3], tol: u8) -> bool {
    got[0].abs_diff(want[0]) <= tol && got[1].abs_diff(want[1]) <= tol && got[2].abs_diff(want[2]) <= tol
}

fn send_escape_key() {
    const VK_ESCAPE: u16 = 0x1B;
    unsafe {
        let scan = MapVirtualKeyW(VK_ESCAPE as u32, MAPVK_VK_TO_VSC) as u16;
        let inputs = [
            INPUT {
                r#type: INPUT_KEYBOARD,
                Anonymous: INPUT_0 {
                    ki: KEYBDINPUT { wVk: VK_ESCAPE, wScan: scan, dwFlags: 0, time: 0, dwExtraInfo: 0 },
                },
            },
            INPUT {
                r#type: INPUT_KEYBOARD,
                Anonymous: INPUT_0 {
                    ki: KEYBDINPUT { wVk: VK_ESCAPE, wScan: scan, dwFlags: KEYEVENTF_KEYUP, time: 0, dwExtraInfo: 0 },
                },
            },
        ];
        let _ = SendInput(2, inputs.as_ptr(), std::mem::size_of::<INPUT>() as i32);
    }
}

fn send_left_click(x: i32, y: i32) {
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
        let _ = SendInput(3, inputs.as_ptr(), std::mem::size_of::<INPUT>() as i32);
    }
}

fn sample_full_popover_state() -> PopoverState {
    PopoverState {
        status: StatusIndicator::Active { detail: Some("Voice ready".into()) },
        elite_running: true,
        system: Some("Sol".into()),
        ship: Some("Krait MkII".into()),
        route: Some(RouteSummary { next_system: "Alpha Centauri".into(), stop_number: 3, total_stops: 12 }),
        crash: true,
        setup: Some("Finish setup: push-to-talk not set…".into()),
        update_ready: Some("Restart to update to 1.2.3".into()),
        paused: false,
        active: true,
        killed: false,
        check_label: "Check for updates".into(),
        check_enabled: true,
    }
}

fn run_ci_self_test() -> Result<(), String> {
    let err_slot: Arc<Mutex<Option<String>>> = Arc::new(Mutex::new(None));
    let err_out = err_slot.clone();

    gpui_platform::application().with_quit_mode(QuitMode::Explicit).with_windowing(WindowingRequest::Headless).run(
        move |cx: &mut App| {
            let font_res = load_saira_fonts(cx);
            let saira_loaded = font_res.is_ok() && cx.text_system().all_font_names().iter().any(|n| n == SAIRA_FAMILY);

            cx.spawn(async move |cx| {
                let res: Result<(), String> = async {
                    if !saira_loaded {
                        return Err(format!("Saira Semi Condensed failed to load: {font_res:?}"));
                    }

                    // 1. Attach D3D11 / WARP via Result API (never panics on failure).
                    cx.update(|cx| cx.request_windowing(WindowingRequest::Windowed(GraphicalEnvironment::detect())))
                        .await
                        .map_err(|e| format!("request_windowing(Windowed) failed: {e:#}"))?;

                    let (tx, rx) = mpsc::channel::<LoopMsg>();
                    let actions: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
                    let actions_sink = actions.clone();
                    let sink: Arc<dyn Fn(&str) + Send + Sync> =
                        Arc::new(move |id: &str| actions_sink.lock().unwrap().push(id.to_string()));

                    // 2. Open full popover on screen and verify painted pixels via BitBlt.
                    let state = sample_full_popover_state();
                    let h = popover_height(&state);
                    let (display_id, _, _) = monitor_work_area_and_scale(PopoverAnchor { x: 120, y: 80 });
                    let opts = popover_window_options(120.0, 80.0, POPOVER_WIDTH, h, display_id);
                    let hwnd_cell = Arc::new(Mutex::new(0isize));
                    let hwnd_cap = hwnd_cell.clone();
                    let tx1 = tx.clone();
                    let sink1 = sink.clone();

                    let handle = cx
                        .open_window(opts, move |window, cx| {
                            if let Ok(hwnd) = hwnd_from_window(window) {
                                *hwnd_cap.lock().unwrap() = hwnd as isize;
                                prepare_popover_hwnd(hwnd);
                            }
                            cx.new(|cx| TrayPopoverView::new(state, 1, tx1, sink1, window, cx))
                        })
                        .await
                        .map_err(|e| format!("open_window failed: {e:#}"))?;

                    cx.background_executor().timer(Duration::from_millis(350)).await;
                    let hwnd = *hwnd_cell.lock().unwrap() as HWND;
                    if hwnd.is_null() || unsafe { IsWindowVisible(hwnd) == 0 } {
                        return Err("popover window is not visible".into());
                    }

                    let client_rect = unsafe {
                        let mut cr: RECT = std::mem::zeroed();
                        GetClientRect(hwnd, &mut cr);
                        let mut tl = POINT { x: cr.left, y: cr.top };
                        let mut br = POINT { x: cr.right, y: cr.bottom };
                        ClientToScreen(hwnd, &mut tl);
                        ClientToScreen(hwnd, &mut br);
                        RECT { left: tl.x, top: tl.y, right: br.x, bottom: br.y }
                    };
                    let (w_px, h_px, pixels) = capture_rect_rgb(client_rect)?;
                    let orange_count = pixels.iter().filter(|&&p| near_rgb(p, [255, 113, 0], 10)).count();
                    let hull_count = pixels.iter().filter(|&&p| near_rgb(p, [26, 19, 16], 6)).count();
                    let seam_count = pixels.iter().filter(|&&p| near_rgb(p, [58, 39, 22], 6)).count();
                    let void_count = pixels.iter().filter(|&&p| near_rgb(p, [12, 13, 15], 6)).count();
                    println!(
                        "astromech-hud ci-self-test pixels ({w_px}x{h_px}): orange={orange_count} hull={hull_count} seam={seam_count} void={void_count}"
                    );
                    if orange_count < 1000 {
                        return Err(format!(
                            "expected Orange #ff7100 hairline + OPEN ASTROMECH fill, found only {orange_count} orange px"
                        ));
                    }
                    if hull_count < 500 || seam_count < 100 || void_count < 1000 {
                        return Err(format!(
                            "missing DESIGN.md surface pixels: hull={hull_count} seam={seam_count} void={void_count}"
                        ));
                    }

                    // 3. Test live UpdatePopover (switch to killed + paused state).
                    let mut updated = sample_full_popover_state();
                    updated.status = StatusIndicator::Killed;
                    updated.killed = true;
                    updated.paused = true;
                    updated.check_label = "Checking…".into();
                    updated.check_enabled = false;
                    handle
                        .update(cx, |view, window, cx| view.update_state(updated, window, cx))
                        .map_err(|e| format!("UpdatePopover failed: {e:#}"))?;
                    cx.background_executor().timer(Duration::from_millis(150)).await;

                    // 4. Test Esc dismissal (when window is foreground) or synthetic Escape.
                    unsafe {
                        SetForegroundWindow(hwnd);
                    }
                    cx.background_executor().timer(Duration::from_millis(100)).await;
                    send_escape_key();
                    let esc_deadline = Instant::now() + Duration::from_secs(2);
                    let mut saw_esc = false;
                    while Instant::now() < esc_deadline {
                        if let Ok(LoopMsg::PopoverClosed { generation: 1, reason: DismissReason::Escape }) =
                            rx.try_recv()
                        {
                            saw_esc = true;
                            break;
                        }
                        cx.background_executor().timer(Duration::from_millis(40)).await;
                    }
                    if !saw_esc {
                        // Clean up if runner desktop refused foreground focus for Escape key.
                        let _ = handle.update(cx, |view, window, _| view.dismiss(DismissReason::Requested, window));
                        return Err("Esc keystroke did not dismiss focused GPUI tray popover".into());
                    }

                    // 5. Reopen idle popover and click the OPEN ASTROMECH primary button via real mouse click.
                    let idle = PopoverState {
                        status: StatusIndicator::Waiting,
                        elite_running: false,
                        system: None,
                        ship: None,
                        route: None,
                        crash: false,
                        setup: None,
                        update_ready: None,
                        paused: false,
                        active: false,
                        killed: false,
                        check_label: "Check for updates".into(),
                        check_enabled: true,
                    };
                    let idle_h = popover_height(&idle);
                    let opts2 = popover_window_options(120.0, 80.0, POPOVER_WIDTH, idle_h, display_id);
                    let hwnd2_cell = Arc::new(Mutex::new(0isize));
                    let hwnd2_cap = hwnd2_cell.clone();
                    let tx2 = tx.clone();
                    let sink2 = sink.clone();
                    let _handle2 = cx
                        .open_window(opts2, move |window, cx| {
                            if let Ok(hwnd) = hwnd_from_window(window) {
                                *hwnd2_cap.lock().unwrap() = hwnd as isize;
                                prepare_popover_hwnd(hwnd);
                            }
                            cx.new(|cx| TrayPopoverView::new(idle, 2, tx2, sink2, window, cx))
                        })
                        .await
                        .map_err(|e| format!("reopen popover failed: {e:#}"))?;
                    cx.background_executor().timer(Duration::from_millis(250)).await;

                    let hwnd2 = *hwnd2_cell.lock().unwrap() as HWND;
                    let cr2 = unsafe {
                        let mut cr: RECT = std::mem::zeroed();
                        GetClientRect(hwnd2, &mut cr);
                        let mut tl = POINT { x: cr.left, y: cr.top };
                        ClientToScreen(hwnd2, &mut tl);
                        tl
                    };
                    // Primary button sits at y = border(1) + header(40) + divider(1) + pad(10) + btn_h/2(17) = 69 px
                    let click_x = cr2.x + (POPOVER_WIDTH as i32) / 2;
                    let click_y = cr2.y + 69;
                    send_left_click(click_x, click_y);

                    let click_deadline = Instant::now() + Duration::from_secs(2);
                    let mut saw_action_close = false;
                    while Instant::now() < click_deadline {
                        if let Ok(LoopMsg::PopoverClosed { generation: 2, reason: DismissReason::Action }) =
                            rx.try_recv()
                        {
                            saw_action_close = true;
                            break;
                        }
                        cx.background_executor().timer(Duration::from_millis(40)).await;
                    }
                    let got_actions = actions.lock().unwrap().clone();
                    if !saw_action_close || got_actions != vec!["open".to_string()] {
                        return Err(format!(
                            "clicking OPEN ASTROMECH failed: closed={saw_action_close} actions={got_actions:?}"
                        ));
                    }

                    // 6. Detach GPU back to Headless and verify QuitMode::Explicit stayed alive.
                    cx.background_executor().timer(Duration::from_millis(150)).await;
                    if !cx.update(|cx| cx.windows().is_empty()) {
                        return Err("expected zero GPUI windows after action dismissal".into());
                    }
                    cx.update(|cx| cx.request_windowing(WindowingRequest::Headless))
                        .await
                        .map_err(|e| format!("request_windowing(Headless) failed: {e:#}"))?;
                    println!("ALL ASTROMECH-HUD GPUI POPOVER SELF-TEST CHECKS PASSED");
                    Ok(())
                }
                .await;

                if let Err(e) = res {
                    *err_out.lock().unwrap() = Some(e);
                }
                cx.update(|cx| cx.quit());
            })
            .detach();
        },
    );

    if let Some(err) = err_slot.lock().unwrap().take() {
        return Err(err);
    }
    Ok(())
}

// ---- Windows CI corner card check over mockgame (`astromech-hud --ci-callout-test`) ----
//
// This process never touches GPUI: it stands where `astromech-core.exe` does. It starts
// `mockgame.exe` (the game's window), starts this same exe as the real daemon, and drives it
// over the JSON-lines pipe, then looks at the desktop the way the game and the commander would:
// which window is in front, where a click lands, and what is on screen.

/// Mockgame's client area (`crates/astromech-mockgame`).
const MOCK_BG: [u8; 3] = [0x18, 0x30, 0x48];
/// Void at 92% over mockgame's client area: the card's body as the screen shows it.
const CARD_OVER_MOCK: [u8; 3] = [13, 16, 20];
const GAME_TITLE: &str = "Elite - Dangerous (CLIENT)";

/// A child process ended when the check is over, however it ends.
struct Ended(std::process::Child);
impl Drop for Ended {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// `check` every 50 ms until it gives a value, or None after `limit`. The desktop has no event
/// for "the compositor showed the frame", so the check looks until it sees it.
fn wait_for<T>(limit: Duration, mut check: impl FnMut() -> Option<T>) -> Option<T> {
    let end = Instant::now() + limit;
    loop {
        if let Some(v) = check() {
            return Some(v);
        }
        if Instant::now() >= end {
            return None;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// The visible top-level windows of process `pid`.
fn visible_windows_of(pid: u32) -> Vec<isize> {
    struct Found {
        pid: u32,
        windows: Vec<isize>,
    }
    unsafe extern "system" fn each(hwnd: HWND, found: LPARAM) -> windows_sys::core::BOOL {
        let found = &mut *(found as *mut Found);
        let mut owner = 0u32;
        GetWindowThreadProcessId(hwnd, &mut owner);
        if owner == found.pid && IsWindowVisible(hwnd) != 0 {
            found.windows.push(hwnd as isize);
        }
        1
    }
    let mut found = Found { pid, windows: Vec::new() };
    unsafe {
        EnumWindows(Some(each), &mut found as *mut Found as LPARAM);
    }
    found.windows
}

/// The CPU time `process` has used, kernel and user.
fn cpu_time(process: HANDLE) -> Option<Duration> {
    let zero = FILETIME { dwLowDateTime: 0, dwHighDateTime: 0 };
    let (mut created, mut exited, mut kernel, mut user) = (zero, zero, zero, zero);
    if unsafe { GetProcessTimes(process, &mut created, &mut exited, &mut kernel, &mut user) } == 0 {
        return None;
    }
    let ticks = |t: FILETIME| (u64::from(t.dwHighDateTime) << 32) | u64::from(t.dwLowDateTime);
    Some(Duration::from_nanos((ticks(kernel) + ticks(user)) * 100))
}

/// What a screen capture of the card's rectangle shows.
#[derive(Debug)]
struct CardPixels {
    /// Rows of the accent bar's column that are Orange `#ff7100`, of `rows`.
    accent: usize,
    rows: usize,
    /// Pixels that are the card's body (Void at 92% over the game), of `all`.
    body: usize,
    /// Pixels still showing the game's client area.
    game: usize,
    /// Pixels of white text.
    white: usize,
    all: usize,
}

fn card_pixels(rect: RECT, scale: f32) -> Result<CardPixels, String> {
    let (w, h, px) = capture_rect_rgb(rect)?;
    let (w, h) = (w as usize, h as usize);
    // The accent bar is the two logical pixels after the one-pixel border.
    let accent_x = ((callout_layout::BORDER + callout_layout::ACCENT / 2.0) * scale).floor() as usize;
    let edge = (2.0 * scale).ceil() as usize;
    let rows = edge..h.saturating_sub(edge);
    let accent = rows.clone().filter(|y| near_rgb(px[y * w + accent_x.min(w - 1)], [255, 113, 0], 12)).count();
    Ok(CardPixels {
        accent,
        rows: rows.len(),
        body: px.iter().filter(|&&p| near_rgb(p, CARD_OVER_MOCK, 8)).count(),
        game: px.iter().filter(|&&p| near_rgb(p, MOCK_BG, 6)).count(),
        white: px.iter().filter(|p| p.iter().all(|&c| c >= 200)).count(),
        all: px.len(),
    })
}

fn run_ci_callout_test(mockgame: &Path) -> Result<(), String> {
    use std::os::windows::io::AsRawHandle;
    use std::process::{Command, Stdio};

    let dir = std::env::temp_dir().join(format!("astromech-hud-callout-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).map_err(|e| format!("creating {}: {e}", dir.display()))?;
    let keys_log = dir.join("keys.log");
    let log_has = |needle: &str| std::fs::read_to_string(&keys_log).is_ok_and(|t| t.contains(needle));

    // 1. The game: mockgame's window, in front, its client area under the corner the card uses.
    let game_process = Command::new(mockgame)
        .args([dir.to_string_lossy().as_ref(), "26", "0", "4", "10", "120"])
        .stdout(Stdio::null())
        .spawn()
        .map_err(|e| format!("starting {}: {e}", mockgame.display()))?;
    let _game_process = Ended(game_process);
    wait_for(Duration::from_secs(15), || log_has("ready").then_some(())).ok_or("mockgame never logged ready")?;
    let title = wide(GAME_TITLE);
    let game = wait_for(Duration::from_secs(10), || {
        let hwnd = unsafe { FindWindowW(std::ptr::null(), title.as_ptr()) };
        (!hwnd.is_null()).then_some(hwnd as isize)
    })
    .ok_or("mockgame's window was not found")? as HWND;
    let in_front = || unsafe { GetForegroundWindow() } == game;

    let (_, work, scale) = monitor_place(unsafe { MonitorFromWindow(game, MONITOR_DEFAULTTOPRIMARY) });
    // Its title bar goes above the top of the work area, so its client area is under the card.
    unsafe {
        SetWindowPos(game, std::ptr::null_mut(), work.right - 780, work.top - 80, 780, 560, SWP_NOZORDER);
        SetForegroundWindow(game);
    }
    wait_for(Duration::from_secs(5), || in_front().then_some(())).ok_or("mockgame did not take the foreground")?;
    let client = client_rect_on_screen(game);
    println!(
        "mockgame: client area {},{} to {},{}; work area right {} top {}; scale {scale}",
        client.left, client.top, client.right, client.bottom, work.right, work.top
    );

    // 2. The real helper, as the core runs it: a daemon on a JSON-lines pipe.
    let exe = std::env::current_exe().map_err(|e| format!("current_exe: {e}"))?;
    let mut hud = Command::new(&exe)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|e| format!("starting the helper {}: {e}", exe.display()))?;
    let hud_pid = hud.id();
    let mut stdin = hud.stdin.take().ok_or("the helper has no stdin")?;
    let stdout = hud.stdout.take().ok_or("the helper has no stdout")?;
    let mut hud = Ended(hud);
    let (tx, events) = mpsc::channel::<HudEvent>();
    std::thread::Builder::new()
        .name("hud-events".into())
        .spawn(move || {
            for line in std::io::BufReader::new(stdout).lines().map_while(Result::ok) {
                if let Ok(event) = serde_json::from_str::<HudEvent>(line.trim()) {
                    if tx.send(event).is_err() {
                        return;
                    }
                }
            }
        })
        .map_err(|e| format!("starting the reader thread: {e}"))?;
    let mut send = |cmd: &HudCmd| -> Result<(), String> {
        let line = serde_json::to_string(cmd).map_err(|e| e.to_string())?;
        writeln!(stdin, "{line}").and_then(|()| stdin.flush()).map_err(|e| format!("writing to the helper: {e}"))
    };
    let next = |what: &str| -> Result<HudEvent, String> {
        events.recv_timeout(Duration::from_secs(30)).map_err(|_| format!("the helper sent no {what} within 30 s"))
    };
    let shown = |what: &str| -> Result<RECT, String> {
        match next(what)? {
            HudEvent::CalloutShown { x, y, width, height } => {
                Ok(RECT { left: x, top: y, right: x + width, bottom: y + height })
            }
            other => Err(format!("expected callout_shown for {what}, got {other:?}")),
        }
    };

    send(&HudCmd::Init { core_pid: None, game_window: Some(GAME_TITLE.into()) })?;
    match next("ready")? {
        HudEvent::Ready { .. } => {}
        other => return Err(format!("expected ready, got {other:?}")),
    }
    if !in_front() {
        return Err("mockgame lost the foreground when the helper started".into());
    }

    // The card's place: 24 logical px in from the top and right of the game's work area.
    let inset = (CALLOUT_INSET * scale).round() as i32;
    let placed = |rect: RECT, card: &CalloutCard| -> Result<(), String> {
        let close = |got: i32, want: i32| (got - want).abs() <= 1;
        let (want_w, want_h) = ((CALLOUT_WIDTH * scale).round() as i32, (callout_height(card) * scale).round() as i32);
        if close(rect.right, work.right - inset)
            && close(rect.top, work.top + inset)
            && close(rect.right - rect.left, want_w)
            && close(rect.bottom - rect.top, want_h)
        {
            Ok(())
        } else {
            Err(format!(
                "the card is at {},{} to {},{}; expected {want_w}x{want_h} with its top right at {},{}",
                rect.left,
                rect.top,
                rect.right,
                rect.bottom,
                work.right - inset,
                work.top + inset
            ))
        }
    };
    // The card, painted: the Orange accent bar down its left edge and the Void body over the game.
    let painted = |rect: RECT, text: bool| -> Result<CardPixels, String> {
        let mut last = None;
        let ok = wait_for(Duration::from_secs(10), || {
            let p = card_pixels(rect, scale).ok()?;
            let ok = p.accent * 10 >= p.rows * 9 && p.body * 2 >= p.all && (!text || p.white >= 30);
            last = Some(p);
            ok.then_some(())
        });
        match (ok, last) {
            (Some(()), Some(p)) => Ok(p),
            (_, p) => Err(format!("the card was not painted: {p:?}")),
        }
    };
    let shows_the_game = |rect: RECT| {
        wait_for(Duration::from_secs(10), || {
            let p = card_pixels(rect, scale).ok()?;
            (p.game * 10 >= p.all * 9).then_some(())
        })
    };

    // 3. A route card over the game.
    let route = CalloutCard::RouteArrival {
        stop_index: 3,
        total_stops: 12,
        remaining_jumps: Some(17),
        next_system: "Wregoe OI-C b54-6".into(),
        scoopable: Some(true),
        neutron: false,
        refuel: true,
        off_route: false,
        copied: true,
        leg_ly: Some(48.21),
    };
    send(&HudCmd::ShowCallout { card: route.clone() })?;
    let rect = shown("the route card")?;
    placed(rect, &route)?;
    if rect.left < client.left || rect.right > client.right || rect.top < client.top || rect.bottom > client.bottom {
        return Err("the card is not over mockgame's client area, so the check can't see through it".into());
    }
    let pixels = painted(rect, true)?;
    println!(
        "route card painted at {},{} {}x{}: {pixels:?}",
        rect.left,
        rect.top,
        rect.right - rect.left,
        rect.bottom - rect.top
    );
    if !in_front() {
        return Err("showing the card took the foreground from mockgame".into());
    }
    // Its window: click-through, never activated, above the game, and still presented by
    // DirectComposition (GPUI's WS_EX_NOREDIRECTIONBITMAP survives the added styles).
    let windows = visible_windows_of(hud_pid);
    let [card_window] = windows[..] else {
        return Err(format!("expected one card window, found {}", windows.len()));
    };
    let ex = unsafe { GetWindowLongPtrW(card_window as HWND, GWL_EXSTYLE) } as u32;
    let wanted = WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_NOACTIVATE | WS_EX_TOPMOST | WS_EX_NOREDIRECTIONBITMAP;
    if ex & wanted != wanted {
        return Err(format!("the card's window has extended styles {ex:#010x}, missing some of {wanted:#010x}"));
    }

    // 4. A click on the card lands in the game, at the same point.
    let (click_x, click_y) = ((rect.left + rect.right) / 2, (rect.top + rect.bottom) / 2);
    let under = unsafe { GetAncestor(WindowFromPoint(POINT { x: click_x, y: click_y }), GA_ROOT) };
    if under != game {
        return Err("the window under the card's centre is not mockgame: the card is not click-through".into());
    }
    send_left_click(click_x, click_y);
    // Checked against where the pointer ends up: SendInput's 0..65535 coordinates can round a
    // pixel away from the point asked for, and the claim is that the click lands in the game
    // where the pointer is, on the card.
    let pointer = || {
        let mut at = POINT { x: 0, y: 0 };
        (unsafe { GetCursorPos(&mut at) } != 0).then_some(at)
    };
    let landed = wait_for(Duration::from_secs(5), || {
        let at = pointer()?;
        let line = format!("click button=left x={} y={} ", at.x - client.left, at.y - client.top);
        let on_card = at.x >= rect.left && at.x < rect.right && at.y >= rect.top && at.y < rect.bottom;
        (on_card && log_has(&line)).then_some(line)
    })
    .ok_or_else(|| {
        let log = std::fs::read_to_string(&keys_log).unwrap_or_default();
        let clicks: Vec<&str> = log.lines().filter(|l| l.contains("click")).collect();
        format!(
            "the click did not pass through the card to mockgame: the pointer is at {:?} and mockgame logged {clicks:?}",
            pointer().map(|at| (at.x, at.y))
        )
    })?;
    if !in_front() {
        return Err("clicking on the card took the foreground from mockgame".into());
    }
    println!("click passed through the card to mockgame: {landed}");

    // 5. A newer card replaces it in the same window, at its own height, without the foreground.
    let notice = CalloutCard::Notice { category: CalloutCategory::Docking, text: "Pad at seven, middle.".into() };
    send(&HudCmd::ShowCallout { card: notice.clone() })?;
    let replaced = shown("the notice card")?;
    placed(replaced, &notice)?;
    if visible_windows_of(hud_pid) != [card_window] {
        return Err("the newer card did not replace the first in its own window".into());
    }
    let pixels = painted(replaced, false)?;
    println!(
        "notice card replaced it in place, {}x{}: {pixels:?}",
        replaced.right - replaced.left,
        replaced.bottom - replaced.top
    );
    if replaced.bottom < rect.bottom {
        // The strip the shorter card gave up shows the game again.
        shows_the_game(RECT { top: replaced.bottom, ..rect })
            .ok_or("the taller card's bottom strip is still on screen")?;
    }
    if !in_front() {
        return Err("replacing the card took the foreground from mockgame".into());
    }

    // 6. Hidden: no window, the game shows through, and the helper goes idle with the GPU detached.
    send(&HudCmd::HideCallout)?;
    match next("callout_hidden")? {
        HudEvent::CalloutHidden => {}
        other => return Err(format!("expected callout_hidden, got {other:?}")),
    }
    wait_for(Duration::from_secs(10), || visible_windows_of(hud_pid).is_empty().then_some(()))
        .ok_or("the card's window is still open after hide_callout")?;
    shows_the_game(rect).ok_or("the card is still on screen after hide_callout")?;
    if !in_front() {
        return Err("hiding the card took the foreground from mockgame".into());
    }
    // Past the detach delay, then two idle seconds measured.
    std::thread::sleep(GPU_DETACH_DELAY + Duration::from_millis(1100));
    let process = hud.0.as_raw_handle() as HANDLE;
    let before = cpu_time(process).ok_or("GetProcessTimes failed for the helper")?;
    std::thread::sleep(Duration::from_secs(2));
    let used = cpu_time(process).ok_or("GetProcessTimes failed for the helper")?.saturating_sub(before);
    println!("helper CPU over 2 idle seconds with no card: {} ms", used.as_millis());
    if used > Duration::from_millis(100) {
        return Err(format!("the helper used {} ms of CPU in 2 idle seconds with no card open", used.as_millis()));
    }

    // 7. The next card comes up again from idle, and the helper quits cleanly with it open.
    send(&HudCmd::ShowCallout { card: route.clone() })?;
    let again = shown("the card after idle")?;
    placed(again, &route)?;
    painted(again, true)?;
    if !in_front() {
        return Err("showing a card from idle took the foreground from mockgame".into());
    }
    send(&HudCmd::Quit)?;
    let status = wait_for(Duration::from_secs(10), || hud.0.try_wait().ok().flatten())
        .ok_or("the helper did not exit within 10 s of quit")?;
    if !status.success() {
        return Err(format!("the helper exited with {status} after quit"));
    }

    let _ = std::fs::remove_dir_all(&dir);
    println!("ALL ASTROMECH-HUD CORNER CALLOUT CHECKS PASSED");
    Ok(())
}
