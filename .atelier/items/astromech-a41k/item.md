---
schema: atelier.item
schema_version: 3
id: astromech-a41k
title: Update developer docs, architecture docs, and user guide
status: approved
mission: astromech-p6lu
labels:
- docs
priority: medium
blocked_by:
- astromech-swgv
- astromech-4kli
implementers:
- thread:delegated-task:command%3Amcp%3A4b575564-8b29-434e-a213-fbda5639c603%3Adelegate-task%3Aimpl-astromech-a41k-r1
ready: null
trivial: null
caused_by: null
created_at: 2026-12-25T06:23:38.977Z
---

## Goal

Bring the project's architecture, design, contributor, and user documentation completely into
line with the new GPUI-capable daemon + localhost HTTP/SSE + on-demand Electron architecture,
removing all stale Tauri and WebView2 references.

## Ready for review

- [x] `docs/ARCHITECTURE.md` records the decision superseding `astromech-6i8s`, documents the
  daemon / HTTP+SSE / Electron / GPUI process model, security model, and split updater layout,
  and explicitly notes that Spike S1 (`§17.4`), `crates/astromech-overlay` (egui), and its VR
  backlog items (`astromech-d4p9`, `astromech-iw0s`, `astromech-um0g`) remain unchanged.
- [x] `docs/V1-DESIGN.md`, `CONTRIBUTING.md`, `AGENTS.md`, `README.md`, and `docs/guide/`
  (including tray popover, in-flight corner popups setting, local dev workflow, and build
  checks) reflect the shipped architecture with zero stale Tauri or WebView2 instructions.
- [x] `scripts/check-guide.py`, `scripts/preview-publish`, `scripts/check-dist.py`, and the
  full CI suite pass cleanly at the mission's closing commit.

## Scope

In: architecture, contributor, and user documentation updates and link/guide checks.

Out: journey harness migration (completed in `astromech-ydr6`), release notes for a future tag,
or LAN/tablet pairing docs.

## Context

Final wrap-up item for mission `astromech-p6lu` before end-to-end mission verification and
close.

## Report

### What changed
- **`docs/ARCHITECTURE.md` (updated to v0.17):**
  - Recorded mission `astromech-p6lu` (25 Dec 2026) superseding `astromech-6i8s` in the revision
    history, §1, §18.1, and §18.6 while keeping earlier v0.6/v0.7 entries clearly marked as
    history.
  - Rewrote §3 diagram, §4 workspace layout & dependency rules (adding `astromech-hud`,
    non-shipped enabler probe `astromech-gpui-probe`, `shell/`, `installer/`, and the no-Tauri
    check), §5 library table (`tray-icon` 0.29, `gpui`/`gpui_platform` 0.3.0, pinned Electron
    45.8.2, `axum`, `rust-embed`, removing `tauri`), §5.1, §5.10a, §5.18, §6 Assembly, §14 (S11
    superseded by `scripts/app_cost.py`), §16.2 licensing table, and §18.1–§18.2 to document the
    shipped 100% GPU-free `astromech-core.exe` daemon, embedded `axum` localhost HTTP+SSE server
    and security model (`Host`/`Origin`/`Sec-Fetch-Site`, constant-time `Authorization: Bearer`,
    Electron sandboxed preload `window.__ASTROMECH_SHELL__`, CSP, opt-in `input` SSE stream),
    thin on-demand `shell/astromech-window.exe` Electron shell, isolated GPUI 0.3
    `astromech-hud.exe` helper (Fork 6), `ui-state.json` persistence (Fork 7), and backwards-compatible
    split updater layout (`latest.json` full `zip` + optional `core_zip` / `shell_version`,
    5-exe `LOCKED_EXES`, Fork 5).
  - Explicitly documented in §17.4, §1, revision history, §4, and §18.1 that Spike S1 (`§17.4`),
    `crates/astromech-overlay` (egui), and its three VR backlog items (`astromech-d4p9`,
    `astromech-iw0s`, `astromech-um0g`) remain unchanged.
