---
schema: atelier.mission
schema_version: 3
id: astromech-p6lu
title: Replace Tauri with a GPUI daemon and an on-demand Electron window
status: open
labels: []
lead: mcp:launch:b03067fe5fed1d6047b5096b139c6951ab3f780416c526922695ecec7b4ca4d1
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

1. **A thin, on-demand Electron shell** for the full 25-screen desk window, loading the Svelte
   app served directly by the Rust daemon over a localhost HTTP + SSE API — keeping zero
   Chromium processes alive when the window is closed, pinning one exact Chromium build across
   CI and Windows users, and letting any local browser (and later a LAN tablet/phone) talk to
   the exact same API.
2. **GPUI native surfaces (`astromech-core.exe` or a GPU-isolated native companion)** for
   sub-50 ms, zero-Chromium desktop system and flat-screen in-flight surfaces: a branded custom
   tray popover (replacing the plain Win32 `HMENU`) and click-through, non-activating corner
   callout popups (e.g., route/system arrival summary while flying in Borderless mode).

## Outcome

Tauri and WebView2 are completely removed from the repository and shipped builds. The work
lands in two releasable phases so Tauri removal never waits on or risks breaking on GPUI:

- **Phase 1 (Tauri removal — shippable on its own):** `astromech-core.exe` runs as a lean
  `tray-icon` Rust daemon serving `astromech-api`, SSE pushes, and the embedded Svelte bundle
  over localhost HTTP, launching a thin, pinned Electron shell on demand and tearing down every
  Electron/Chromium process when the window closes. All Tauri/WebView2 dependencies are deleted
  atomically alongside the rebuilt NSIS installer, backwards-compatible updater, CI workflows,
  and Windows smoke/cost suites.
- **Phase 2 (GPUI native surfaces):** GPUI 0.3 layers on top with verified GPU device-loss
  containment (so a GPU driver reset never aborts the daemon holding PTT and the kill switch),
  delivering the branded GPUI tray popover and non-activating, click-through GPUI corner
  callout popups for flat-screen flight.

Every existing Svelte page, browser test, journey test, and static preview keeps working.
Legacy installs from the last Tauri release (`v1.0.0-alpha.6` or any later Tauri hotfix)
auto-update cleanly into the new layout via `latest.json`'s full `zip`, while new installs
prefer a small optional `core_zip` when the installed Electron shell version is unchanged.

## Success criteria

