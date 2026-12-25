//! Stdin/stdout JSON-line wire protocol and pure layout geometry shared between
//! `astromech-core` (supervisor) and `astromech-hud.exe` (GPUI 0.3 helper).
//!
//! Mirrors `crates/astromech-core/src/window.rs`. Two surfaces share it: the tray popover
//! ([`PopoverState`]) and the in-flight corner callout card ([`CalloutCard`]).

use serde::{Deserialize, Serialize};

/// The HUD helper executable staged beside `astromech-core.exe`.
pub const EXE: &str = if cfg!(windows) { "astromech-hud.exe" } else { "astromech-hud" };

/// Branded tray popover logical width in px (`design.md §1`).
pub const POPOVER_WIDTH: f32 = 300.0;

/// Minimum logical inset from the display work area edges when anchoring the popover.
pub const WORK_AREA_MARGIN: f32 = 8.0;

/// In-flight corner callout card logical width in px (`design.md §2`).
pub const CALLOUT_WIDTH: f32 = 340.0;

/// Logical inset of the corner card from the top and right edges of the game's monitor work
/// area (`design.md §2`).
pub const CALLOUT_INSET: f32 = 24.0;

/// The top line of a [`CalloutCard::Notice`]: what kind of callout it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CalloutCategory {
    Arrival,
    Exploration,
    Mining,
    Docking,
    Materials,
}

impl CalloutCategory {
    /// The category as the card prints it.
    pub fn label(self) -> &'static str {
        match self {
            Self::Arrival => "ARRIVAL",
            Self::Exploration => "EXPLORATION",
            Self::Mining => "MINING",
            Self::Docking => "DOCKING",
            Self::Materials => "MATERIALS",
        }
    }
}

/// What the in-flight corner callout card shows (`design.md §2`). The core decides which cards
/// exist and when (`astromech_core::popups`); the helper only draws them.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "card", rename_all = "snake_case")]
pub enum CalloutCard {
    /// An arrival while following a route that was not plotted in the galaxy map.
    RouteArrival {
        /// 1-based place of the next stop among the route's stops.
        stop_index: usize,
        total_stops: usize,
        /// Jumps to the end of the route, where every leg still to fly knows its jumps.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        remaining_jumps: Option<u32>,
        next_system: String,
        /// Whether the next stop's star can be fuel-scooped, where the route says.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        scoopable: Option<bool>,
        /// The next stop is a neutron star.
        neutron: bool,
        /// The plotter marked the next stop as a fuel stop.
        refuel: bool,
        /// The system arrived in is not on the leg being flown.
        off_route: bool,
        /// This arrival copied the next stop to the clipboard.
        copied: bool,
        /// Light years from the stop before to the next stop, where the route says.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        leg_ly: Option<f64>,
    },
    /// A callout the game's HUD does not show.
    Notice { category: CalloutCategory, text: String },
}

impl CalloutCard {
    /// Whether the card has its third line (the copied note and the leg distance).
    pub fn has_secondary_line(&self) -> bool {
        matches!(self, Self::RouteArrival { copied, leg_ly, .. } if *copied || leg_ly.is_some())
    }
}

/// Compact status badge shown on the right of the popover's header strip (`design.md §1`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum StatusIndicator {
    Waiting,
    Starting,
    Active {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        detail: Option<String>,
    },
    Paused,
    Killed,
    Testing,
    Error {
        text: String,
    },
}

/// Active route summary shown in the popover's live context strip (`design.md §1`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RouteSummary {
    pub next_system: String,
    /// 1-based index of the next stop (`1..=total`).
    pub stop_number: usize,
    pub total_stops: usize,
}

