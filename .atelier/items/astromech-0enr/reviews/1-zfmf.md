---
schema: atelier.review
schema_version: 3
round: 1
commit: 7bef15f79e7bd1aba799e881f5984b32966f890b
reviewers:
- thread:delegated-task:command%3Amcp%3Ad2162865-aa44-472a-966f-04895168620e%3Adelegate-task%3Areview-astromech-0enr-r1
model: null
verdict: approve
created_at: 2026-12-25T12:40:22.928Z
---

## Summary

Reviewed `main...7bef15f79e7bd1aba799e881f5984b32966f890b` against `astromech-0enr`'s Goal,
all nine Ready-for-review lines, and `astromech-p6lu`'s mission decisions (Forks 1–7).

**Size:**
- **Complexity:** high — atomically replaces `app/src-tauri` with `crates/astromech-app`, adds
  the custom NSIS installer and split full/core in-app updater, migrates three browser tests
  and six integration tests, and rewrites all CI/release workflows and Windows smoke/cost
  harnesses.
- **Value:** high — completes Phase 1 (`no-tauri`, `electron-window-lifecycle`,
  `install-and-upgrade`) as a shippable Tauri-free release and unblocks Phase 2 GPUI work
  (`astromech-swgv`).
- **Risk of merging it:** medium — touches installer, updater, and upgrade paths that reach
  existing `v1.0.0-alpha.6` users, though every Windows workflow (CI, App window cost, Release
  dry run + `v1.0.0-alpha.6` upgrade smoke) passed on real runners and nothing is tagged or
  published yet.

**What I checked and how:**
- **Rust host & core (`crates/astromech-app`, `crates/astromech-core`):** read `Cargo.toml`,
  `build.rs`, `src/main.rs`, `src/host.rs`, `src/tray.rs` (diffed against the old Tauri
  `tray.rs`), `windows/astromech-core.exe.manifest`, `app.rs`, `update.rs`, `sign-update.rs`,
  `cli.rs`, `crash.rs`, and `diagnostics.rs`. Verified `TrayUi`'s `REFRESH_QUEUED` coalescing,
  main-thread message loop, drop/shutdown ordering, `window`/`embed-assets` feature gating,
  clean migration of all six `tests/*.rs` + `tests/support/mod.rs`, `LOCKED_EXES`, split
  manifest `pick`/`stage` logic, and `Alpha6Manifest` backwards-compatibility test.
- **Tauri/WebView2 removal:** ran `git grep` across `7bef15f7` (`Cargo.lock`, code, scripts,
  workflows, `app/package.json`) and reproduced `scripts/check-deps.py` locally (`34 workspace
  crates, 808 packages, no Tauri`; only `tauri-winrt-notification` via `notify-rust`/`gpui`
  remains and is explicitly documented and allowlisted).
- **Frontend & tests (`app/`, `shell/`):** inspected `app/src/lib/transport.ts`, `main.ts`,
  `app/src/test/core.ts`, `coreCalls.browser.test.ts`, `staleCore.browser.test.ts`,
  `coreFailure.browser.test.ts`, `transport.test.ts`, `eslint.config.js`, `package.json`, and
  `shell/scripts/stage.js`. Confirmed regression coverage is preserved (with added offline core
  coverage) and `set-version.py` matches `shell/package.json` and all 34 `version.workspace =
  true` crate manifests.
- **Installer, updater & workflows:** reviewed `installer/astromech.nsi`,
  `scripts/stage-install.py`, `scripts/build-installer.py`, `scripts/pack-update.py`,
  `scripts/set-version.py`, `.github/workflows/{ci,criteria,release,app-cost}.yml`,
  `scripts/onboarding_smoke.py`, `scripts/upgrade_smoke.py`, `scripts/app_cost.py`,
  `NOTICE.md`, `THIRD_PARTY.md`, and `docs/releases/electron-cutover.md`.
- **Reproduced local checks & verified CI runs:** ran `scripts/check-deps.py`,
  `scripts/test_pack_update.py` (5/5 ok), `scripts/test_app_cost.py` (26/26 ok), and
  `scripts/check-guide.py` (23 pages, 0 problems) against `7bef15f7`. Verified via `gh run view`
  and job logs that CI (`51783958781` on `f5608312`), App window cost (`51780566021` on
  `5a2145ad`, including the non-vacuous foreground-lock note and all gates PASS), and Release
  dry run (`51783884610` on `a5ba67ec`, including `onboarding_smoke.py` and `upgrade_smoke.py`
  from `v1.0.0-alpha.6` through updater full zip, small zip, NSIS upgrade, and clean uninstall)
  all completed green.

**What I could not check directly:**
- Interactive Windows GUI / real-game behaviour on local hardware (this machine is Linux);
  relied on the verified Windows GitHub Actions logs for the MSVC build, NSIS installer, CDP
  onboarding smoke, `v1.0.0-alpha.6` upgrade smoke, and `app_cost.py` measurements.
- End-to-end `v1.0.0-alpha.6` HTTP download + ed25519 verification against a live signed feed
  (as noted in the Report, covered indirectly by `sign-update --verify`, `upgrade_smoke.py`'s
  manifest/hash checks, and the `Alpha6Manifest` unit test rather than signing a fake local-URL
  manifest with the production key).

All nine Ready-for-review lines hold. One non-blocking `Useful` finding below is deferred; no
blocking findings.

## Finding 1: Useful: in-app full-zip updates do not clear stale files from `shell/` on future Electron upgrades

Recommendation: defer

In `installer/astromech.nsi` (`SecMain`), upgrading with the NSIS installer removes
`$INSTDIR\shell` before extracting the new tree (`RMDir /r "$INSTDIR\shell"`) with the comment
that another Electron version's files must not stay beside the new one's. In
`crates/astromech-core/src/update.rs`, `copy_payload` overlays `from/shell` onto
`install_dir/shell` file-by-file via `copy_dir` without clearing the target directory first.

That merge behaviour is required for `core_zip` updates (which ship only `shell/resources/app/`
and must leave the installed Electron runtime untouched), and it does not break the cutover
from `v1.0.0-alpha.6` (which has no `shell/`). However, on a future Electron version bump
applied via the in-app updater (full zip, where `from/shell/astromech-window.exe` is present),
any DLLs, `.pak` files, or resources renamed or dropped by the newer Electron build will remain
behind in `install_dir/shell` indefinitely. Removing `install_dir/shell` inside `copy_payload`
before copying when `from/shell/astromech-window.exe` (or `astromech-window` off Windows) is
present would keep full in-app updates as clean as NSIS upgrades.
