---
schema: atelier.item
schema_version: 3
id: astromech-ez6p
title: "Rebuild Fleet ship view: read-only Fitted ground truth, named loadouts, inline workshop, and module swapper"
status: approved
mission: astromech-wrqb
labels: []
priority: high
blocked_by:
- astromech-r7l5
- astromech-045f
- astromech-brjl
implementers:
- thread:delegated-task:command%3Amcp%3A77dac41b-6e14-40b5-82b9-66eb6064ad1d%3Adelegate-task%3A41f231b2-91e9-42b3-bb6b-64e32cf54c3e
ready: null
trivial: null
caused_by: null
created_at: 2026-12-26T03:26:11.436Z
---

## Goal

Rebuild `Fleet > Ship` (`app/src/modules/engineering/*`) from `spike/ui-overhaul` (`9e29594a`)
using core `ui-state.json` persistence (`windowState.svelte.ts`) and real Rust `Plan.swaps`
evaluation (`astromech-045f`): pure read-only `Fitted` ground truth, named Loadouts with
explicit calm `Set as active`, unified Outfitting Telemetry Card with collapsible 3x2 stat
comparison, clean 2-row module cards, inline Workshop Drawer (`Engineering | Swap module`),
direct-manipulation blueprint hexes + experimental chip rack, `ModulePicker` pulling compatible
`Stored Modules` first, editable rolls per grade, and rock-solid `shopping_set` arrival-callout
syncing.

## Ready for review

*(Lead to refine checklist once `astromech-045f` and `astromech-brjl` land; must deliver the
following toward the mission Outcome:)*

- [x] Named loadouts (`ShipBuilds`: `activeId`, `builds[]` with `targets`, `swaps`, `rolls`)
  persist via `getWindowState` / `setWindowState` (`ui-state.json`, never `localStorage`) with
  transparent migration of legacy single-`Plan` entries, verified across a core restart in
  `app/journeys/window-state.journey.ts`.
- [x] `Fitted` renders static read-only 2-row cards (Elite orange installed hexes + quality `%`,
  zero click handlers or edit chevrons); Loadout mode supports `+ New loadout`, `Rename`,
  `Duplicate`, `Delete` (never auto-promoting a draft when the active loadout is deleted),
  a calm smoked-outline `Set as active` toggle, and editable rolls per grade (`G1-G5` + reset).
- [x] Unified Outfitting Telemetry Card displays headline gauges (`Jump`, `Shields`, `Speed`,
  `Power`) and expands a 3x2 `Stats.svelte` comparison (with `%` resistance units, real Rust
  `engineering_stats` deltas for targets and swaps/strips, and a visible incomplete-stats notice
  whenever `ShipSide.unresolved` is non-empty).
- [x] Inline Workshop Drawer has generous top padding, one unified top bar (`Engineering | Swap
  module` + contextual `Find to buy` / `Reset slot`, no `Engineers` button), direct-manipulation
  clickable blueprint rows populated from canonical `Fleet.groups` (working even for module
  groups absent from the rest of the fleet) with `G1-G5` hexes + experimental chips (zero
  `<select>` dropdowns; selected state preserved on hover), and `ModulePicker.svelte` listing
  compatible `Stored Modules` (identified by `StoredRef`) first, real bulkhead suffixes
  (`_armour_grade1..3`, `_armour_mirrored`, `_armour_reactive`), disabling unsupported
  empty-symbol catalogue sizes, plus `Strip slot`.
- [x] What `astromech-045f` left for this item (it merged at `dfefff17`):
  - `savedPlan` in `app/src/lib/engineering.ts` drops `swaps` when it reads a saved plan;
    saved loadouts carry their swaps through a reload and a core restart.
  - The journal leaves an emptied slot out of `Loadout`, so a stripped-and-fitted slot has no
    row. The core remembers the slot and accepts a swap into it but does not send it to the
    window. A slot the commander emptied still shows as an *Empty* card that opens `Swap
    module`; expose the core's known slots (`Ship.slots`) for that, in a small Rust change
    inside this item, with a test.
  - The core applies no size limit to power plant, thrusters, FSD, distributor and military
    slots, because `data/catalog/ships.json` has no hull bay sizes (life support, sensors and
    sized optional/hardpoint slots are limited). `ModulePicker` offers every class there and
    does not invent a limit; a refusal from the core (`misfit`) shows next to the slot.