/// Complete tray popover state rendered by `astromech-hud.exe` (`design.md §1`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PopoverState {
    pub status: StatusIndicator,
    /// True while Elite Dangerous (or the launcher) has an active session.
    pub elite_running: bool,
    /// Current star system, when known from the active session.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub system: Option<String>,
    /// Current ship name or model, when known from the active session.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ship: Option<String>,
    /// Active route's next stop, when following a route with stops remaining.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub route: Option<RouteSummary>,
    /// True when the previous run left a crash marker (`Save diagnostics…`).
    pub crash: bool,
    /// First unfinished setup item, e.g. `"Finish setup: push-to-talk not set…"`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub setup: Option<String>,
    /// Staged update prompt, e.g. `"Restart to update to 1.2.3"`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub update_ready: Option<String>,
    /// Voice is currently paused.
    pub paused: bool,
    /// Active session can toggle the kill switch.
    pub active: bool,
    /// Kill switch is currently engaged (row says `Re-arm` in Orange).
    pub killed: bool,
    /// Label for the update-check row (`"Check for updates"`, `"Checking…"`, `"Downloading…"`).
    pub check_label: String,
    /// False while an update check or download is already in progress.
    pub check_enabled: bool,
}

impl PopoverState {
    /// Whether the live context strip (system/ship and/or active route) should be shown.
    pub fn has_context(&self) -> bool {
        (self.elite_running && (self.system.is_some() || self.ship.is_some())) || self.route.is_some()
    }

    /// Whether the system/ship line inside the live context strip should be shown.
    pub fn has_ship_line(&self) -> bool {
        self.elite_running && (self.system.is_some() || self.ship.is_some())
    }

    /// Number of attention rows currently active (0..=3).
    pub fn attention_count(&self) -> usize {
        usize::from(self.crash) + usize::from(self.setup.is_some()) + usize::from(self.update_ready.is_some())
    }
}

/// Physical screen coordinates of the tray icon click that opened the popover.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct PopoverAnchor {
    /// Physical screen X of the click (from `tray-icon` or `GetCursorPos`).
    pub x: i32,
    /// Physical screen Y of the click.
    pub y: i32,
}

/// Commands sent from `astromech-core` to `astromech-hud.exe` over stdin JSON lines.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "cmd", rename_all = "snake_case")]
pub enum HudCmd {
    /// Handshake on startup; HUD replies with [`HudEvent::Ready`].
    /// `core_pid` is `astromech-core.exe`'s PID so the helper can call
    /// `AllowSetForegroundWindow(core_pid)` before emitting an action.
    /// `game_window` is the title of the game's window, whose monitor the corner card goes on.
    Init {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        core_pid: Option<u32>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        game_window: Option<String>,
    },
    /// Open (or reposition & refresh) the branded tray popover at `anchor`.
    ShowPopover { anchor: PopoverAnchor, state: PopoverState },
    /// Update an already-open tray popover in place without opening it if hidden.
    UpdatePopover { state: PopoverState },
    /// Hide/close the tray popover if open.
    HidePopover,
    /// Show `card` in the corner callout popup, replacing the card it shows if it is open. The
    /// popup never takes the foreground and passes every click to the window under it.
    ShowCallout { card: CalloutCard },
    /// Hide the corner callout popup if open.
    HideCallout,
    /// Cleanly close all surfaces and exit 0.
    Quit,
}

/// Why the tray popover closed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DismissReason {
    Blur,
    Escape,
    Action,
    Requested,
}

/// Events sent from `astromech-hud.exe` to `astromech-core` over stdout JSON lines.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "event", rename_all = "snake_case")]
pub enum HudEvent {
    /// Handshake complete; `pid` is the HUD process id for `AllowSetForegroundWindow`.
    Ready { pid: u32 },
    /// Popover opened at logical screen bounds `(x, y, width, height)`.
    PopoverShown { x: f32, y: f32, width: f32, height: f32 },
    /// Popover closed.
    PopoverHidden { reason: DismissReason },
    /// The corner callout popup is showing a card at this client rectangle, in physical screen
    /// pixels.
    CalloutShown { x: i32, y: i32, width: i32, height: i32 },
    /// The corner callout popup closed.
    CalloutHidden,
    /// An interactive row or button was clicked; `id` matches `astromech_core::tray::Id::as_str()`.
    Action { id: String },
    /// Non-fatal GPU/windowing failure (e.g. D3D11 init failed); core must fall back to native menu.
    Unavailable { reason: String },
}

