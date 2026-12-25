---
schema: atelier.item
schema_version: 3
id: astromech-2mfo
title: "Enabler: verify GPUI 0.3 on Windows WARP, cargo-deny, device-loss containment, Raw Input, and click-through popups"
status: approved
mission: astromech-p6lu
labels:
- enabler
priority: high
blocked_by: []
implementers:
- thread:delegated-task:command%3Amcp%3A77f9c02d-5bc9-4c92-a889-c55aa3210361%3Adelegate-task%3Aimpl-astromech-2mfo-r1
ready: null
trivial: null
caused_by: null
created_at: 2026-12-25T06:23:27.673Z
---

## Goal

Prove every GPUI platform assumption in `.atelier/missions/astromech-p6lu/architecture.md`
before Phase 2 builds on it: `gpui` 0.3.0 + `tray-icon` compatibility with `rust-toolchain.toml`
and `deny.toml` (audited with the GPUI feature explicitly enabled), Linux headless gating,
Windows CI (software WARP) rendering, D3D11 init-failure / device-loss containment so the kill
switch can never abort on a driver reset, Raw Input coexistence, and real click-through +
non-activating popup behaviour against `mockgame.exe`.

## Ready for review

- [x] A small probe crate/module pins `gpui` 0.3.0 and `tray-icon` (not `gpui-tray`, which
  targets `gpui` 0.2.2) behind an opt-in Cargo feature so default `--workspace` builds on Linux
  pull zero GPU/display/GTK libraries.
- [x] `cargo deny --features <gpui-feature> --target x86_64-pc-windows-msvc check` (explicitly
  excluding `astromech-voice`'s GPL `sherpa` feature, and not relying on `all-features = false`
  which skips opt-in features) passes with zero copyleft or unapproved licence exceptions; CI
  runs this check on every push.
