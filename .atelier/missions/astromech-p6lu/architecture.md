# Architecture — astromech-p6lu

Codebase-verified contracts, seam ownership, walking skeleton, assumptions, and hotspots for
replacing Tauri with a GPUI-capable Rust daemon and an on-demand Electron window.

---

## Target Process & Component Model

```
┌──────────────────────────────────────────────────────────────────────┐
│ astromech-core.exe  (always-on daemon; Phase 1: tray-icon,           │
│                      Phase 2: + GPUI popover & corner popups, OR     │
│                      GPUI isolated in supervised astromech-hud.exe   │
│                      if astromech-2mfo finds in-process D3D11 loss   │
│                      cannot be contained without aborting core)      │
│                                                                      │
│  ├── astromech-core     journal/Status, gamewatch, session, route,   │
│  │                      voice, callouts, updater, autostart, single- │
│  │                      instance mutex (Local\astromech-core),       │
│  │                      embedded axum HTTP + SSE server (127.0.0.1)  │
│  ├── astromech-api      Registry (Exposure::Window / Local), State,  │
│  │                      control.rs (legacy TCP for CLI/world)        │
│  ├── astromech-input    Raw Input RIDEV_INPUTSINK (PTT, kill switch, │
│  │                      opt-in SSE input feed) + SendInput executor  │
│  └── crates/astromech-app (bin `astromech-core`, `window` feature)   │
│       ├── Tray (`tray-icon`; Phase 2 adds GPUI custom popover)       │
│       ├── Phase 2: GPUI corner callout popup (click-through, no-act) │
│       └── Electron window supervisor (stdin/stdout JSON pipe)        │
└──────────┬─────────────────────────────────────┬─────────────────────┘
           │ stdin/stdout JSON                   │ stdin/stdout JSON +
           │ (supervised child)                  │ localhost HTTP + SSE
           ▼                                     ▼
 astromech-voice-worker.exe       shell/astromech-window.exe (Electron)
 (GPL-3.0 static sherpa-onnx;     (spawned on demand; exits on WM_CLOSE;
  unchanged)                       0 MB RAM / 0 GPU while closed)
```

---

## Verified Existing Seams (Main @ `40ae6594`, `v1.0.0-alpha.6`)

1. **`astromech-core::app::Ui` trait** (`crates/astromech-core/src/app.rs:41-54`):
   `refresh()`, `open_window(route)`, `window_open()`, `state() -> UiState`, `quit()`.
   `UiState` is extended with `window_pid: Option<u32>` so Windows smoke/cost scripts can
   locate and `WM_CLOSE` the Electron `"astromech"` HWND cleanly. Phase 2 adds a structured
   callout popup sink (`CalloutCard`) on `Ui` or `Boundaries` so unit and world tests verify
   emitted cards without GPUI.
2. **`astromech-core::tray` model** (`crates/astromech-core/src/tray.rs`):
   Already pure data (`Menu`, `Shape`, `Id`, `Item`, `read(&Core)`). Phase 1 renders it via
   `tray-icon` (reusing the 175-line logic from `app/src-tauri/src/tray.rs`); Phase 2 renders
   the same `Menu` plus live ship/route summary in the GPUI tray popover (keeping the native
   menu as GPU-unavailable fallback).
3. **`astromech-api::Registry` & `control`** (`crates/astromech-api/src/control.rs`):
   `reg.dispatch_then(&control::window_request(cmd, args), &progress)` enforces
   `Exposure::Window` vs `Exposure::Local`, catches panics via `catch_unwind`, streams
   progress, and runs `after_reply`. `Endpoint` (`core.json`) adds `#[serde(default)] pub
   http_port: Option<u16>` (and world stdout `Contact` adds `http_port: u16`) while keeping
   legacy TCP `control.rs` working for `--quit`, single-instance, and world clients.
4. **Crate dependency rules (`scripts/check-deps.py:21`) & build order (`ci.yml`):**
   - `astromech-api` must NEVER depend on `astromech-input`, `astromech-policy`, or
     `astromech-core`. Therefore the `axum` HTTP + SSE server lives in `astromech-core` (e.g.
     `crates/astromech-core/src/http.rs`, injecting `Arc<Registry>` and an input-subscriber
     callback) so `astromech-api` stays sync and dependency-clean.
   - `TOP = "astromech-app"` moves from `app/src-tauri` to `crates/astromech-app` (preserving
     package name `astromech-app`, binary name `astromech-core`, and all six integration tests
     from `app/src-tauri/tests/`).
   - **Cargo feature naming (one consistent name everywhere):** `crates/astromech-app` keeps
     `window` (Phase 1: `tray-icon` + embedded Svelte assets via `embed-assets`; Phase 2: adds
     `gpui` behind `window` or a `gpui` feature enabled by `window`), while default features
     remain headless so `cargo clippy --workspace` and `cargo test --workspace` on Linux
     require neither prebuilt `app/dist/` nor GPU/display libraries.
   - **Graceful `tokio`/HTTP shutdown:** `HttpServer::drop` sends a `oneshot` shutdown signal
     and joins its `tokio` runtime thread cleanly so parallel `world_mode.rs` tests never leak
     sockets or block temp-dir cleanup.