/// Layout constants shared between height calculation and GPUI rendering so the popup's
/// `WindowOptions` bounds match its content with zero clipping or vertical overflow.
pub mod layout {
    pub const BORDER: f32 = 1.0;
    pub const DIVIDER: f32 = 1.0;
    pub const HEADER_H: f32 = 40.0;
    pub const CONTEXT_PAD_Y: f32 = 16.0; // 8 top + 8 bottom
    pub const CONTEXT_LINE_H: f32 = 20.0;
    pub const CONTEXT_GAP: f32 = 4.0;
    pub const SECTION_PAD_Y: f32 = 8.0; // 4 top + 4 bottom
    pub const ROW_H: f32 = 34.0;
    pub const PRIMARY_WRAP_PAD_Y: f32 = 20.0; // 10 top + 10 bottom
    pub const PRIMARY_BTN_H: f32 = 34.0;
}

/// Exact deterministic logical height for `state`, in px.
pub fn popover_height(state: &PopoverState) -> f32 {
    use layout::*;

    let mut h = BORDER * 2.0 + HEADER_H + DIVIDER;

    if state.has_context() {
        let mut lines: usize = 0;
        if state.has_ship_line() {
            lines += 1;
        }
        if state.route.is_some() {
            lines += 1;
        }
        h += CONTEXT_PAD_Y + (lines as f32) * CONTEXT_LINE_H + ((lines.saturating_sub(1)) as f32) * CONTEXT_GAP;
        h += DIVIDER;
    }

    let attn = state.attention_count();
    if attn > 0 {
        h += SECTION_PAD_Y + (attn as f32) * ROW_H + DIVIDER;
    }

    // Primary action (OPEN ASTROMECH)
    h += PRIMARY_WRAP_PAD_Y + PRIMARY_BTN_H;

    // Controls section (Pause voice + optional Kill switch / Re-arm)
    let controls = 1 + usize::from(state.active);
    h += DIVIDER + SECTION_PAD_Y + (controls as f32) * ROW_H;

    // Footer section (Check for updates + Quit astromech)
    h += DIVIDER + SECTION_PAD_Y + 2.0 * ROW_H;

    h
}

/// Layout constants of the corner callout card, shared between [`callout_height`] and the GPUI
/// rendering so the popup's bounds match its content.
pub mod callout_layout {
    pub const BORDER: f32 = 1.0;
    /// The Orange bar down the card's left edge.
    pub const ACCENT: f32 = 2.0;
    pub const PAD_X: f32 = 12.0;
    pub const PAD_Y: f32 = 10.0;
    pub const GAP: f32 = 4.0;
    /// The caps line: `ROUTE · STOP 3 OF 12`, or a notice's category.
    pub const TOP_H: f32 = 14.0;
    /// The next stop's system.
    pub const MAIN_H: f32 = 24.0;
    /// The copied note and leg distance, and each line of a notice's text.
    pub const LINE_H: f32 = 18.0;
    /// A notice's text is at most this many lines; the card keeps room for them.
    pub const NOTICE_LINES: usize = 2;
}

/// Exact logical height of the corner callout card for `card`, in px.
pub fn callout_height(card: &CalloutCard) -> f32 {
    use callout_layout::*;
    let frame = BORDER * 2.0 + PAD_Y * 2.0 + TOP_H + GAP;
    match card {
        CalloutCard::RouteArrival { .. } => frame + MAIN_H + if card.has_secondary_line() { GAP + LINE_H } else { 0.0 },
        CalloutCard::Notice { .. } => frame + NOTICE_LINES as f32 * LINE_H,
    }
}

/// The logical-pixel `(x, y)` origin of the corner callout card: [`CALLOUT_INSET`] in from the
/// top and right edges of a monitor's physical work area `(work_left, work_top, work_right)` at
/// DPI scale factor `scale = dpi / 96.0`. Logical, as [`popover_logical_origin`] explains, so a
/// scaled display never falls back to GPUI's centred `1536x1095` window.
pub fn callout_logical_origin(work_left: i32, work_top: i32, work_right: i32, scale: f32) -> (f32, f32) {
    let s = if scale.is_finite() && scale > 0.0 { scale } else { 1.0 };
    let left = work_left as f32 / s;
    let x = (work_right as f32 / s - CALLOUT_WIDTH - CALLOUT_INSET).max(left);
    (x, work_top as f32 / s + CALLOUT_INSET)
}

