---
schema: atelier.item
schema_version: 3
id: astromech-l7pn
title: "Keep what the window saves across app starts: its localStorage is lost when the core's port changes"
status: approved
mission: astromech-p6lu
labels: []
priority: high
blocked_by: []
implementers:
- thread:delegated-task:command%3Amcp%3A15f3364d-4627-44db-bb99-7f6a17c8e764%3Adelegate-task%3Aimpl-astromech-l7pn-r1
ready: null
trivial: null
caused_by: null
created_at: 2026-12-25T09:10:46.609Z
---

## Goal

A commander's engineering plans, Odyssey picks and picked controller preset are still there
after the app restarts, once the window is the Electron shell.

The page keeps them in `localStorage`, which Chromium keeps per origin. The shell loads the page
from `http://127.0.0.1:<http_port>`, and the core takes a new port from the OS on every start
(`crates/astromech-core/src/http/mod.rs`), so each start of the app is a new origin with empty
storage. Under Tauri the origin never changed, so this is a regression that arrives with the
cutover (`astromech-0enr`). Nothing carries the Tauri window's storage over to the shell either,
so the first start after the update loses it whatever is done about the port.

What is kept there today:

- engineering plans, one per ship (`app/src/lib/engineering.ts`);
- Odyssey picks (`app/src/lib/odyssey.ts`);
- the picked controller preset (`app/src/lib/store.svelte.ts`);
- the Controller page's activity filter (`app/src/modules/controller/View.svelte`);
- whether the route's sidebar is collapsed (`app/src/modules/route/follow.svelte.ts`).

Two ways to fix it, found while building `astromech-g5ba`:

1. Keep this state in the core, which already keeps settings in its data folder, and have the
   page read and write it over the API. It also survives a cleared Chromium profile, and it is
   the only one of the two that can carry the Tauri window's saved state over, if the page hands
   what it has to the core in the last Tauri release.
2. Have the core remember its HTTP port and ask for it again on the next start. Smaller, but the
   port can be taken by then, and the state is lost that time.

## Ready for review

- [x] Engineering plans, Odyssey picks and the picked controller preset made in the Electron
  window are there after the app is quit and started again, covered by a test that restarts the
  core.
- [x] The item says what happens to state saved in the Tauri window before the cutover: carried
  over, or lost once and said so in the release notes.

## Scope

In: where the page's saved state lives and how it survives a restart of the core.

Out: the shell and its supervisor (`astromech-g5ba`), and the cutover itself (`astromech-0enr`).

## Report

### What changed

Implemented Approach 1 (core-persisted window state in `<data_dir>/ui-state.json`) so remembered window choices survive core restarts on new ephemeral HTTP ports and cleared Chromium profiles:

- **Core persistence (`crates/astromech-core/src/ui_state.rs`, `app.rs`, `lib.rs`):**
  - Added atomic JSON persistence at `<data_dir>/ui-state.json` (`BTreeMap<String, String>`) serialized under `Core::ui_state_lock`, with key/value/entry/total size bounds (`MAX_KEY_LEN = 128`, printable ASCII without whitespace; `MAX_VALUE_LEN = 256 KiB`; `MAX_ENTRIES = 256`; `MAX_TOTAL_BYTES = 2 MiB`; `MAX_READ_BYTES = 4 MiB`) and graceful empty recovery for missing or corrupt files.
  - Registered two `Exposure::Window` commands: `window_state` (`Answer<WindowStateEntries>`) and `set_window_state` (`SetWindowStateArgs { key, value: Option<String> }` → `Answer<Nothing>`, where `value: null` deletes the key).
  - Regenerated checked-in TypeScript bindings (`app/src/lib/api/commands.ts`, `app/src/lib/api/types/WindowStateEntries.ts`, `app/src/lib/api/types/SetWindowStateArgs.ts`).
  - Added `--world-dir <DIR>` (`requires = "world"`) in `crates/astromech-core/src/cli.rs` and `world.rs` so restart tests can keep a world's working copy (`data/` and `bindings/` paths) across consecutive core processes while leaving all other `--world` runs unchanged.
- **Frontend migration & preview/test support:**
  - Added shared reactive helper `app/src/lib/windowState.svelte.ts` (`getWindowState`, `setWindowState`, `hydrateWindowState`, `flushWindowState`, `resetWindowState`) with optimistic synchronous reads, serialized write queueing, dirty-key protection against late hydration clobbering, and retry-on-failure.
  - Hydrated window state before mounting in `app/src/main.ts` when talking to a real core (`inTauri() || bridged() || shelled()`), and retried hydration on status poll in `app/src/App.svelte` (calling `binds.syncShown()` if a saved controller preset arrives after mount).
  - Migrated all five production `localStorage` sites onto `windowState.svelte.ts`:
    - ship engineering plans (`app/src/lib/engineering.ts`, `app/src/modules/engineering/plan.svelte.ts`);
    - Odyssey suit/weapon picks (`app/src/lib/odyssey.ts`, `app/src/modules/suits/View.svelte`);
    - picked controller preset (`app/src/lib/store.svelte.ts`);
    - Controller page activity filter (`app/src/modules/controller/View.svelte`);
    - route sidebar collapsed state (`app/src/modules/route/follow.svelte.ts`).
  - Added `window_state` and `set_window_state` handlers to `app/src/preview/fakecore.ts` (both `coreHandlers` and `NO_CORE`, cleared by `resetFakeCore()`), preserved `previewOption` defaults, wired `resetWindowState()` into `app/src/test/setup.ts` and `app/src/test/transport.ts`, and updated affected browser tests.
