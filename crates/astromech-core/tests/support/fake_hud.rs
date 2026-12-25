//! Stand-in for `astromech-hud.exe`, started by `tests/hud.rs` to test `astromech_core::hud`
//! deterministically without a GPU or display server.
//!
//! Modes (selected via argv):
//! - default: normal handshake (`Ready`), answers `ShowPopover` / `UpdatePopover` / `HidePopover` /
//!   `ShowCallout` / `HideCallout` / `Quit`. Special `check_label` values on `ShowPopover` trigger deterministic scenarios:
//!   - `"trigger:<id>"` emits `Action { id }` and `PopoverHidden { reason: Action }`
//!   - `"blur"` emits `PopoverHidden { reason: Blur }`
//!   - `"esc"` emits `PopoverHidden { reason: Escape }`
//!   - `"gpu_fail"` emits `Unavailable { reason: "D3D11 init failed" }`
//!   - `"abort"` aborts the process immediately (simulating GPU device-loss WndProc abort)
//!   - `"hang_quit"` ignores `Quit` so the supervisor's quit-grace termination path is tested
//! - `--hang-init`: never replies to `Init` (tests handshake timeout fallback)
//! - `--fail-init`: immediately emits `Unavailable` on `Init` and exits 1

use astromech_hud::{DismissReason, HudCmd, HudEvent};
use std::io::{BufRead, Write};

fn emit(ev: &HudEvent) {
    let mut out = std::io::stdout().lock();
    writeln!(out, "{}", serde_json::to_string(ev).unwrap()).and_then(|()| out.flush()).unwrap();
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    eprintln!("argv {args:?}");

    let hang_init = args.iter().any(|a| a == "--hang-init");
    let fail_init = args.iter().any(|a| a == "--fail-init");

    let mut lines = std::io::stdin().lock().lines();
    let mut next = move || -> Option<HudCmd> {
        let line = lines.next()?.ok()?;
        eprintln!("got {line}");
        serde_json::from_str(&line).ok()
    };

    let Some(HudCmd::Init { .. }) = next() else {
        std::process::exit(2);
    };

    if hang_init {
        loop {
            std::thread::park();
        }
    }
    if fail_init {
        emit(&HudEvent::Unavailable { reason: "simulated D3D11 init failure".into() });
        std::process::exit(1);
    }

    // Include non-JSON noise before a real event, matching Chromium/GPUI stdout resilience.
    println!("non-json diagnostic line");
    emit(&HudEvent::Ready { pid: std::process::id() });

    let mut hang_on_quit = false;
    while let Some(cmd) = next() {
        match cmd {
            HudCmd::Init { .. } => emit(&HudEvent::Ready { pid: std::process::id() }),
            HudCmd::ShowPopover { anchor, state } => {
                if state.check_label == "gpu_fail" {
                    emit(&HudEvent::Unavailable { reason: "simulated D3D11 init failed on show".into() });
                    continue;
                }
                if state.check_label == "abort" {
                    emit(&HudEvent::PopoverShown {
                        x: anchor.x as f32,
                        y: anchor.y as f32,
                        width: 300.0,
                        height: 220.0,
                    });
                    std::process::abort();
                }
                if state.check_label == "hang_quit" {
                    hang_on_quit = true;
                }
                emit(&HudEvent::PopoverShown { x: anchor.x as f32, y: anchor.y as f32, width: 300.0, height: 220.0 });
                if let Some(id) = state.check_label.strip_prefix("trigger:") {
                    emit(&HudEvent::Action { id: id.to_string() });
                    emit(&HudEvent::PopoverHidden { reason: DismissReason::Action });
                } else if state.check_label == "blur" {
                    emit(&HudEvent::PopoverHidden { reason: DismissReason::Blur });
                } else if state.check_label == "esc" {
                    emit(&HudEvent::PopoverHidden { reason: DismissReason::Escape });
                }
            }
            HudCmd::UpdatePopover { .. } => {}
            HudCmd::HidePopover => emit(&HudEvent::PopoverHidden { reason: DismissReason::Requested }),
            HudCmd::ShowCallout { .. } => emit(&HudEvent::CalloutShown { x: 1556, y: 24, width: 340, height: 86 }),
            HudCmd::HideCallout => emit(&HudEvent::CalloutHidden),
            HudCmd::Quit => {
                if hang_on_quit {
                    loop {
                        std::thread::park();
                    }
                }
                std::process::exit(0);
            }
        }
    }
}
