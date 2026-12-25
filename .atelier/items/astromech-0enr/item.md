---
schema: atelier.item
schema_version: 3
id: astromech-0enr
title: Cut over from Tauri to tray-icon daemon + Electron shell with NSIS, updater, CI, and smoke/cost suites
status: in_review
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

- [x] `crates/astromech-app` replaces `app/src-tauri` (preserving package name `astromech-app`,
  binary name `astromech-core`, CLI flags, `Local\astromech-core` mutex, `astromech-shell.exe`
  forwarder contract, and all six integration tests migrated from `app/src-tauri/tests/` to
  `crates/astromech-app/tests/`). Uses `tray-icon` + native dark Win32 menu + the Electron
  supervisor from `astromech-g5ba` + opt-in SSE `input` press-listener wiring, gated behind the
  `window` feature (default features stay headless on Linux).
- [x] All Tauri and WebView2 artefacts are deleted: `app/src-tauri`, `tauri` / `wry` / `tao` /
  `webview2-com` in `Cargo.toml` / `Cargo.lock`, `@tauri-apps/api` and `@tauri-apps/cli` in
  `app/package.json`, and the Tauri branch of `app/src/lib/transport.ts`. Verified by `cargo
  metadata`, `Cargo.lock`, `app/package.json`, and `scripts/check-deps.py`.
- [x] `app/src/lib/proxy.browser.test.ts`, `app/src/lib/ui/staleTauri.browser.test.ts`, and
  `app/src/lib/ui/tauriFailure.browser.test.ts` are migrated onto the HTTP + SSE transport
  without losing their regression coverage, and `pnpm test` passes.
- [x] `scripts/set-version.py`, `.github/workflows/ci.yml`, `.github/workflows/criteria.yml`,
  and `.github/workflows/release.yml` are updated for `crates/astromech-app` + `shell/` with
  zero `app/src-tauri` or `pnpm tauri` references. `release.yml` builds an unsigned per-user
  Windows NSIS installer containing `astromech-core.exe` (with `embed-assets`),
  `astromech-voice-worker.exe`, `astromech-shell.exe`, `starmap.db`, notices (`NOTICE.md`,
  `THIRD_PARTY.md`, `LICENSE`, `COPYING-GPL-3.0.txt`, Electron `LICENSES.chromium.html`), and
  `shell/`, with NSIS `PREINSTALL`/`PREUNINSTALL` stopping `astromech-window.exe` alongside the
  core/worker/forwarder.
- [x] Backwards-compatible updater (`decisions.md` Fork 5): `scripts/pack-update.py` preserves
  subdirectories (`shell/...`); `latest.json` keeps top-level `{ zip, sha256, url }` pointing
  to the **full** zip (so frozen installs from the last Tauri release auto-update cleanly with
  `shell/`) and adds optional `{ core_zip, core_sha256, core_url, shell_version }` that new
  daemons prefer when `shell/astromech-window.exe` is present and matches `shell_version`;
  `LOCKED_EXES` in `crates/astromech-core/src/update.rs` includes `astromech-window.exe`.
- [x] `scripts/onboarding_smoke.py` drives Electron over CDP (closing via `UiState::window_pid`)
  and passes end-to-end under the 5-minute budget; `scripts/upgrade_smoke.py` is updated to
  start from the one-process last Tauri release (`v1.0.0-alpha.6`+) and passes both the
  in-app signed updater and NSIS installer routes.
- [x] `scripts/webview_cost.py` and `.github/workflows/webview-cost.yml` are replaced by
  `scripts/app_cost.py` / `.github/workflows/app-cost.yml` gating: windowless daemon with 0
  Electron processes, open/route/focus (verified foreground) / close over 5 cycles with 0
  Electron processes left within 15 s of each close, median window open `< 2.0 s`, Electron
  crash recovery (daemon/tray/Raw Input survive and reopen cleanly), quit with window open, and
  idle CPU ≤ 1% windowless and open.
- [x] `NOTICE.md` and `THIRD_PARTY.md` credit Electron/Chromium (including its dynamically
  linked LGPL-2.1 `ffmpeg.dll`, flagged for Sumeet before tagging a release).
- [x] The cutover's release notes draft (or release-notes checklist in `docs/releases/` /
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

## Report

### What you get

`astromech-core.exe` no longer contains a browser. It is a small daemon (the core, a
`tray-icon` tray, Raw Input, the HTTP and control APIs) that starts
`shell\astromech-window.exe` (Electron 45.8.2) only while the window is open. On a Windows
runner the core idles at 0.28% of the machine with about 7.5 MB of private memory and no
Electron process; the window opens in a median 0.23 s and every process of it is gone 0.13 s
after a close. An install of v1.0.0-alpha.6 upgrades to it by its own updater and by the new
installer, and all three workflows are green on real Windows runners.

