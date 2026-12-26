---
schema: atelier.mission
schema_version: 3
id: astromech-wrqb
title: "Overhaul the window UI: smoky Elite theme, domain nav, loadouts, slim quests, and direct Settings"
status: open
labels: []
lead: mcp:launch:f902cb12a58b42d3864f56de813602c498df36df45062f180b12b169a77825c8
planners:
- 45f2d412-d052-4989-9478-4cc82ad26833
ready: null
created_at: 2026-12-26T03:22:47.854Z
---

## Why

Sumeet audited the astromech window on 25 Dec 2026 and found that despite earlier layout work (`astromech-xajc`), the app still felt like a junk drawer:

- **Hard to find features and mismatched categories:** Engineering mixed inventory, unlocks, and stored ship hardware; Build Plans sat disconnected from both Ship Loadouts and Materials; and a flat top bar offered no clear grouping.
- **Inverted-looking colours and over-scaled text:** The brown-orange surface palette felt muddy and inverted, while auto-zooming text by display height (145% at 1440p, 180% at 4K) overcompensated like browser zoom.
- **Visual and interaction bugs:** Ship images failed to render for newer hulls, a persistent `Route finished` banner appeared across every page, instant hover tooltips interrupted scanning, side panels crushed grids like Materials and Loadout in half, translucent `<Dropdown>` popovers bled underlying buttons through, boolean settings used `On`/`Off` button groups that shifted layout on click, and disconnected feedback lines appeared far from the control toggled.
- **Unwanted Setup wizard:** Sumeet asked to remove the guided Setup flow entirely and let `Settings` configure folders, buttons, microphone, and calibration directly in place.
- **Cluttered engineering and quest flow:** Ship loadout editing lived in a cramped split form with `<select>` dropdowns, used Elite's installed-orange colour for planned upgrades, and duplicated material tables and farming essays in a bloated `Now` widget instead of letting each dedicated tool do its job.

Over an interactive UI spike on branch `spike/ui-overhaul` (final reference commit `9e29594a`), Sumeet iterated on the palette, typography, spacing, iconography, two-tier navigation, Fleet loadouts with inline module swapping, slim `Now` Active Quests, quest-aware dedicated views, and direct `Settings`, and directed shipping that design cleanly onto `main`.

Items port and clean up the settled design from `spike/ui-overhaul` (`9e29594a`) onto current `main` (`edd2ab89`+, post-`astromech-p6lu` Electron + GPUI daemon), preserving `main`'s `ui-state.json` persistence, `In-flight corner popups` setting, `shopping_set` arrival callouts, HTTP+SSE transport, and all lint and test gates. `spike/ui-overhaul` itself never merges.

## Outcome

A commander opens astromech directly onto `Now` (no Setup wizard, with an actionable setup cue whenever voice/config setup is incomplete) in a calm, smoky-grey Elite-inspired interface with clear white-and-orange hierarchy, steel-blue planned targets, icons across navigation and game data, delayed unobtrusive tooltips, human-friendly timestamps, and comfortable 100% default scaling across displays.

Navigation splits cleanly into a clustered single-row top bar (`Now` | `Fleet · Engineering` | `Trade · Exploration · Galaxy`, plus `Controls` and `Settings`) paired with a contextual left sidebar that adapts cleanly down to 875 px width, a slide-over Route Drawer, a bottom status bar, and non-blocking right-docked Inspector Drawers that never crush data grids.

In `Fleet`, `Fitted` is pure read-only ground truth from the journal while named Loadouts persist across core restarts via `ui-state.json`, allow direct-manipulation engineering hexes and real Rust-backed module swapping and stripping (including all engineering groups and accurate reconciliation once hardware is fitted), and show live Coriolis stat comparisons in a unified telemetry card. Active loadouts feed a combined multi-ship inventory evaluation, keep core arrival callouts (`shopping_set`) accurately synced, and drive a slim 1-line-per-objective `Active Quests` checklist on `Now` that launches straight into quest-aware `Materials` grids, `Material Traders`, `Faction States`, `Outfitting`, `Stored Modules`, `Engineers`, and the Route Drawer without dropping any existing planning capability. `Settings` configures Elite folders, buttons, microphone, calibration, callouts, and data sharing directly with `<Toggle>` switches and toast confirmations.

