# Decisions — astromech-p6lu

Living record of the architectural and product forks for replacing Tauri with a GPUI daemon
and an on-demand Electron window.

---

## Fork 1: What UI belongs in GPUI vs Electron/Svelte, and should Tauri removal depend on GPUI?

**Options:**
- **A. Pure headless Rust daemon (`tray-icon` only) + Electron window, no GPUI.** Smallest
  daemon (~4 MB), zero GPU device in the daemon, but keeps the plain Win32 `HMENU` tray menu
  and leaves no zero-Chromium renderer for instant flat-screen corner popups.
- **B. Full GPUI rewrite of all 25 screens.** Single ~20 MB binary, zero Chromium, but months
  of rewrite cost, loss of CSS `@container` queries / 63 Playwright tests / standalone web
  previews / future browser & tablet dashboard, and exposure to Windows AccessKit/IME gaps.
- **C. Single-step cutover requiring GPUI before deleting Tauri.** Couples Tauri removal to a
  toolkit this repo has never built on Windows CI.
- **D. Two-phase hybrid split (Chosen):**
  - **Phase 1 (`astromech-ydr6` → `astromech-g5ba` → `astromech-0enr`):** Replace Tauri with a
    `tray-icon` Rust daemon + HTTP/SSE + on-demand Electron shell and land installer, updater,
    CI, and smoke/cost suites atomically with Tauri deletion.
  - **Phase 2 (`astromech-2mfo` → `astromech-swgv` → `astromech-4kli`):** Layer GPUI 0.3 on
    top for the branded tray popover and non-activating flat-screen corner callout popups.

**Decision:** **D.** GPUI owns *only* the compact native desktop surfaces (branded tray popover
and flat-screen in-flight corner callout popups). All 25 full-window screens stay Svelte 5 +
TS. No desktop screen is duplicated across toolkits.

**VR overlay note:** Spike S1 (`docs/ARCHITECTURE.md §17.4`), `crates/astromech-overlay`
(egui), and its three backlog items (`astromech-d4p9`, `astromech-iw0s`, `astromech-um0g`)
remain **unchanged** by this mission. `gpui` 0.3.0 only exposes offscreen `render_to_image`
behind `test-support` (CPU RGBA), not a public D3D11 texture export for OpenVR. GPUI stands
strictly on the tray popover and desktop corner popups; any future switch of the VR overlay
away from `egui` requires its own spike.

**Fallback gate (`astromech-2mfo`):** If `astromech-2mfo` finds an unresolvable Windows WARP,
Rust-toolchain, or licence blocker in `gpui` 0.3.0, Phase 1 (`no-tauri` + Electron + HTTP/SSE)
still ships cleanly and the lead returns to Sumeet before starting Phase 2.

---

## Fork 2: Where do the Svelte assets live, and what wire protocol connects UI to core?

**Options:**
- **A. Electron bundles `app/dist/` locally and talks to `astromech-core` over the existing raw
  TCP JSON-lines control API via Node IPC.** Couples UI versions to Electron builds, requires
  re-shipping Electron (or `app.asar`) on UI changes, and cannot serve browsers/tablets.
- **B. `astromech-core` embeds `axum` HTTP + SSE and serves both `astromech-api` and the built
  Svelte `app/dist/` bundle (Chosen).**

**Decision:** **B.** `astromech-core` runs an embedded `axum` server bound strictly to
`127.0.0.1:0` (ephemeral `http_port` published in `core.json`) serving:
- `POST /api/call` — streams NDJSON progress lines followed by `{ok, value}` / `{ok: false, error}`
  directly from `astromech-api::Registry` with `Origin::AppWindow`.
- `GET /api/events?topics=...` — Server-Sent Events (SSE) carrying daemon pushes (`route`,
  `status`, `callout`, and **opt-in** `input` only when explicitly requested by a client
  actively listening on Controls / Onboarding / Key Tester).