### Green runs (GitHub Actions, real Windows runners)

| Workflow | Run | Commit |
|---|---|---|
| CI (Linux + Windows) | https://github.com/brewer-corp/astromech/actions/runs/51783958781 | `f5608312` |
| App window cost | https://github.com/brewer-corp/astromech/actions/runs/51780566021 | `5a2145ad` |
| Release build, dry run (`workflow_dispatch`: `installer` and `upgrade` green, `publish` skipped) | https://github.com/brewer-corp/astromech/actions/runs/51783884610 | `a5ba67ec` |

The commits after `5a2145ad` change only `installer/astromech.nsi` (one ignored setting
removed, `a5ba67ec`), `scripts/check-deps.py` (`f5608312`) and this record, none of which
App window cost builds or runs, so its run was not repeated. Nothing was tagged or published.
`ASTROMECH_UPDATE_KEY` was not touched; the dry run signed its own `0.0.0-dev` manifest with
it, as non-tag runs already did, and the artifact is not a release.

### What the runs measured

**App window cost** (`scripts/app_cost.py`, release build with `window,embed-assets`, run
51780566021; every gate PASS):

| Gate | Measured |
|---|---|
| `--background`: no Electron process | 1 app process, window closed, 0 shell processes |
| Raw Input with no window | a SendInput tap of F15 arrived on the SSE `input` stream as `Key_F15` |
| Open by a second start with `--route`, in front of another program's window | exit 0, page loaded after 0.737 s, in front |
| Token in no command line; DevTools port; minimum size and dark title bar | 5 command lines read, 0 with the token; Chrome/156 answered; 400 x 300 refused |
| Page changes | 15 of 15 reached the same window |
| 5 cycles of reopen, focus (open and minimised) and WM_CLOSE | every reopen in front; 0 Electron processes 0.12 to 0.13 s after each close (limit 15 s) |
| Median window open under 2.0 s | 0.23 s over 5 opens (0.737, 0.187, 0.233, 1.147, 0.21); 0.231 s with the app not running |
| Electron killed with the window open | core, tray icon (`rect`) and Raw Input (a key before and after) alive; reopen in a new process in 0.236 s, in front |
| Quit with the window open | exit 0, 0 shell processes left |
| Idle CPU at most 1% of the machine | 0.28% with no window (1.13% of one core), 0.10% with the window open; in use 0.08% |
| Memory (reported, not bounded) | 7.5 MB with no window; 108.6 MB with the window open (5 processes); core 5.9 to 6.4 MB 30 s after each close |

The first run on `99ea4736` (51777733401) agreed: median open 0.30 s, idle CPU 0.04% and 0.57%.

**Release build dry run** (run 51780567191 on `5a2145ad`, figures; the rerun on `a5ba67ec`
passed the same steps with no NSIS warning, its onboarding in 19.94 s):

- Installer `astromech_0.0.0-dev_x64-setup.exe` 124.4 MB, built by `makensis` 3.13; install
  size 406 MB. Full update zip 170.3 MB, small zip 19.1 MB. `latest.json` signed, and
  `sign-update --verify` accepted it against the public key every install has.
