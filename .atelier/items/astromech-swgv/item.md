---
schema: atelier.item
schema_version: 3
id: astromech-swgv
title: Add GPUI branded tray popover with GPU device-loss containment
status: approved
mission: astromech-p6lu
labels:
- feature
priority: high
blocked_by:
- astromech-2mfo
- astromech-0enr
implementers:
- thread:delegated-task:command%3Amcp%3Ad2162865-aa44-472a-966f-04895168620e%3Adelegate-task%3Aimpl-astromech-swgv-r1
ready: null
trivial: null
caused_by: null
created_at: 2026-12-25T06:23:37.075Z
---

## Goal

Layer GPUI 0.3 onto the Tauri-free daemon (using the D3D11 device-loss containment model proven
in `astromech-2mfo`—either verified in-process recovery/fallback or a supervised native GPUI
helper `astromech-hud.exe` so a GPU driver reset can never abort PTT or the kill switch) and
deliver the branded GPUI tray popover specified in `.atelier/missions/astromech-p6lu/design.md`.

## Ready for review

- [x] `crates/astromech-app` (or the supervised GPUI helper if `astromech-2mfo` selected process
  isolation) integrates `gpui` 0.3.0 behind the `window` / `gpui` feature (default Linux
  `--workspace` builds stay headless), and CI runs `cargo deny --features <gpui-feature>
  --target x86_64-pc-windows-msvc check` on every push.
- [x] Right-clicking the `tray-icon` icon opens the branded GPUI `WindowKind::PopUp` tray
  popover styled to `design.md` and `DESIGN.md` (`ASTROMECH` header + live status, optional
  live ship/route context strip, attention rows for crash / unfinished setup / ready update,
  filled Orange `OPEN ASTROMECH` primary button, `Pause voice` toggle, `Kill switch` / `Re-arm`
  while active, `Check for updates`, `Quit`), anchored cleanly inside the display work area and
  dismissing on outside click, `Esc`, or action click. Left-clicking the tray icon opens or
  focuses the Electron window.
- [x] GPU containment guarantee holds: if D3D11 initialization fails or a device reset occurs,
  `astromech-core.exe` (voice, PTT, kill switch, `SendInput`, HTTP server, Electron supervisor)
  does **not** abort, and the tray falls back to the native `tray-icon` menu so the app stays
  operable.
- [x] `scripts/app_cost.py`, `scripts/onboarding_smoke.py`, `scripts/upgrade_smoke.py`,
  `scripts/check-deps.py`, `cargo test --workspace`, and Windows CI all pass (including updated
  packaging/updater manifests if a supervised `astromech-hud.exe` helper was added).

## Scope

In: GPUI 0.3 integration with verified device-loss containment, branded tray popover UI, native
fallback path, and CI/packaging updates for any GPUI feature/helper binary.

Out: in-flight corner callout popups (`astromech-4kli`), SteamVR overlays, or changing the 25
Svelte screens.

## Context

First Phase 2 delivery item for `astromech-p6lu`. Lead refines exact module/helper structure
once `astromech-2mfo` records its device-loss containment finding.

## Report

### What changed

