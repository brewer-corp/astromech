---
schema: atelier.mission
schema_version: 3
id: astromech-p6lu
title: Replace Tauri with a GPUI daemon and an on-demand Electron window
status: open
labels: []
lead: null
planners:
- 6b541844-bbf9-4d32-b2a5-487a21250ee5
ready: null
created_at: 2026-12-25T06:21:15.560Z
---

## Why

Sumeet decided on 25 Dec 2026 to leave Tauri behind rather than keep paying the worst costs of
both worlds. Today `astromech-core.exe` carries the web-stack split (104k LOC Rust + 32k LOC
Svelte/TS, `ts-rs` bindings, JSON command boundary) while fighting an OS-managed WebView2
runtime we neither bundle nor control: `tao` hijacks process-wide Raw Input registration on
startup (`app/src-tauri/src/host.rs`), creating a WebView2 window on the main thread can
deadlock on Windows, dying WebView2 renderer/browser processes require raw `webview2-com`
recovery handlers, dark tray menus require `uxtheme.dll` ordinal hacks, Linux CI must compile
around WebKitGTK with feature gates, and an 814-line `scripts/webview_cost.py` harness exists
solely to police WebView2 teardown leaks.

At the same time, rewriting all 25 data-dense Svelte screens (keybinds, VKB sheets, engineer
trees, Places finders, build planner, route timeline, exploration, Powerplay, logbook) into
GPUI would discard mature CSS layout/typography (`DESIGN.md`), 63 Playwright browser tests,
standalone web previews, and a future browser/tablet dashboard.

The split Sumeet chose gives each stack the job it excels at:

1. **GPUI in the always-on Rust daemon (`astromech-core.exe`)** for native, sub-50 ms,
   zero-Chromium system and in-flight surfaces: a branded custom tray popover (replacing the
   plain Win32 `HMENU`), click-through non-activating corner callout popups (e.g., route/system
   arrival summary while flying), and a DirectX 11 foundation for a future SteamVR overlay.
2. **A thin, on-demand Electron shell** for the full 25-screen desk window, loading the Svelte
   app served directly by the daemon over a local HTTP + SSE API — keeping zero Chromium
   processes alive when the window is closed, pinning one exact Chromium build across CI and
   Windows users, and letting any local browser (and later a LAN tablet/phone) talk to the
   exact same API.

## Outcome

Tauri and WebView2 are completely removed from the repository and shipped builds.
`astromech-core.exe` is an always-on Rust daemon hosted on GPUI (`QuitMode::Explicit`) that
owns the core pipeline, voice, Raw Input, `SendInput`, updater, an embedded localhost HTTP + SSE
server serving `astromech-api` and the built Svelte frontend, a branded GPUI tray popover, and
non-activating GPUI corner callout popups during flight.

Opening the full window launches a thin, pinned Electron shell against the daemon's localhost
HTTP endpoint; closing the window terminates every Electron/Chromium process completely. Every
existing Svelte page, browser test, journey test, and static preview keeps working. Routine
signed in-app updates still ship small `astromech-core.exe` zips (including the embedded
Svelte bundle) without re-downloading Chromium unless the Electron runtime itself changes.

Worth shipping incrementally on their own:
- the GPUI platform/Raw Input/license enabler;
- the localhost HTTP + SSE server and `transport.ts` adapter (which immediately lets the real
  Svelte app run directly in any local browser against `astromech-core`).

## Success criteria

- **no-tauri**: Zero `tauri`, `wry`, `tao`, `webview2-com`, `@tauri-apps/*`, or `app/src-tauri`
  references remain in `Cargo.toml`, `Cargo.lock`, `app/package.json`, CI, or release builds.
  Checked by `cargo metadata`, `app/package.json` inspection, `scripts/check-deps.py`, and
  `cargo deny check` passing on CI.
- **http-and-browser-first**: Every `Exposure::Window` command in `astromech-api::Registry` and
  every live push topic (`input`, `route`, progress streams) works over `astromech-core`'s
  localhost HTTP + SSE server, guarded by the per-run token and `Host`/`Origin`/`Sec-Fetch-Site`
  checks. `Exposure::Local` commands (`quit`, `open_window`) are refused with `Origin::AppWindow`.
  Proven by automated Rust HTTP API tests, the full `app/journeys/*.journey.ts` suite in CI,
  and `scripts/check-dist.py` confirming no preview/fixture code ships in `app/dist`.
- **gpui-daemon-and-surfaces**: `astromech-core.exe` starts windowless (`--background`) on GPUI
  with zero Electron/Chromium processes, opens a branded GPUI tray popover styled to
  `DESIGN.md` with every tray action working (`Open`, `Pause voice`, `Kill switch`, `Check for
  updates`, `Restart to update`, `Save diagnostics`, `Finish setup`, `Quit`), and shows a
  non-activating, click-through GPUI corner callout popup on route/system arrival without
  stealing focus from `mockgame.exe`. Proven by unit/integration tests plus the Windows smoke
  harness.
