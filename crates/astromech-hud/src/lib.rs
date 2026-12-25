//! # astromech-hud
//!
//! Supervised native GPUI 0.3 helper for astromech (`astromech-hud.exe`), isolated from
//! `astromech-core.exe` so a D3D11 init failure or GPU driver reset (`DXGI_ERROR_DEVICE_REMOVED`)
//! can never abort push-to-talk, the kill switch, Raw Input, or the HTTP server
//! (mission `astromech-p6lu`, decision Fork 6).
//!
//! The library target exports the pure-Rust stdin/stdout JSON-line protocol ([`protocol`]) and
//! `DESIGN.md` visual tokens ([`theme`]) with zero GPU or platform dependencies, so
//! `astromech-core` can supervise `astromech-hud.exe` while remaining 100% GPU-free.

pub mod protocol;
pub mod theme;

pub use protocol::{
    callout_height, callout_logical_origin, popover_height, popover_logical_origin, CalloutCard, CalloutCategory,
    DismissReason, HudCmd, HudEvent, PopoverAnchor, PopoverState, RouteSummary, StatusIndicator, CALLOUT_INSET,
    CALLOUT_WIDTH, EXE, POPOVER_WIDTH,
};
