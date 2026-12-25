---
schema: atelier.item
schema_version: 3
id: astromech-g5ba
title: Build thin on-demand Electron desktop shell and stdin/stdout window supervisor
status: open
mission: astromech-p6lu
labels:
- feature
priority: high
blocked_by:
- astromech-ydr6
implementers: []
ready: null
trivial: null
caused_by: null
created_at: 2026-12-25T06:23:36.461Z
---

## Goal

Create the thin, pinned Electron window shell (`shell/`) that loads the Svelte app directly
from `astromech-core`'s localhost HTTP + SSE server, and build the Rust window supervisor that
spawns, focuses, routes, monitors, and cleanly tears down Electron on demand so zero Chromium
processes exist when the window is closed.

## Ready for review

- [ ] A minimal Electron shell package (`shell/`) opens a single `BrowserWindow` pointed at
  `astromech-core`'s `http://127.0.0.1:<http_port>/#/<route>`, receives `{ http_port, token,
  route }` without placing the token in process command-line arguments (e.g. via stdin JSON or
  private `core.json` read), and exposes a locked-down `contextBridge` preload
  (`contextIsolation: true`, `nodeIntegration: false`, `sandbox: true`).
- [ ] The window enforces `DESIGN.md`'s minimum size (`1100 × 700` logical px, refitted down to
  the display work area on smaller screens and on display/DPI changes, matching
  `app/src-tauri/src/window_size.rs`), dark Windows titlebar, external links delegated safely,
  `--remote-debugging-port=<PORT>` forwarding when requested for CI smoke tests, and logs/reports
  initial page load and active route so `ui_state` reports `{ window, page }` accurately.
- [ ] Closing the window (`WM_CLOSE` / X) exits the Electron process cleanly with zero lingering
  Chromium/Electron child processes; clicking "Open" or a second start while already open focuses
  the existing window and navigates to the requested route without spawning a second window.
- [ ] A Rust supervisor module (behind `Ui` or callable by the future GPUI host) manages
  spawning, single-window focus/route dispatch, crash detection (detecting unexpected Electron
  exit and allowing clean reopen), and clean shutdown on daemon `quit`, with automated unit /
  integration tests.

## Scope

In: the Electron shell (`shell/`), preload bridge, window-size/DPI rules, CDP port plumbing,
and the Rust Electron process supervisor.

Out: removing Tauri (`astromech-swgv`), GPUI tray/HUD surfaces, NSIS installer packaging
(`astromech-0enr`), or rewriting any Svelte page.

## Context

Owes mission `astromech-p6lu` the `electron-window-lifecycle` foundation so `astromech-swgv`
can swap out Tauri in one clean step with a working full desktop window ready behind it.
Detailed checklist may be refined by the mission lead after `astromech-ydr6` lands.