- **electron-window-lifecycle**: Opening the window (tray, Start Menu, second start with
  `--route`, or `astromech-shell.exe` forwarder) launches or focuses the thin Electron shell at
  the requested route with `1100 × 700` minimum-size enforcement; closing the window terminates
  all Electron/Chromium processes within 15 s across 5 open/close cycles; killing the Electron
  process leaves the daemon, tray, voice, and Raw Input alive and allows clean reopen; idle CPU
  is ≤ 1% of the machine windowless and open. Proven by the replacement Windows lifecycle/cost
  CI workflow (`scripts/app_cost.py`).
- **install-and-upgrade**: Windows Release CI builds a per-user unsigned NSIS installer,
  passes the full `scripts/onboarding_smoke.py` run (install → wizard → live `gear down`
  against `mockgame.exe` → every module opened with zero broken calls → kill switch with window
  open and closed, within the 5-minute budget), and passes `scripts/upgrade_smoke.py` upgrading
  from the previous Tauri release (`v1.0.0-alpha.6`) via both the in-app signed updater and NSIS
  installer. Routine update zips do not repack the unchanged Electron runtime.
- **not-proven-at-close (explicitly left for Sumeet on real hardware)**: Real-game frame-time /
  VRR (FreeSync) impact alongside Elite Dangerous (Borderless and SteamVR) on Sumeet's RX 9070
  XT, subjective visual/ergonomic sign-off on the GPUI tray popover and corner callout timing
  in real flight, and real-microphone voice rounds.

## Scope

### Enablers (land first)
- `astromech-2mfo`: Verify standalone `gpui` + tray crate versions, `cargo-deny` license
  compatibility, Linux headless build gating (no GPU/display libraries required for `--world`
  or Linux CI), GPUI Windows Raw Input coexistence with `astromech-input::listen`, and
  `WS_EX_NOACTIVATE` / `WS_EX_TOPMOST` / `WS_EX_TRANSPARENT` popup window flags.

### Walking Skeleton
- `astromech-ydr6`: Localhost HTTP + SSE server in `astromech-core` (wrapping
  `astromech-api::Registry` and serving the embedded Svelte `app/dist` bundle) + HTTP transport
  in `app/src/lib/transport.ts`, proving the real Svelte app works end-to-end directly in
  Chromium without Tauri. (Can run in parallel with `astromech-2mfo`.)

### Delivery
- `astromech-g5ba`: Thin, on-demand Electron desktop shell (`shell/`) + Rust `Ui` adapter for
  spawning, routing, focusing, and tearing down the Electron window.
- `astromech-swgv`: GPUI daemon host (`crates/astromech-app`, replacing `app/src-tauri`) with
  the branded GPUI tray popover and full removal of Tauri/WebView2.
- `astromech-4kli`: GPUI in-flight corner callout popups (route/system arrival summary +
  callout feed, with a Settings toggle and non-focus-stealing verification against
  `mockgame.exe`).
- `astromech-0enr`: Windows NSIS packaging, split/incremental signed-zip in-app updater
  support, updated CI workflows, `scripts/onboarding_smoke.py`, `scripts/upgrade_smoke.py`, and
  the replacement `scripts/app_cost.py` lifecycle/cost workflow.
- `astromech-a41k`: Updated `app/journeys/` harness, `docs/ARCHITECTURE.md`,
  `docs/V1-DESIGN.md`, `CONTRIBUTING.md`, `AGENTS.md`, `README.md`, and `docs/guide/`.

### Out of Scope
- **Rewriting the 25 Svelte screens in GPUI.** All full-window screens stay Svelte 5 + TS.
- **SteamVR / OpenVR overlay implementation.** GPUI's DX11 daemon lays the foundation, but
  OpenVR texture integration and in-headset panels stay in their own future mission.
- **LAN / remote tablet/phone network binding.** The HTTP server binds strictly to `127.0.0.1`
  in this mission. Opt-in LAN binding, pairing, and a narrower read-only LAN exposure tier wait
  for a dedicated follow-up item.
- **New Elite Dangerous game features** beyond the GPUI tray popover and corner arrival/route
  callout popup.
- **Code signing or macOS/Linux desktop packaging.** Windows x64 per-user unsigned NSIS remains
  the shipped target; Linux stays headless core + CI/dev/tests.

## Authority

Sumeet gave the direction in conversation on 25 Dec 2026 (replacing Tauri with a GPUI daemon
for tray/HUD/future-VR surfaces + an on-demand Electron window over an HTTP API) and requested
independent plan review by Claude Fable and a separate Gemini Neon thread.

The mission lead may decide crate layout, exact HTTP route paths, Electron build tooling
(direct NSIS script vs `electron-builder`), GPUI tray/callout micro-layout within `design.md`
and `DESIGN.md`, and item sequencing or splits as early findings land.

**Must wait for Sumeet (irreversible or reserved):**
- Publishing a GitHub Release tag (`v*`), rotating `ASTROMECH_UPDATE_KEY`, or changing the
  signed update manifest contract in a way that breaks `v1.0.0-alpha.6` installs from
  auto-updating.
- Adding any copyleft/non-permissive dependency (beyond the existing `sherpa` voice-worker
  exception) or changing the MIT source licence.
- Enabling LAN network binding by default or relaxing localhost token/origin protections.
- Dropping the upgrade test from `v1.0.0-alpha.6`, dropping the zero-Electron-when-closed
  guarantee, or shipping mocked passes in Windows smoke/lifecycle checks.

## Result
