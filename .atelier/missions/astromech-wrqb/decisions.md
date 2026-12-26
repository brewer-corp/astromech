# Decisions — astromech-wrqb

Architectural and product forks settled for shipping the `spike/ui-overhaul` (`9e29594a`) UI overhaul onto `main`.

---

## Fork 1: How to integrate `spike/ui-overhaul` onto `main`

**Options:**
- **A. Merge or cherry-pick `spike/ui-overhaul` directly.** Fast, but `spike/ui-overhaul` branched at `5fccc869` before `astromech-p6lu` landed (Electron cutover, `ui-state.json` window persistence, `In-flight corner popups` toggle in `Callouts.svelte`), contains raw CSS colours/lengths that fail `pnpm lint`, uses `localStorage` for named loadouts (which wipes on ephemeral port restart), and has un-updated tests and guide docs.
- **B. Port and clean up the settled spike design onto `main` in sequenced Atelier items, treating `spike/ui-overhaul` (`9e29594a`) as the visual and behavioural reference (Chosen).**

**Decision:** **B.** Every item reworks/ports the spike's components cleanly onto `main` with proper design tokens in `tokens.css`, core `ui-state.json` persistence, real Rust backend support for module swaps, preserved `main` features (`setCornerPopups`, HTTP+SSE transport, `hydrateWindowState`), and passing lint, Playwright, and journey tests. `spike/ui-overhaul` never merges.

---

## Fork 2: Persistence and evaluation of Named Loadouts and Module Swaps

**Options:**
- **A. Keep named loadouts and module swaps frontend-only in `localStorage` (as in the spike).** Fails in production because `astromech-core` binds an ephemeral localhost HTTP port on every run (`astromech-l7pn`), wiping `localStorage`, and leaves `engineering_stats` / `engineering_plan` unaware of swapped or stripped modules.
- **B. Add a brand-new core file format (`plans.json`) and CRUD commands for named loadouts.** Clean long term, but adds unnecessary API surface and migration complexity when `ui-state.json` (`astromech-l7pn`) already persists `engineering_plan:<shipId>` safely up to 256 KB per key (2 MB total).
- **C. Persist `ShipBuilds` (`activeId` + named builds with `targets`, `swaps`, `rolls`) in core's existing `ui-state.json` via `window_state`/`set_window_state`, and extend Rust's `Plan` struct with `swaps: Vec<ModuleSwap>` so `engineering_stats`, `engineering_plan`, and `engineering_trip` evaluate real swapped/stripped modules (Chosen).**

**Decision:** **C.**
- Frontend `saveShipBuilds` / `loadShipBuilds` uses `getWindowState` / `setWindowState` under the existing per-ship key prefix (transparently migrating any legacy single-`Plan` JSON into a single active `"Upgrade Plan"` build on read).
- Rust `Plan` adds `#[serde(default)] pub swaps: Vec<ModuleSwap>` where each `ModuleSwap` carries `slot: String`, `item: Option<String>` (`None` means stripped/empty slot), and optional `from_stored: bool` metadata. Legacy JSON without `swaps` deserializes unchanged.
- `planned_modules` applies `swaps` first (removing stripped slots, replacing swapped items and clearing prior journal engineering unless preserving a stored engineered module's applied state), then applies engineering `targets`. `astromech_ship::compare`, `astromech_engineering::evaluate`, and `astromech_engineering::trip` immediately compute accurate stats, grade-1 costs, and engineer trips for swapped modules.
- Generating empty unequipped hull bays from `EDCD/coriolis-data` is deferred out of this mission so builds and tests remain 100% offline.

---

## Fork 3: Removing the Setup / Onboarding wizard safely

**Options:**
- **A. Delete all `onboarded`, `onboarding_done`, and `setup_needed` plumbing from Rust, tests, and `astromech-hud`.** Churns `every_window_command.rs`, `core-replies.json`, `tray.rs`, `astromech-hud`, and `astromech-core/src/setup.rs` for zero user benefit, and loses `setup_needed` health signals (like "push-to-talk not set" or "config file has an error").
- **B. Delete the Setup wizard UI and window hijack while keeping `setup_needed` live signals and routing all `setup` entry points straight to `Settings` (Chosen).**

**Decision:** **B.**
- Delete `app/src/lib/onboarding/` (except any reusable calibration component used by `Settings`) and remove the `status?.onboarded === false` redirect in `App.svelte` so the window always opens directly on `Now`.
- Map `#/setup` and `#/setup/*` hashes in `App.svelte` and `Id::Setup` in `crates/astromech-core/src/tray.rs` to route `"settings"`, so the GPUI tray popover (`astromech-hud`) and any saved link open `Settings` cleanly.
- Move Elite folder detection and editing (`find_elite`, `set_folders` for Bindings and Journals) directly into `Settings`, alongside inline press-to-bind for PTT and kill switch, microphone dropdown + level check, and calibration dialog.
- Keep `onboarding_done` and `onboarded` in the core API as harmless backwards-compatible plumbing so existing core tests and fixtures do not churn unnecessarily, while updating `scripts/onboarding_smoke.py` and `app/journeys/harness.ts` to verify fresh-install configuration directly in `Settings`.

---

## Fork 4: Text scaling (`TEXT_SIZE_STEPS` and display defaults)

**Options:**
- **A. Keep `main`'s `[100, 115, 130, 145, 160, 180]` and auto-zoom `firstStep(screen.height)` (145% at 1440p, 180% at 4K).** Reproduces the exact "250% browser zoom" overcompensation Sumeet rejected.
- **B. Default to `100%` on every display (letting Windows DPI scaling handle high-DPI screens) and offer gentle steps `[90, 100, 110, 120, 130]` synced across Rust `TEXT_SIZE_STEPS` and TS `scale.svelte.ts`, clamping legacy saved values cleanly on read (Chosen).**

**Decision:** **B.**
- `crates/astromech-core/src/config.rs` updates `TEXT_SIZE_STEPS` to `[90, 100, 110, 120, 130]` and clamps any previously saved numeric value (such as `145`, `160`, `180` from alpha.6/alpha.7) cleanly to `100` (or nearest valid step) instead of rejecting `astromech.toml` on load.
- `app/src/lib/scale.svelte.ts` sets `firstStep` to return `100` on every display and migrates legacy words (`smaller` -> `90`, `normal` -> `100`, `larger` -> `110`).

---

## Fork 5: ESLint token and page-sizing enforcement

**Options:**
- **A. Relax `app/eslint-rules/tokens.js` and `pageSizing.js` to accept the spike's raw hex/rgba/px values.** Weakens the repository's strongest visual consistency guard.
- **B. Define every smoky-grey surface, steel-blue plan accent, spacing step (`--sp-5`), and drawer width as named tokens in `tokens.css` and `DESIGN.md`, keeping ESLint strict (Chosen).**

**Decision:** **B.** All component styles under `app/src/` use named CSS tokens from `app/src/design/tokens.css` (or `color-mix()` of tokens, which `tokens.js` allows) so `pnpm --dir app lint` stays strictly green without adding ad-hoc exemptions. Any new frame component (`NavSidebar.svelte`, `StatusBar.svelte`, route drawer) is listed alongside existing frame files in `PAGE_SIZING_EXEMPT` only if it is part of the outer app frame, never for ordinary page content.