- **`docs/V1-DESIGN.md`, `CONTRIBUTING.md`, `AGENTS.md`, `README.md`:**
  - Updated `docs/V1-DESIGN.md` (§1.2, §7.1–§7.3, §7.5, §7.7–§7.8, §7.10–§7.11, §7.15) to remove
    all stale Tauri/WebView2/plain-menu/NSIS-template/release-CI instructions while preserving
    historical M0 notes and `v1.0.0-alpha.6` upgrade-path details.
  - Updated `CONTRIBUTING.md` directory tree, build/run workflows, `astromech-hud` (`--features
    gpui`), and pre-PR checks (including the explicit-feature Windows `cargo deny` check).
  - Updated `AGENTS.md` and `README.md` to reflect `astromech-core.exe`,
    `shell/astromech-window.exe`, `astromech-hud.exe`, the tray popover, and in-flight corner
    popups.
- **`docs/guide/`:**
  - Updated `getting-started.md`, `callouts.md`, `routes.md`, `using-the-app.md`, `voice.md`,
    and `voice-tester.md` in plain short sentences (`docs/V1-DESIGN.md §6.5`) to document the
    branded tray popover (with native Windows menu fallback), zero-browser-memory window close,
    split zip updates, `ui-state.json`, and in-flight corner popups (`Settings → Callouts →
    In-flight corner popups`).
  - Audited all target docs via `grep` for stale `tauri`, `webview2`, `src-tauri`,
    `webview_cost`, `WindowsNotifier`, `powershell`, `HMENU`, `wry`, `tao`, `webkit2gtk`,
    `@tauri-apps`, and `uxtheme` references; zero stale current-state instructions remain.

### Verification (with `TMPDIR=$PWD/target/tmp`)
- `python3 scripts/check-guide.py`: PASS (`checked 23 guide pages: 0 problem(s)`)
- `python3 scripts/check-deps.py`: PASS (`dependency rules OK (35 workspace crates, 809 packages, no Tauri)`)
- Python CI test suites (`test_mvp_criteria.py` 23, `test_gen_neutron.py` 2, `test_gen_eddn_outfitting.py` 4, `test_check_release_notes.py` 2, `test_app_cost.py` 26, `test_pack_update.py` 5): PASS (62/62 OK)
- `cargo deny check`: PASS (`advisories ok, bans ok, licenses ok, sources ok`)
- `cargo deny --features astromech-hud/gpui,astromech-gpui-probe/gpui,astromech-app/window --target x86_64-pc-windows-msvc check`: PASS (`advisories ok, bans ok, licenses ok, sources ok`)
- `cargo fmt --all --check`: PASS
- `cargo clippy --workspace --all-targets --locked -- -D warnings`: PASS
- `cargo test --workspace --locked`: PASS
- `cd shell && pnpm install --frozen-lockfile && pnpm lint && pnpm check && pnpm test`: PASS (18/18 tests)
- `cd app && pnpm install --frozen-lockfile && pnpm lint && pnpm check && pnpm build`: PASS (`0 errors and 0 warnings`)
- `python3 scripts/check-dist.py app/dist`: PASS (`97 files in app/dist, no browser preview or dev bridge`)
- `cd app && pnpm test`: PASS (`102 passed (102)`, `930 passed (930)`)
- `cd app && pnpm exec tsc -p journeys`: PASS
- `cd app && pnpm bridge-check`: PASS (`status_line: "Waiting for Elite"`)
- `cd app && node --test 'journeys/*.journey.ts'`: PASS (9/9 journeys)
- `scripts/preview-publish --page route --query route=exact`: PASS (`app/dist-preview/` built cleanly and removed afterward)

### Lead merge note

- Fixed conditional findings `1-j97v.1` and `1-j97v.2` (plus deferred `1-j97v.3` and `1-j97v.4`):
  - Removed stale Tauri/WebView2 diagram embeds (`01-components.png`, `08-app-processes.png`) and
    deleted the two stale `.mmd`/`.png` pairs, replacing §18.1's embed with an up-to-date inline
    Mermaid process diagram.
  - Updated `docs/V1-DESIGN.md` §2.1 and §2.2 to describe the GPUI tray popover (with native
    menu fallback) matching §7.1.
  - Fixed the three remaining stale Tauri/WebView2 lines in `docs/KEYBINDS.md` and
    `docs/COMPETITORS.md`, and corrected the `uxtheme.dll` fallback note, idle helper memory
    figures, and §1 HTTP+SSE wording in `docs/ARCHITECTURE.md`.
  - Verified `scripts/check-guide.py` (0 problems) and `scripts/check-deps.py` pass.