- `GET /*` — the built Svelte `app/dist/` bundle (embedded via `rust-embed` behind an opt-in
  `embed-assets` Cargo feature on `astromech-app` so default `--workspace` builds never require
  prebuilt `app/dist/`, and served from `--assets-dir` in dev/world/journey runs).

The existing TCP JSON-lines control API in `astromech-api::control` stays intact for local CLI
clients (`--quit`, second start, world harness) so those callers never break mid-migration.

---

## Fork 3: Electron process lifecycle & window control

**Options:**
- **A. Single long-lived Electron process owning the tray and hiding its `BrowserWindow`.**
  Leaves ~60–100 MB+ of Chromium resident in the tray while flying Elite.
- **B. On-demand Electron process spawned and supervised by `astromech-core` over a
  bidirectional stdin/stdout JSON-lines pipe (Chosen).**

**Decision:** **B.** `astromech-core.exe` owns the single-instance mutex (`Local\astromech-core`),
Start-with-Windows (`--background`), tray icon, and `--quit`. Opening the window spawns
`shell/astromech-window.exe` and communicates with its Electron main process over stdin/stdout
JSON lines (same proven pattern as `astromech-voice-worker.exe`):
- Passes `{ http_port, token, route, debug_port }` over stdin (never in process argv).
- Focuses an already-open window via main-process `{ cmd: "focus", route }` paired with
  `AllowSetForegroundWindow` across the 3-process chain (second-start → daemon → Electron).
- Reports `{ event: "page_loaded", route, ms }`, `{ event: "route", page }`, and `window_pid`
  into `UiState` so `onboarding_smoke.py`, `upgrade_smoke.py`, and `app_cost.py` work
  deterministically.
- Closing the window exits Electron completely (**0 Chromium processes / 0 browser GPU memory**
  while flying). Unexpected EOF triggers clean crash detection so the next Open spawns fresh.

---

## Fork 4: Localhost authentication, browser scope & `input` topic safety

**Options:**
- **A. Unauthenticated `127.0.0.1` HTTP server or token embedded in `GET /` HTML / `?token=`.**
  Vulnerable to drive-by browser tabs, DNS rebinding, URL history leaks, and CSP breakage.
- **B. Strict bearer-token + origin/host guards, Electron preload injection, opt-in `input`
  stream, and plain-browser human login deferred out of this mission (Chosen).**