- [x] On GitHub Actions `windows-latest` (Microsoft Basic Render Driver / software WARP), the
  probe builds on `x86_64-pc-windows-msvc` and runs automated checks verifying and recording in
  `architecture.md` and `decisions.md`:
  1. **D3D11 init + WARP + teardown:** `QuitMode::Explicit` GPUI initializes cleanly on WARP,
     opens and closes a `WindowKind::PopUp` transparent window cleanly with Saira font (recording
     whether variable `font-stretch` or bundled static Semi Condensed + `tnum` is used), and
     reports idle windowless and post-close private working set (MB).
  2. **Device-loss / graphics-init containment:** Documents what `gpui_platform_windows` 0.3.0
     does on graphics init failure and D3D11 device removal (`DXGI_ERROR_DEVICE_REMOVED`) and
     decides containment in `decisions.md` Fork 6 (verified safe in-process recovery/fallback
     OR isolating GPUI into a lightweight supervised helper `astromech-hud.exe` so
     `astromech-core.exe` holding PTT and the kill switch stays 100% GPU-free and never aborts
     on a driver reset).
  3. **Raw Input coexistence:** Starting `astromech-input::listen::source` alongside GPUI still
     delivers background keyboard/mouse/HID Raw Input while `mockgame.exe` has focus.
  4. **Behavioural focus & click-through:** Opening a transparent popup styled for click-through
     (`WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_NOACTIVATE | WS_EX_TOPMOST` or verified
     equivalent with GPUI's `WS_EX_NOREDIRECTIONBITMAP`) over `mockgame.exe` leaves
     `mockgame.exe` as the foreground window **and** a synthetic mouse click at the popup's
     screen coordinates lands in `mockgame.exe`.
- [x] The probe executable is uploaded as a Windows CI workflow artifact with a short README so
  Sumeet can run a 10-minute FreeSync/VRR check beside Elite (Borderless) before
  `astromech-4kli` starts.
- [x] Explicit stop gate recorded: if `gpui` 0.3.0 fails `rust-toolchain.toml`, `cargo-deny`,
  or Windows WARP compatibility, record the finding in `decisions.md` and escalate Phase 2 to
  Sumeet without blocking Phase 1 (`astromech-0enr`).

## Scope

In: GPUI 0.3 + `tray-icon` pinning, explicit-feature `cargo-deny`, Linux headless gating,
Windows CI (WARP) probe for D3D11/device-loss/Raw Input/focus/click-through/memory, CI probe
artifact, and updating `architecture.md` / `decisions.md`.

Out: removing Tauri (`astromech-0enr`), building the full tray popover (`astromech-swgv`),
building the Electron shell (`astromech-g5ba`), or VR OpenVR texture export.

## Context

Runs in parallel with Phase 1 (`astromech-ydr6`) and de-risks all Phase 2 assumptions before
`astromech-swgv` and `astromech-4kli` start.

## Report

### What changed
- Added `crates/astromech-gpui-probe` (`gpui-probe` binary) pinning `gpui = "=0.3.0"`,
  `gpui_platform = "=0.3.0"`, and `tray-icon = "0.29"` (`default-features = false`) under
  `[target.'cfg(windows)'.dependencies]` behind the opt-in `gpui` Cargo feature. Default
  `--workspace` builds on Linux pull zero dependencies for `astromech-gpui-probe` (no GPU,
  display, or GTK libraries).
- Bundled static `wdth=87.5` (`wght=400/500/600`, 82 KB each, OFL-1.1) Saira Semi Condensed TTF
  instances from Google Fonts' 2020 v2 `Saira[wdth,wght].ttf` with `OS/2.usWidthClass=5`,
  OpenType WWS bit `0x0100`, and `nameID 21/22` `"Saira Semi Condensed"` so
  `gpui_platform_windows::direct_write`'s hardcoded `DWRITE_FONT_STRETCH_NORMAL` lookup matches
  all 3 weights cleanly with working OpenType `tnum`. Credited in `NOTICE.md`.
- Extended `crates/astromech-mockgame/src/main.rs` to log `WM_LBUTTONDOWN` (`click button=left
  x=... y=...`) in `keys.log` so click-through can be verified behaviourally against `mockgame.exe`.
- Updated `rust-toolchain.toml` from stable `1.99.0` (Oct 2026) to current stable `1.101.0`
  (Dec 2026) because `gpui-macros 0.3.0` uses `str::trim_prefix` (stabilized after `1.99.0`),
  and fixed the single new `clippy::unnecessary_lazy_evaluations` warning in
  `crates/astromech-ship/src/lib.rs:288`.
- Added `RUSTSEC-2026-0192` (`ttf-parser 0.25.1` unmaintained via `gpui 0.3.0`, no known
  vulnerability) to `deny.toml` and added `cargo deny --features astromech-gpui-probe/gpui
  --target x86_64-pc-windows-msvc check` to `.github/workflows/ci.yml` and
  `.github/workflows/gpui-probe.yml`. Zero copyleft crates and zero licence exceptions.
- Added `.github/workflows/gpui-probe.yml` running clippy, release build, automated WARP
  verification (`gpui-probe.exe --ci --mockgame mockgame.exe`), and uploading the
  `gpui-probe-windows-x64` artifact (`gpui-probe.exe`, `README.md`, `SAIRA-OFL.txt`,
  `gpui-probe-report.txt`) for Sumeet's FreeSync/VRR check beside Elite (Borderless).
- Recorded all observed Windows WARP findings, font findings, stop-gate clearance, and the
  Fork 6 containment decision in `.atelier/missions/astromech-p6lu/architecture.md` and
  `.atelier/missions/astromech-p6lu/decisions.md`.

### Windows CI WARP & full CI verification evidence (post-`main` merge)
- **Full `CI` (`ci.yml`, `workflow_dispatch` on synced head `58674030`):** https://github.com/brewer-corp/astromech/actions/runs/51757648902 (Linux + Windows MSVC + Tauri build/clippy)
- **`GPUI Windows WARP probe` (`gpui-probe.yml`, `workflow_dispatch` on synced head `58674030`):** https://github.com/brewer-corp/astromech/actions/runs/51757652128 (all steps passed)
- **Uploaded artifact:** `gpui-probe-windows-x64` (`4,867,069` bytes, artifact ID `17837524952`)
- **GPU & D3D11:** `Microsoft Basic Render Driver` (`Direct3D 11.1 feature level`,
  `WS_EX_NOREDIRECTIONBITMAP: true`), `tray-icon` 0.29 created cleanly alongside GPUI,
  `QuitMode::Explicit` survived popup close.
- **Typography:** `"Saira Semi Condensed"` loaded and resolved distinctly from `.SystemUIFont`
  across Regular (400), Medium (500), and SemiBold (600). Proportional digits (`tnum=0`) measured
  `26.00 px` (`"11111"`) vs `46.96 px` (`"88888"`) at `16 px`; tabular digits (`tnum=1`) snapped
  both to `44.08 px` (`tnum_equal_width: true`).
- **Private Working Set (`PROCESS_MEMORY_COUNTERS_EX2`, run `51757652128`):**
  - Before GPUI: `1.38 MB` PWS (`9.57 MB` WS)
  - Idle windowless (`WindowingRequest::Headless`, GPU detached): `2.54 MB` PWS (`18.61 MB` WS)
  - Idle windowless (D3D11 + WARP attached): `3.04 MB` PWS (`21.44 MB` WS)
  - Popup open & painted: `8.76 MB` PWS (`34.23 MB` WS)
  - Post-close (GPU attached): `7.18 MB` PWS (`34.36 MB` WS)
  - Post-close (`WindowingRequest::Headless`, GPU detached): `5.68 MB` PWS (`30.96 MB` WS)
- **Raw Input coexistence:** `gpui_platform_windows 0.3.0` makes zero Raw Input calls;
  `astromech-input::listen::source` delivered `VK_F24` while GPUI + popup were open and
  `mockgame.exe` had focus.
- **Focus, click-through & composited paint (`1-olfr.1`, `1-olfr.2`):**
  - Scaled display coordinates (`1-olfr.1`): `top_right_logical_origin` and
    `centered_logical_origin` divide physical monitor coordinates by `GetDpiForMonitor` scale
    (`dpi / 96.0`), covered by unit test
    `top_right_corner_converts_physical_work_area_to_logical_at_150_percent_scale`.
  - Transparent `WindowKind::PopUp` with `WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_NOACTIVATE |
    WS_EX_TOPMOST` (preserving `WS_EX_NOREDIRECTIONBITMAP`, `used_set_layered_window_attributes:
    false`) covered `(400, 301)` over `mockgame.exe`, kept `mockgame.exe` foreground before/after
    open and after click, `WindowFromPoint` resolved to `mockgame.exe`, synthetic mouse click
    landed in `mockgame.exe` (`click button=left`), and GPUI received `0` clicks.
  - Pixel readback (`BitBlt(SRCCOPY | CAPTUREBLT)` over `mockgame.exe`'s `#183048` client area,
    sampling from `GetClientRect(popup_hwnd)` via `ClientToScreen`): `mock_bg_rgb = [24, 48, 72]`,
    `accent_bar_scan_rgb[0..4] = [[58, 39, 22], [255, 113, 0], [255, 113, 0], [13, 16, 20]]`
    (1 px Seam `#3a2716`, 2 px Orange `#ff7100` bar, Void `#0c0d0f` @ 92% blended over `#183048`),
    `card_body_rgb = [13, 16, 20]`. Proves DirectComposition paints per-pixel alpha while
    click-through **without** calling `SetLayeredWindowAttributes`.
- **Containment decision (Fork 6):** Isolate GPUI 0.3 in a lightweight supervised helper
  **`astromech-hud.exe`** so `astromech-core.exe` (PTT, kill switch, `SendInput`, Raw Input,
  native `tray-icon` fallback) remains 100% GPU-free and can never abort on `DXGI_ERROR_DEVICE_REMOVED`
  (`gpui_platform_windows` panics in `platform.rs:423`, `platform.rs:483`, and inside `WndProc`
  at `events.rs:1358`). Proven in CI: GPUI worker abort (`exit code -1073740791`) left the
  GPU-free parent alive and still receiving `VK_F24` Raw Input.
- **Stop gate:** Cleared (only required updating `rust-toolchain.toml` from `1.99.0` to current
  stable `1.101.0`; zero licence or WARP blockers).

### Shipped dependency version moves in `Cargo.lock` vs `main` (`1-olfr.3`)
Merged `main` (`8f6f60eb`) and re-resolved `Cargo.lock` from `main:Cargo.lock` via `cargo metadata`
(not `cargo update`). `tokio` (`1.54.2`), `mio`, and `axum` stayed unchanged. Shipped dependency
versions (`astromech-app --features window`, `astromech-shell`, `astromech-voice` on
`x86_64-pc-windows-msvc`) that moved relative to `main`:
- `icu_collections`: `2.3.0` → `2.4.0`
- `icu_locale_core`: `2.3.0` → `2.4.0`
- `icu_normalizer`: `2.3.0` → `2.4.0`
- `icu_normalizer_data`: `2.3.0` → `2.4.0`
- `icu_properties`: `2.3.0` → `2.4.0`
- `icu_properties_data`: `2.3.0` → `2.4.0`
- `icu_provider`: `2.3.1` → `2.4.0`
- `libc`: `0.2.190` → `0.2.192`
- `tinystr`: `0.8.4` → `0.8.5`
- `yoke`: `0.8.3` → `0.8.4`
- `zerovec`: `0.11.8` → `0.11.9`
- `zerovec-derive`: `0.11.6` → `0.11.7`

(Non-shipped/build-only lock moves: `toml 0.8.2 -> 0.8.23`, `toml_datetime 0.6.3 -> 0.6.11`,
`proc-macro-crate 2.0.2 -> 2.0.0`; all other additions are GPUI 0.3 / `tray-icon` 0.29
probe-feature crates not linked by shipped binaries.)

### Local checks run
- `cargo fmt --all -- --check` — pass
- `cargo clippy --workspace --all-targets --locked -- -D warnings` — pass
- `cargo test --workspace --locked` — pass
- `cargo deny check` — pass (`advisories ok, bans ok, licenses ok, sources ok`)
- `cargo deny --features astromech-gpui-probe/gpui --target x86_64-pc-windows-msvc check` — pass (`advisories ok, bans ok, licenses ok, sources ok`)
- `python3 scripts/check-deps.py` — pass (`dependency rules OK (34 workspace crates)`)

### Responses

- 1-olfr.1: fixed in b2f59d7ec7cae5c7bc6c59a4f98d78c2deedd7c9
- 1-olfr.2: fixed in b2f59d7ec7cae5c7bc6c59a4f98d78c2deedd7c9
- 1-olfr.3: fixed in b2f59d7ec7cae5c7bc6c59a4f98d78c2deedd7c9
