# Architecture — astromech-p6lu

Codebase-verified contracts, seam ownership, walking skeleton, assumptions, and hotspots for
replacing Tauri with a GPUI-capable Rust daemon and an on-demand Electron window.

---

## Target Process & Component Model

```
┌──────────────────────────────────────────────────────────────────────┐
│ astromech-core.exe  (always-on daemon; 100% GPU-free per             │
│                      astromech-2mfo Fork 6 containment decision)     │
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
│       ├── Tray (`tray-icon` 0.29; native fallback if HUD exits)      │
│       ├── Phase 2: GPUI HUD supervisor (stdin/stdout JSON pipe)      │
│       └── Electron window supervisor (stdin/stdout JSON pipe)        │
└─────┬─────────────────────────┬──────────────────────────────┬───────┘
      │ stdin/stdout JSON       │ stdin/stdout JSON            │ stdin/stdout JSON +
      │ (supervised child)      │ (supervised child, Phase 2)  │ localhost HTTP + SSE
      ▼                         ▼                              ▼
astromech-voice-worker.exe  astromech-hud.exe (GPUI 0.3)   shell/astromech-window.exe
(GPL-3.0 static sherpa;     (D3D11/DirectComposition;      (Electron; spawned on demand;
 unchanged)                  branded tray popover +         exits on WM_CLOSE;
                             click-through corner popups;   0 MB RAM / 0 GPU while closed)
                             isolated from core on TDR)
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

## Explicit Assumptions (verified in `astromech-2mfo`, Windows CI run [51757652128](https://github.com/brewer-corp/astromech/actions/runs/51757652128))

1. **Verified — Toolchain, `cargo-deny`, D3D11/WARP, `tray-icon`, and memory:**
   - `gpui` 0.3.0 + `gpui_platform` 0.3.0 + `tray-icon` 0.29 (`default-features = false`) compile
     on `x86_64-pc-windows-msvc` once `rust-toolchain.toml` is bumped from `1.99.0` to stable
     **`1.101.0`** (`gpui-macros 0.3.0` uses `str::trim_prefix`, stabilized after `1.99.0`).
     Default Linux `--workspace` builds pull zero GPU/display/GTK crates (`astromech-gpui-probe`
     has zero dependencies on Linux).
   - `cargo deny --features astromech-gpui-probe/gpui --target x86_64-pc-windows-msvc check`
     passes with **zero copyleft crates and zero licence exceptions** (only one non-security
     unmaintained advisory ignored: `RUSTSEC-2026-0192` for `ttf-parser 0.25.1` via `gpui 0.3.0`).
   - On `windows-latest`, GPUI initializes **`Microsoft Basic Render Driver`** (`Direct3D 11.1
     feature level`, DirectComposition enabled), `tray-icon` 0.29 coexists cleanly on the GPUI
     Win32 message loop, and `QuitMode::Explicit` stays alive across popup open/close.
   - Observed Private Working Set (`PROCESS_MEMORY_COUNTERS_EX2`) on WARP (`51757652128`):
     - Before GPUI: `1.38 MB` PWS (`9.57 MB` WS)
     - Idle windowless (`WindowingRequest::Headless`, GPU detached): `2.54 MB` PWS (`18.61 MB` WS)
     - Idle windowless (D3D11 + WARP attached): `3.04 MB` PWS (`21.44 MB` WS)
     - Transparent `WindowKind::PopUp` open & painted: `8.76 MB` PWS (`34.23 MB` WS)
     - Post-close (GPU attached): `7.18 MB` PWS (`34.36 MB` WS)
     - Post-close (`WindowingRequest::Headless`, GPU detached): `5.68 MB` PWS (`30.96 MB` WS)
2. **Verified — Raw Input coexistence:**
   - Static inspection of `gpui_platform_windows 0.3.0` confirms zero `RegisterRawInputDevices` /
     `WM_INPUT` usage.
   - Runtime check on `windows-latest`: starting `astromech-input::listen::source` before GPUI
     still delivers synthetic `VK_F24` Raw Input while GPUI + popup are active and `mockgame.exe`
     has focus.
3. **Verified & Decided — Device-loss / graphics-init containment (`decisions.md` Fork 6):**
   - `gpui_platform_windows 0.3.0` panics on failed initial `attach_gpu()` (`platform.rs:423`,
     avoidable via `WindowingRequest::Headless` + `request_windowing`), panics on failed
     `device_monitor()` recovery on the `VSyncProvider` thread (`platform.rs:483`), and panics
     **inside `extern "system" fn` `WndProc`** on failed `recover_renderer()` (`events.rs:1358`),
     which is an uncatchable FFI abort.
   - **Decision:** Isolate GPUI into a supervised helper **`astromech-hud.exe`** so
     `astromech-core.exe` (kill switch, PTT, Raw Input, `SendInput`, native `tray-icon` fallback)
     stays 100% GPU-free. Proven on `windows-latest`: when the GPUI child aborts (`exit code
     -1073740791`), the GPU-free parent stays alive and continues receiving `VK_F24` Raw Input.
4. **Verified — Click-through, focus preservation, composited paint, DPI bounds, and Saira Semi Condensed + `tnum`:**
   - Applying `WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_NOACTIVATE | WS_EX_TOPMOST` (preserving
     GPUI's `WS_EX_NOREDIRECTIONBITMAP`) to a `WindowKind::PopUp` transparent window positioned
     over `mockgame.exe`: leaves `mockgame.exe` foreground before/after open and after click,
     `WindowFromPoint` resolves to `mockgame.exe`, synthetic mouse click at the popup's screen
     coordinates `(400, 301)` lands in `mockgame.exe` (`click button=left` in `keys.log`), and
     the GPUI view receives `0` clicks.
   - **Composited paint proof (`BitBlt(SRCCOPY | CAPTUREBLT)` in run `51757652128`):**
     DirectComposition renders per-pixel alpha cleanly **without** calling
     `SetLayeredWindowAttributes` (`used_set_layered_window_attributes: false`). Over
     `mockgame.exe`'s `#183048` (`[24, 48, 72]`) client area, sampling from `GetClientRect`
     (converted via `ClientToScreen`, inside Windows' invisible DWM frame offset) read back
     `[58, 39, 22]` (1 px Seam `#3a2716`), `[255, 113, 0]` × 2 (2 px Orange `#ff7100` accent
     bar), and `[13, 16, 20]` (exact 92.16% alpha blend of Void `#0c0d0f` over `#183048`).
   - **DPI / logical coordinate rule (`astromech-swgv`, `astromech-4kli`):** GPUI `WindowOptions`
     bounds are **logical pixels** of the target display (physical Win32 `rcWork` / screen coords
     divided by the monitor's scale factor `GetDpiForMonitor(..., MDT_EFFECTIVE_DPI) / 96.0`, or
     taken directly from `PlatformDisplay::visible_bounds()`). Passing unscaled physical
     coordinates on a >100% scaled display fails `WindowsDisplay::check_given_bounds` and GPUI
     **silently falls back to a centred `1536×1095` logical window** (`DEFAULT_WINDOW_SIZE`).
   - `gpui::Font` has no `stretch` axis and `direct_write.rs` hardcodes
     `DWRITE_FONT_STRETCH_NORMAL`; bundling static `wdth=87.5` instances (`wght=400/500/600`)
     from OFL-1.1 Saira v2 (`Saira[wdth,wght].ttf`) with `OS/2.usWidthClass=5`, WWS bit `0x0100`,
     and `nameID 21/22` `"Saira Semi Condensed"` resolves all 3 weights to distinct `FontId`s and
     transforms proportional digits (`"11111"` = `26.00 px`, `"88888"` = `46.96 px` at `16 px`,
     `tnum=0`) into exact equal-width tabular figures (`44.08 px` vs `44.08 px`, `tnum=1`).
   - Artifact **`gpui-probe-windows-x64`** (containing `gpui-probe.exe`, `README.md`,
     `SAIRA-OFL.txt`, `gpui-probe-report.txt`) uploaded in run `51757652128` for Sumeet's
     10-minute FreeSync/VRR check beside Elite (Borderless).

---

## Shared Hotspot Files & Coordination

- `Cargo.toml`, `Cargo.lock`, `deny.toml` — touched by `astromech-ydr6`, `astromech-2mfo`,
  `astromech-0enr`, `astromech-swgv` (keep WIP = 1 on workspace Cargo edits).
- `crates/astromech-core/src/app.rs` & `cli.rs` — touched by `astromech-ydr6`,
  `astromech-g5ba`, `astromech-0enr`, `astromech-4kli`.
- `app/src/lib/transport.ts` & `app/src/main.ts` — touched by `astromech-ydr6`, `astromech-0enr`.
- `.github/workflows/{ci,release,criteria,app-cost}.yml` — cut over atomically in
  `astromech-0enr`, extended with GPUI feature checks in `astromech-swgv`.