/// Computes the logical-pixel `(x, y)` origin for a GPUI `WindowKind::PopUp` tray popover of
/// size `(pop_w, pop_h)` anchored to physical click coordinates `(click_x, click_y)` inside a
/// Win32 monitor's physical work area `(work_left, work_top, work_right, work_bottom)` at DPI
/// scale factor `scale = dpi / 96.0`.
///
/// Converting physical coordinates to logical coordinates before passing `WindowBounds` to GPUI
/// ensures GPUI's `WindowsDisplay::check_given_bounds` always sees the popup on-monitor on
/// scaled displays (125% / 150% / 200%) and never falls back to `1536x1095`
/// (`architecture.md` Assumption 4).
pub fn popover_logical_origin(
    click_x: i32,
    click_y: i32,
    work_left: i32,
    work_top: i32,
    work_right: i32,
    work_bottom: i32,
    scale: f32,
    pop_w: f32,
    pop_h: f32,
) -> (f32, f32) {
    let s = if scale.is_finite() && scale > 0.0 { scale } else { 1.0 };
    let wl = work_left as f32 / s;
    let wt = work_top as f32 / s;
    let wr = work_right as f32 / s;
    let wb = work_bottom as f32 / s;
    let cx = click_x as f32 / s;
    let cy = click_y as f32 / s;

    let min_x = wl + WORK_AREA_MARGIN;
    let max_x = (wr - pop_w - WORK_AREA_MARGIN).max(min_x);
    let x = (cx - pop_w / 2.0).clamp(min_x, max_x);

    let min_y = wt + WORK_AREA_MARGIN;
    let max_y = (wb - pop_h - WORK_AREA_MARGIN).max(min_y);
    let mid_y = (wt + wb) / 2.0;

    // If click is in the lower half (standard bottom taskbar or overflow tray), anchor above the
    // click / work-area bottom; if in the upper half (top taskbar), anchor below the click / top.
    let raw_y = if cy >= mid_y { cy - pop_h - WORK_AREA_MARGIN } else { cy + WORK_AREA_MARGIN };
    let y = raw_y.clamp(min_y, max_y);

    (x, y)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn idle_state() -> PopoverState {
        PopoverState {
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
        }
    }

    fn route_card() -> CalloutCard {
        CalloutCard::RouteArrival {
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
        }
    }

    #[test]
    fn protocol_commands_and_events_round_trip() {
        let mut st = idle_state();
        st.status = StatusIndicator::Active { detail: Some("Voice ready".into()) };
        st.elite_running = true;
        st.system = Some("Sol".into());
        st.ship = Some("Krait MkII".into());
        st.route = Some(RouteSummary { next_system: "Alpha Centauri".into(), stop_number: 2, total_stops: 10 });
        st.crash = true;
        st.setup = Some("Finish setup: push-to-talk not set…".into());
        st.update_ready = Some("Restart to update to 1.2.3".into());
        st.active = true;

        let cmds = [
            HudCmd::Init { core_pid: Some(9876), game_window: Some("Elite - Dangerous (CLIENT)".into()) },
            HudCmd::Init { core_pid: None, game_window: None },
            HudCmd::ShowPopover { anchor: PopoverAnchor { x: 1850, y: 1060 }, state: st.clone() },
            HudCmd::UpdatePopover { state: st },
            HudCmd::HidePopover,
            HudCmd::ShowCallout { card: route_card() },
            HudCmd::ShowCallout {
                card: CalloutCard::Notice { category: CalloutCategory::Mining, text: "Platinum 34%.".into() },
            },
            HudCmd::HideCallout,
            HudCmd::Quit,
        ];
        for cmd in cmds {
            let json = serde_json::to_string(&cmd).unwrap();
            let parsed: HudCmd = serde_json::from_str(&json).unwrap();
            assert_eq!(parsed, cmd);
        }
        assert_eq!(
            serde_json::from_str::<HudCmd>(r#"{"cmd":"init"}"#).unwrap(),
            HudCmd::Init { core_pid: None, game_window: None }
        );

        let events = [
            HudEvent::Ready { pid: 4242 },
            HudEvent::PopoverShown { x: 1612.0, y: 690.0, width: 300.0, height: 340.0 },
            HudEvent::PopoverHidden { reason: DismissReason::Escape },
            HudEvent::CalloutShown { x: 1556, y: 24, width: 340, height: 86 },
            HudEvent::CalloutHidden,
            HudEvent::Action { id: "open".into() },
            HudEvent::Unavailable { reason: "D3D11 init failed".into() },
        ];
        for ev in events {
            let json = serde_json::to_string(&ev).unwrap();
            let parsed: HudEvent = serde_json::from_str(&json).unwrap();
            assert_eq!(parsed, ev);
        }
    }

    #[test]
    fn height_grows_strictly_with_optional_sections() {
        let base = idle_state();
        let h_base = popover_height(&base);

        let mut with_ship = base.clone();
        with_ship.elite_running = true;
        with_ship.system = Some("Sol".into());
        assert!(popover_height(&with_ship) > h_base);

        let mut with_route = with_ship.clone();
        with_route.route = Some(RouteSummary { next_system: "Sirius".into(), stop_number: 1, total_stops: 4 });
        assert!(popover_height(&with_route) > popover_height(&with_ship));

        let mut with_attn = with_route.clone();
        with_attn.crash = true;
        with_attn.setup = Some("Finish setup: push-to-talk not set…".into());
        with_attn.update_ready = Some("Restart to update to 1.2.3".into());
        with_attn.active = true;
        assert!(popover_height(&with_attn) > popover_height(&with_route));
    }

    #[test]
    fn popover_anchor_clamps_inside_work_area_across_dpi_and_taskbar_edges() {
        let h = 280.0;
        // 1. 100% DPI 1920x1080, bottom taskbar (work bottom = 1040), click bottom-right tray.
        let (x, y) = popover_logical_origin(1850, 1060, 0, 0, 1920, 1040, 1.0, POPOVER_WIDTH, h);
        assert_eq!(x, 1920.0 - POPOVER_WIDTH - WORK_AREA_MARGIN);
        assert_eq!(y, 1040.0 - h - WORK_AREA_MARGIN);

        // 2. 150% DPI 2560x1440, bottom taskbar (work bottom = 1380), click bottom-right tray.
        let scale = 1.5;
        let (x, y) = popover_logical_origin(2480, 1410, 0, 0, 2560, 1380, scale, POPOVER_WIDTH, h);
        let work_w = 2560.0 / scale;
        let work_h = 1380.0 / scale;
        assert!((x - (work_w - POPOVER_WIDTH - WORK_AREA_MARGIN)).abs() < 0.01);
        assert!((y - (work_h - h - WORK_AREA_MARGIN)).abs() < 0.01);
        // Physical center must remain inside [0..2560, 0..1380] so GPUI never falls back to 1536x1095.
        let phys_cx = (x + POPOVER_WIDTH / 2.0) * scale;
        let phys_cy = (y + h / 2.0) * scale;
        assert!((0.0..2560.0).contains(&phys_cx), "phys_cx={phys_cx}");
        assert!((0.0..1380.0).contains(&phys_cy), "phys_cy={phys_cy}");

        // 3. Top taskbar (work top = 40), click top-right tray.
        let (x, y) = popover_logical_origin(1850, 20, 0, 40, 1920, 1080, 1.0, POPOVER_WIDTH, h);
        assert_eq!(x, 1920.0 - POPOVER_WIDTH - WORK_AREA_MARGIN);
        assert_eq!(y, 40.0 + WORK_AREA_MARGIN);

        // 4. Negative-coordinate left monitor [-1920..0, 0..1040] at 100% DPI.
        let (x, y) = popover_logical_origin(-100, 1060, -1920, 0, 0, 1040, 1.0, POPOVER_WIDTH, h);
        assert_eq!(x, 0.0 - POPOVER_WIDTH - WORK_AREA_MARGIN);
        assert_eq!(y, 1040.0 - h - WORK_AREA_MARGIN);

        // 5. Negative-coordinate left monitor [-2560..0, 0..1400] at 150% DPI: verify physical
        //    center (`center * display.scale_factor`) lands on the left monitor for GPUI's
        //    `WindowsDisplay::check_given_bounds` once `display_id` selects that HMONITOR.
        let (x, y) = popover_logical_origin(-120, 1420, -2560, 0, 0, 1400, 1.5, POPOVER_WIDTH, h);
        let phys_cx = (x + POPOVER_WIDTH / 2.0) * 1.5;
        let phys_cy = (y + h / 2.0) * 1.5;
        assert!((-2560.0..0.0).contains(&phys_cx), "phys_cx={phys_cx}");
        assert!((0.0..1400.0).contains(&phys_cy), "phys_cy={phys_cy}");

        // 6. Invalid/zero scale falls back safely to 1.0.
        let (x, y) = popover_logical_origin(1850, 1060, 0, 0, 1920, 1040, 0.0, POPOVER_WIDTH, h);
        assert_eq!(x, 1920.0 - POPOVER_WIDTH - WORK_AREA_MARGIN);
        assert_eq!(y, 1040.0 - h - WORK_AREA_MARGIN);
    }

    #[test]
    fn the_callout_card_is_as_tall_as_its_lines() {
        // Border 2 + padding 20 + caps line 14 + gap 4 = 40, then the lines of each card.
        assert_eq!(callout_height(&route_card()), 40.0 + 24.0 + 4.0 + 18.0);
        let CalloutCard::RouteArrival { stop_index, total_stops, next_system, .. } = route_card() else {
            unreachable!()
        };
        let bare = CalloutCard::RouteArrival {
            stop_index,
            total_stops,
            remaining_jumps: None,
            next_system,
            scoopable: None,
            neutron: false,
            refuel: false,
            off_route: false,
            copied: false,
            leg_ly: None,
        };
        assert_eq!(callout_height(&bare), 40.0 + 24.0, "no copied note and no distance: no third line");
        let notice = CalloutCard::Notice { category: CalloutCategory::Docking, text: "Pad at seven, middle.".into() };
        assert_eq!(callout_height(&notice), 40.0 + 2.0 * 18.0);
    }

    #[test]
    fn the_callout_card_sits_inset_from_the_top_right_of_the_work_area() {
        // 100%: 1920x1080 with a bottom taskbar.
        assert_eq!(callout_logical_origin(0, 0, 1920, 1.0), (1920.0 - 340.0 - 24.0, 24.0));
        // 150% on 2560x1440: logical bounds whose physical centre stays on the monitor, so GPUI
        // never falls back to its centred 1536x1095 window.
        let (x, y) = callout_logical_origin(0, 0, 2560, 1.5);
        assert!((x - (2560.0 / 1.5 - 364.0)).abs() < 0.01 && y == 24.0, "{x} {y}");
        assert!((0.0..2560.0).contains(&((x + CALLOUT_WIDTH / 2.0) * 1.5)));
        // A second monitor to the left at 125%, with a top taskbar 40 px high.
        let (x, y) = callout_logical_origin(-2560, 40, 0, 1.25);
        assert_eq!((x, y), (-364.0, 40.0 / 1.25 + 24.0));
        assert!((-2560.0..0.0).contains(&((x + CALLOUT_WIDTH / 2.0) * 1.25)));
        // A work area narrower than the card keeps the card's left edge on it.
        assert_eq!(callout_logical_origin(100, 0, 400, 1.0).0, 100.0);
        // A scale that isn't one counts as 100%.
        assert_eq!(callout_logical_origin(0, 0, 1920, 0.0), (1556.0, 24.0));
    }
}
