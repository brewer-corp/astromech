# Decisions — astromech-wrqb

Architectural and product forks settled for shipping the `spike/ui-overhaul` (`9e29594a`) UI overhaul onto `main`.

---

## Fork 1: How to integrate `spike/ui-overhaul` onto `main`

**Options:**
- **A. Merge or cherry-pick `spike/ui-overhaul` directly.** Fast, but `spike/ui-overhaul` branched at `5fccc869` before `astromech-p6lu` landed (Electron cutover, `ui-state.json` window persistence, `In-flight corner popups` toggle in `Callouts.svelte`), contains raw CSS colours/lengths that fail `pnpm lint`, uses `localStorage` for named loadouts (which wipes on ephemeral port restart), and has un-updated tests and guide docs.
- **B. Port and clean up the settled spike design onto `main` in sequenced Atelier items, treating `spike/ui-overhaul` (`9e29594a`) as the visual and behavioural reference (Chosen).**

**Decision:** **B.** Every item reworks/ports the spike's components cleanly onto `main` with proper design tokens in `tokens.css`, core `ui-state.json` persistence, real Rust backend support for module swaps and combined multi-ship evaluation, preserved `main` features (`setCornerPopups`, `shopping_set` arrival callouts, HTTP+SSE transport, `hydrateWindowState`), and passing lint, Playwright, and journey tests. `spike/ui-overhaul` never merges.

---

## Fork 2: Persistence, representation, and evaluation of Named Loadouts and Module Swaps

**Options:**
- **A. Keep named loadouts and module swaps frontend-only in `localStorage` (as in the spike).** Fails in production because `astromech-core` binds an ephemeral localhost HTTP port on every run (`astromech-l7pn`), wiping `localStorage`, leaves `engineering_stats` / `engineering_plan` / `engineering_trip` unaware of swaps, and double-counts shared inventory across active ships.
- **B. Add a brand-new core file format (`plans.json`) and CRUD commands for named loadouts.** Adds unnecessary API surface when `ui-state.json` (`astromech-l7pn`) already persists `engineering_plan:<shipId>` safely up to 256 KB per key (2 MB total).
- **C. Persist `ShipBuilds` (`activeId` + named builds with `targets`, `swaps`, `rolls`) in core's existing `ui-state.json` via `window_state`/`set_window_state`, extend Rust's `Plan` with `swaps: Vec<ModuleSwap>` referencing stored modules via `StoredRef` (resolved server-side from `Fleet.stored_modules`), and add combined multi-ship evaluation in `astromech-engineering` (Chosen).**

