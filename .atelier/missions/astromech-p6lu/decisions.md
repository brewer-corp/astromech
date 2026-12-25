# Decisions — astromech-p6lu

Living record of the architectural and product forks for replacing Tauri with a GPUI daemon
and an on-demand Electron window.

---

## Fork 1: What UI belongs in GPUI vs Electron/Svelte?

**Options:**
- **A. Pure headless Rust daemon (`tray-icon` only) + Electron window.** Smallest daemon (~4 MB),
  no GPUI dependency, but keeps the plain Win32 `HMENU` tray menu and leaves no zero-Chromium
  renderer for instant in-flight corner popups or future DX11 VR overlays.
- **B. Full GPUI rewrite of all 25 screens.** Single ~20 MB binary, zero Chromium, but months
  of rewrite cost, loss of CSS `@container` queries / 63 Playwright tests / standalone web
  previews / future browser & tablet dashboard, and exposure to Windows AccessKit/IME gaps.
- **C. Hybrid split (Chosen): GPUI owns compact system & in-flight surfaces; Electron/Svelte
  owns the 25-screen desk window.**

**Decision:** **C.** GPUI inside `astromech-core.exe` renders only:
1. the branded tray popover (Steam-style custom borderless popup anchored at the tray click),
2. non-activating, click-through in-flight corner callout popups (route/system arrival summary),
3. (later mission) offscreen DX11 VR overlay panels.

All 25 full-window screens, onboarding, keybinds, VKB sheets, engineer trees, Places finders,
and browser previews stay in Svelte 5 + TypeScript. No desktop screen is duplicated across
both toolkits.

**Why:** Eliminates Chromium while flying (instant 10–30 ms in-flight popups, zero focus-steal
risk from WebView2/Chromium, ~15–35 MB warm daemon) while keeping web-speed UI craft and
cross-device browser compatibility for the complex desk window.

---

## Fork 2: Where do the Svelte assets live, and what wire protocol connects UI to core?

**Options:**
- **A. Electron bundles `app/dist/` locally and talks to `astromech-core` over the existing raw
  TCP JSON-lines control API via Node IPC.** Keeps `control.rs` unchanged, but couples UI
  versions to Electron builds, requires re-shipping Electron (or its `app.asar`) on every UI
  change, and cannot be opened directly in a browser or tablet.
- **B. `astromech-core` embeds `axum` HTTP + SSE and serves both `astromech-api` and the built
  Svelte `app/dist/` bundle (Chosen).**

**Decision:** **B.** `astromech-core` runs an embedded `axum` server bound strictly to
`127.0.0.1:0` (ephemeral port published in `core.json`) serving:
- `POST /api/call` — streams NDJSON progress lines followed by `{ok, value}` / `{ok: false, error}`
  directly from `astromech-api::Registry` with `Origin::AppWindow` (identical wire semantics
  to `app/dev/bridge.ts` and `crates/astromech-api/src/control.rs`).
- `GET /api/events` — Server-Sent Events (SSE) carrying daemon pushes (`input`, `route`,
  `status`/`callout` notifications, `core-restarted`).
- `GET /` and static assets — the built Svelte `app/dist/` bundle (embedded in the release
  binary via `rust-embed`, or served from disk in dev).

Electron is a thin ~150-line shell that loads `http://127.0.0.1:<port>/` and injects the
per-run auth token via its preload script.

**Why:**
1. Zero UI/API version skew: `astromech-core` always serves the exact Svelte build matching its
   `astromech-api` handlers.
2. Small in-app updates: updating `astromech-core.exe` updates Rust core, GPUI, *and* the
   Svelte UI in one ~15–25 MB binary without touching the ~100 MB Electron runtime.
3. Browser-ready out of the box: opening the URL in Chrome/Edge (and later on a tablet over
   LAN) works with zero extra frontend build.

*(Note: the existing TCP JSON-lines control API in `astromech-api::control` can either remain
alongside HTTP for `--quit`/single-instance/world CLI callers during transition or be unified
onto HTTP once all local clients migrate; keeping `control.rs` intact during Item 2 avoids
breaking world tests and `app/dev/core.ts` mid-flight.)*

---

## Fork 3: Electron process lifecycle

**Options:**
- **A. Single long-lived Electron process owning the tray and hiding its `BrowserWindow`.**
  Fast reopen, but keeps Chromium's main + helper processes (~60–100 MB+) permanently resident
  at Windows login while playing Elite.