## Success criteria

- **design-system-and-lint**: `DESIGN.md` (revision 6) matches `app/src/design/tokens.css`, the new frame, narrow-window layout, and removal of onboarding; `pnpm --dir app lint` passes with zero raw CSS colours, font sizes, or non-token spacing outside `tokens.css` and valid `TOKENS_EXEMPT` / `PAGE_SIZING_EXEMPT` rules; and `pnpm --dir app check` + `pnpm --dir app build` + `python3 scripts/check-dist.py` pass with zero errors.
- **rust-loadout-swaps-and-scale**: `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, `python3 scripts/check-deps.py`, and `cargo deny check` pass. Rust tests prove that `Plan` module swaps and strips match `astromech_ship::stats` on an equivalent fitted loadout, compute accurate material/trader/trip results (including swapping into a module group absent from the fleet, stored-module grade continuation with unknown-quality/experimental estimate flags, and swap reconciliation once the journal fits the module), combine needs across multiple active ships without double-spending inventory, and deserialize legacy `Plan` JSON cleanly. Text size migration follows one exact rule owned by `scale.svelte.ts`: `null` -> `100`, `> 130` (`145`, `160`, `180`) -> `100`, `115` -> `110`, `100`/`130` stay, legacy words `smaller`/`normal`/`larger` -> `90`/`100`/`110`, saved once to `astromech.toml` against Rust's `TEXT_SIZE_STEPS = [90, 100, 110, 120, 130]`.
- **no-wizard-direct-settings**: Opening the app on a fresh core lands directly on `Now` with no Setup wizard hijack and surfaces an actionable setup cue when `setup_needed` is non-empty that opens `Settings` in one click; legacy `#/setup*` routes open `Settings` and tray `Id::Setup` keeps opening `Settings` through `crates/astromech-app/src/tray.rs`; Elite folders (`Bindings` and `Journals`), PTT, kill switch, microphone, calibration, callouts (including `In-flight corner popups`), and data sharing are configured directly in place with `<Toggle>` controls and localized feedback; and `scripts/onboarding_smoke.py` passes live on Windows CI via `gh workflow run release.yml --ref <branch>` (with `.github/workflows/release.yml` path triggers updated from `onboarding` to `settings`).
- **browser-and-journey-suites**: `pnpm --dir app test` (Playwright browser tests), `pnpm --dir app exec tsc -p journeys`, and `node --test 'app/journeys/*.journey.ts'` pass against the real headless `astromech-core` binary, covering named loadout persistence in `ui-state.json`, read-only `Fitted` vs editable Loadout switching, module swap evaluation and reconciliation, `shopping_set` syncing/clearing across deactivate/delete/switch/empty, slim `Now` Active Quests handoff, and quest-aware views (preserving editable rolls, over-cap warnings, post-farm `FarmStep.then` trades, and per-stop/blocked engineer jobs).
- **docs-ci-and-visual-verification**: Each player-visible item ships matching `docs/guide/` updates (and `docs/V1-DESIGN.md` updates for direct Settings) with `python3 scripts/check-guide.py` passing, and before/after captures. Final verification confirms `gh run list --branch main` Windows CI green, captures `1100x700`, `1920x1080`, `3840x2160` (4K desktop window), and `875x971` (Galaxy Z Fold 7 inner display) at 100% and 130% text size with zero clipping, zero sideways scroll, zero crushed grids, and working ship icons/silhouettes, and completes a fresh-agent usability check with every blocking confusion or dead end fixed and rechecked before closing the mission.
- **not-proven-at-close (explicitly left for Sumeet on Windows hardware)**: Real-microphone calibration checks and subjective visual ergonomics beside Elite Dangerous on Sumeet's 4K monitor.

## Scope

