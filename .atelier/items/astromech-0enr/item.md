---
schema: atelier.item
schema_version: 3
id: astromech-0enr
title: Cut over from Tauri to tray-icon daemon + Electron shell with NSIS, updater, CI, and smoke/cost suites
status: building
mission: astromech-p6lu
labels:
- infra
priority: high
blocked_by:
- astromech-ydr6
- astromech-g5ba
implementers:
- thread:delegated-task:command%3Amcp%3Ad051449a-30de-4539-96d2-84ae1e294481%3Adelegate-task%3Aimpl-astromech-0enr-r1
ready: null
trivial: null
caused_by: null
created_at: 2026-12-25T06:23:38.322Z
---

## Goal

Complete Phase 1 in one atomic, green cutover: replace `app/src-tauri` with
`crates/astromech-app` (a `tray-icon` Rust daemon supervising the on-demand Electron window,
with embedded Svelte assets behind `embed-assets`), delete every Tauri/WebView2 dependency and
migrate the three Tauri browser tests + six integration test suites, and rebuild Windows NSIS
packaging, the backwards-compatible `latest.json` updater, CI workflows, and all Windows
smoke/cost suites so `main` never loses buildability, installability, or smoke coverage.

## Ready for review

- [ ] `crates/astromech-app` replaces `app/src-tauri` (preserving package name `astromech-app`,
  binary name `astromech-core`, CLI flags, `Local\astromech-core` mutex, `astromech-shell.exe`
  forwarder contract, and all six integration tests migrated from `app/src-tauri/tests/` to
  `crates/astromech-app/tests/`). Uses `tray-icon` + native dark Win32 menu + the Electron
  supervisor from `astromech-g5ba` + opt-in SSE `input` press-listener wiring, gated behind the
  `window` feature (default features stay headless on Linux).
- [ ] All Tauri and WebView2 artefacts are deleted: `app/src-tauri`, `tauri` / `wry` / `tao` /
  `webview2-com` in `Cargo.toml` / `Cargo.lock`, `@tauri-apps/api` and `@tauri-apps/cli` in
  `app/package.json`, and the Tauri branch of `app/src/lib/transport.ts`. Verified by `cargo
  metadata`, `Cargo.lock`, `app/package.json`, and `scripts/check-deps.py`.
- [ ] `app/src/lib/proxy.browser.test.ts`, `app/src/lib/ui/staleTauri.browser.test.ts`, and
  `app/src/lib/ui/tauriFailure.browser.test.ts` are migrated onto the HTTP + SSE transport
  without losing their regression coverage, and `pnpm test` passes.
- [ ] `scripts/set-version.py`, `.github/workflows/ci.yml`, `.github/workflows/criteria.yml`,
  and `.github/workflows/release.yml` are updated for `crates/astromech-app` + `shell/` with
  zero `app/src-tauri` or `pnpm tauri` references. `release.yml` builds an unsigned per-user
  Windows NSIS installer containing `astromech-core.exe` (with `embed-assets`),
  `astromech-voice-worker.exe`, `astromech-shell.exe`, `starmap.db`, notices (`NOTICE.md`,
  `THIRD_PARTY.md`, `LICENSE`, `COPYING-GPL-3.0.txt`, Electron `LICENSES.chromium.html`), and
  `shell/`, with NSIS `PREINSTALL`/`PREUNINSTALL` stopping `astromech-window.exe` alongside the
  core/worker/forwarder.
- [ ] Backwards-compatible updater (`decisions.md` Fork 5): `scripts/pack-update.py` preserves
  subdirectories (`shell/...`); `latest.json` keeps top-level `{ zip, sha256, url }` pointing
  to the **full** zip (so frozen installs from the last Tauri release auto-update cleanly with
  `shell/`) and adds optional `{ core_zip, core_sha256, core_url, shell_version }` that new
  daemons prefer when `shell/astromech-window.exe` is present and matches `shell_version`;
  `LOCKED_EXES` in `crates/astromech-core/src/update.rs` includes `astromech-window.exe`.
- [ ] `scripts/onboarding_smoke.py` drives Electron over CDP (closing via `UiState::window_pid`)
  and passes end-to-end under the 5-minute budget; `scripts/upgrade_smoke.py` is updated to
  start from the one-process last Tauri release (`v1.0.0-alpha.6`+) and passes both the
  in-app signed updater and NSIS installer routes.
- [ ] `scripts/webview_cost.py` and `.github/workflows/webview-cost.yml` are replaced by
  `scripts/app_cost.py` / `.github/workflows/app-cost.yml` gating: windowless daemon with 0
  Electron processes, open/route/focus (verified foreground) / close over 5 cycles with 0
  Electron processes left within 15 s of each close, median window open `< 2.0 s`, Electron
  crash recovery (daemon/tray/Raw Input survive and reopen cleanly), quit with window open, and
  idle CPU ≤ 1% windowless and open.
- [ ] `NOTICE.md` and `THIRD_PARTY.md` credit Electron/Chromium (including its dynamically
  linked LGPL-2.1 `ffmpeg.dll`, flagged for Sumeet before tagging a release).
- [ ] The cutover's release notes draft (or release-notes checklist in `docs/releases/` /
  `astromech-0enr` Report) explicitly states that updating from a Tauri alpha resets saved
  engineering plans, Odyssey picks, the picked controller preset, the Controller activity
  filter, and the route sidebar's fold once (`decisions.md` Fork 7), after which they persist
  in `<data_dir>/ui-state.json`.

## Scope

In: `crates/astromech-app` (`tray-icon` host), Tauri/WebView2 removal, test migrations, NSIS
installer, backwards-compatible `latest.json` (`zip` + `core_zip`), `pack-update.py`,
`LOCKED_EXES`, CI/release/criteria/app-cost workflows, and onboarding/upgrade/cost scripts.

Out: GPUI surfaces (`astromech-swgv`, `astromech-4kli`), code signing, or publishing a `v*`
release tag.

## Context

Completes Phase 1 (`no-tauri`, `electron-window-lifecycle`, `install-and-upgrade`) as a fully
shippable, Tauri-free release before Phase 2 adds GPUI on top.