- [x] Core arrival callouts (`shopping_set`) stay accurately synced with the active loadout:
  editing a draft never changes the active list; deactivating (`setActive(null)`), deleting,
  switching active loadouts, or clearing the last target updates/clears `shopping_set` with
  monotonic request ordering so stale replies cannot restore cleared lists (proven by browser
  test). Existing `Build.svelte` capabilities stay reachable until `astromech-12xl` replaces
  them.
- [x] Matching `docs/guide/` ships/loadout pages and `DESIGN.md` updates plus before/after
  captures are included; `pnpm --dir app lint`, `pnpm --dir app check`, `pnpm --dir app build`,
  `pnpm --dir app test`, `python3 scripts/check-guide.py`, and journeys pass.

## Scope

In: `crates/astromech-engineering/src/fleet.rs` and the generated `app/src/lib/api/types/*`
(exposing known slots only), `app/src/lib/engineering.ts`, `app/src/lib/moduleCatalog.ts`,
`app/src/modules/engineering/{View,Loadout,ModulePicker,Stats,plan.svelte.ts}*`, matching
`DESIGN.md` and `docs/guide/` pages, related `engineering` browser tests, and
`app/journeys/window-state.journey.ts` coverage.

Out: deleting `Build.svelte` / `Materials > Shopping list`, `Now` Active Quests, and quest-aware
Materials/Traders/Faction States/Outfitting/Stored/Engineers views (`astromech-12xl`).

## Report

You can now see what a ship has apart from what you plan for it. `Fitted` can't be changed, and each
ship has any number of named loadouts that engineer, swap and strip modules on the module's own card.
A plan saved by an older version opens as the active loadout "Upgrade Plan".

### Before and after

| The ship as fitted | Before | After |
|---|---|---|
| 875 x 971 | [before](../../../docs/design/revision-6/ship-fitted-875x971-before.png) | [after](../../../docs/design/revision-6/ship-fitted-875x971-after.png) |
| 1100 x 700 | [before](../../../docs/design/revision-6/ship-fitted-1100x700-before.png) | [after](../../../docs/design/revision-6/ship-fitted-1100x700-after.png) |
| 1920 x 1080 | [before](../../../docs/design/revision-6/ship-fitted-1920x1080-before.png) | [after](../../../docs/design/revision-6/ship-fitted-1920x1080-after.png) |
| 3840 x 2160 | [before](../../../docs/design/revision-6/ship-fitted-3840x2160-before.png) | [after](../../../docs/design/revision-6/ship-fitted-3840x2160-after.png) |

| A loadout, one workshop open | Before | After |
|---|---|---|
| 875 x 971 | new | [after](../../../docs/design/revision-6/ship-loadout-875x971-after.png) |
| 1100 x 700 | new | [after](../../../docs/design/revision-6/ship-loadout-1100x700-after.png) |
| 1920 x 1080 | new | [after](../../../docs/design/revision-6/ship-loadout-1920x1080-after.png) |
| 3840 x 2160 | new | [after](../../../docs/design/revision-6/ship-loadout-3840x2160-after.png) |