- Install smoke: all files present including `shell\astromech-window.exe`,
  `shell\LICENSES.chromium.html` and `uninstall.exe`; `--background` gave one
  `astromech-core`, no `astromech-window`; uninstall left only `data\`.
- `scripts/onboarding_smoke.py`: **PASS**, install to verified gear-down in 23.38 s (budget
  300 s). 24 pages opened over CDP with no refused call; the window closed through
  `ui_state.window_pid` with none of its processes left; the kill switch worked with the
  window open and closed.
- `scripts/app_cost.py --checks-only` on the installed app: every check PASS. The first
  window open after the install took 2.24 s (the next four 0.28 to 0.30 s); the 2 s gate is
  on the median and is App window cost's, so this is reported, not gated.
- `scripts/upgrade_smoke.py` from `v1.0.0-alpha.6`: **PASS**, 64 checks in 92 s.
  - Updater route: alpha.6's own `--apply-update` helper copied this build's full zip in 2 s
    and relaunched; the old core exited 0 after logging `quitting`; one `astromech-core.exe`
    of this build; the window open at Settings in `shell\astromech-window.exe`; no WebView2
    process of the app's left; Run value unchanged; `astromech-shell.exe` opened the window;
    `uninstall.exe` is this build's.
  - Then the small zip applied by this build's helper: Electron's runtime untouched (same
    hash and mtime), a new core, the window at Settings.
  - NSIS route: `setup.exe /S` over the running alpha.6, started from the Start-menu
    shortcut, same checks. Then `setup.exe /S` again over the running Electron window, and
    `uninstall.exe /S` with the app running: no process, program file, shortcut, uninstall
    entry or Run value left, the data folder kept.

**CI**: the Windows job builds and lints `-p astromech-app --features window`, runs the
shell's e2e sandboxed and `app_cost.py --checks-only` on the debug app (all PASS). The Linux
job is green again (see "Found on the way").

### Local checks (this machine, all pass)

```
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked                      # 145 test binaries ok
cargo deny check
cargo deny --features astromech-gpui-probe/gpui --target x86_64-pc-windows-msvc check
cargo deny --features astromech-gpui-probe/gpui,astromech-app/window --target x86_64-pc-windows-msvc check
python3 scripts/check-deps.py                        # 34 workspace crates, 808 packages, no Tauri
python3 scripts/check-guide.py
python3 scripts/test_app_cost.py                     # 26 tests
python3 scripts/test_pack_update.py                  # 5 tests
app/:   pnpm lint; pnpm check; pnpm exec tsc -p journeys; pnpm build;
        python3 scripts/check-dist.py app/dist; pnpm test (102 files, 929 tests);
        pnpm bridge-check; node --test journeys/*.journey.ts (9 pass)
shell/: pnpm lint; pnpm check; pnpm test (18 pass);
        ASTROMECH_SHELL_ARGS="--no-sandbox --ozone-platform=headless" pnpm e2e (5 pass)
```

`TMPDIR=$PWD/target/tmp` for the cargo commands. The Windows host was first type-checked
here against a stub with `cargo clippy --target x86_64-pc-windows-msvc`; CI's Windows job is
the real check.

### What changed, by Ready-for-review line

1. **`crates/astromech-app` replaces `app/src-tauri`.** Same package name, binary name, CLI
   flags (`--webview-debug-port` kept), mutex and forwarder contract. `src/host.rs` is a
   message-only window with the `tray-icon`/muda tray (dark menu) and
   `astromech_core::window::Supervisor`; `src/tray.rs` builds the menu. Both are behind
   `window`, and `embed-assets` embeds `app/dist`. The six test files moved to
   `crates/astromech-app/tests/` (`every_window_command`, `preview_fixtures`, `world_mode`,
   `world_net`, `world_steps`, `world_voice`, with `support/`). The diagnostics zip includes
   `astromech-window.log`.
2. **Tauri and WebView2 are gone.** `Cargo.lock` has no `tauri`, `wry`, `tao` or
   `webview2-com`; `app/package.json` has no `@tauri-apps/*` (135 lines left
   `pnpm-lock.yaml`); `transport.ts` has no Tauri branch. `scripts/check-deps.py` fails if any
   comes back, over `cargo metadata --all-features`. One name is allowed on purpose:
   `tauri-winrt-notification`, the toast crate of `notify-rust`, which only gpui's optional
   feature pulls in and which has no webview.
3. **The three browser tests** are `coreCalls`, `staleCore` and `coreFailure`
   `.browser.test.ts`. They run the real HTTP transport and fake only `fetch`, through the new
   `app/src/test/core.ts`.
4. **Scripts and workflows.** `set-version.py` stamps `shell/package.json` instead of
   `tauri.conf.json`. `ci.yml`, `criteria.yml` and `release.yml` have no `app/src-tauri` or
   `pnpm tauri`. A release is one install tree (`scripts/stage-install.py`), made into the
   installer by `scripts/build-installer.py` and `installer/astromech.nsi` (per-user,
   unsigned, the same folder, registry key and shortcut as Tauri's). Its `StopApp` runs
   before install and uninstall: `--quit`, then `taskkill` of `astromech-window.exe`, the
   forwarder, the core and the worker.
5. **Split updater.** `pack-update.py --tree` writes the full zip and the core zip and
   `latest.json` with the old fields naming the full zip plus `core_zip`, `core_sha256`,
   `core_url`, `shell_version`. `update::pick` takes the core zip when
   `shell/astromech-window.exe` exists and `shell/version` matches. `LOCKED_EXES` includes
   `astromech-window.exe`. Unit tests cover both picks, a staged payload not being reused for
   the other zip, the `shell/` folder through extract and copy, and alpha.6's own manifest
   struct reading the new file.
6. **Smokes.** `onboarding_smoke.py` and `upgrade_smoke.py` as measured above.
7. **Cost.** `app_cost.py`, `test_app_cost.py` and `app-cost.yml` replace the `webview_cost`
   trio and `window_smoke.py`.
8. **Notices.** `NOTICE.md` and `THIRD_PARTY.md` credit Electron, Chromium, Node.js and V8.
9. **Cutover release notes.** `docs/releases/electron-cutover.md` is the checklist for the
   first release after alpha.6, with the paragraph to paste.

### For Sumeet before any release tag

- **`ffmpeg.dll`.** Electron's `shell\ffmpeg.dll` is Chromium's FFmpeg, LGPL-2.1-or-later,
  loaded as a separate library. It ships as Electron provides it, with its notice in
  `shell\LICENSES.chromium.html`. The alternative is Electron's own
  `ffmpeg-v45.8.2-win32-x64.zip` build (same licence, no patent-encumbered codecs). The window
  cannot start without the file. His decision, per the mission's Authority.
- **More copyleft than `ffmpeg.dll`.** Chromium itself carries LGPL and MPL code inside
  `astromech-window.exe` (WebKit's parts of the rendering engine, hunspell, Symphonia, NSPR).
  No Electron app can remove it. `NOTICE.md` says so. The Authority reserves "other copyleft
  dependencies" for him, and these came with the decision to use Electron.
- **The release notes must say this** (decision Fork 7): updating from a Tauri alpha resets,
  once, saved ship engineering plans, Odyssey suit picks, the picked controller preset, the
  Controller page's activity filter and the route sidebar's fold. The old window kept them in
  WebView2's browser storage, which the new window cannot read. From the cutover release on
  they are in `<data_dir>/ui-state.json` and survive every restart and update. Everything
  the core owns carries over.

### Decisions I made, and what would change them

- **The updater route is alpha.6's helper applying this build's full zip, not its download
  from the signed feed.** The item says "in-app signed updater". The helper is the old code
  that touches the new files, and the run proves it. What is not driven end to end is
  alpha.6 fetching `latest.json`, checking the signature and downloading. Three things stand
  in for it: `sign-update --verify` in the release run, the sha256 and field checks in
  `upgrade_smoke.py`, and a unit test that reads the new manifest with alpha.6's struct
  (it ignores unknown fields, and the signature covers the raw bytes). Driving the real
  fetch needs a manifest for a version above alpha.6 with a local URL, signed with the
  production key in CI. I did not sign test manifests with that key unasked. If the lead or
  Sumeet wants it, it is a settings `feed` override plus one signing step in the `upgrade` job.
- **`uninstall.exe` ships in the tree and in both zips.** An install updated in-app from
  alpha.6 would otherwise keep Tauri's uninstaller, which knows nothing of `shell\` and would
  leave Electron's runtime behind, most of the 406 MB install. NSIS can only write an uninstaller from a running installer, so
  `build-installer.py` compiles the script once with `/DINNER`, runs that to get
  `uninstall.exe`, puts it in the tree and compiles the installer proper. Alpha.6's helper
  already copies an uninstaller when the payload has one. The upgrade smoke checks the hash
  and the clean uninstall.
- **`app-cost.yml` also runs on pushes to `main` and `astromech-*` branches** that touch the
  app, the shell or the harness. A new workflow cannot be dispatched by hand until it is on
  `main`, and nothing here opens pull requests, so `pull_request` alone would never run it.
- **The foreground gate is strict.** On Windows a session where the decoy window cannot be
  put in front fails the gate instead of skipping it. The runners pass it.
- **The old WebView2 profile is left alone on upgrade** (`%LOCALAPPDATA%\io.github.spadaval.astromech`).
  The uninstaller removes it only when "Settings, logs and speech models" is ticked.
- **Docs.** I fixed what would now be wrong to follow: `CONTRIBUTING.md`'s build, run,
  release and cost sections, the moved test paths (25 world files, `ARCHITECTURE.md`,
  `PLOTTING.md`), `DESIGN.md`'s pointer, `V1-DESIGN.md` §7.2 and `AGENTS.md`'s first line.
  `ARCHITECTURE.md` §18.1 still describes the one-process Tauri app in prose; that rewrite is
  `astromech-a41k`.

### Found on the way

- **`main`'s CI has been red since `astromech-l7pn` merged** (run 51771018197), on
  `app/src/lib/transport.test.ts` timing out at 5 s on the runner. The test reloaded the
  whole preview once per 20 microtasks of its load, 239 times by now, so its cost grew with
  the square of the preview. The rounds are now spaced geometrically (about 25): 1.7 s to
  0.2 s here, green on CI. Merging this item turns `main` green again.
- **GitHub's Windows Server 2025 image has no NSIS.** `release.yml` installs it with `choco`
  (3.13 at the time of the run; not pinned).
- **`cargo metadata` without `--all-features`** returns 390 of the lock file's 808 packages,
  so the first version of the no-Tauri check would have missed Tauri behind a feature. Fixed.
- **An unused workspace dependency** (`astromech-overlay` in the root `Cargo.toml`) that
  cargo 1.101 warned about on every build. Removed.
- The forwarder focus case in `app_cost.py` runs only where `astromech-shell.exe` sits beside
  the app: on the installed app in the release run, not in App window cost.
