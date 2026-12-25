---
schema: atelier.item
schema_version: 3
id: astromech-swgv
title: Replace Tauri host with GPUI daemon and branded tray popover
status: open
mission: astromech-p6lu
labels:
- feature
priority: high
blocked_by:
- astromech-2mfo
- astromech-ydr6
- astromech-g5ba
implementers: []
ready: null
trivial: null
caused_by: null
created_at: 2026-12-25T06:23:37.075Z
---

## Goal

Replace `app/src-tauri` with a GPUI-hosted `astromech-app` (`astromech-core.exe`) daemon
(`QuitMode::Explicit`) that renders the branded GPUI tray popover specified in
`.atelier/missions/astromech-p6lu/design.md`, supervises the on-demand Electron window via
`astromech-g5ba`, streams Raw Input events to open UI clients over SSE, and removes every
Tauri and WebView2 dependency from the workspace and frontend.

## Ready for review

- [ ] `crates/astromech-app` builds `astromech-core.exe` (keeping the binary name, CLI flags,
  single-instance mutex `Local\astromech-core`, `Start with Windows` `--background`, and
  `astromech-shell.exe` forwarder contract) with GPUI gated behind a `desktop` (or `window`)
  feature so headless `--workspace` builds on Linux remain dependency-free.
- [ ] The GPUI tray popover implements every section and action in `design.md` (`ASTROMECH`
  header + live status, optional live ship/route context strip, attention rows for crash /
  unfinished setup / ready update, filled Orange `OPEN ASTROMECH` primary button, `Pause voice`
  toggle, `Kill switch` / `Re-arm` while active, `Check for updates`, `Quit`), styled to
  `DESIGN.md` tokens, anchored cleanly inside the display work area, and dismissing on outside
  click or `Esc`. Left-click on the tray icon opens/focuses Electron; right-click opens the
  popover.
- [ ] Raw Input presses reach open Electron/browser clients via the SSE `input` topic (starting
  the press-listener subscription only while at least one client is subscribed) without
  disturbing PTT or the kill switch while Elite/`mockgame.exe` is focused.
- [ ] All Tauri and WebView2 artefacts are deleted: `app/src-tauri`, `tauri` / `wry` / `tao` /
  `webview2-com` in `Cargo.toml` / `Cargo.lock`, `@tauri-apps/api` and `@tauri-apps/cli` in
  `app/package.json`, and the Tauri branch of `app/src/lib/transport.ts`.
- [ ] `scripts/check-deps.py`, `cargo deny check`, `cargo clippy`, `cargo test --workspace`,
  `pnpm check`, `pnpm lint`, and `pnpm test` pass with zero Tauri references remaining.

## Scope

In: GPUI daemon host, custom tray popover, Electron `Ui` wiring, SSE input-listener wiring,
and complete Tauri/WebView2 removal.

Out: in-flight corner callout popups (`astromech-4kli`), NSIS installer/updater/release CI
rewire (`astromech-0enr`), or SteamVR overlays.

## Context

Delivers the core architectural switch of mission `astromech-p6lu` (`no-tauri` and the tray
half of `gpui-daemon-and-surfaces`). Detailed checklist may be refined by the mission lead
once `astromech-2mfo`, `astromech-ydr6`, and `astromech-g5ba` land.