5. **Frontend transport seam** (`app/src/lib/transport.ts`, `app/src/main.ts`, `app/src/lib/bridge.ts`):
   Selection precedence:
   1. `setTransport(...)` test override (Vitest)
   2. Vite dev bridge (`import.meta.env.DEV && VITE_ASTROMECH_BRIDGE`)
   3. Daemon HTTP + SSE (`window.__ASTROMECH_SHELL__` present — Electron preload or Playwright
      `addInitScript` in journeys)
   4. Browser preview (`VITE_PREVIEW` or `DEV` without bridge/shell)
   5. Tauri (`inTauri()`, deleted in `astromech-0enr`).
   Three Vitest browser tests (`proxy.browser.test.ts`, `staleTauri.browser.test.ts`,
   `tauriFailure.browser.test.ts`) currently mock `@tauri-apps/api/*`; `astromech-0enr` migrates
   them onto the HTTP+SSE transport before deleting `@tauri-apps/api`.
6. **Shipped `v1.0.0-alpha.6` updater (Verified — closes old Assumption 5):**
   `crates/astromech-core/src/update.rs` at `40ae6594` already extracts (`extract_zip:313`) and
   copies (`copy_payload`/`copy_dir:341`) subdirectories recursively, skipping only top-level
   `data`. However, `scripts/pack-update.py` flattens paths (`name = p.name`), `Manifest`
   reads only `{ version, notes, zip, sha256, url }`, `LOCKED_EXES` (`update.rs:495`) lists
   only `astromech-shell.exe`, `astromech-voice-worker.exe`, and `astromech-core.exe`, and
   `scripts/upgrade_smoke.py` currently targets two-process `v1.0.0-alpha.4`. All four are
   addressed in `astromech-0enr` per `decisions.md` Fork 5.
7. **Callouts & routes (`callouts.rs`, `route.rs`):**
   - `callouts.rs:284-314` currently routes `channels.notification` to `WindowsNotifier`
     (spawning `powershell.exe` for WinRT toasts). In `astromech-4kli`, GPUI corner popups
     supersede `WindowsNotifier` on desktop builds (headless/disabled uses `LogNotifier`) so
     there are never duplicate desktop popups.
   - `route.rs:15-21` marks galaxy-map routes with `route.from_game()`; `astromech-4kli`
     suppresses route-arrival GPUI popups for `from_game()` routes to obey `AGENTS.md`'s
     HUD non-duplication rule.

---

## Wire Contracts

### 1. Localhost HTTP + SSE API (`crates/astromech-core/src/http.rs`)
- **Bind:** `127.0.0.1:0` only. Never `0.0.0.0`.
- **Auth & CSRF guard on `/api/*`:**
  1. `Host` matches `127.0.0.1:<port>`, `localhost:<port>`, or `[::1]:<port>`.
  2. `Authorization: Bearer <token>` matches `core.json` token (constant-time compare).
  3. On `POST /api/call`: `Content-Type: application/json` + same-origin `Sec-Fetch-Site`
     (when present) or matching `Origin: http://<host>`.
- **Routes:**
  - `POST /api/call` — `{ "cmd": string, "args"?: any }` → `200 application/x-ndjson`
    (`{"progress": V}\n` … then `{"ok": true, "value": V}\n` or `{"ok": false, "error": ...}\n`),
    always stamped `Origin::AppWindow` (refusing `Exposure::Local`).
  - `GET /api/events?topics=<csv>` — `200 text/event-stream` (`fetch`-based client sends
    `Authorization: Bearer <token>`, never in URL). Topics: `route`, `status`, `callout`, and
    opt-in `input` (Raw Input press-listener thread runs only while `input` subscriber count >
    0).
  - `GET /*` — serves `app/dist/` (embedded when compiled with `embed-assets`, else from
    `--assets-dir`), with CSP `default-src 'self'; connect-src 'self'; style-src 'self'
    'unsafe-inline'`.

### 2. Rust Supervisor ↔ Electron Main Process (stdin/stdout JSON lines)
Mirrors `astromech-voice-worker.exe`:
- **Daemon → Electron (stdin):**
  - `{"cmd": "init", "http_port": u16, "token": string, "route": string?, "debug_port": u16?}`
    (token never appears in process argv).
  - `{"cmd": "focus", "route": string?}` — daemon calls `AllowSetForegroundWindow(electron_pid)`
    first (and a second `astromech-core.exe` start calls `AllowSetForegroundWindow(daemon_pid)`
    before calling `open_window`); Electron runs `win.restore(); win.show(); win.focus()` and
    forwards `route` to the renderer.
  - `{"cmd": "quit"}` — closes window and exits Electron cleanly.