- **no-tauri**: Zero `tauri`, `wry`, `tao`, `webview2-com`, `@tauri-apps/*`, or `app/src-tauri`
  references remain in `Cargo.toml`, `Cargo.lock`, `app/package.json`, CI, or release builds.
  Checked by `cargo metadata`, `Cargo.lock` and `app/package.json` inspection, and
  `scripts/check-deps.py`. Every Cargo feature shipped on Windows (including the GPUI feature,
  excluding `astromech-voice`'s GPL `sherpa`) passes `cargo deny --features <desktop-feature>
  --target x86_64-pc-windows-msvc check` in CI, and Electron's `LICENSES.chromium.html` /
  `LICENSE` ship with `shell/` and are credited in `NOTICE.md` / `THIRD_PARTY.md`.
- **http-and-browser-first**: Every `Exposure::Window` command in `astromech-api::Registry` and
  every live push topic (`input` opt-in only, `route`, progress streams) works over
  `astromech-core`'s localhost HTTP + SSE server, guarded by the per-run bearer token and
  `Host`/`Origin`/`Sec-Fetch-Site` checks. `Exposure::Local` commands (`quit`, `open_window`)
  are refused with `Origin::AppWindow`. Proven by an automated `every_window_command` HTTP
  test, negative security tests, the full `app/journeys/*.journey.ts` suite running directly
  against `astromech-core`'s HTTP + SSE server in CI (not the Vite TCP bridge), and
  `scripts/check-dist.py`.
- **electron-window-lifecycle**: Opening the window (tray, Start Menu, second start with
  `--route`, or `astromech-shell.exe` forwarder) launches or focuses (verified foreground via
  `AllowSetForegroundWindow`) the thin Electron shell at the requested route with `1100 × 700`
  minimum-size enforcement; closing the window terminates all Electron/Chromium processes within
  15 s across 5 open/close cycles; median window open is `< 2.0 s` on Windows CI; killing the
  Electron process leaves the daemon, tray, voice, and Raw Input alive and allows clean reopen;
  idle CPU is ≤ 1% of the machine windowless and open. Proven by `scripts/app_cost.py` in
  `.github/workflows/app-cost.yml`.
- **install-and-upgrade**: Windows Release CI builds an unsigned per-user NSIS installer,
  passes the full `scripts/onboarding_smoke.py` run (install → wizard → live `gear down`
  against `mockgame.exe` → every module opened with zero broken calls → kill switch with window
  open and closed, within the 5-minute budget), and passes `scripts/upgrade_smoke.py` upgrading
  from the last Tauri release (`v1.0.0-alpha.6`+) via both the in-app signed updater and NSIS
  installer. `latest.json` keeps top-level `zip` as the full tree for legacy installs and adds
  optional `core_zip` + `shell_version` so new installs download only the small core+UI zip
  when Electron is unchanged.
- **gpui-daemon-and-surfaces**: The daemon runs windowless (`--background`) with zero
  Electron/Chromium processes and survives GPU init failure or D3D11 device loss without
  aborting PTT or the kill switch; opens a branded GPUI tray popover styled to `DESIGN.md` with
  every tray action working; and shows a non-activating, click-through GPUI corner callout
  popup on external-route arrival (suppressing `route.from_game()` galaxy-map routes) and
  eligible non-HUD callouts, proven against `mockgame.exe` by verifying both that foreground
  focus stays on `mockgame.exe` and that a synthetic mouse click at the card's coordinates
  passes through to `mockgame.exe`.
- **not-proven-at-close (explicitly left for Sumeet on real hardware)**: Real-game frame-time /
  FreeSync VRR impact alongside Elite Dangerous (Borderless) on Sumeet's RX 9070 XT (an early
  probe exe is published by `astromech-2mfo` so Sumeet can test this before `astromech-4kli`
  lands), subjective visual/ergonomic sign-off on the GPUI tray popover and corner callout
  timing in real flight, and real-microphone voice rounds.

## Scope

### Phase 1 — Walking Skeleton & Atomic Tauri Removal (shippable standalone)
- `astromech-ydr6` *(Walking Skeleton, starts immediately)*: Localhost `axum` HTTP + SSE server
  serving `astromech-api::Registry` and `app/dist` (embedded behind `embed-assets`, or
  `--assets-dir`), HTTP+SSE transport in `app/src/lib/transport.ts`, `every_window_command`
  HTTP test, and `app/journeys/harness.ts` migrated off the Vite TCP bridge onto the daemon's
  HTTP + SSE server.
- `astromech-g5ba`: Thin, on-demand Electron desktop shell (`shell/`) + Rust stdin/stdout JSON
  supervisor (`AllowSetForegroundWindow` focus chain, `UiState { window, page, window_pid }`,
  navigation lock-down, `render-process-gone`, Electron licence files).
- `astromech-0enr`: Atomic cutover from Tauri to `crates/astromech-app` (`tray-icon` daemon +
  Electron supervisor) with NSIS installer, backwards-compatible `latest.json` (`zip` +
  `core_zip`), updated `ci.yml`/`release.yml`/`criteria.yml`/`app-cost.yml`, updated
  `onboarding_smoke.py`/`upgrade_smoke.py`/`app_cost.py`, migrated `app/src-tauri/tests/*` and
  the 3 Tauri browser tests, and complete deletion of `app/src-tauri` and all Tauri/WebView2
  dependencies.

### Phase 2 — GPUI Enabler, Native Surfaces & Wrap-up
- `astromech-2mfo` *(Enabler, starts immediately in parallel with `astromech-ydr6`)*: Verify
  `gpui` 0.3.0 + `tray-icon` on Windows CI (`windows-latest` software WARP), `cargo deny` with
  the GPUI feature enabled, Raw Input coexistence, D3D11 init-failure / device-loss
  containment, layered click-through (`WS_EX_LAYERED` + real click landing in `mockgame.exe`),
  and publish the probe exe as a CI artifact for Sumeet's early FreeSync/VRR check beside Elite.
- `astromech-swgv`: Layer GPUI onto the Tauri-free daemon (or GPU-isolated helper per
  `astromech-2mfo`'s containment decision) to deliver the branded GPUI tray popover with
  fallback safety.
- `astromech-4kli`: Non-activating, click-through GPUI in-flight corner callout popups
  (superseding `WindowsNotifier`, suppressing `route.from_game()`, using a structured
  `CalloutCard` sink seam, with Settings toggle and focus + click-through verification against
  `mockgame.exe`).
- `astromech-a41k`: Final updates to `docs/ARCHITECTURE.md` (recording `astromech-6i8s`
  superseded and confirming Spike S1 / `astromech-overlay` unchanged), `docs/V1-DESIGN.md`,
  `CONTRIBUTING.md`, `AGENTS.md`, `README.md`, and `docs/guide/`.

### Out of Scope
- **Rewriting the 25 Svelte screens in GPUI.** All full-window screens stay Svelte 5 + TS.
- **SteamVR / OpenVR overlay implementation.** Spike S1 (`docs/ARCHITECTURE.md §17.4`),
  `crates/astromech-overlay` (egui), and its three backlog items (`astromech-d4p9`,
  `astromech-iw0s`, `astromech-um0g`) remain untouched by this mission. Any future decision to
  replace egui with GPUI for VR requires its own spike proving public D3D11 texture export.
- **LAN / remote tablet/phone network binding and plain-browser human login UI.** The HTTP
  server binds strictly to `127.0.0.1` in this mission; Electron injects the bearer token via
  its sandboxed preload and tests inject it via Playwright `addInitScript`. Opt-in LAN binding,
  pairing, and a read-only LAN exposure tier wait for a dedicated follow-up item.
- **New Elite Dangerous game features** beyond the GPUI tray popover and corner arrival/route
  callout popup.
- **Code signing or macOS/Linux desktop packaging.** Windows x64 per-user unsigned NSIS remains
  the shipped target; Linux stays headless core + CI/dev/tests.

## Authority

Sumeet gave the direction in conversation on 25 Dec 2026 (replacing Tauri with a GPUI daemon
for tray/HUD surfaces + an on-demand Electron window over an HTTP API) and requested
independent plan review by Claude Fable and a separate Gemini Neon thread.

The mission lead may decide crate layout, exact HTTP route paths, Electron NSIS build tooling,
in-process vs helper-process GPUI device-loss containment based on `astromech-2mfo`'s findings,
GPUI tray/callout micro-layout within `design.md` and `DESIGN.md`, and item splits as early
findings land.

**Must wait for Sumeet (irreversible or reserved):**
- Publishing a GitHub Release tag (`v*`), rotating `ASTROMECH_UPDATE_KEY`, or changing the
  signed update manifest contract in a way that breaks installs from the last Tauri release
  (`v1.0.0-alpha.6`+) from auto-updating.
- **Electron's bundled `ffmpeg.dll` (LGPL-2.1, dynamically linked):** shipping stock Electron's
  LGPL-2.1 `ffmpeg.dll` (standard for MIT Electron apps; dynamically linked, not statically
  linked like GPL `sherpa-onnx`) vs stripping it—flagged explicitly in `decisions.md` Fork 6
  for Sumeet's confirmation before any release tag. Adding any other copyleft/non-permissive
  dependency or changing the MIT source licence also waits for Sumeet.
- Enabling LAN network binding by default or relaxing localhost token/origin protections.
- Dropping GPUI if `astromech-2mfo` hits an unresolvable Windows WARP/toolchain/licence
  blocker (Phase 1 `no-tauri` may still finish cleanly while returning to Sumeet on Phase 2).
- Dropping the upgrade test from the last Tauri release, dropping the zero-Electron-when-closed
  guarantee, or shipping mocked passes in Windows smoke/lifecycle checks.

## Result

## Plan responses

- 1-20xx.1: fixed in 26f245367dade40a13c276858a521d9f50a0894e
- 1-20xx.2: fixed in 26f245367dade40a13c276858a521d9f50a0894e
- 1-20xx.3: fixed in 26f245367dade40a13c276858a521d9f50a0894e
- 1-20xx.4: fixed in 26f245367dade40a13c276858a521d9f50a0894e
- 1-20xx.5: fixed in 26f245367dade40a13c276858a521d9f50a0894e
- 1-20xx.6: fixed in 26f245367dade40a13c276858a521d9f50a0894e
- 1-20xx.7: fixed in 26f245367dade40a13c276858a521d9f50a0894e
- 1-20xx.8: fixed in 26f245367dade40a13c276858a521d9f50a0894e
- 1-36sp.1: fixed in 26f245367dade40a13c276858a521d9f50a0894e
- 1-36sp.2: fixed in 26f245367dade40a13c276858a521d9f50a0894e
- 1-36sp.3: fixed in 26f245367dade40a13c276858a521d9f50a0894e
- 1-36sp.4: fixed in 26f245367dade40a13c276858a521d9f50a0894e
- 1-36sp.5: fixed in 26f245367dade40a13c276858a521d9f50a0894e
- 1-36sp.6: fixed in 26f245367dade40a13c276858a521d9f50a0894e
- 1-36sp.7: fixed in 26f245367dade40a13c276858a521d9f50a0894e
- 1-36sp.8: fixed in 26f245367dade40a13c276858a521d9f50a0894e