**Decision:** **C.**
- Frontend `saveShipBuilds` / `loadShipBuilds` uses `getWindowState` / `setWindowState` under the existing per-ship key prefix (transparently migrating any legacy single-`Plan` JSON into one active `"Upgrade Plan"` build on read).
- Rust `Plan` adds `#[serde(default)] #[ts(optional)] pub swaps: Vec<ModuleSwap>` where `ModuleSwap` carries `slot: String`, `item: Option<String>` (`None` = stripped/empty), and optional `stored: Option<StoredRef>`. Legacy JSON without `swaps` deserializes unchanged, and existing TS callers constructing `Plan` without `swaps` keep compiling.
- Core resolves stored-module engineering from its own `Fleet.stored_modules` (never trusting client-asserted `Applied` fields, since `StoredModule` in Elite's journal gives canonical `blueprint` and `level` only, with no roll quality or experimental). Full contract and reconciliation rules live in `architecture.md` §1.3.
- Combined multi-ship evaluation (`evaluate_many` / `engineering_plans`) sums recipe needs across all active loadouts first, reserves inventory once, and runs trade/farm planning on the combined remainder so two active ships never double-spend the same surplus.
- Generating empty unequipped hull bays from `EDCD/coriolis-data` is deferred out of this mission so builds and tests remain 100% offline.

---

## Fork 3: Removing the Setup / Onboarding wizard safely

**Options:**
- **A. Delete all `onboarded`, `onboarding_done`, and `setup_needed` plumbing from Rust, tests, and `astromech-hud`.** Churns `every_window_command.rs`, `core-replies.json`, `tray.rs`, `astromech-hud`, and `astromech-core/src/setup.rs` for zero user benefit, and loses `setup_needed` health signals.
- **B. Delete the Setup wizard UI and window hijack, surface `setup_needed` as an actionable frame cue opening `Settings`, route `#/setup*` to `Settings`, and leave Rust's tray `Id::Setup` action id untouched (Chosen).**

**Decision:** **B.**
- Delete `app/src/lib/onboarding/` wizard screens (preserving reusable calibration dialog components) and remove the `status?.onboarded === false` hijack in `App.svelte` so the window opens directly on `Now`.
- When `status.setup_needed` is non-empty (e.g., PTT not bound, speech models missing, config error), the frame shows a compact actionable setup cue naming the first missing item whose single click opens `Settings` directly.
- Map `#/setup` and `#/setup/*` hashes in `App.svelte` to `"settings"`. Do **not** change `Id::Setup => "setup"` in `crates/astromech-core/src/tray.rs` (that string is the GPUI popover action id parsed by `hud.rs:438`; `crates/astromech-app/src/tray.rs:139` already opens `"settings"`).
- Move Elite folder detection and editing (`find_elite`, `set_folders` for Bindings and Journals) directly into `Settings`, alongside inline press-to-bind for PTT and kill switch, microphone dropdown + level check, and calibration dialog.
- Keep `onboarding_done` and `onboarded` in the core API as backwards-compatible plumbing, update `scripts/onboarding_smoke.py`, `.github/workflows/release.yml`, `CONTRIBUTING.md`, and `docs/V1-DESIGN.md`, and verify the smoke test live via `gh workflow run release.yml --ref <branch>`.

---

## Fork 4: Text scaling (`TEXT_SIZE_STEPS` and exact migration rule)

**Options:**
- **A. Keep `main`'s `[100, 115, 130, 145, 160, 180]` and auto-zoom `firstStep(screen.height)` (145% at 1440p, 180% at 4K).** Reproduces the exact "250% browser zoom" overcompensation Sumeet rejected.
- **B. Default to `100%` on every display, use steps `[90, 100, 110, 120, 130]`, and reset auto-zoomed values `> 130` (`145`, `160`, `180`) to `100` in one owner (`scale.svelte.ts`) (Chosen).**

**Decision:** **B.**
- **One migration owner (`app/src/lib/scale.svelte.ts` `settle`):** `crates/astromech-core/src/config.rs` already accepts any `u16` in `TextSize::Percent(u16)` on read and validates `TEXT_SIZE_STEPS` only on `set_window` writes (`setup.rs:263`). Rust updates `TEXT_SIZE_STEPS` to `[90, 100, 110, 120, 130]` and does not double-migrate on read.
- **Exact migration rule in `scale.svelte.ts`:**
  - `null` -> `100` (never auto-zoom by `screen.height`)
  - numeric `> 130` (`145`, `160`, `180`, which alpha.6/alpha.7 auto-saved on 1440p/4K displays) -> `100` (so Sumeet's 4K display opens at `100%`, not `130%`)
  - other numeric (e.g., `115`) -> nearest step in `[90, 100, 110, 120, 130]` (`115` -> `110`; ties go to smaller)
  - `100` and `130` stay as-is (explicitly accepted that an old auto-saved `130` from a 1300-1399 px display remains `130`)
  - legacy words: `smaller` -> `90`, `normal` -> `100`, `larger` -> `110`
  - whenever the settled value differs from the saved value, `startScale` saves it once via `set_window`.

---

## Fork 5: ESLint token and page-sizing enforcement

**Options:**
- **A. Relax `app/eslint-rules/tokens.js` and `pageSizing.js` to accept the spike's raw hex/rgba/px values.** Weakens the repository's strongest visual consistency guard.
- **B. Define every smoky-grey surface, steel-blue plan accent, spacing step (`--sp-5`), and drawer width as named tokens in `tokens.css` and `DESIGN.md`, keeping ESLint strict (Chosen).**

**Decision:** **B.** All component styles under `app/src/` use named CSS tokens from `app/src/design/tokens.css` (or `color-mix()` of tokens, which `tokens.js` allows) so `pnpm --dir app lint` stays strictly green without adding ad-hoc exemptions. Frame components (`NavSidebar.svelte`, `StatusBar.svelte`, route drawer) join existing frame files in `PAGE_SIZING_EXEMPT` only where they belong to the outer shell, never for ordinary page content.