- **Electron → Daemon (stdout):**
  - `{"event": "ready", "pid": u32}`
  - `{"event": "page_loaded", "route": string?, "ms": u64}` (daemon logs `window: page loaded
    <ms> ms after start` for `scripts/app_cost.py`).
  - `{"event": "route", "page": string?}` (updates `UiState::page`).
  - `{"event": "closed"}` (clean close); unexpected stdout EOF = crash detected, clears window
    handle so next `open_window` respawns cleanly.
- **Electron renderer hardening:**
  - `contextIsolation: true`, `nodeIntegration: false`, `sandbox: true`; preload exposes only
    `Object.freeze({ token })` on `window.__ASTROMECH_SHELL__`.
  - `webContents.setWindowOpenHandler` denies all popups; `will-navigate` blocks any navigation
    outside `http://127.0.0.1:<http_port>`.
  - `render-process-gone` logs the reason and reloads (or exits cleanly on repeated crash so
    the supervisor can reopen).

### 3. Structured Callout Popup Seam (Phase 2, `astromech-4kli`)
```rust
pub enum CalloutCard {
    RouteArrival {
        stop_index: usize,
        total_stops: usize,
        remaining_jumps: Option<u32>,
        next_system: String,
        scoopable: Option<bool>,
        neutron: bool,
        refuel: bool,
        off_route: bool,
        copied: bool,
        leg_ly: Option<f64>,
    },
    Notice {
        category: &'static str,
        text: String,
    },
}
```
Delivered through a sink on `Ui` / `Boundaries` so unit and world tests assert exact emitted
cards deterministically without GPUI.

---

## Explicit Assumptions (verified in `astromech-2mfo`)

1. **Assumption:** `gpui` 0.3.0 + `tray-icon` compile on `rust-toolchain.toml` (`1.99.0`,
   `x86_64-pc-windows-msvc`), pass `cargo deny --features <gpui-feature> --target
   x86_64-pc-windows-msvc check` (all licences in `deny.toml`'s permissive allowlist), and
   initialize D3D11 + DirectWrite on GitHub Actions `windows-latest` (Microsoft Basic Render
   Driver / software WARP).
   - *Verified by:* `astromech-2mfo` on Windows CI.
2. **Assumption:** `gpui_platform_windows` 0.3.0 never registers Raw Input (`WM_INPUT`), so
   `astromech-input::listen::source` works unchanged alongside GPUI while `mockgame.exe` has
   focus.
   - *Verified by:* `astromech-2mfo` Windows probe test.
3. **Assumption:** D3D11 init failure or device removal (`DXGI_ERROR_DEVICE_REMOVED`) either
   can be contained safely in-process without panicking `astromech-core.exe`, **or** GPUI
   surfaces must be isolated into a small supervised native helper process
   (`astromech-hud.exe`) so a GPU driver reset can never abort PTT or the kill switch.
   - *Verified by:* `astromech-2mfo` (records the chosen containment in `decisions.md` before
     `astromech-swgv` starts).
4. **Assumption:** Applying `WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_NOACTIVATE |
   WS_EX_TOPMOST` (compatible with GPUI's `WS_EX_NOREDIRECTIONBITMAP`) to a GPUI
   `WindowKind::PopUp` transparent window renders Saira cleanly (variable `font-stretch` or
   bundled static Semi Condensed + `tnum`), does not steal foreground focus from
   `mockgame.exe`, and passes mouse clicks at the card's coordinates through to `mockgame.exe`.
   - *Verified by:* `astromech-2mfo` Windows probe test (behavioural click + foreground check),
     plus probe exe published as CI artifact for Sumeet's early FreeSync/VRR check beside Elite.

---

## Shared Hotspot Files & Coordination

- `Cargo.toml`, `Cargo.lock`, `deny.toml` — touched by `astromech-ydr6`, `astromech-2mfo`,
  `astromech-0enr`, `astromech-swgv` (keep WIP = 1 on workspace Cargo edits).
- `crates/astromech-core/src/app.rs` & `cli.rs` — touched by `astromech-ydr6`,
  `astromech-g5ba`, `astromech-0enr`, `astromech-4kli`.
- `app/src/lib/transport.ts` & `app/src/main.ts` — touched by `astromech-ydr6`, `astromech-0enr`.
- `.github/workflows/{ci,release,criteria,app-cost}.yml` — cut over atomically in
  `astromech-0enr`, extended with GPUI feature checks in `astromech-swgv`.