- **Supervised GPUI 0.3 helper (`crates/astromech-hud`, binary `astromech-hud.exe`):**
  - Follows `decisions.md` Fork 6 process isolation: `astromech-core.exe` remains 100% GPU-free
    while `astromech-hud.exe` renders GPUI 0.3 behind an opt-in Windows-only `gpui` feature (so
    default Linux `--workspace` builds and `astromech-core` pull zero GPU/display libraries).
  - Pure-Rust stdin/stdout JSON-line wire protocol (`crates/astromech-hud/src/protocol.rs`)
    shared by `astromech-core::hud` and `astromech-hud.exe`, mirroring
    `crates/astromech-core/src/window.rs` and extensible for `astromech-4kli` corner callouts.
  - Branded GPUI `WindowKind::PopUp` tray popover (`crates/astromech-hud/src/win.rs`) styled to
    `design.md §1` and `DESIGN.md`: `300 px` logical width, deterministic auto-height, `0 px`
    square corners, `1 px` Seam (`#3a2716`) border on Void (`#0c0d0f`), bundled static Saira
    Semi Condensed (`wght=400/500/600` + OpenType `tnum`, `OFL.txt`, reproducible fontTools
    generator in `scripts/gen-saira-fonts.py`, credited in `NOTICE.md`).
  - Layout: Hull (`#1a1310`) header strip with `1 px` Orange (`#ff7100`) bottom hairline,
    `ASTROMECH` wordmark + compact live status indicator (`Waiting for Elite`, `Starting voice…`,
    `Active · Voice ready`, `Paused`, `Kill switch on`, `Voice tester`, `Voice failed`); optional
    Hull live context strip (current system & ship + `Next: <system>` in Orange Lit `#ffa04a`
    with tabular `<n> of <N>`); optional attention block (`Save diagnostics…` with Alarm Red
    `#f0412e` `!`, `Finish setup: …` with Orange `!`, `Restart to update to <ver>` in Orange);
    single filled Orange `OPEN ASTROMECH` primary button; Controls (`Pause voice` / `Resume
    voice`, optional `Kill switch` / `Re-arm` while active); Footer (`Check for updates` / busy
    disabled state, `Quit astromech`).
  - DPI-safe anchoring (`popover_logical_origin` converting Win32 physical click coordinates and
    `rcWork` via `GetDpiForMonitor / 96.0` so scaled displays never hit GPUI's `1536×1095`
    fallback), foreground handoff via `AllowSetForegroundWindow(hud_pid)` before `ShowPopover`,
    dismissal on outside click (blur), `Esc`, or action click, and idle GPU detach back to
    `WindowingRequest::Headless` (`400 ms` after hide) under `QuitMode::Explicit`.
- **Supervisor, tray integration, and native fallback (`crates/astromech-core/src/{hud,tray,route,update}.rs`, `crates/astromech-app/src/{host,tray}.rs`):**
  - `HudSupervisor` manages `astromech-hud.exe` lifecycle, handshake, `AllowSetForegroundWindow`
    handoff, live `UpdatePopover` pushes, clean `Quit` shutdown, and automatic fallback to the
    native dark Win32 `tray-icon` menu if `astromech-hud.exe` is missing, fails D3D11 init,
    times out on handshake, or aborts unexpectedly (including GPU device-loss abort).
  - Left-clicking the tray icon hides any open popover and opens/focuses the Electron window;
    right-clicking opens the GPUI popover (or uses the native `tray-icon` menu when fallback is
    active). Both paths execute the same `Tray::execute` action handler.
- **Packaging, updater, CI, and smoke/cost suites:**
  - Included `astromech-hud.exe` in `scripts/stage-install.py`, `scripts/pack-update.py` (in
    both full `zip` and slim `core_zip`), `scripts/test_pack_update.py`, `installer/astromech.nsi`
    (`StopApp` + uninstall), `crates/astromech-core/src/update.rs` (`LOCKED_EXES`),
    `scripts/upgrade_smoke.py`, `scripts/check-deps.py`, `scripts/app_cost.py` /
    `scripts/test_app_cost.py` (tracking `astromech-hud.exe` CPU/memory and verifying 0 HUD and
    0 Electron processes remain after `--quit`), and `.github/workflows/{ci,release,app-cost}.yml`.

### Verification

- **Local checks (Linux):**
  - `cargo fmt --all -- --check` — pass
  - `cargo clippy --workspace --all-targets --locked -- -D warnings` — pass
  - `cargo test --workspace --locked` — pass (including 4 `astromech-hud` protocol/geometry tests,
    6 `crates/astromech-core/tests/hud.rs` supervisor/fallback/containment tests against `fake-hud`,
    7 `tray` tests, and 13 `update` tests)
  - `cargo deny check` — `advisories ok, bans ok, licenses ok, sources ok`
  - `cargo deny --features astromech-hud/gpui,astromech-gpui-probe/gpui,astromech-app/window --target x86_64-pc-windows-msvc check` — `advisories ok, bans ok, licenses ok, sources ok`
  - `python3 scripts/check-deps.py` — `dependency rules OK (35 workspace crates, 809 packages, no Tauri)`
  - `python3 scripts/check-guide.py` — `checked 23 guide pages: 0 problem(s)`
  - `python3 scripts/test_app_cost.py` — 26 tests OK
  - `python3 scripts/test_pack_update.py` — 5 tests OK
