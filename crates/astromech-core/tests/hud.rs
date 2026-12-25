//! Integration tests for `astromech_core::hud::HudSupervisor` against a real child process
//! (`fake-hud`, mirroring `tests/window.rs`), covering handshake, popover lifecycle, action
//! dispatch, missing-exe fallback, D3D11 init failure fallback, handshake timeout, simulated
//! GPU device-loss abort containment, and hung-quit cleanup.
#![allow(clippy::disallowed_methods)] // tests are exempt for now (astromech-c7lc)

use astromech_core::hud::{HudConfig, HudStatus, HudSupervisor};
use astromech_core::tray::Id;
use astromech_hud::{CalloutCard, CalloutCategory, PopoverAnchor, PopoverState, StatusIndicator};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex};
use std::time::Duration;

const LIMIT: Duration = Duration::from_secs(30);

fn sample_state(check_label: &str) -> PopoverState {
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
        check_label: check_label.into(),
        check_enabled: true,
    }
}

fn notice() -> CalloutCard {
    CalloutCard::Notice { category: CalloutCategory::Docking, text: "Pad at seven, middle.".into() }
}

struct Harness {
    sup: HudSupervisor,
    actions: Receiver<Id>,
    unavailable: Arc<Mutex<Vec<String>>>,
}

fn harness(dir: &Path, program: PathBuf, args: &[&str], handshake_timeout: Duration, quit_grace: Duration) -> Harness {
    let (action_tx, actions) = mpsc::channel();
    let unavailable: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let u = unavailable.clone();
    let sup = HudSupervisor::new(HudConfig {
        program,
        args: args.iter().map(|s| s.to_string()).collect(),
        log: dir.join("logs").join("astromech-hud.log"),
        game_window: Some("Elite - Dangerous (CLIENT)".into()),
        handshake_timeout,
        quit_grace,
        on_action: Arc::new(move |id| {
            let _ = action_tx.send(id);
        }),
        on_unavailable: Arc::new(move |reason| u.lock().unwrap().push(reason)),
    });
    Harness { sup, actions, unavailable }
}

fn fake_hud_exe() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_fake-hud"))
}

fn wait_status(sup: &HudSupervisor, what: &str, pred: impl Fn(&HudStatus) -> bool) -> HudStatus {
    let (st, ok) = sup.wait(LIMIT, pred);
    assert!(ok, "timed out waiting for {what}; status={st:?}");
    st
}

