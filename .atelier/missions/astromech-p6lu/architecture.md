# Architecture — astromech-p6lu

Codebase-verified contracts, seam ownership, walking skeleton, assumptions, and hotspots for
replacing Tauri with a GPUI daemon and an on-demand Electron window.

---

## Target Process & Component Model

```
┌──────────────────────────────────────────────────────────────────────┐
│ astromech-core.exe  (single always-on daemon, GPUI QuitMode::Explicit)│
│                                                                      │
│  ├── astromech-core     journal/Status, gamewatch, session, route,   │
│  │                      voice, callouts, updater, autostart, single- │
│  │                      instance mutex (Local\astromech-core)        │
│  ├── astromech-api      Registry (Exposure::Window / Local), State,  │
│  │                      control.rs (TCP) + HTTP/SSE server (axum)    │
│  │                      serving /api/call, /api/events, & app/dist   │
│  ├── astromech-input    Raw Input RIDEV_INPUTSINK (PTT, kill switch, │
│  │                      window press feed) + SendInput executor      │
│  └── crates/astromech-app (GPUI host, behind `desktop` feature)      │
│       ├── Tray icon + GPUI custom tray popover (WindowKind::PopUp)   │
│       ├── GPUI corner callout popup (WS_EX_NOACTIVATE|TRANSPARENT)   │
│       └── Electron window supervisor (spawn / focus / route / close) │
└──────────────────┬─────────────────────────────┬─────────────────────┘
                   │ stdin/stdout JSON           │ localhost HTTP + SSE
                   │ (supervised child)          │ (127.0.0.1 + bearer token)
                   ▼                             ▼
   astromech-voice-worker.exe     shell/astromech-window.exe (Electron)
   (GPL-3.0 static sherpa-onnx;   (spawned on demand; exits on WM_CLOSE;
    unchanged)                     0 MB RAM / 0 GPU while closed)
                                         ▲
                                         │ (same HTTP + SSE API)
                                   Any local browser (Chrome/Edge)
```

---

## Verified Existing Seams (Main @ `40ae6594`)

1. **`astromech-core::app::Ui` trait** (`crates/astromech-core/src/app.rs:41-54`):
   `refresh()`, `open_window(route)`, `window_open()`, `state() -> UiState`, `quit()`.
   The core already depends only on this trait, not on Tauri. Replacing `TauriUi` in
   `app/src-tauri/src/host.rs` with `GpuiUi` in `crates/astromech-app` requires minimal core
   changes (adding a callout/popup hook or subscribing to core/session events).
2. **`astromech-core::tray` model** (`crates/astromech-core/src/tray.rs`):
   Already pure data (`Menu`, `Shape`, `Id`, `Item`, `read(&Core)`). The GPUI tray popover
   reads the same `Menu` plus live route/ship summary from `Core` without duplicating business
   logic.
3. **`astromech-api::Registry` & `control`** (`crates/astromech-api/src/control.rs`):
   `reg.dispatch_then(&control::window_request(cmd, args), &progress)` already enforces
   `Exposure::Window` vs `Exposure::Local`, catches panics via `catch_unwind`, streams progress
   values, and runs `after_reply` hooks cleanly.
   `Endpoint` (`core.json`) currently holds `{ port, token, pid, version }`. Extending it with
   `http_port: u16` (optional/defaulted for backwards-compatible reads during upgrade) preserves
   all existing TCP control clients (`--quit`, second start, world mode) while exposing the
   HTTP + SSE port to Electron and local tooling.
4. **Frontend transport seam** (`app/src/lib/transport.ts`, `app/src/lib/bridge.ts`):
   Every page call and subscription already routes through `call()` and `subscribe()`.
   `app/src/lib/bridge.ts` *already* implements streaming NDJSON over `fetch("POST", ...)` for
   `{progress}` and `{ok, value|error}` lines, and `app/dev/bridge.ts` *already* implements
   `Host` + `Content-Type: application/json` + `Sec-Fetch-Site` + `Origin` refusal checks.
