---
schema: atelier.item
schema_version: 3
id: astromech-2mfo
title: "Enabler: verify GPUI 0.3 on Windows WARP, cargo-deny, device-loss containment, Raw Input, and click-through popups"
status: open
mission: astromech-p6lu
labels:
- enabler
priority: high
blocked_by: []
implementers: []
ready: null
trivial: null
caused_by: null
created_at: 2026-12-25T06:23:27.673Z
---

## Goal

Prove every GPUI platform assumption in `.atelier/missions/astromech-p6lu/architecture.md`
before Tauri is touched: standalone `gpui` + tray dependency compatibility with `deny.toml`
and Rust 1.90+, Linux headless builds staying completely free of GPU/display libraries, and
Windows coexistence with `astromech-input`'s background Raw Input (`RIDEV_INPUTSINK`) and
non-activating click-through popup windows.

## Ready for review

- [ ] A small workspace crate (or feature-gated module, e.g. `crates/astromech-gpui-probe` or a
  minimal `crates/astromech-daemon` skeleton) pins the exact standalone `gpui` and tray crate
  (`gpui-tray` or `tray-icon`, recording the choice in `decisions.md`) behind an opt-in Cargo
  feature so default `--workspace` builds on Linux pull zero GPU/display/GTK libraries.
- [ ] `cargo deny check` passes with no copyleft or unapproved licence exceptions; any needed
  permissive font/transitive notes are documented in `deny.toml` and `architecture.md`.
- [ ] `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`,
  and `cargo test --workspace --locked` pass on Linux and Windows CI, and the GPUI feature
  compiles cleanly on Windows MSVC (`x86_64-pc-windows-msvc`).
- [ ] On Windows, a probe or integration test verifies and records in `architecture.md`:
  1. Starting `astromech-input::listen::source` alongside GPUI's event loop still receives
     background keyboard/mouse/HID Raw Input while another window (`mockgame.exe`) has focus,
     documenting any required startup ordering.
  2. Opening a `WindowKind::PopUp` + `WindowBackgroundAppearance::Transparent` window with
     `WS_EX_NOACTIVATE | WS_EX_TOPMOST | WS_EX_TRANSPARENT` renders with Saira (recording
     whether variable `font-stretch` or static Semi Condensed + `tnum` is used) and does not
     steal foreground focus from `mockgame.exe`.
  3. Idle private working set (MB) of a windowless `QuitMode::Explicit` GPUI process is
     measured and recorded in `architecture.md`.

## Scope

In: dependency pinning, `deny.toml` check, Linux headless gating, Windows Raw Input / focus /
font / memory verification, and updating `architecture.md` with verified contracts.

Out: removing Tauri, building the full tray popover UI, building the Electron shell, or
changing production installers.

## Context

De-risks all four GPUI assumptions in `.atelier/missions/astromech-p6lu/architecture.md` so
Items `astromech-swgv` and `astromech-4kli` build on verified Win32/GPUI facts rather than
discovering incompatibilities mid-migration.