- **Tests:**
  - Rust unit tests in `crates/astromech-core/src/ui_state.rs` (missing file, atomic round-trip, overwrite/delete, corrupt JSON recovery, key/value/entry/total size bounds).
  - Added `window_state` and `set_window_state` (with `.reads`) to `app/src-tauri/tests/every_window_command.rs`.
  - Added `window_state_survives_a_core_restart_on_a_new_http_port` in `app/src-tauri/tests/world_mode.rs` (restarting `astromech-core` on a guaranteed new HTTP port and verifying set + delete persistence over HTTP).
  - Added `app/src/lib/windowState.browser.test.ts` (dirty-key protection against in-flight hydration, retry after failed hydration, ordered write queue).
  - Added Playwright restart journey `app/journeys/window-state.journey.ts` (with `persist: true` / `restart()` support in `app/journeys/harness.ts` and `app/dev/core.ts`, and synthetic world `worlds/journeys/window-state/`), proving engineering plans, Odyssey suit picks, picked controller preset, and Controller activity filter made in the built UI survive a full core restart on a guaranteed new ephemeral HTTP port and fresh Chromium context.

### Pre-cutover Tauri WebView2 state decision

Recorded in `.atelier/missions/astromech-p6lu/decisions.md` (Fork 7):

- **Lost once on the Tauri → Electron cutover upgrade, and called out explicitly in the cutover release notes.**
- Frozen `v1.0.0-alpha.6` (Tauri/WebView2) is already shipped and stores these five keys inside WebView2's Chromium LevelDB profile directory. Parsing Chromium LevelDB internals is undocumented and fragile, and no intermediate Tauri release is planned before `astromech-0enr`.
- All core-owned data (`astromech.toml`, `astromech.sqlite`, `device-overrides.json`, `history.sqlite`, search filters, routes, text size, mic calibration, learned phrases) carries over untouched. The cutover release notes (`docs/releases/v*.md`) must call out that upgrading from the Tauri alpha resets saved ship engineering plans, Odyssey suit picks, the picked controller preset, the Controller activity filter and the route sidebar's collapsed state once, and that from the cutover release onward they live in `<data_dir>/ui-state.json` and survive all future restarts and updates.

### Verification

All checks ran cleanly on branch `astromech-l7pn` (with `TMPDIR="$PWD/target/tmp"`):

- `ASTROMECH_UPDATE_BINDINGS=1 cargo test -p astromech-core --lib bindings` — 2 passed (`bindings_are_the_checked_in_typescript`, `bindings_use_json_value_only_where_allowed`).
- `cargo test -p astromech-core --lib ui_state` — 4 passed.
- `cargo fmt --all --check` — passed.
- `cargo clippy --workspace --all-targets --locked -- -D warnings` — passed.
- `cargo test --workspace --locked` — passed (including `every_window_command`, `world_mode::window_state_survives_a_core_restart_on_a_new_http_port`, and `committed_worlds` after adding `worlds/journeys/window-state/`).
- `cargo deny check` — passed (`advisories ok, bans ok, licenses ok, sources ok`).
- `python3 scripts/check-deps.py` — passed (`dependency rules OK (34 workspace crates)`).
- `python3 scripts/check-guide.py` — passed (`checked 23 guide pages: 0 problem(s)`).
- `cd app && pnpm install --frozen-lockfile && pnpm lint && pnpm check && pnpm build && python3 ../scripts/check-dist.py dist && pnpm test && pnpm exec tsc -p journeys && node --test 'journeys/*.journey.ts'` — passed (`eslint` 0 errors, `svelte-check` 0 errors / 0 warnings, `vite build` + `check-dist.py` clean, `pnpm test` 102/102 files / 929/929 tests passed, `tsc -p journeys` 0 errors, `journeys/*.journey.ts` 9/9 passed including `window-state.journey.ts`).

### Lead merge note

- Fixed conditional finding `1-upew.1`: added a Ready for review line on `astromech-0enr` via
  backlog branch `backlog/0enr-release-note-line` requiring the cutover release notes to announce
  the one-time reset of Tauri `localStorage` state (`decisions.md` Fork 7).
- Fixed conditional finding `1-upew.2`: updated `docs/ARCHITECTURE.md` (lines 857 and 1816) and
  `docs/V1-DESIGN.md` (line 192) to document `ui-state.json`, `window_state`/`set_window_state`,
  and `--world-dir`/`--assets-dir`. Verified `scripts/check-guide.py` passes (0 problems).