5. **CLI & legacy forwarder** (`crates/astromech-core/src/cli.rs`, `crates/astromech-shell`):
   `--background`, `--route <PAGE>`, `--quit`, `--world <DIR>`, `--apply-update`, and
   `--webview-debug-port <PORT>` (can keep the flag name as an alias or rename cleanly with
   `--window-debug-port` / alias so scripts don't break) all live in `astromech-core`.
   `astromech-shell.exe` simply forwards arguments to `astromech-core.exe` and stays unchanged.
6. **Dependency rules & CI** (`scripts/check-deps.py`, `.github/workflows/ci.yml`, `deny.toml`):
   `TOP = "astromech-app"` must remain the top-level binary package with nothing depending on
   it. Headless Linux CI (`cargo test --workspace --locked`) must continue to compile
   `astromech-app` with default features off (no GPUI / no display libs).

---

## Walking Skeleton (Item 2, paired with Enabler Item 1)

- **Item 1 (Enabler):** Proves GPUI compiles and passes `cargo-deny` cleanly, stays gated off
  for Linux headless builds, and coexists on Windows with `astromech-input`'s Raw Input
  `RIDEV_INPUTSINK` and `WS_EX_NOACTIVATE | WS_EX_TOPMOST | WS_EX_TRANSPARENT` popups.
- **Item 2 (Walking Skeleton):** Stands up the embedded `axum` HTTP + SSE server in
  `astromech-core` serving `POST /api/call`, `GET /api/events`, and the built Svelte
  `app/dist/` bundle, and wires an HTTP+SSE transport in `app/src/lib/transport.ts`. Once Item 2
  merges, running `astromech-core` and opening its localhost URL in Chromium exercises the real
  core and real Svelte UI end-to-end with zero Tauri and zero Vite proxy.

---

## Wire Contract: Localhost HTTP + SSE API

- **Bind address:** `127.0.0.1:0` (OS-assigned ephemeral port). Never `0.0.0.0` in this mission.
- **Auth & CSRF guard** (applied to `/api/*`):
  1. `Host` header must match `127.0.0.1:<port>`, `localhost:<port>`, or `[::1]:<port>`.
  2. `Authorization: Bearer <token>` must match the per-run 128-bit token in `core.json`
     (constant-time comparison).
  3. On `POST /api/call`: `Content-Type` must be `application/json`, and `Sec-Fetch-Site` (when
     present) must be `same-origin`, else `Origin` must match `http://<host>`.
  4. On `GET /api/events`: client uses `fetch` streaming (not browser `EventSource`) so the
     `Authorization: Bearer <token>` header is sent without putting the token in URLs.
- **Endpoints:**
  - `POST /api/call` — body `{"cmd": string, "args"?: any}` → `200 application/x-ndjson`
    streaming `{"progress": V}\n` lines followed by `{"ok": true, "value": V}\n` or
    `{"ok": false, "error": "..."}\n`. Always dispatches with `Origin::AppWindow` (refusing
    `Exposure::Local`).
  - `GET /api/events` — `200 text/event-stream` with `event: <topic>\ndata: <json>\n\n` for:
    - `input` (Raw Input events while any UI client is subscribed — subscriber count starts/stops
      the `astromech-input` press-listener thread automatically, replacing `Host::start_input`!),
    - `route` (daemon asking the open window to navigate to a page),
    - `status` / `callout` (lightweight invalidation/toast push).
  - `GET /*` — static Svelte bundle (`index.html` + `/assets/*` + `/devices/*` + `/engineers/*`),
    served from embedded release assets (`rust-embed`) or a `--assets-dir` override in dev,
    with strict CSP (`default-src 'self'; connect-src 'self'; style-src 'self' 'unsafe-inline'`).
- **Bootstrap in Electron:**
  - `astromech-core` launches `shell/astromech-window.exe` passing the `app_dir` path (or
    passing `{http_port, token, route}` over stdin JSON—never placing the token in process
    argv).
  - Electron's preload script exposes a frozen `window.__ASTROMECH_SHELL__` object (`{ token,
    openExternal?, reportRoute?, onFocusRoute? }`) via `contextBridge`, with `contextIsolation:
    true`, `nodeIntegration: false`, `sandbox: true`.
  - Electron reports its active route and ready state (`window: page loaded <ms> ms after start`
    logged by the core or via a small shell-to-core signal) so `ui_state` and `scripts/app_cost.py`
    observe window open/closed/page deterministically.

---

## Explicit Assumptions (must be verified in Item 1 / early items)

1. **Assumption:** Standalone `gpui` (and `gpui-tray` or `tray-icon`) on crates.io in Dec 2026
   uses licences compatible with `deny.toml`'s permissive allowlist (MIT / Apache-2.0 / BSD /
   etc.) and builds cleanly on `rust-toolchain.toml` (Rust ≥ 1.90, `x86_64-pc-windows-msvc`).
   - *Verified by:* Item 1 (`cargo deny check` + Windows MSVC CI build).
   - *Fallback:* If `gpui-tray` pulls incompatible deps or lacks click-coordinates for custom
     popovers, use the already-proven `tray-icon` crate (same crate Tauri wraps) to get click
     coordinates and open the GPUI `WindowKind::PopUp` window directly.
2. **Assumption:** GPUI's Windows platform event loop either does not register Raw Input
   (`RegisterRawInputDevices`) for keyboard/mouse, or starting `astromech-input::listen::source`
   *after* GPUI's application initialization preserves full Raw Input delivery while Elite is
   focused (as `host.rs:437` did for `tao`).
   - *Verified by:* Item 1 Windows test / `onboarding_smoke.py` kill-switch test before & after
     window creation.
3. **Assumption:** A GPUI `WindowKind::PopUp` + `WindowBackgroundAppearance::Transparent` window
   on Windows can be given `WS_EX_NOACTIVATE | WS_EX_TOPMOST | WS_EX_TRANSPARENT` via its raw
   `HWND` (using `raw-window-handle` or Win32 window hook) without breaking GPUI's D3D11
   presentation, and does not steal foreground focus from `mockgame.exe`.
   - *Verified by:* Item 1 (and Item 5 against `mockgame.exe`).
4. **Assumption:** GPUI on Windows supports Saira variable font (or bundled static Saira Semi
   Condensed with `tnum` OpenType feature) cleanly via DirectWrite.
   - *Verified by:* Item 1 / Item 4 visual check; fallback is bundling static Saira Semi
     Condensed `.ttf`/`.otf` weights 400/500/600 with `FontFeatures` `tnum` if DirectWrite
     variable width axis (`wdth`) needs workarounds.
5. **Assumption:** The existing `v1.0.0-alpha.6` Tauri updater (`astromech-core.exe
   --apply-update`) extracts every file and subdirectory in the update zip into `install_dir`
   and relaunches `astromech-core.exe`.
   - *Verified by:* Reading `crates/astromech-core/src/update.rs` (`apply_update`) at start of
     Item 6 and proving it live in `scripts/upgrade_smoke.py` against the real `v1.0.0-alpha.6`
     setup.exe! (If `v1.0.0-alpha.6`'s `apply_update` only copies top-level files or refuses
     subdirs, Item 6 must handle that before shipping!)

---

## Shared Hotspot Files & Coordination

- `Cargo.toml`, `Cargo.lock`, `deny.toml` — touched by Items 1, 2, 4, 6 (keep WIP = 1 across
  workspace dep changes).
- `crates/astromech-core/src/app.rs` & `cli.rs` — touched by Items 2, 3, 4, 5.
- `app/src/lib/transport.ts` — touched by Items 2, 3, 4.
- `.github/workflows/ci.yml` & `.github/workflows/release.yml` — touched by Items 1, 4, 6.
- `crates/astromech-app` (moved from `app/src-tauri` in Item 4, keeping package name
  `astromech-app` and bin name `astromech-core` so `scripts/check-deps.py` and existing paths
  stay coherent).
