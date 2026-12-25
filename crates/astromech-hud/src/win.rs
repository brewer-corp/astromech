//! Windows GPUI 0.3 tray popover daemon and WARP CI self-test (`astromech-swgv`).

use crate::Mode;
use astromech_hud::protocol::{layout, popover_height, popover_logical_origin};
use astromech_hud::theme::{
    ALARM_RED, HULL, HULL_RAISED, LABEL_GREY, ON_ORANGE, OPTIONS_GREY, ORANGE, ORANGE_DIM, ORANGE_LIT, ORANGE_MID,
    PROSE_GREY, ROW_HOVER, SAIRA_FAMILY, SEAM, VOID, WHITE,
};
use astromech_hud::{
    DismissReason, HudCmd, HudEvent, PopoverAnchor, PopoverState, RouteSummary, StatusIndicator, POPOVER_WIDTH,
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
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use windows_sys::Win32::Foundation::{HWND, POINT, RECT};
use windows_sys::Win32::Graphics::Gdi::{
    BitBlt, ClientToScreen, CreateCompatibleDC, CreateDIBSection, DeleteDC, DeleteObject, GetDC, GetMonitorInfoW,
    MonitorFromPoint, ReleaseDC, SelectObject, BITMAPINFO, BITMAPINFOHEADER, BI_RGB, CAPTUREBLT, DIB_RGB_COLORS,
    HMONITOR, MONITORINFO, MONITOR_DEFAULTTONEAREST, SRCCOPY,
};
use windows_sys::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    MapVirtualKeyW, SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, INPUT_MOUSE, KEYBDINPUT, KEYEVENTF_KEYUP,
    MAPVK_VK_TO_VSC, MOUSEEVENTF_ABSOLUTE, MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP, MOUSEEVENTF_MOVE,
    MOUSEEVENTF_VIRTUALDESK, MOUSEINPUT,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    AllowSetForegroundWindow, GetClientRect, GetSystemMetrics, GetWindowLongPtrW, IsWindowVisible, SetCursorPos,
    SetForegroundWindow, SetWindowLongPtrW, SetWindowPos, GWL_EXSTYLE, HWND_TOPMOST, SM_CXVIRTUALSCREEN,
    SM_CYVIRTUALSCREEN, SM_XVIRTUALSCREEN, SM_YVIRTUALSCREEN, SWP_FRAMECHANGED, SWP_NOMOVE, SWP_NOSIZE,
    WS_EX_TOOLWINDOW, WS_EX_TOPMOST,
};

const SAIRA_REGULAR: &[u8] = include_bytes!("../assets/fonts/SairaSemiCondensed-Regular.ttf");
const SAIRA_MEDIUM: &[u8] = include_bytes!("../assets/fonts/SairaSemiCondensed-Medium.ttf");
const SAIRA_SEMIBOLD: &[u8] = include_bytes!("../assets/fonts/SairaSemiCondensed-SemiBold.ttf");

/// Brief idle delay after hiding the popover before detaching D3D11 back to `Headless`.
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
    unsafe {
        let monitor = MonitorFromPoint(POINT { x: anchor.x, y: anchor.y }, MONITOR_DEFAULTTONEAREST);
        // Matches `gpui_platform_windows::display::WindowsDisplay::display_id_for_monitor`:
        // `DisplayId::new(monitor.0 as u64)`. Passing this in `WindowOptions::display_id` ensures
        // GPUI validates and scales the bounds against the clicked monitor rather than falling
        // back to a centred 1536x1095 window on the primary monitor.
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

// ---- Branded GPUI Tray Popover View (`design.md §1` + `DESIGN.md`) ----

enum LoopMsg {
    Cmd(HudCmd),
    StdinClosed,
    PopoverClosed { generation: u64, reason: DismissReason },
    DetachGpuIfIdle { generation: u64 },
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

    // Start in Headless mode: ~2.5 MB PWS, 0% CPU, zero D3D11 device until first popover open.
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
                let mut generation: u64 = 0;
                let mut gpu_attached = false;

                loop {
                    let rx_bg = rx.clone();
                    let msg = cx.background_executor().spawn(async move { rx_bg.lock().unwrap().recv() }).await;
                    let Ok(msg) = msg else { break };

                    match msg {
                        LoopMsg::Cmd(HudCmd::Init { core_pid: pid }) => {
                            if let Some(pid) = pid {
                                core_pid.store(pid, Ordering::SeqCst);
                            }
                            emit(&HudEvent::Ready { pid: std::process::id() });
                        }
                        LoopMsg::Cmd(HudCmd::ShowPopover { anchor, state }) => {
                            generation += 1;
                            let my_gen = generation;

                            if !gpu_attached {
                                match cx
                                    .update(|cx| {
                                        cx.request_windowing(WindowingRequest::Windowed(GraphicalEnvironment::detect()))
                                    })
                                    .await
                                {
                                    Ok(()) => gpu_attached = true,
                                    Err(err) => {
                                        eprintln!("astromech-hud: D3D11 init failed: {err:#}");
                                        emit(&HudEvent::Unavailable { reason: format!("D3D11 init failed: {err:#}") });
                                        continue;
                                    }
                                }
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
                                schedule_gpu_detach(cx, tx.clone(), generation);
                            }
                        }
                        LoopMsg::PopoverClosed { generation: closed_gen, reason } => {
                            if closed_gen == generation {
                                active = None;
                                emit(&HudEvent::PopoverHidden { reason });
                                schedule_gpu_detach(cx, tx.clone(), generation);
                            }
                        }
                        LoopMsg::DetachGpuIfIdle { generation: detach_gen } => {
                            if active.is_none() && detach_gen == generation && gpu_attached {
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

fn schedule_gpu_detach(cx: &mut gpui::AsyncApp, tx: Sender<LoopMsg>, generation: u64) {
    cx.spawn(async move |cx| {
        cx.background_executor().timer(GPU_DETACH_DELAY).await;
        let _ = tx.send(LoopMsg::DetachGpuIfIdle { generation });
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