### Enablers (start immediately, in parallel)
- `astromech-r7l5` *(Foundation & Design System, starts immediately)*: Update `DESIGN.md` (tokens, typography, primitives, drawer), `tokens.css`, `TEXT_SIZE_STEPS` + `scale.svelte.ts` migration + `fakecore.ts` + `every_window_command.rs:297`, shared UI primitives (`Glyph`, `ShipIcon`, `Hexes`, `Toggle`, `Dropdown`, `Button`, `Toasts`, delayed `tip.ts`), and non-blocking right-docked Inspector Drawers (`Split`, `Board`, `ListDetail`).
- `astromech-045f` *(Backend Loadout Swaps & Combined Evaluation, starts immediately)*: Extend `astromech-engineering` (`fleet.rs`, `plan.rs`, `trip.rs`) and `astromech-ship::compare` + `astromech-api` (`commands.rs`, `lookups.rs`) with real `ModuleSwap` / `StoredRef` support, swap reconciliation against fitted journal modules, canonical all-groups + item-to-group exposure, combined multi-ship inventory evaluation (`engineering_plans`), real bulkhead suffix verification, regenerated `ts-rs` bindings (`#[ts(optional)]` on `Plan.swaps`), and `preview/shell.ts` `samePlan` compatibility.

### Delivery (sequenced cleanly across shared hotspots)
- `astromech-brjl` *(blocked by `astromech-r7l5`)*: Two-tier clustered top bar (`nav.ts`), responsive narrow-window collapse (down to `875x971` and `1100x700` at 130%), contextual `NavSidebar`, slide-over Route Drawer (eliminating the persistent `Route finished` banner), bottom `StatusBar`, `Station` and `Now` block polish, human-friendly timestamps, `DESIGN.md` frame sections + captures, matching guide updates, and updated `App`/`route`/`window-state` tests and journeys.
- `astromech-a652` *(blocked by `astromech-r7l5`, `astromech-brjl`)*: Delete the Setup wizard UI, add an actionable setup-needed cue opening `Settings`, route `#/setup*` to `Settings` (leaving `tray.rs` `Id::Setup` action id untouched since `astromech-app/src/tray.rs:139` already opens `settings`), embed Elite folder detection/editing and inline PTT/kill-switch/mic/calibration controls into `Settings`, upgrade `Settings`, `Callouts` (preserving `In-flight corner popups`), and `Data Sharing` to `<Toggle>` and inline/toast feedback, update `scripts/onboarding_smoke.py`, `.github/workflows/release.yml`, `CONTRIBUTING.md`, `DESIGN.md`, `docs/V1-DESIGN.md`, and `docs/guide/`, and verify the smoke test live via `gh workflow run release.yml --ref <branch>`.
- `astromech-ez6p` *(blocked by `astromech-r7l5`, `astromech-045f`, `astromech-brjl`)*: Read-only `Fitted` view vs named Loadouts persisted in core `ui-state.json`, unified Outfitting Telemetry Card + collapsible 3x2 `Stats.svelte` comparison (with visible incomplete-stats state when `unresolved` is non-empty), 2-row module cards, inline Workshop Drawer (`Engineering | Swap module`) using canonical `Fleet` group options and real bulkhead/outfitting symbols, `ModulePicker` pulling compatible `Stored Modules` first, editable rolls per grade, accurate `shopping_set` syncing/clearing (no draft auto-promotion on delete), `DESIGN.md` & guide updates, and before/after captures.
- `astromech-12xl` *(blocked by `astromech-brjl`, `astromech-ez6p`)*: Shared app-level `ActiveQuestContext` backed by combined multi-ship evaluation (refreshing on materials-only journal changes and owning app-wide `shopping_set` sync), slim 1-line-per-objective `QuestLog` on `Now`, deletion of standalone `Build Plans` and `Materials > Shopping list` once every capability is re-homed (over-cap warnings on `Materials`, `FarmStep.then` post-farm trades in `Material Traders` + material drawer, per-stop engineer jobs in Route Drawer + blocked jobs in `Engineers`), quest-aware `Materials`, `Material Traders`, `Faction States`, `Outfitting`, `Stored Modules`, and `Engineers`, guide updates, and before/after captures.
- `astromech-iqnh` *(blocked by `astromech-a652`, `astromech-12xl`)*: Final cross-screen verification at `1100x700`, `1920x1080`, `3840x2160`, and `875x971` (100% and 130%), full Rust + frontend + journey + guide check, `gh run list --branch main` Windows CI verification, and fresh-agent usability walkthrough with any blocking issue resolved and rechecked before closing.