#[test]
fn handshake_show_update_action_and_clean_quit() {
    let dir = tempfile::tempdir().unwrap();
    let h = harness(dir.path(), fake_hud_exe(), &[], LIMIT, LIMIT);
    assert!(!h.sup.show_callout(&notice()), "no card before the helper is up");

    let pid = h.sup.start().unwrap();
    assert!(pid > 0);
    assert!(h.sup.is_ready());
    assert!(!h.sup.popover_open());
    assert!(h.unavailable.lock().unwrap().is_empty());

    // The corner card: shown, replaced in place, hidden.
    assert!(h.sup.show_callout(&notice()));
    wait_status(&h.sup, "callout shown", |s| matches!(s, HudStatus::Ready { callout_open: true, .. }));
    assert!(h.sup.show_callout(&notice()));
    h.sup.hide_callout();
    wait_status(&h.sup, "callout hidden", |s| matches!(s, HudStatus::Ready { callout_open: false, .. }));

    // Show popover, update in place, then hide.
    h.sup.show_popover(PopoverAnchor { x: 1850, y: 1060 }, sample_state("Check for updates")).unwrap();
    wait_status(&h.sup, "popover open", |s| matches!(s, HudStatus::Ready { popover_open: true, .. }));
    h.sup.update_popover(sample_state("Checking…"));
    h.sup.hide_popover();
    wait_status(&h.sup, "popover hidden", |s| matches!(s, HudStatus::Ready { popover_open: false, .. }));

    // Show popover and click an action -> core receives tray::Id and popover closes.
    h.sup.show_popover(PopoverAnchor { x: 1850, y: 1060 }, sample_state("trigger:pause")).unwrap();
    assert_eq!(h.actions.recv_timeout(LIMIT).unwrap(), Id::Pause);
    wait_status(&h.sup, "action dismissed popover", |s| matches!(s, HudStatus::Ready { popover_open: false, .. }));

    // Clean shutdown leaves no unavailable fallback triggered.
    h.sup.close();
    assert_eq!(h.sup.status(), HudStatus::Stopped);
    assert!(h.unavailable.lock().unwrap().is_empty());

    let log = std::fs::read_to_string(dir.path().join("logs").join("astromech-hud.log")).unwrap();
    let expected_init =
        format!(r#""cmd":"init","core_pid":{},"game_window":"Elite - Dangerous (CLIENT)""#, std::process::id());
    assert!(log.contains(&expected_init), "{log}");
    let card = r#""cmd":"show_callout","card":{"card":"notice","category":"docking","text":"Pad at seven, middle."}"#;
    assert_eq!(log.matches(card).count(), 2, "{log}");
    assert!(log.contains(r#""cmd":"hide_callout""#), "{log}");
    assert!(log.contains(r#""cmd":"show_popover""#), "{log}");
    assert!(log.contains(r#""cmd":"update_popover""#), "{log}");
    assert!(log.contains(r#""cmd":"hide_popover""#), "{log}");
    assert!(log.contains(r#""cmd":"quit""#), "{log}");
}

#[test]
fn missing_helper_triggers_native_menu_fallback_without_aborting() {
    let dir = tempfile::tempdir().unwrap();
    let missing = dir.path().join("missing-astromech-hud");
    let h = harness(dir.path(), missing, &[], LIMIT, LIMIT);

    let err = h.sup.start().unwrap_err();
    assert!(err.contains("missing"), "{err}");
    assert!(!h.sup.is_ready());
    assert!(matches!(h.sup.status(), HudStatus::Unavailable { .. }));
    assert_eq!(h.unavailable.lock().unwrap().len(), 1);
}

#[test]
fn d3d11_init_failure_triggers_fallback_cleanly() {
    let dir = tempfile::tempdir().unwrap();
    // 1. Fail on startup Init.
    let h = harness(dir.path(), fake_hud_exe(), &["--fail-init"], LIMIT, LIMIT);
    let err = h.sup.start().unwrap_err();
    assert!(err.contains("D3D11"), "{err}");
    assert_eq!(h.unavailable.lock().unwrap().len(), 1);

    // 2. Fail on first ShowPopover GPU attach.
    let dir2 = tempfile::tempdir().unwrap();
    let h2 = harness(dir2.path(), fake_hud_exe(), &[], LIMIT, LIMIT);
    h2.sup.start().unwrap();
    h2.sup.show_popover(PopoverAnchor { x: 100, y: 100 }, sample_state("gpu_fail")).unwrap();
    wait_status(&h2.sup, "unavailable after gpu_fail", |s| matches!(s, HudStatus::Unavailable { .. }));
    assert_eq!(h2.unavailable.lock().unwrap().len(), 1);
}

#[test]
fn handshake_timeout_kills_hung_helper_and_falls_back() {
    let dir = tempfile::tempdir().unwrap();
    let h = harness(dir.path(), fake_hud_exe(), &["--hang-init"], Duration::from_millis(150), LIMIT);
    let err = h.sup.start().unwrap_err();
    assert!(err.contains("timed out"), "{err}");
    assert!(matches!(h.sup.status(), HudStatus::Unavailable { .. }));
    assert_eq!(h.unavailable.lock().unwrap().len(), 1);
}

#[test]
fn simulated_gpu_device_loss_abort_is_contained_and_falls_back() {
    let dir = tempfile::tempdir().unwrap();
    let h = harness(dir.path(), fake_hud_exe(), &[], LIMIT, LIMIT);
    h.sup.start().unwrap();

    // Child aborts immediately (mirroring gpui_platform_windows WndProc FFI abort on device loss).
    h.sup.show_popover(PopoverAnchor { x: 400, y: 400 }, sample_state("abort")).unwrap();
    let st = wait_status(&h.sup, "abort containment fallback", |s| matches!(s, HudStatus::Unavailable { .. }));
    match st {
        HudStatus::Unavailable { reason } => assert!(reason.contains("exited unexpectedly"), "{reason}"),
        other => panic!("expected Unavailable, got {other:?}"),
    }
    // Fallback callback fires exactly once, and parent process is completely unaffected.
    assert_eq!(h.unavailable.lock().unwrap().len(), 1);
    assert!(h.sup.show_popover(PopoverAnchor { x: 400, y: 400 }, sample_state("Check for updates")).is_err());
}

#[test]
fn hung_helper_is_terminated_after_quit_grace() {
    let dir = tempfile::tempdir().unwrap();
    let h = harness(dir.path(), fake_hud_exe(), &[], LIMIT, Duration::from_millis(100));
    h.sup.start().unwrap();
    h.sup.show_popover(PopoverAnchor { x: 100, y: 100 }, sample_state("hang_quit")).unwrap();
    wait_status(&h.sup, "popover open before hung quit", |s| matches!(s, HudStatus::Ready { popover_open: true, .. }));
    h.sup.close();
    assert_eq!(h.sup.status(), HudStatus::Stopped);
}

/// Real Windows GPUI 0.3 proof (run on Windows CI after building `astromech-hud --features gpui`):
/// verifies (1) normal `HudSupervisor` lifecycle with the real `astromech-hud.exe` on WARP, and
/// (2) GPU device-loss abort containment (`--test-abort-on-show`) where the GPUI child aborts
/// while `astromech-core`'s supervisor and Raw Input survive and trigger native menu fallback.
#[cfg(windows)]
#[test]
#[ignore = "requires built Windows GPUI astromech-hud.exe (run in CI Windows job)"]
fn real_gpui_hud_lifecycle_and_device_loss_abort_containment() {
    let hud_exe = std::env::var_os("ASTROMECH_HUD_EXE")
        .map(PathBuf::from)
        .expect("set ASTROMECH_HUD_EXE to target/<profile>/astromech-hud.exe");
    assert!(hud_exe.is_file(), "missing {}", hud_exe.display());

    // 1. Normal lifecycle with real GPUI astromech-hud.exe on WARP.
    let dir = tempfile::tempdir().unwrap();
    let h = harness(dir.path(), hud_exe.clone(), &[], Duration::from_secs(15), Duration::from_secs(5));
    let pid = h.sup.start().expect("real astromech-hud.exe failed Ready handshake");
    assert!(pid > 0);
    h.sup.show_popover(PopoverAnchor { x: 600, y: 500 }, sample_state("Check for updates")).unwrap();
    wait_status(&h.sup, "real GPUI popover open", |s| matches!(s, HudStatus::Ready { popover_open: true, .. }));
    h.sup.update_popover(sample_state("Checking…"));
    h.sup.hide_popover();
    wait_status(&h.sup, "real GPUI popover hidden", |s| matches!(s, HudStatus::Ready { popover_open: false, .. }));
    // The corner card, drawn by the real helper: shown, replaced in place, hidden.
    assert!(h.sup.show_callout(&notice()));
    wait_status(&h.sup, "real GPUI callout shown", |s| matches!(s, HudStatus::Ready { callout_open: true, .. }));
    assert!(h.sup.show_callout(&notice()));
    h.sup.hide_callout();
    wait_status(&h.sup, "real GPUI callout hidden", |s| matches!(s, HudStatus::Ready { callout_open: false, .. }));
    h.sup.close();
    assert_eq!(h.sup.status(), HudStatus::Stopped);
    assert!(h.unavailable.lock().unwrap().is_empty());

    // 2. Simulated GPU device-loss abort: GPUI child aborts after opening on WARP; parent core
    //    (and its Raw Input subscription) stays alive and triggers native menu fallback.
    let raw_sub = astromech_input::listen::source::subscribe();
    assert!(raw_sub.status.starts_with("Raw Input: ok"), "parent Raw Input failed: {}", raw_sub.status);

    let dir2 = tempfile::tempdir().unwrap();
    let h2 = harness(dir2.path(), hud_exe, &["--test-abort-on-show"], Duration::from_secs(15), Duration::from_secs(5));
    h2.sup.start().expect("abort-test astromech-hud.exe failed Ready handshake");
    h2.sup.show_popover(PopoverAnchor { x: 600, y: 500 }, sample_state("Check for updates")).unwrap();
    let st = wait_status(&h2.sup, "real GPUI abort fallback", |s| matches!(s, HudStatus::Unavailable { .. }));
    match st {
        HudStatus::Unavailable { reason } => assert!(reason.contains("exited unexpectedly"), "{reason}"),
        other => panic!("expected Unavailable after real GPUI abort, got {other:?}"),
    }
    assert_eq!(h2.unavailable.lock().unwrap().len(), 1);
    drop(raw_sub);
}
