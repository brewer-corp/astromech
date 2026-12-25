---
schema: atelier.item
schema_version: 3
id: astromech-swgv
title: Add GPUI branded tray popover with GPU device-loss containment
status: building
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

- [ ] `crates/astromech-app` (or the supervised GPUI helper if `astromech-2mfo` selected process
  isolation) integrates `gpui` 0.3.0 behind the `window` / `gpui` feature (default Linux
  `--workspace` builds stay headless), and CI runs `cargo deny --features <gpui-feature>
  --target x86_64-pc-windows-msvc check` on every push.
- [ ] Right-clicking the `tray-icon` icon opens the branded GPUI `WindowKind::PopUp` tray
  popover styled to `design.md` and `DESIGN.md` (`ASTROMECH` header + live status, optional
  live ship/route context strip, attention rows for crash / unfinished setup / ready update,
  filled Orange `OPEN ASTROMECH` primary button, `Pause voice` toggle, `Kill switch` / `Re-arm`
  while active, `Check for updates`, `Quit`), anchored cleanly inside the display work area and
  dismissing on outside click, `Esc`, or action click. Left-clicking the tray icon opens or
  focuses the Electron window.
- [ ] GPU containment guarantee holds: if D3D11 initialization fails or a device reset occurs,
  `astromech-core.exe` (voice, PTT, kill switch, `SendInput`, HTTP server, Electron supervisor)
  does **not** abort, and the tray falls back to the native `tray-icon` menu so the app stays
  operable.
- [ ] `scripts/app_cost.py`, `scripts/onboarding_smoke.py`, `scripts/upgrade_smoke.py`,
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
