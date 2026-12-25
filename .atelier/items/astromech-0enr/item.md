---
schema: atelier.item
schema_version: 3
id: astromech-0enr
title: Cut over from Tauri to tray-icon daemon + Electron shell with NSIS, updater, CI, and smoke/cost suites
status: open
mission: astromech-p6lu
labels:
- infra
priority: high
blocked_by:
- astromech-ydr6
- astromech-g5ba
implementers: []
ready: null
trivial: null
caused_by: null
created_at: 2026-12-25T06:23:38.322Z
---

## Goal

Rewire Windows packaging, the signed in-app updater, CI workflows, and Windows smoke/cost
verification so the GPUI + Electron app installs cleanly per-user, upgrades cleanly from the
previous Tauri release (`v1.0.0-alpha.6`), keeps routine update zips small, and proves all
lifecycle and resource gates in CI.

## Ready for review

- [ ] `.github/workflows/release.yml` builds an unsigned per-user Windows NSIS installer
  without Tauri, installing `astromech-core.exe` (with GPUI + embedded Svelte assets),
  `astromech-voice-worker.exe`, `astromech-shell.exe`, `starmap.db`, notices, and `shell/`
  (pinned Electron runtime).
- [ ] `scripts/pack-update.py` and `crates/astromech-core/src/update.rs` support incremental
  routine updates (overlaying `astromech-core.exe` + worker + `shell/resources/app/` without
  repacking unchanged Electron binaries) *and* cleanly handle missing/mismatched Electron
  runtimes when upgrading from a pre-Electron Tauri release (`v1.0.0-alpha.6`), preserving
  ed25519 signature + SHA-256 verification.
- [ ] `scripts/onboarding_smoke.py` drives the installed Electron window over CDP and passes
  end-to-end (install → onboarding wizard → live `gear down` vs `mockgame.exe` → every module
  opened with zero broken calls → kill switch with window open and closed, under the 5-minute
  budget).
- [ ] `scripts/upgrade_smoke.py` passes upgrading from `v1.0.0-alpha.6` (Tauri) to the new
  GPUI + Electron build via both the in-app signed updater and the NSIS installer, proving
  clean quit, single daemon, working Electron window at `--route settings`, and working
  `astromech-shell.exe` forwarder.
- [ ] `scripts/webview_cost.py` and `.github/workflows/webview-cost.yml` are replaced by
  `scripts/app_cost.py` / `.github/workflows/app-cost.yml` measuring and gating: windowless
  GPUI daemon with 0 Electron processes, open/route/close over 5 cycles with 0 Electron
  processes left within 15 s of each close, Electron crash recovery (daemon/tray/Raw Input
  stay alive and reopen cleanly), quit with window open, and idle CPU ≤ 1% windowless and open.
- [ ] `.github/workflows/ci.yml` passes cleanly on both Linux (headless) and Windows (GPUI +
  Electron build and tests).

## Scope

In: NSIS installer script/build, updater split/migration logic, `release.yml`, `ci.yml`,
`app-cost.yml`, `onboarding_smoke.py`, `upgrade_smoke.py`, `app_cost.py`.

Out: code signing, macOS/Linux desktop installers, or publishing a `v*` release tag (reserved
for Sumeet).

## Context

Delivers `electron-window-lifecycle` and `install-and-upgrade` criteria for mission
`astromech-p6lu`. Lead should verify `v1.0.0-alpha.6`'s `apply_update` subdirectory handling
before finalizing the updater zip layout (Assumption 5 in `architecture.md`).
