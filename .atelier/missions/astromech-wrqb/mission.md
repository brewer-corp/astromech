---
schema: atelier.mission
schema_version: 3
id: astromech-wrqb
title: "Overhaul the window UI: smoky Elite theme, domain nav, loadouts, slim quests, and direct Settings"
status: open
labels: []
lead: null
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

Items port and clean up the settled design from `spike/ui-overhaul` (`9e29594a`) onto current `main` (`edd2ab89`+, post-`astromech-p6lu` Electron + GPUI daemon), preserving `main`'s `ui-state.json` persistence, `In-flight corner popups` setting, HTTP+SSE transport, and all lint and test gates. `spike/ui-overhaul` itself never merges.

## Outcome

A commander opens astromech directly onto `Now` (no Setup wizard) in a calm, smoky-grey Elite-inspired interface with clear white-and-orange hierarchy, steel-blue planned targets, icons across navigation and game data, delayed unobtrusive tooltips, human-friendly timestamps, and comfortable 100% default scaling across displays.

Navigation splits cleanly into a clustered single-row top bar (`Now` | `Fleet · Engineering` | `Trade · Exploration · Galaxy`, plus `Controls` and `Settings`) paired with a contextual left sidebar, a slide-over Route Drawer, a bottom status bar, and non-blocking right-docked Inspector Drawers that never crush data grids.

In `Fleet`, `Fitted` is pure read-only ground truth from the journal while named Loadouts persist across core restarts via `ui-state.json`, allow direct-manipulation engineering hexes and real Rust-backed module swapping and stripping, and show live Coriolis stat comparisons in a unified telemetry card. Active loadouts feed a slim 1-line-per-objective `Active Quests` checklist on `Now` that launches straight into quest-aware `Materials` grids, `Material Traders`, `Faction States`, `Outfitting`, and `Stored Modules`. `Settings` configures Elite folders, buttons, microphone, calibration, callouts, and data sharing directly with `<Toggle>` switches and toast confirmations.

## Success criteria