- **GitHub Actions (real Linux & Windows runners, commit `b69feac5`):**
  - **CI** (Linux + Windows): https://github.com/brewer-corp/astromech/actions/runs/51790629793 — **SUCCESS**
    - `astromech-hud.exe --ci-self-test` on Windows WARP: verified `300×423` full popover pixel
      readback (`orange=9111`, `hull=27757`, `seam=2655`, `void=81664`), Saira Semi Condensed,
      `UpdatePopover`, `Esc` dismissal, synthetic click on `OPEN ASTROMECH` → `Action { id: "open" }`,
      and clean detach to `WindowingRequest::Headless`.
    - `real_gpui_hud_lifecycle_and_device_loss_abort_containment` on Windows WARP: verified real
      `astromech-hud.exe` lifecycle through `HudSupervisor` and verified `--test-abort-on-show`
      child abort leaves `astromech-core` and Raw Input alive while triggering native menu fallback.
  - **App window cost** (Windows release): https://github.com/brewer-corp/astromech/actions/runs/51790631184 — **SUCCESS**
    - Windowless (`--background`): `0` Electron shell processes, `2` processes (`astromech-core.exe`
      + `astromech-hud.exe`), `7.3 MB` mean / `8.7 MB` max USS, `0.06%` idle CPU (`0.13%` open).
    - Median window open: `0.30 s`; quit with window open: `exit code 0`, `shell_left = []`,
      `hud_left = []`; tray icon `rect` across all 7 checks.
  - **Release build dry-run** (Windows installer + smoke + upgrade, no publish): https://github.com/brewer-corp/astromech/actions/runs/51790632447 — **SUCCESS**
    - Silent install/uninstall smoke test verified `astromech-hud.exe` installed and exited on `--quit`.
    - `onboarding_smoke.py`: **PASS** (`24.43 s` install to verified gear-down, budget `300 s`,
      all 24 pages opened, kill switch verified open & closed).
    - `app_cost.py --checks-only` against installed app: **PASS**.
    - `upgrade_smoke.py` from `v1.0.0-alpha.6`: **PASS** across updater full zip (`174.7 MB`),
      updater slim `core_zip` (`23.5 MB`, containing `astromech-hud.exe` while leaving Electron
      unchanged), NSIS installer over both `v1.0.0-alpha.6` and running new build, and clean
      silent uninstall.
- **Round-1 conditional approval fixes (`cfc89e23`):**
  - `1-enqd.1`: `monitor_work_area_and_scale` now returns `Option<DisplayId>` constructed as
    `DisplayId::new(monitor as usize as u64)` (matching `gpui_platform_windows 0.3.0`'s
    `WindowsDisplay::display_id_for_monitor`) and passes `display_id` in `popover_window_options`,
    with a mixed-DPI secondary-monitor unit test in `crates/astromech-hud/src/protocol.rs`.
  - `1-enqd.2`: `HudCmd::Init` now carries `core_pid: Option<u32>` (populated by
    `HudSupervisor::start()` and asserted in `crates/astromech-core/tests/hud.rs`), and
    `astromech-hud.exe` calls `AllowSetForegroundWindow(core_pid)` before emitting
    `HudEvent::Action` so `OPEN ASTROMECH` / attention actions pass foreground rights through to
    `astromech-core.exe` → `shell/astromech-window.exe`.
  - **CI on fixed commit `cfc89e23`** (Linux + Windows, including WARP self-test `300×423`
    `orange=9111 hull=27757 seam=2655 void=81664` and
    `real_gpui_hud_lifecycle_and_device_loss_abort_containment`):
    https://github.com/brewer-corp/astromech/actions/runs/51796423542 — **SUCCESS**

### Responses

- 1-enqd.1: fixed in cfc89e23602cb3f3dc8184e2a27273f84da27af4
- 1-enqd.2: fixed in cfc89e23602cb3f3dc8184e2a27273f84da27af4