**Decision:** **B.**
- Server binds exclusively to `127.0.0.1` (no `0.0.0.0`).
- `/api/*` requires: loopback `Host` matching this server's port, constant-time `Authorization:
  Bearer <token>` matching `core.json`, and on `POST /api/call`: `Content-Type:
  application/json` + same-origin `Sec-Fetch-Site` / `Origin`.
- `POST /api/call` always stamps `Origin::AppWindow`, refusing `Exposure::Local` (`quit`,
  `open_window`).
- **Bootstrap:** Electron's sandboxed preload (`contextIsolation: true`, `nodeIntegration:
  false`, `sandbox: true`) injects `window.__ASTROMECH_SHELL__ = Object.freeze({ token })` from
  stdin bootstrap. Automated journeys (`app/journeys/harness.ts`) inject the exact same
  `window.__ASTROMECH_SHELL__` object via Playwright `page.addInitScript`. Human plain-browser
  and LAN-tablet sign-in (with its own pairing flow and narrower `Exposure::LanReadOnly` tier
  that never exposes `voice_test_live` or system-wide `input` key presses to browser extensions)
  is explicitly deferred to a follow-up item.
- **Opt-in `input` stream:** `GET /api/events` never broadcasts system-wide Raw Input presses
  unless the client explicitly subscribes to the `input` topic (only active while Controls, Key
  Tester, or Onboarding press-to-bind is mounted), and the core's press-listener thread runs
  only while at least one `input` subscriber exists.

---

## Fork 5: Packaging & backwards-compatible split in-app updater

**Options:**
- **A. Replace `latest.json`'s single `zip` with a small core-only zip.** Breaks any player on
  frozen `v1.0.0-alpha.6` (whose shipped `update.rs` reads only `{ version, notes, zip, sha256,
  url }` and cannot fetch a missing Electron shell) if they skip the first Electron release,
  and breaks offline `scripts/upgrade_smoke.py`.
- **B. Keep top-level `zip` as the full install tree and add optional `core_zip` +
  `shell_version` fields in `latest.json` (Chosen).**

**Decision:** **B.**
- `latest.json` keeps top-level `{ version, notes, zip, sha256, url }` pointing to the **full**
  zip (containing `astromech-core.exe`, `astromech-voice-worker.exe`, `astromech-shell.exe`,
  `starmap.db`, notices, and `shell/`). Any frozen install from the last Tauri release
  (`v1.0.0-alpha.6`+, whose `extract_zip` and `copy_payload` already recurse into
  subdirectories) auto-updates cleanly to any future version with a working Electron window.
- `latest.json` adds optional `{ core_zip, core_sha256, core_url, shell_version }` (covered by
  the same ed25519 signature over `latest.json` bytes). New daemons check whether
  `<install_dir>/shell/astromech-window.exe` exists and matches `shell_version`; when it does,
  they download only `core_zip` (~15–25 MB: `astromech-core.exe` with embedded Svelte assets +
  worker + forwarder + `starmap.db` + tiny `shell/resources/app/` JS files), falling back to
  full `zip` whenever `shell/` is missing or `shell_version` changed.
- `scripts/pack-update.py` is extended to pack subdirectories cleanly (`shell/...`), and
  `astromech-window.exe` is added to `LOCKED_EXES` (`update.rs:495`) and NSIS
  `PREINSTALL`/`PREUNINSTALL` hooks from the first Electron release on.
- `scripts/upgrade_smoke.py` is updated to start from the one-process last Tauri release
  (`v1.0.0-alpha.6`+, replacing the old two-process `v1.0.0-alpha.4` harness).

---

## Fork 6: GPU device-loss containment & third-party licensing (`tray-icon`, GPUI, Electron)

1. **Tray crate:** `gpui-tray` 0.3.0 depends on `gpui` 0.2.2 (incompatible with `gpui` 0.3.0).
   Use **`tray-icon`** directly (already proven in this repo) both in Phase 1 (native menu) and
   Phase 2 (icon + click coordinates opening the GPUI `WindowKind::PopUp` popover, with native
   menu kept as fallback if GPU init fails).
2. **D3D11 device-loss containment (critical for kill switch safety):** In
   `gpui_platform_windows` 0.3.0, failed graphics initialization (`platform.rs:423`) and failed
   device-loss recovery (`events.rs:1358`, `platform.rs:483`) panic on the main/vsync threads,
   which `crates/astromech-core/src/crash.rs` turns into a hard abort—killing PTT and the kill
   switch mid-flight. `astromech-2mfo` must test D3D11 init failure and device removal on
   Windows and decide containment before `astromech-swgv` starts: either verified safe
   in-process recovery/fallback, or **isolating GPUI surfaces into a lightweight supervised
   helper process (`astromech-hud.exe`)** talking to `astromech-core.exe`, keeping
   `astromech-core.exe` (kill switch, PTT, voice, `SendInput`, `tray-icon` fallback) 100%
   GPU-free and immune to driver resets.
3. **Licences (`cargo-deny` + Electron):**
   - `deny.toml` sets `all-features = false` (to exclude `astromech-voice`'s GPL `sherpa`).
     CI and `astromech-2mfo` must run an explicit second check `cargo deny --features
     <desktop-feature> --target x86_64-pc-windows-msvc check` so GPUI's dependency tree is
     audited on every push.
   - Electron ships Chromium's `LICENSES.chromium.html`, `LICENSE`, and a dynamically linked
     **LGPL-2.1 `ffmpeg.dll`**. Ship Electron's licence files alongside `shell/`, update
     `NOTICE.md` and `THIRD_PARTY.md`, and note the dynamically linked LGPL-2.1 `ffmpeg.dll`
     for Sumeet under `mission.md` Authority before tagging a release.