- **design-system-and-lint**: `DESIGN.md` (revision 6) matches `app/src/design/tokens.css`, `pnpm --dir app lint` passes with zero raw CSS colours, font sizes, or non-token spacing outside `tokens.css` and explicit `TOKENS_EXEMPT` / `PAGE_SIZING_EXEMPT` rules, and `pnpm --dir app check` + `pnpm --dir app build` + `python3 scripts/check-dist.py` pass with zero errors.
- **rust-loadout-swaps-and-scale**: `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, `python3 scripts/check-deps.py`, and `cargo deny check` pass. Rust tests prove that `Plan` module swaps and strips produce accurate Coriolis stats (`astromech_ship::compare`), material and trader calculations (`astromech_engineering::evaluate`), and engineer trips (`astromech_engineering::trip`), that legacy `Plan` JSON without `swaps` deserializes cleanly, and that saved `text_size` values (`145`, `160`, `180`, or legacy words) migrate cleanly to the new `TEXT_SIZE_STEPS` (`[90, 100, 110, 120, 130]`).
- **no-wizard-direct-settings**: Opening the app on a fresh core lands directly on `Now` with no Setup wizard hijack; legacy `#/setup` and tray `setup` actions open `Settings`; Elite folders (`Bindings` and `Journals`), PTT, kill switch, microphone, calibration, callouts (including `In-flight corner popups`), and data sharing are configured directly in place with `<Toggle>` controls and localized feedback; and `scripts/onboarding_smoke.py` passes syntax/unit checks targeting direct `Settings` setup instead of the removed wizard.
- **browser-and-journey-suites**: `pnpm --dir app test` (Playwright browser tests), `pnpm --dir app exec tsc -p journeys`, and `node --test 'app/journeys/*.journey.ts'` pass against the real headless `astromech-core` binary, including tests covering named loadout persistence in `ui-state.json`, read-only `Fitted` vs editable Loadout switching, module swap evaluation, slim `Now` Active Quests handoff, and quest-aware highlights in `Materials`, `Material Traders`, `Faction States`, `Outfitting`, and `Stored Modules`.
- **docs-and-visual-verification**: `python3 scripts/check-guide.py` passes with updated user guide pages under `docs/guide/`. Screenshots are captured across key pages at `1100x700`, `1920x1080`, `3840x2160` (Sumeet's desktop window), and `875x971` (Galaxy Z Fold 7 inner display), showing zero clipping, zero crushed grids, and working ship icons for both PNG and post-2024 silhouette hulls. A fresh agent with only a user goal (no brief or code) runs an exploratory usability check on the new screens and reports no blocking confusion or dead ends.
- **not-proven-at-close (explicitly left for Sumeet on Windows hardware)**: Live execution of `scripts/onboarding_smoke.py` inside a Windows runner against `mockgame.exe` (verified in Windows CI when pushed/released), subjective aesthetic judgment beside Elite Dangerous on Sumeet's 4K monitor, and real-microphone calibration checks.

## Scope

### Enablers (start immediately, in parallel)
- `astromech-r7l5` *(Foundation & Design System, starts immediately)*: Update `DESIGN.md`, `tokens.css`, `TEXT_SIZE_STEPS` + `scale.svelte.ts`, shared UI primitives (`Glyph`, `ShipIcon`, `Hexes`, `Toggle`, `Dropdown`, `Button`, `Toasts`, delayed `tip.ts`), and non-blocking right-docked Inspector Drawers (`Split`, `Board`, `ListDetail`).
- `astromech-045f` *(Backend Loadout Module Swaps, starts immediately)*: Extend `astromech-engineering` (`Plan`, `ModuleSwap`, `planned_modules`, `evaluate`, `trip`) and `astromech-ship::compare` with real module swap and strip support, regenerate `ts-rs` bindings, and cover with unit and command tests.

### Delivery (sequenced cleanly across shared hotspots)
- `astromech-brjl` *(blocked by `astromech-r7l5`)*: Two-tier clustered top bar (`nav.ts`), contextual `NavSidebar`, slide-over Route Drawer (eliminating the persistent `Route finished` banner), bottom `StatusBar`, `Station` and `Now` block polish, and human-friendly timestamps.
- `astromech-a652` *(blocked by `astromech-r7l5`, `astromech-brjl`)*: Delete the Setup wizard UI, route tray/legacy `setup` links to `Settings`, embed Elite folder detection/editing and inline PTT/kill-switch/mic/calibration controls into `Settings`, upgrade `Settings`, `Callouts` (preserving `In-flight corner popups`), and `Data Sharing` to `<Toggle>` and inline/toast feedback, and update `scripts/onboarding_smoke.py` and journeys.
- `astromech-ez6p` *(blocked by `astromech-r7l5`, `astromech-045f`, `astromech-brjl`)*: Read-only `Fitted` view vs named Loadouts persisted in core `ui-state.json`, unified Outfitting Telemetry Card + collapsible 3x2 `Stats.svelte` comparison, 2-row module cards, inline Workshop Drawer (`Engineering | Swap module`), direct-manipulation blueprint hexes + experimental chip rack, and `ModulePicker` pulling compatible `Stored Modules` first.
- `astromech-12xl` *(blocked by `astromech-brjl`, `astromech-ez6p`)*: Shared `ActiveQuestContext`, 1-line-per-objective `QuestLog` on `Now`, deletion of standalone `Build Plans` and `Materials > Shopping list`, and quest-aware wiring in `Materials`, `Material Traders`, `Faction States`, `Outfitting`, and `Stored Modules`.
- `astromech-iqnh` *(blocked by `astromech-a652`, `astromech-12xl`)*: User guide updates (`docs/guide/`), full Rust + frontend + journey verification, 4K and Fold inner display screenshots, and fresh-agent usability walkthrough.

### Out of Scope
- **Empty unequipped hull bay templates in `data/catalog/ships.json`:** Module swapping covers every slot reported in the ship's journal `Loadout` (including stripping a slot to empty and refitting it). Generating empty unequipped bays from an external `EDCD/coriolis-data` clone is deferred to a follow-up item so this mission stays offline-reproducible.
- **GPUI tray popover or corner callout visual redesign:** `crates/astromech-hud` stays unchanged except verifying its `"setup"` action opens `Settings` cleanly through `tray.rs`.
- **Controls pages redesign (`My Controller`, `All Keybinds`, `Presets`, `Key Tester`):** They keep their existing layout and spacing exemptions, inheriting only the updated frame, colours, icons, and text scale.
- **Releasing a new GitHub tag (`v1.0.0-alpha.8`) or changing installer/updater signing.**
- **Committing Frontier assets, game files, datamined data, or personal logs.**

## Authority

Sumeet gave this direction in conversation on 25 Dec 2026 after reviewing `spike/ui-overhaul` (`9e29594a`) and asked to create the mission, run independent plan reviews, and launch an implementation lead thread.

The mission lead may refine item checklists as earlier items land, adjust CSS token names and ESLint rules so all checks remain strict and green, and split any item that grows unwieldy.

**Must wait for Sumeet (irreversible or reserved):**
- Publishing a GitHub Release tag or pushing destructive git operations.
- Dropping any user-visible capability without an explicit in-place replacement (e.g., removing Setup wizard steps without preserving folder editing, button capture, mic selection, level check, and calibration in `Settings`).
- Adding raw-colour or page-sizing ESLint bypasses as a shortcut instead of defining proper design tokens, or skipping failing Playwright/journey/Rust checks.
- Re-introducing a "baby app" quest view on `Now` that duplicates material tables or farming prose, or reverting `Fitted` away from pure read-only ground truth.

## Result