| Other states | Before | After |
|---|---|---|
| Engineering a module, 1920 x 1080 | [before](../../../docs/design/revision-6/ship-module-1920x1080-before.png) | [after](../../../docs/design/revision-6/ship-module-1920x1080-after.png) |
| Engineering a module, 875 x 971 | [before](../../../docs/design/revision-6/ship-module-875x971-before.png) | [after](../../../docs/design/revision-6/ship-module-875x971-after.png) |
| Swapping a module, 1920 x 1080 | new | [after](../../../docs/design/revision-6/ship-swap-1920x1080-after.png) |
| Swapping a module, 875 x 971 | new | [after](../../../docs/design/revision-6/ship-swap-875x971-after.png) |
| Stats compared with fitted, 1920 x 1080 | new | [after](../../../docs/design/revision-6/ship-stats-1920x1080-after.png) |
| Stats compared with fitted, 875 x 971 | new | [after](../../../docs/design/revision-6/ship-stats-875x971-after.png) |
| Materials and trip, 1920 x 1080 | [before](../../../docs/design/revision-6/ship-plan-1920x1080-before.png) | [after](../../../docs/design/revision-6/ship-plan-1920x1080-after.png) |
| Materials and trip, 875 x 971 | [before](../../../docs/design/revision-6/ship-plan-875x971-before.png) | [after](../../../docs/design/revision-6/ship-plan-875x971-after.png) |

All are the real app and core in headless Chromium, in the worlds `preview/krait` and
`preview/engineering`.

### Worth a look before merging

- **`Plan` is now `Materials and trip`, inside a loadout.** Everything `Build.svelte` did is still there.
  Its stats and rolls moved up the same page, into the figures panel and the `Rolls` button.
- **`ModulePanel.svelte` is gone.** What it did is in the workshop: target, materials against what is
  held, engineers, and the link to Engineers. "Add to plan" (one grade up) is now a press on a hexagon.
- **`Hexes.svelte` is outside the listed scope and changed.** It takes an optional `onpick`, because
  `DESIGN.md` says one component draws every hexagon.
- **Some modules can't be picked.** `data/catalog/ships.json` has no figures for the size 8 standard
  frame shift drive, some Mk II modules and pre-engineered variants. They are listed but disabled.
- **An oversized core module is accepted.** The core doesn't know how big a hull's power plant, thruster,
  drive, distributor and military slots are, so every class is offered there, as this item asks.

### Choices I made

- Delete has an Undo line instead of a confirmation.
- A link to `/plan` with no loadout named opens the active one.
- A swap the core refuses leaves the fitted module on the card, with the reason under it.
- `docs/V1-DESIGN.md` listed module swaps and several builds per ship as out of v1. I updated that row.

### Found and not fixed

Both are in the core's module data, outside this item's scope:

- `data/catalog/engineering.json` names 22 standard modules after their pre-engineered variant, so a 5E
  Cargo Rack reads "Extended Cargo Rack" on its card.
- `ModuleInfo::display()` in `crates/astromech-engineering/src/data.rs` expects mounts "F", "G" and "T"
  but the data says "Fixed", "Gimballed" and "Turreted", so the core's names never include the mount. The
  cards take the mount from the outfitting catalogue instead.

### After review

The window worked out for itself what a planned module becomes, and differed from the core. It now reads
the core's reply where that says it: whether a swap is refused or bought, which stored copy it takes, and
the grade a target is raised to. The rest is one function, `plannedEngineering`, which follows the core's
`planned_modules`. The core's and the window's tests read the same cases,
`crates/astromech-engineering/tests/planned-modules.json`.

### Checks

| Check | Result |
|---|---|
| `pnpm --dir app lint` | no problems |
| `pnpm --dir app check` | 1027 files, 0 errors, 0 warnings |
| `pnpm --dir app build` | built |
| `pnpm --dir app test` (run as two shards) | 110 files, 998 tests passed |
| `node --test 'app/journeys/*.journey.ts'` | 9 passed |
| `python3 scripts/check-guide.py` | 23 pages, 0 problems |
| `cargo fmt --all -- --check` | clean |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | clean |
| `cargo test --workspace --locked` | 1503 passed, 0 failed, 3 ignored |

The restart journey starts from an old single plan, copies it, renames the copy, swaps its power plant and
changes its rolls, then finds both loadouts after the core restarts on a new port. The browser test for
late `shopping_set` replies fails when the ordering guard is taken out. No agent new to the page has tried
it yet; I left that to the lead, as my brief says not to start a reviewer.

### Responses

- 1-vrqf.1: fixed in 3fbf023a39942fd25ed2450b0bc9a9de1cb0cbbc
