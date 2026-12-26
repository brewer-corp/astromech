# Architecture — astromech-wrqb

Codebase-verified contracts, seams, hotspot ownership, and technical constraints on `main` (`edd2ab89`, `v1.0.0-alpha.7`), referencing `spike/ui-overhaul` (`9e29594a`).

---

## 1. Verified Seams on `main` (`edd2ab89`)

### 1.1 Window State Persistence (`crates/astromech-core/src/ui_state.rs`, `app/src/lib/windowState.svelte.ts`)
- `astromech-core` serves the Svelte bundle over an ephemeral `127.0.0.1:<port>`, so browser `localStorage` resets on restart.
- `window_state` / `set_window_state` persists JSON strings atomically to `<data_dir>/ui-state.json` (bounds: `MAX_KEY_LEN = 128`, `MAX_VALUE_LEN = 256 KB`, `MAX_ENTRIES = 256`, `MAX_TOTAL_BYTES = 2 MB`).
- `app/src/lib/engineering.ts` on `main` already saves ship plans through `getWindowState` / `setWindowState`. Named loadouts (`ShipBuilds`) MUST use this same store (never `localStorage`) and hydrate after `hydrateWindowState()` resolves in `App.svelte`.

### 1.2 Text Size Config & Migration (`crates/astromech-core/src/config.rs:134`, `setup.rs:263`, `app/src/lib/scale.svelte.ts`)
- `TextSize::Percent(u16)` in `config.rs` already accepts any `u16` when reading `astromech.toml`; only `set_window` (`setup.rs:263`) checks `TEXT_SIZE_STEPS`.
- **Single migration owner (`scale.svelte.ts` `settle`):**
  - `crates/astromech-core/src/config.rs` updates `TEXT_SIZE_STEPS` to `[90, 100, 110, 120, 130]` (and `app/src/preview/fakecore.ts` updates its matching step validator; `crates/astromech-app/tests/every_window_command.rs:297` updates its valid-write assertion from `145` to a new step like `110` while keeping coverage for reading legacy percentages).
  - `scale.svelte.ts` `settle` maps: `null` -> `100`; `> 130` (`145`, `160`, `180`) -> `100`; other numbers -> nearest step (`115` -> `110`, `100` and `130` stay); legacy words `smaller`/`normal`/`larger` -> `90`/`100`/`110`, saving once via `set_window` when changed.

### 1.3 Engineering, Stored Modules, Swaps & Combined Multi-Ship Evaluation
Verified files: `crates/astromech-engineering/src/{fleet,plan,trip,data}.rs`, `crates/astromech-ship/src/lib.rs`, `crates/astromech-api/src/{commands,lookups}.rs`, `data/catalog/{ships,outfitting}.json`.

1. **Canonical groups & module-to-group exposure (`fleet.rs`):**
   - On `main`, `FleetBuilder::build` populates `Fleet.groups` only for module groups currently fitted on owned ships. Swapping a fitted Pulse Laser to a Beam Laser when no ship has a Beam Laser would leave the workshop with zero blueprints.
   - `Fleet` must expose `groups` for all supported engineering module groups (from `data.rs`) AND expose canonical `item -> group` lookup (either via a dedicated map or helper command / catalog field) so `Loadout.svelte` never relies on ad-hoc frontend string maps and every supported replacement has full blueprints and experimentals.
