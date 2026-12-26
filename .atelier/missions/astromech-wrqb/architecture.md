# Architecture — astromech-wrqb

Codebase-verified contracts, seams, hotspot ownership, and technical constraints on `main` (`edd2ab89`, `v1.0.0-alpha.7`), referencing `spike/ui-overhaul` (`9e29594a`).

---

## 1. Verified Seams on `main` (`edd2ab89`)

1. **Window State Persistence (`crates/astromech-core/src/ui_state.rs`, `app/src/lib/windowState.svelte.ts`):**
   - `astromech-core` serves the Svelte bundle over an ephemeral `127.0.0.1:<port>`, so browser `localStorage` resets on restart.
   - `window_state` / `set_window_state` persists JSON strings atomically to `<data_dir>/ui-state.json` (bounds: `MAX_KEY_LEN = 128`, `MAX_VALUE_LEN = 256 KB`, `MAX_ENTRIES = 256`, `MAX_TOTAL_BYTES = 2 MB`).
   - `app/src/lib/engineering.ts` on `main` already saves ship plans through `getWindowState` / `setWindowState`. Named loadouts (`ShipBuilds`) MUST use this same store (NOT `localStorage` as in the spike) and hydrate cleanly after `hydrateWindowState()` resolves in `App.svelte`.
2. **Text Size Config (`crates/astromech-core/src/config.rs:134`, `crates/astromech-core/src/setup.rs:68,263`, `app/src/lib/scale.svelte.ts`):**
   - `TEXT_SIZE_STEPS` is currently `[100, 115, 130, 145, 160, 180]` in Rust and validated by `set_window`.
   - Updating `STEPS` in `scale.svelte.ts` to `[90, 100, 110, 120, 130]` requires updating `TEXT_SIZE_STEPS` in `crates/astromech-core/src/config.rs` in the same item, while clamping previously saved values (`145`, `160`, `180`, or legacy string enums) on read so existing `astromech.toml` files never fail to load.
3. **Engineering & Ship Stats Pipeline (`crates/astromech-engineering/src/plan.rs`, `crates/astromech-ship/src/lib.rs`, `crates/astromech-api/src/commands.rs:113-149`):**
   - `engineering_plan`, `engineering_stats`, and `engineering_trip` accept `PlanArg { plan: astromech_engineering::Plan }`.
   - `data/catalog/ships.json` already contains all 1,169 module symbols with Coriolis `grp`, `class`, `rating`, and `stats` (including `<ship_type>_armour_grade1..5` bulkheads).
   - `data/catalog/outfitting.json` already maps all 150 module families to `{ class, rating, symbols }`.
   - Extending `Plan` with `#[serde(default)] pub swaps: Vec<ModuleSwap>` preserves backwards compatibility with all existing serialized plans and fixtures (`crates/astromech-app/tests/every_window_command.rs`, `crates/astromech-app/tests/preview_fixtures.rs`).
   - `ModuleSwap` contract:
     ```rust
     #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ts_rs::TS)]
     pub struct ModuleSwap {
         pub slot: String,
         /// New journal module symbol (e.g. "int_hyperdrive_overcharge_size5_class5"),
         /// or None when the slot is stripped/empty in this loadout.
         pub item: Option<String>,
         /// Optional applied engineering carried over from an earmarked StoredModule.
         #[serde(default, skip_serializing_if = "Option::is_none")]
         #[ts(optional)]
         pub stored_engineering: Option<Applied>,
     }
     ```
   - `planned_modules(modules: &[ModuleSnap], plan: &Plan)` (or `(&[ModuleSnap], &[Target], &[ModuleSwap])`):
     1. Applies each `ModuleSwap`: if `item: None`, removes the module from `out`; if `item: Some(sym)`, replaces `m.item = sym`, clears journal `Modifiers`, and sets `m.engineering` to `None` (or synthesizes `ModEngineering` from `stored_engineering` if provided).
     2. Applies each `Target` onto the resulting `out`, validating blueprint/experimental compatibility against the *effective* module's group (`data::module(&m.item)`).
   - `cost_target(ship, swap_opt, target, rolls)` computes grade-1-upward costs when a module is swapped to a fresh unengineered item, or continues from `stored_engineering` when fitted from an engineered stored module, and returns zero cost (or skips cleanly) if the slot is stripped.
   - `astromech_ship::compare(ship, &plan.targets, &plan.swaps)` (or taking `&Plan`) runs real Coriolis math on `planned_modules` so swapping an FSD, shield generator, booster, weapon, or bulkhead updates jump range, shields, armour, speed, power, and DPS accurately.
   - Regenerating `ts-rs` types updates `app/src/lib/api/types/Plan.ts` and adds `ModuleSwap.ts`.
4. **Setup / Onboarding Entry Points (`App.svelte`, `crates/astromech-core/src/tray.rs:64`, `crates/astromech-hud/src/win.rs:644`, `scripts/onboarding_smoke.py`, `app/journeys/harness.ts`):**
   - `crates/astromech-hud` sends `"setup"` action on clicking its setup banner, which routes through `crates/astromech-core/src/tray.rs` (`Id::Setup => "setup"`). Changing `Id::Setup` to `"settings"` and redirecting `#/setup*` in `App.svelte` to `"settings"` keeps `astromech-hud` working without touching GPUI code.
   - `Settings` adds Elite folder status/edit (`find_elite`, `set_folders` from `crates/astromech-core/src/setup.rs`) so removing `app/src/lib/onboarding/` loses zero configuration functionality.
   - `app/src/modules/settings/Callouts.svelte` on `main` includes the `In-flight corner popups` (`setCornerPopups`) control added by `astromech-4kli`; porting the spike's `Callouts.svelte` MUST preserve it (using `<Toggle>`).
   - `scripts/onboarding_smoke.py` currently waits for `"Find Elite"` in `.setup-step` and clicks `"Finish"`. `astromech-a652` updates it to open `Settings` directly, verify Elite folders found, bind PTT and kill switch via inline capture, and proceed straight to live `gear down` verification.