### Out of Scope
- **Empty unequipped hull bay templates in `data/catalog/ships.json`:** Module swapping covers every slot reported in the ship's journal `Loadout` (including stripping a slot to empty and refitting it). Generating empty unequipped bays from an external `EDCD/coriolis-data` clone is deferred to a follow-up item so this mission stays offline-reproducible.
- **GPUI tray popover or corner callout visual redesign:** `crates/astromech-hud` stays unchanged; its `"setup"` action already opens `Settings` through `crates/astromech-app/src/tray.rs:139`.
- **Controls pages redesign (`My Controller`, `All Keybinds`, `Presets`, `Key Tester`):** They keep their existing layout and spacing exemptions, inheriting only the updated frame, colours, icons, and text scale.
- **Cutting a new GitHub Release tag (`v1.0.0-alpha.8`) or changing installer/updater signing.**
- **Committing Frontier assets, game files, datamined data, or personal logs.**

## Authority

Sumeet gave this direction in conversation on 25 Dec 2026 after reviewing `spike/ui-overhaul` (`9e29594a`) and asked to create the mission, run independent plan reviews, and launch an implementation lead thread.

The mission lead may refine item checklists as earlier items land, adjust CSS token names and ESLint rules so all checks remain strict and green, and split any item that grows unwieldy.

**Must wait for Sumeet (irreversible or reserved):**
- Publishing a GitHub Release tag or running destructive git operations.
- Dropping any user-visible capability without an explicit in-place replacement (including Setup wizard controls, editable rolls per grade, over-cap warnings, post-farm `FarmStep.then` trades, per-stop/blocked engineer jobs, and `shopping_set` arrival callouts).
- Adding raw-colour or page-sizing ESLint bypasses as a shortcut instead of defining proper design tokens, or skipping failing Playwright/journey/Rust checks.
- Re-introducing a "baby app" quest view on `Now` that duplicates material tables or farming prose, or reverting `Fitted` away from pure read-only ground truth.

## Result

## Plan responses

- 1-upmi.1: fixed in a44ce88396ab02ea8d3ee89f15a89aee8c9705b7
- 1-upmi.2: fixed in a44ce88396ab02ea8d3ee89f15a89aee8c9705b7
- 1-upmi.3: fixed in a44ce88396ab02ea8d3ee89f15a89aee8c9705b7
- 1-upmi.4: fixed in a44ce88396ab02ea8d3ee89f15a89aee8c9705b7
- 1-upmi.5: fixed in a44ce88396ab02ea8d3ee89f15a89aee8c9705b7
- 1-upmi.6: fixed in a44ce88396ab02ea8d3ee89f15a89aee8c9705b7
- 1-upmi.7: fixed in a44ce88396ab02ea8d3ee89f15a89aee8c9705b7
- 1-upmi.8: fixed in a44ce88396ab02ea8d3ee89f15a89aee8c9705b7
- 1-upmi.9: fixed in a44ce88396ab02ea8d3ee89f15a89aee8c9705b7
- 1-zd4k.1: fixed in a44ce88396ab02ea8d3ee89f15a89aee8c9705b7
- 1-zd4k.2: fixed in a44ce88396ab02ea8d3ee89f15a89aee8c9705b7
- 1-zd4k.3: fixed in a44ce88396ab02ea8d3ee89f15a89aee8c9705b7
- 1-zd4k.4: fixed in a44ce88396ab02ea8d3ee89f15a89aee8c9705b7
- 1-zd4k.5: fixed in a44ce88396ab02ea8d3ee89f15a89aee8c9705b7
- 1-zd4k.6: fixed in a44ce88396ab02ea8d3ee89f15a89aee8c9705b7
- 1-zd4k.7: fixed in a44ce88396ab02ea8d3ee89f15a89aee8c9705b7
- 1-zd4k.8: fixed in a44ce88396ab02ea8d3ee89f15a89aee8c9705b7
