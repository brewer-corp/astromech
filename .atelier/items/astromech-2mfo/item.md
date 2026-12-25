---
schema: atelier.item
schema_version: 3
id: astromech-2mfo
title: "Enabler: verify GPUI 0.3 on Windows WARP, cargo-deny, device-loss containment, Raw Input, and click-through popups"
status: building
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

- [ ] A small probe crate/module pins `gpui` 0.3.0 and `tray-icon` (not `gpui-tray`, which
  targets `gpui` 0.2.2) behind an opt-in Cargo feature so default `--workspace` builds on Linux
  pull zero GPU/display/GTK libraries.
- [ ] `cargo deny --features <gpui-feature> --target x86_64-pc-windows-msvc check` (explicitly
  excluding `astromech-voice`'s GPL `sherpa` feature, and not relying on `all-features = false`
  which skips opt-in features) passes with zero copyleft or unapproved licence exceptions; CI
  runs this check on every push.
- [ ] On GitHub Actions `windows-latest` (Microsoft Basic Render Driver / software WARP), the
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
- [ ] The probe executable is uploaded as a Windows CI workflow artifact with a short README so
  Sumeet can run a 10-minute FreeSync/VRR check beside Elite (Borderless) before
  `astromech-4kli` starts.
- [ ] Explicit stop gate recorded: if `gpui` 0.3.0 fails `rust-toolchain.toml`, `cargo-deny`,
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