5. **ESLint & Design System Gates (`app/eslint.config.js`, `app/eslint-rules/tokens.js`, `app/eslint-rules/pageSizing.js`):**
   - `tokens.js` forbids raw hex/rgb/named colours, raw font sizes, and non-token spacing in every `.svelte` and `.css` file under `app/src/` outside `tokens.css` and `TOKENS_EXEMPT`. `color-mix()` of tokens and `var(--token)` pass.
   - `pageSizing.js` enforces that page modules under `app/src/modules/` do not hardcode page widths or font sizes outside `PAGE_SIZING_EXEMPT`.
   - `tokens.test.js`, `pageSizing.test.js`, and `imports.test.js` validate exemptions and fail on stale exemptions.
6. **Active Quests Context (`app/src/lib/activeQuests.svelte.ts`) & Performance Hygiene:**
   - Avoid polling `engineering_fleet` with redundant `JSON.stringify` loops or unbounded parallel `evaluatePlan` storms across every mounted view: share one reactive instance via Svelte context (`provideActiveQuests` / `useActiveQuests` in `App.svelte`) or singleton store with deduplicated fetches and cancellation tokens, triggered on route/fleet/plan changes rather than duplicate timers per page.

---

## 2. Hotspot Ownership & Sequencing

| Hotspot | Owner Item | Why serialized |
|---|---|---|
| `DESIGN.md`, `tokens.css`, `eslint.config.js`, `lib/ui/*`, `scale.svelte.ts`, `config.rs` | `astromech-r7l5` (Foundation) | Every downstream UI item depends on tokens, `<Toggle>`, `<Dropdown>`, `Glyph`, `ShipIcon`, and `Split` drawer |
| `crates/astromech-engineering/src/plan.rs`, `trip.rs`, `crates/astromech-ship/src/lib.rs`, `api/types/` | `astromech-045f` (Backend Enabler) | Disjoint from `astromech-r7l5`; runs in parallel before `astromech-ez6p` consumes `Plan.swaps` |
| `App.svelte`, `lib/nav.ts`, `NavSidebar.svelte`, `StatusBar.svelte`, `modules/route/*`, `modules/station/*` | `astromech-brjl` (Frame & Nav) | Owns the outer shell, route drawer, and navigation structure |
| `modules/settings/*`, `modules/datasharing/*`, `lib/onboarding/*`, `tray.rs`, `scripts/onboarding_smoke.py` | `astromech-a652` (Direct Settings) | Removes Setup wizard cleanly after `astromech-brjl` establishes the new frame |
| `modules/engineering/*`, `lib/engineering.ts`, `lib/moduleCatalog.ts` | `astromech-ez6p` (Fleet Loadouts) | Builds on `astromech-r7l5` tokens/primitives, `astromech-045f` `Plan.swaps`, and `astromech-brjl` Fleet sidebar |
| `lib/activeQuests.svelte.ts`, `lib/quests.ts`, `modules/now/QuestLog.svelte`, `modules/materials/*`, `modules/places/*`, `modules/stored/*` | `astromech-12xl` (Quests & Quest-Aware Views) | Consumes `astromech-ez6p` active loadouts and wires `Now` + 5 dedicated views |
| `docs/guide/*`, screenshots, fresh-agent walkthrough | `astromech-iqnh` (Docs & Verification) | Runs once all UI and backend items are landed |

---

## 3. Known Rabbit Holes & Verification Notes

- **Preview fixtures & `ts-rs` drift:** Whenever `Plan` changes in Rust, run `cargo test -p astromech-api` (or the repo's `ts-rs` export test) to regenerate `app/src/lib/api/types/` and verify `app/src/preview/shell.ts` still typechecks and serves sample plans cleanly.
- **Browser preview fake for `engineering_plan` / `engineering_stats`:** Check `app/src/preview/shell.ts` — the preview fake should handle arbitrary `Plan` payloads (including `swaps`) gracefully instead of throwing when a user creates a new loadout in browser preview mode.
- **Token test regressions:** `app/eslint-rules/tokens.test.js` checks that every entry in `TOKENS_EXEMPT` is still needed. Do not leave stale exemptions after refactoring pages.
- **No `localStorage` regressions:** Verify via `app/journeys/window-state.journey.ts` (or a new journey test) that named loadouts and active loadout flags survive restarting the core on a new ephemeral HTTP port.
- **Assumption (verified in `astromech-045f`):** All module symbols selectable in `ModulePicker` (`data/catalog/outfitting.json` + `<ship_type>_armour_grade1..5`) exist in `data/catalog/ships.json` or fall back cleanly with `unresolved` reported rather than failing `engineering_stats`. Verified by a Rust test in `astromech-045f` iterating over `outfitting.json` symbols against `ships.json`.
