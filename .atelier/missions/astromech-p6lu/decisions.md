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

**Settled by `astromech-2mfo` (Windows CI WARP run
[51757652128](https://github.com/brewer-corp/astromech/actions/runs/51757652128)):**

1. **Tray crate:** `gpui-tray` 0.3.0 depends on `gpui` 0.2.2 (incompatible with `gpui` 0.3.0).
   Use **`tray-icon` 0.29** (`default-features = false`, Windows-only target dep so Linux pulls
   zero GTK/AppIndicator crates) both in Phase 1 (native menu) and Phase 2 (icon + click
   coordinates opening the GPUI `WindowKind::PopUp` popover, with native menu kept as fallback
   when GPU surfaces are unavailable). Verified working alongside GPUI 0.3.0 on Windows CI.
   - **Cross-process foreground handoff note (`astromech-swgv`):** Because `tray-icon` stays in
     `astromech-core.exe` while the GPUI popover opens in `astromech-hud.exe`, Windows grants
     foreground activation rights to `astromech-core.exe` on tray click. In `astromech-swgv`,
     `astromech-core.exe` must call `AllowSetForegroundWindow(hud_pid)` inside its tray click
     handler before messaging `astromech-hud.exe` so the popover can activate, receive keyboard
     input (`Esc`), and dismiss cleanly on click-away.
2. **D3D11 device-loss containment — Decision: isolate GPUI in a lightweight supervised helper
   (`astromech-hud.exe`).**
   Source inspection of `gpui_platform_windows 0.3.0` and `gpui_renderer_d3d11 0.3.0` proves
   in-process containment is **not safe** for the kill switch:
   - Default startup (`platform.rs:423`) panics on `attach_gpu()` error (avoidable on initial
     start via `WindowingRequest::Headless` + `cx.request_windowing(WindowingRequest::Windowed(...))`,
     which returns `Task<Result<()>>`).
   - Once GPU is attached, `D3D11Session::device_monitor` (`gpui_renderer_d3d11.rs:82-102`) runs
     on the `VSyncProvider` thread. On `DXGI_ERROR_DEVICE_REMOVED` / `DXGI_ERROR_DEVICE_RESET`
     it sleeps 350 ms and retries `DirectXDevices::new()` 5 times (~850 ms total). If recovery
     fails, `platform.rs:483` executes `panic!("Device lost: {err}")` on `VSyncProvider` (writing
     `crash.marker` and killing the vsync/monitor thread).
   - Worse, when `WM_GPUI_GPU_DEVICE_LOST` is synchronously sent to open windows,
     `WindowsWindowInner::handle_device_lost` (`events.rs:1358`) executes `panic!("Device lost:
     {err}")` **on the main UI thread inside `extern "system" fn` `WndProc`**, which is a
     guaranteed FFI `nounwind` process abort (and `crash.rs` also aborts main-thread panics).
     Neither `catch_unwind` nor a custom panic hook can prevent process termination.
   - **Decision:** Run GPUI 0.3 exclusively in a lightweight supervised helper process
     (`astromech-hud.exe`, communicating with `astromech-core.exe` over stdin/stdout JSON lines,
     matching `astromech-voice-worker.exe` and `astromech-window.exe`). `astromech-core.exe`
     (holding PTT, kill switch, `SendInput`, Raw Input, HTTP/SSE, and native `tray-icon`
     fallback) stays **100% GPU-free** and never aborts on a driver reset. `astromech-hud.exe`
     may also call `request_windowing(WindowingRequest::Headless)` when no surface is open
     (dropping Private Working Set to ~5.7 MB and stopping `VSyncProvider` wakeups). Also avoids
     Windows `.rc`/manifest resource collision with `gpui`'s default `embed-resource` manifest.
   - Proven on Windows CI (`51757652128`): when the GPUI worker aborts (`exit code -1073740791`),
     the GPU-free parent detects exit cleanly and continues delivering Raw Input (`VK_F24`).
   - **Click-through DirectComposition paint (`astromech-4kli`):** Adding `WS_EX_LAYERED |
     WS_EX_TRANSPARENT | WS_EX_NOACTIVATE | WS_EX_TOPMOST` while keeping GPUI's
     `WS_EX_NOREDIRECTIONBITMAP` paints per-pixel alpha cleanly **without** calling
     `SetLayeredWindowAttributes` (`BitBlt(SRCCOPY | CAPTUREBLT)` verified exact `#3a2716`
     border, 2 px `#ff7100` accent bar, and 92% Void blend `[13, 16, 20]` over `#183048` in
     run `51757652128`).
3. **Typography (Saira Semi Condensed + `tnum`):**
   - `gpui::Font` 0.3.0 has no `stretch`/`wdth` variation axis, and
     `gpui_platform_windows/src/direct_write.rs` hardcodes `DWRITE_FONT_STRETCH_NORMAL` in
     `IDWriteFontSet::GetMatchingFonts` (lines 357, 431, 590, 1993, 2439).
   - DirectWrite's Weight-Stretch-Style (WWS) parser also strips `"Semi Condensed"` /
     `"SemiCondensed"` into `DWRITE_FONT_STRETCH_SEMI_CONDENSED` (making those faces invisible to
     GPUI's `DWRITE_FONT_STRETCH_NORMAL` query) unless `OS/2.usWidthClass = 5`, `OS/2.fsSelection`
     WWS bit (`0x0100`), and `nameID 21/22` are set; and the older 2016 static
     `ofl/sairasemicondensed` TTFs lacked a `GSUB tnum` table.
   - **Decision:** Bundle static `wdth=87.5` instances (`wght=400/500/600`, ~82 KB each, 246 KB
     total) generated from the 2020 OFL-1.1 v2 `Saira[wdth,wght].ttf` (same source as
     `@fontsource-variable/saira`, no Reserved Font Name) with `OS/2.usWidthClass = 5`, WWS flag
     `0x0100`, and `nameID 21/22` `"Saira Semi Condensed"`. Verified on Windows CI: all 3 weights
     resolve to distinct `FontId`s and OpenType `tnum` snaps `"11111"` / `"88888"` from
     `26.00 px` / `46.96 px` (`tnum=0`) to identical `44.08 px` / `44.08 px` (`tnum=1`).
4. **Rust toolchain & licences (`cargo-deny` + Electron):**
   - **Toolchain:** `gpui-macros 0.3.0` uses `str::trim_prefix` (stabilized after `1.99.0`).
     `rust-toolchain.toml` was updated from stable `1.99.0` (Oct 2026) to current stable
     **`1.101.0`** (Dec 2026); the entire workspace passes `fmt`, `clippy -D warnings`, and tests
     on `1.101.0`. **Stop gate cleared** — no blocker to Phase 2.
   - **`cargo-deny`:** `cargo deny --features astromech-gpui-probe/gpui --target
     x86_64-pc-windows-msvc check` passes with **zero copyleft crates and zero licence
     exceptions** (all GPUI 0.3 + `tray-icon` 0.29 crates are already in `deny.toml`'s permissive
     allowlist). Only one non-security unmaintained advisory was added to `[advisories].ignore`:
     `RUSTSEC-2026-0192` (`ttf-parser 0.25.1` via `gpui 0.3.0`, unmaintained in favor of
     `skrifa`, no known vulnerability). This explicit-feature check now runs on every push in
     `.github/workflows/ci.yml` and `.github/workflows/gpui-probe.yml`.
   - Electron ships Chromium's `LICENSES.chromium.html`, `LICENSE`, and a dynamically linked
     **LGPL-2.1 `ffmpeg.dll`**. Ship Electron's licence files alongside `shell/`, update
     `NOTICE.md` and `THIRD_PARTY.md`, and note the dynamically linked LGPL-2.1 `ffmpeg.dll`
     for Sumeet under `mission.md` Authority before tagging a release.

---

## Fork 7: Window state persistence across restarts & pre-cutover Tauri `localStorage` (`astromech-l7pn`)

**Options:**
- **A. Remember the HTTP port and ask the OS for it again on the next start.** Keeps
  `localStorage` working when the port is free, but loses all saved window state whenever
  another process takes the port or the Chromium profile is cleared.
- **B. Persist window state in the core's data directory (`<data_dir>/ui-state.json`) via
  `window_state` / `set_window_state` (Chosen).**

**Decision:** **B.** The five window-saved choices (ship engineering plans, Odyssey suit picks,
picked controller preset, Controller activity filter, route sidebar collapsed state) now live
in `<data_dir>/ui-state.json`, written atomically by `astromech-core` with key/value/total
size bounds (`crates/astromech-core/src/ui_state.rs`). The page hydrates them from the core on
startup (`app/src/lib/windowState.svelte.ts`) and writes changes back over `POST /api/call`, so
they survive ephemeral HTTP port changes on every core restart and cleared Chromium profiles.

**Pre-cutover Tauri WebView2 `localStorage`:** **Reset once on the Tauri → Electron cutover
upgrade, and called out explicitly in the cutover release notes.** Frozen `v1.0.0-alpha.6`
(Tauri/WebView2) is already shipped and stores those five keys inside WebView2's Chromium
LevelDB profile directory; parsing LevelDB internals out of WebView2's profile is undocumented
and fragile, and no intermediate Tauri migration release is planned before the cutover
(`astromech-0enr`). All core-owned data (`astromech.toml`, `astromech.sqlite`,
`device-overrides.json`, `history.sqlite`, search filters, routes, text size, mic calibration,
learned phrases) carries over untouched. The cutover release notes (`docs/releases/v*.md`) must
note explicitly that upgrading from the Tauri alpha resets saved ship engineering plans,
Odyssey suit picks, the picked controller preset, the Controller activity filter and the route
sidebar's collapsed state once, and that from the cutover release onward they are stored in
astromech's data folder (`ui-state.json`) and survive all future restarts and updates.
