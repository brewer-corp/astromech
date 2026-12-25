---
schema: atelier.item
schema_version: 3
id: astromech-g5ba
title: Build thin on-demand Electron desktop shell and stdin/stdout window supervisor
status: building
mission: astromech-p6lu
labels:
- feature
priority: high
blocked_by:
- astromech-ydr6
implementers:
- thread:delegated-task:command%3Amcp%3A77f9c02d-5bc9-4c92-a889-c55aa3210361%3Adelegate-task%3Aimpl-astromech-g5ba-r1
ready: null
trivial: null
caused_by: null
created_at: 2026-12-25T06:23:36.461Z
---

## Goal

Create the thin, pinned Electron window shell (`shell/`) that loads the Svelte app directly
from `astromech-core`'s localhost HTTP + SSE server, and build the Rust stdin/stdout JSON
supervisor that spawns, focuses (with `AllowSetForegroundWindow` across the 3-process chain),
routes, tracks `UiState` (`window`, `page`, `window_pid`), and cleanly tears down Electron on
demand so zero Chromium processes exist when the window is closed.

## Ready for review

- [ ] A minimal Electron shell package (`shell/`) communicates with the Rust supervisor over
  bidirectional stdin/stdout JSON lines (matching `astromech-voice-worker.exe`): receives
  `{"cmd": "init", "http_port", "token", "route", "debug_port"}` over stdin (token never in
  argv), handles `{"cmd": "focus", "route"}` (`win.restore(); win.show(); win.focus()` + route
  navigation) and `{"cmd": "quit"}`, and emits `ready` (with PID), `page_loaded` (route + ms),
  `route`, and `closed` events on stdout.
- [ ] Renderer security is locked down: `contextIsolation: true`, `nodeIntegration: false`,
  `sandbox: true`; preload exposes only `Object.freeze({ token })` on
  `window.__ASTROMECH_SHELL__`; `webContents.setWindowOpenHandler` denies popups and
  `will-navigate` blocks navigation outside `http://127.0.0.1:<http_port>`;
  `render-process-gone` logs and reloads (or exits cleanly on repeated crash so the supervisor
  can reopen).
- [ ] The window enforces `DESIGN.md`'s minimum size (`1100 × 700` logical px, refitted down to
  the display work area on smaller screens and on display/DPI changes, matching
  `app/src-tauri/src/window_size.rs`), dark Windows titlebar, and `--remote-debugging-port`
  forwarding when requested for CI smoke tests.
- [ ] Closing the window (`WM_CLOSE` / X) exits Electron cleanly with zero lingering
  Electron/Chromium child processes. Opening again while already open passes
  `AllowSetForegroundWindow` along the process chain (second-start → daemon → Electron) and
  focuses the existing window (verified by checking the Electron window becomes foreground).
- [ ] `UiState` exposes `window_pid: Option<u32>` alongside `window`, `tray`, and `page`, and
  the Rust supervisor detects unexpected Electron exit via stdout EOF so the daemon, tray,
  voice, and Raw Input keep running and the next Open respawns cleanly. Covered by automated
  supervisor protocol/lifecycle tests.
- [ ] Electron licence files (`LICENSE`, `LICENSES.chromium.html`) are wired to travel with
  the packaged `shell/` tree.

## Scope

In: `shell/` Electron package, preload bridge, navigation/crash hardening, window-size/DPI
rules, stdin/stdout JSON control protocol, `AllowSetForegroundWindow` chain, `UiState::window_pid`,
and Rust supervisor module + tests.

Out: deleting Tauri or cutting over CI/NSIS/updater (`astromech-0enr`), GPUI surfaces
(`astromech-swgv`, `astromech-4kli`), or rewriting Svelte screens.

## Context

Completes the Electron half of Phase 1 so `astromech-0enr` can switch `astromech-app`, CI,
packaging, and smoke harnesses cleanly in one atomic cutover.