2. **Stored-module identity & journal limits (`fleet.rs`, `plan.rs`):**
   - `astromech_journal::StoredModule` (`crates/astromech-journal/src/lib.rs:302`) provides `storage_slot: Option<i64>`, `item`, `system`, `blueprint` (canonical symbol), and `level` (grade), but **never** roll `quality` or `experimental`.
   - Extend `fleet::Stored` with `storage_slot: Option<i64>`, `blueprint: Option<String>` (canonical blueprint id), and a stable `key: String` (using `storage_slot` when present, else deterministic index by `(item, system, blueprint, grade, occurrence)`) so UI tagging (`For <Ship>`) distinguishes identical copies.
   - Define `ModuleSwap` and `StoredRef` in `crates/astromech-engineering/src/plan.rs`:
     ```rust
     #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ts_rs::TS)]
     pub struct StoredRef {
         #[serde(default, skip_serializing_if = "Option::is_none")]
         #[ts(optional)]
         pub storage_slot: Option<i64>,
         #[serde(default, skip_serializing_if = "Option::is_none")]
         #[ts(optional)]
         pub key: Option<String>,
         pub item: String,
         #[serde(default, skip_serializing_if = "Option::is_none")]
         #[ts(optional)]
         pub system: Option<String>,
         #[serde(default, skip_serializing_if = "Option::is_none")]
         #[ts(optional)]
         pub blueprint: Option<String>,
         #[serde(default, skip_serializing_if = "Option::is_none")]
         #[ts(optional)]
         pub grade: Option<u8>,
     }

     #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ts_rs::TS)]
     pub struct ModuleSwap {
         pub slot: String,
         /// New journal module symbol, or None when stripped/empty.
         pub item: Option<String>,
         /// Present when sourcing from a specific stored module in `Fleet.stored_modules`.
         #[serde(default, skip_serializing_if = "Option::is_none")]
         #[ts(optional)]
         pub stored: Option<StoredRef>,
     }
     ```
   - Add `#[serde(default)] #[ts(optional)] pub swaps: Vec<ModuleSwap>` to `Plan`. Because `#[ts(optional)]` generates `swaps?: Array<ModuleSwap>`, existing TS callers and fixtures constructing `Plan` without `swaps` stay valid immediately in `astromech-045f`.
   - **Server-side stored resolution & unknown-field semantics:** Rust resolves `swap.stored` against `fleet.stored_modules` (by `storage_slot` first, then `key`, then `(item, system, blueprint, grade)`). Because Elite's `StoredModules` journal omits `quality` and `experimental`, stats synthesize `ModEngineering` at `quality = 1.0` and `experimental = None`, while `cost_target` assumes the stored grade is complete (charging `grade + 1..=target.grade`, charging `target.experimental` whenever requested, and writing an estimate note in `TargetCost.note`).
3. **Swap reconciliation against subsequent journal `Loadout` / `EngineerCraft` events:**
   - A `ModuleSwap` is reconciled against the ship's current fitted slot before applying:
     - **Satisfied replacement:** If `swap.item == Some(sym)` matches the currently fitted module's `item` (case-insensitively) AND `swap.stored` does not still match an unequipped stored module in `fleet.stored_modules` (or has no `stored` ref), the swap is satisfied. `planned_modules` and `cost_target` keep the fitted module's real journal `Modifiers` and `EngineerCraft` progress (never wiping newly crafted grades back to G1), and active quests do not list it as pending purchase/storage.
     - **Pending replacement:** Fitted `item != swap.item` (or `swap.stored` still exists in storage and differs from fitted) -> `planned_modules` replaces `item`, clears journal `Modifiers`, and applies stored blueprint/grade (if stored) or unengineered (if buying new).
     - **Pending strip:** `swap.item == None` and the slot is currently fitted -> `planned_modules` removes the slot, `cost_target` skips any target on that slot with zero cost, and quests treat it as a strip action (never a Stored Modules acquisition). If the slot is already absent in the journal, the strip is satisfied.
     - **Invalid swaps:** Unknown slot or duplicate slot entries (last wins) are handled deterministically without panicking; an item whose class exceeds the slot's max class is ignored with a clear note rather than producing bogus stats.
4. **Real bulkhead suffixes & `outfitting.json` symbol coverage:**
   - Verified in `data/catalog/ships.json`: bulkheads use `<ship_type>_armour_grade1` (Lightweight), `_armour_grade2` (Reinforced), `_armour_grade3` (Military), `_armour_mirrored` (Mirrored), and `_armour_reactive` (Reactive). There are zero `_armour_grade4` or `_armour_grade5` entries.
   - Verified in `data/catalog/outfitting.json`: 23 module sizes have empty `symbols: []`. `ModulePicker` only allows selecting sizes with a verified symbol present in `ships.json` (disabling/marking unsupported sizes instead of fabricating synthetic item strings). `Stats.svelte` surfaces a visible incomplete-stats notice whenever `ShipSide.unresolved` is non-empty.