- **B. On-demand Electron process spawned by `astromech-core` when the window opens and
  terminated when the window closes (Chosen).**

**Decision:** **B.** `astromech-core.exe` owns the single-instance mutex (`Local\astromech-core`),
Start-with-Windows (`--background`), tray icon, and `--quit`. Clicking "Open astromech" (or a
second start / `--route` / `astromech-shell.exe`) spawns `shell/astromech-window.exe` if not
running, or focuses the running window and sends a `route` event over SSE/IPC if already open.
Closing the window (`WM_CLOSE` / X) exits the Electron process completely.

**Why:** Guarantees **zero Chromium processes and zero browser GPU memory** when the commander
closes the window to fly, matching the resource discipline established in `astromech-kjfs`
while eliminating WebView2's COM teardown bugs.

---

## Fork 4: Localhost authentication & future LAN readiness

**Options:**
- **A. Unauthenticated `127.0.0.1` HTTP server.** Vulnerable to cross-site requests and DNS
  rebinding from any browser tab on the user's PC (critical because `voice_test_live` can press
  keys and `set_folders`/keybind edits write files).
- **B. Per-run 128-bit bearer token + strict `Host`/`Origin`/`Sec-Fetch-Site` validation,
  loopback-only for now (Chosen).**

**Decision:** **B.** Reuse the exact defence-in-depth already proven in `app/dev/bridge.ts`
plus the per-run token from `core.json`:
- Server binds exclusively to `127.0.0.1` (no `0.0.0.0` in this mission).
- `POST /api/call` and `GET /api/events` require `Authorization: Bearer <token>` (or for
  `EventSource`, a `fetch`-based SSE reader with the `Authorization` header so the token never
  appears in URLs/logs/browser history) **and** validate `Host` is `127.0.0.1:<port>` or
  `localhost:<port>` and `Origin` / `Sec-Fetch-Site` are same-origin.
- Electron passes the token from the daemon (via stdin/pipe or temp env/arg-free handshake read
  from `core.json`, never on the process command line where other local tools might read it)
  into the renderer via a minimal `contextBridge` preload (`window.__ASTROMECH_SHELL__`).
- `Exposure::Local` commands (`quit`, `open_window`) remain refused on `/api/call` (which always
  stamps `Origin::AppWindow`).

**Why:** Keeps the same security boundary as the current Tauri/control-API design, prevents
drive-by browser exploitation, and cleanly reserves a future `Exposure::LanReadOnly` +
pairing-code design for when LAN tablet access is enabled.

---

## Fork 5: Packaging & in-app updater (NSIS + signed zip)

**Options:**
- **A. Ship Electron inside every in-app update zip (~90–120 MB every alpha release).** Simple,
  but painful for frequent alpha updates and slow on CI/user connections.
- **B. Split install layout (`astromech-core.exe` + `shell/` Electron runtime) with an
  electron-version stamp in `latest.json` (Chosen).**

**Decision:** **B.**
- The per-user NSIS installer installs the complete tree: `astromech-core.exe`,
  `astromech-voice-worker.exe`, `astromech-shell.exe`, `starmap.db`, notices, and
  `shell/` (the unpacked Electron shell).
- `astromech-core.exe` embeds the Svelte `app/dist/` bundle.
- Routine signed update zips (`astromech-<ver>-windows-x64.zip`) carry `astromech-core.exe`,
  `astromech-voice-worker.exe`, `astromech-shell.exe`, `starmap.db`, notices, and the tiny
  `shell/resources/app/` JS files (~50 KB)—**not** the ~100 MB Electron binaries—unless the
  Electron shell runtime version changes (or when upgrading from a pre-Electron Tauri release
  like `v1.0.0-alpha.6`, where the updater checks if `shell/astromech-window.exe` is missing or
  outdated and downloads the shell package or full zip).
- Upgrading from `v1.0.0-alpha.6` (Tauri) via the in-app updater **must** land `shell/` too, so
  the first Electron release (or any release when `shell/` is absent / mismatched) ships a
  compatible upgrade path verified by `scripts/upgrade_smoke.py`.

**Why:** Keeps routine updates fast (~15–25 MB) while guaranteeing seamless one-click upgrades
from existing `v1.0.0-alpha.6` Tauri installs without asking players to run a manual installer.
