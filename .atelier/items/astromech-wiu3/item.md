---
schema: atelier.item
schema_version: 3
id: astromech-wiu3
title: Prepare v1.0.0-alpha.7 release notes and audit muda in deny.toml
status: approved
mission: null
labels: []
priority: medium
blocked_by: []
implementers:
- mcp:launch:b03067fe5fed1d6047b5096b139c6951ab3f780416c526922695ecec7b4ca4d1
ready: null
trivial: null
caused_by: null
created_at: 2026-12-25T21:41:40.249Z
---

## Goal

Remove `muda` from `deny.toml`'s global exclude list so Windows menu crates (`muda`, `dpi`,
`keyboard-types`) are audited by `cargo-deny`, correct the one-sentence `ffmpeg.dll` note in
`docs/releases/electron-cutover.md`, and write the `v1.0.0-alpha.7` release notes (updating
`README.md`'s release-notes link) ahead of tagging `v1.0.0-alpha.7`.

## Ready for review

- [x] `deny.toml` no longer excludes `muda`, and both `cargo deny check` and
  `cargo deny --features astromech-hud/gpui,astromech-gpui-probe/gpui,astromech-app/window --target x86_64-pc-windows-msvc check` pass.
- [x] `docs/releases/electron-cutover.md` accurately states that stock Electron's bundled
  `ffmpeg.dll` is already open-codecs-only (LGPL-2.1-or-later).
- [x] `docs/releases/v1.0.0-alpha.7.md` documents the `astromech-p6lu` Electron + GPUI cutover
  (including the Fork 7 one-time reset of the five window settings), `README.md` links to it,
  and `python3 scripts/check-release-notes.py docs/releases/v1.0.0-alpha.7.md` +
  `python3 scripts/check-guide.py` pass with 0 problems.

## Scope

In: `deny.toml`, `docs/releases/electron-cutover.md`, `docs/releases/v1.0.0-alpha.7.md`, and
`README.md`.

Out: changing application code or modifying `Cargo.lock`.

## Report

- Removed `"muda"` from `[graph].exclude` in `deny.toml` so `muda`, `dpi`, and `keyboard-types`
  are audited on Windows alongside `tray-icon` (matching `THIRD_PARTY.md`).
- Checked `docs/releases/electron-cutover.md` against Electron `v45.8.2` `build/args/all.gn` /
  `ffmpeg.gn` / `release.gn` (review `1-yqmp.1`) and restored `docs/releases/electron-cutover.md`
  to `main`'s accurate text (stock Electron builds FFmpeg with `proprietary_codecs = true`;
  only the separate `ffmpeg-v45.8.2-win32-x64.zip` strips proprietary codecs).
- Added `docs/releases/v1.0.0-alpha.7.md` (covering all `astromech-p6lu` changes, Fork 7
  one-time reset callout, split updater, Electron/Chromium licences, all 47 open `needs-human`
  checks updated for Electron + GPUI, and known limits — removing "(or on a second monitor)" per
  `1-yqmp.2`) and pointed `README.md` at it.

Checks:
- `cargo deny check`: PASS (`advisories ok, bans ok, licenses ok, sources ok`)
- `cargo deny --features astromech-hud/gpui,astromech-gpui-probe/gpui,astromech-app/window --target x86_64-pc-windows-msvc check`: PASS (`advisories ok, bans ok, licenses ok, sources ok`)
- `python3 scripts/check-release-notes.py docs/releases/v1.0.0-alpha.7.md`: PASS (47 open needs-human issues, 0 problems)
- `python3 scripts/check-guide.py`: PASS (23 pages, 0 problems)
- `python3 scripts/check-deps.py`: PASS (35 workspace crates, 809 packages, no Tauri)

### Responses

- 1-yqmp.1: fixed in d6d7d9650fd2c81afc561b2953230ca257f8066c