5. **Trip & Stats command paths (`commands.rs`, `lookups.rs:461`, `trip.rs:83,128`):**
   - `engineering_stats` passes `plan.swaps` to `astromech_ship::compare`.
   - `engineering_trip` (`crates/astromech-api/src/lookups.rs:461` -> `astromech_engineering::trip::plan_trip`) evaluates against the effective (reconciled + swapped) modules so each stop's `jobs` list uses the swapped module's name and new engineering group.
6. **Combined multi-ship inventory evaluation (`plan.rs`, `commands.rs`):**
   - Add `astromech_engineering::evaluate_many(ships: &[Ship], plans: &[Plan], stored: &[Stored], ledger: &Ledger) -> CombinedPlanResult` exposed via `engineering_plans` command: sums recipe material needs across all active ships first, reserves inventory **once**, runs `trade_surplus` and `farm_route` on the combined remainder, and returns combined `materials`, `trades`, `farm` (including `FarmStep.then`), per-ship summaries, and per-ship unresolved/shopping lists. This prevents two active ships from double-spending the same inventory or trader surplus.
7. **Preview compatibility (`app/src/preview/shell.ts`):**
   - Update `samePlan` in `preview/shell.ts` to compare `swaps` as well as `targets` and `rolls`, and handle `engineering_plans` + arbitrary `Plan` payloads with `swaps` gracefully in browser preview mode.

### 1.4 Setup Removal & Tray / Smoke Seams (`App.svelte`, `crates/astromech-app/src/tray.rs:139`, `scripts/onboarding_smoke.py`, `.github/workflows/release.yml`)
- `crates/astromech-core/src/tray.rs:64` (`Id::Setup => "setup"`) is the GPUI popover action id parsed by `crates/astromech-core/src/hud.rs:438`. Do **not** rename it. `crates/astromech-app/src/tray.rs:139-141` already routes `Id::Setup` to `core.open_window(Some("settings"))`.
- `App.svelte` stops redirecting `status?.onboarded === false` to a wizard, maps `#/setup` and `#/setup/*` to `"settings"`, and renders an actionable setup cue in `StatusBar` whenever `status.setup_needed` is non-empty.
- `app/src/modules/settings/Callouts.svelte` on `main` includes `In-flight corner popups` (`setCornerPopups` from `astromech-4kli`); porting the spike's `Callouts.svelte` MUST preserve it (with `<Toggle>`).
- `scripts/onboarding_smoke.py` is updated to open `Settings`, verify Elite folders found, bind PTT and kill switch inline, and run live `gear down` verification. `.github/workflows/release.yml` replaces `app/src/lib/onboarding/**` in its PR path list with `app/src/modules/settings/**` and is dispatched live on the branch via `gh workflow run release.yml --ref <branch>` in `astromech-a652`.

### 1.5 ESLint & Design System Gates (`app/eslint.config.js`, `app/eslint-rules/{tokens,pageSizing}.js`)
- `tokens.js` forbids raw colours, font sizes, and non-token spacing outside `tokens.css` and `TOKENS_EXEMPT`. `color-mix()` of tokens and `var(--token)` pass.
- `pageSizing.js` enforces that page modules under `app/src/modules/` do not hardcode page widths or font sizes outside `PAGE_SIZING_EXEMPT`.
- `tokens.test.js`, `pageSizing.test.js`, and `imports.test.js` validate exemptions and fail on stale exemptions.

### 1.6 Shared `ActiveQuestContext` & `shopping_set` Arrival Callouts Contract (`app/src/lib/activeQuests.svelte.ts`, `crates/astromech-core/src/callouts.rs`)
- **Arrival briefing `shopping_set` contract:** Core persists each ship's shopping list (`SHOPPING_KEY`) across restarts to speak arrival callouts in matching faction states. The core's list for a ship MUST always equal what that ship's **active** loadout still needs, and MUST be cleared (`[]`) on deactivation (`setActive(null)`), deletion (without auto-promoting any draft), switching active loadout, or clearing the last target. Monotonic request IDs prevent stale async evaluations from restoring cleared lists.
- Until `astromech-12xl` lands, `astromech-ez6p` preserves and fixes `shopping_set` across every loadout mutation.
- In `astromech-12xl`, a single shell-level `ActiveQuestContext` (provided via Svelte context in `App.svelte`) owns combined `engineering_plans` evaluation and app-wide `shopping_set` syncing, refreshing on plan edits, fleet updates, AND materials-only journal changes (e.g., `materials_inventory` / ledger revision or status tick while staying on `Now`), with deduplicated requests and cancellation tokens (never per-page polling loops).

---

## 2. Hotspot Ownership & Sequencing

| Hotspot | Owner Item | Notes |
|---|---|---|
| `DESIGN.md` (tokens, type, primitives, drawer), `tokens.css`, `lib/ui/*`, `scale.svelte.ts`, `config.rs`, `fakecore.ts`, `every_window_command.rs:297` | `astromech-r7l5` | Foundation; starts immediately; runs full `cargo test --workspace` |
| `crates/astromech-engineering/src/{fleet,plan,trip,lib}.rs`, `crates/astromech-ship/src/lib.rs`, `crates/astromech-api/src/{commands,lookups}.rs`, `api/types/`, `preview/shell.ts`, `every_window_command.rs:368` | `astromech-045f` | Backend enabler; starts in parallel with `astromech-r7l5` (distinct sections of `every_window_command.rs`) |
| `App.svelte`, `lib/nav.ts`, `NavSidebar.svelte`, `StatusBar.svelte`, `modules/route/*`, `modules/station/*`, `DESIGN.md` (frame + narrow-window sections), `app/journeys/{route,window-state}.journey.ts` | `astromech-brjl` | Owns outer shell, narrow-window collapse, route drawer, and frame journeys |
| `modules/settings/*`, `modules/datasharing/*`, `lib/onboarding/*`, `App.svelte` (setup cue + `#/setup*`), `scripts/onboarding_smoke.py`, `.github/workflows/release.yml`, `CONTRIBUTING.md`, `DESIGN.md` (onboarding line), `docs/V1-DESIGN.md` | `astromech-a652` | Removes Setup wizard cleanly and verifies Windows smoke via `workflow_dispatch` |
| `modules/engineering/*`, `lib/engineering.ts`, `lib/moduleCatalog.ts`, `DESIGN.md` (hexes/loadout) | `astromech-ez6p` | Fleet read-only `Fitted`, named loadouts in `ui-state.json`, inline workshop + swapper, rolls editor, `shopping_set` |
| `lib/activeQuests.svelte.ts`, `lib/quests.ts`, `modules/now/QuestLog.svelte`, `modules/materials/*`, `modules/places/*`, `modules/stored/*`, `modules/unlocks/*`, `modules/route/*` (per-stop jobs) | `astromech-12xl` | Combined quests, `ActiveQuestContext`, removes `Build.svelte` / `Shopping list` only after all capabilities are wired |
| Final 4K/Fold sweep, `gh run list --branch main`, fresh-agent walkthrough | `astromech-iqnh` | Runs once all feature items land; every blocking walkthrough finding fixed before close |

---

## 3. Known Rabbit Holes & Verification Notes

- **`ts-rs` drift:** Whenever `Plan`, `ModuleSwap`, `StoredRef`, `Stored`, or `CombinedPlanResult` changes in Rust, regenerate `app/src/lib/api/types/` and verify `pnpm --dir app check` and `app/src/preview/shell.ts`.
- **Swap stat reference proof:** Test `astromech_ship::compare` on a ship with slot S swapped to module Y against `astromech_ship::stats` on a journal loadout with Y actually fitted in slot S (and similarly for a strip against a loadout omitting S) using `crates/astromech-ship/tests/coriolis.rs` fixtures for exact numerical equivalence.
- **No `localStorage` regressions:** Verify via `app/journeys/window-state.journey.ts` that named loadouts, swaps, rolls, and active flags survive restarting `astromech-core` on a new ephemeral HTTP port.
- **Token test regressions:** `app/eslint-rules/tokens.test.js` fails on stale entries in `TOKENS_EXEMPT`. Remove exemptions no longer needed as pages are refactored.
