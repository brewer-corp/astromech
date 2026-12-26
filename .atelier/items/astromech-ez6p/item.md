---
schema: atelier.item
schema_version: 3
id: astromech-ez6p
title: "Rebuild Fleet ship view: read-only Fitted ground truth, named loadouts, inline workshop, and module swapper"
status: building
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

- [ ] Named loadouts (`ShipBuilds`: `activeId`, `builds[]` with `targets`, `swaps`, `rolls`)
  persist via `getWindowState` / `setWindowState` (`ui-state.json`, never `localStorage`) with
  transparent migration of legacy single-`Plan` entries, verified across a core restart in
  `app/journeys/window-state.journey.ts`.
- [ ] `Fitted` renders static read-only 2-row cards (Elite orange installed hexes + quality `%`,
  zero click handlers or edit chevrons); Loadout mode supports `+ New loadout`, `Rename`,
  `Duplicate`, `Delete` (never auto-promoting a draft when the active loadout is deleted),
  a calm smoked-outline `Set as active` toggle, and editable rolls per grade (`G1-G5` + reset).
- [ ] Unified Outfitting Telemetry Card displays headline gauges (`Jump`, `Shields`, `Speed`,
  `Power`) and expands a 3x2 `Stats.svelte` comparison (with `%` resistance units, real Rust
  `engineering_stats` deltas for targets and swaps/strips, and a visible incomplete-stats notice
  whenever `ShipSide.unresolved` is non-empty).
- [ ] Inline Workshop Drawer has generous top padding, one unified top bar (`Engineering | Swap
  module` + contextual `Find to buy` / `Reset slot`, no `Engineers` button), direct-manipulation
  clickable blueprint rows populated from canonical `Fleet.groups` (working even for module
  groups absent from the rest of the fleet) with `G1-G5` hexes + experimental chips (zero
  `<select>` dropdowns; selected state preserved on hover), and `ModulePicker.svelte` listing
  compatible `Stored Modules` (identified by `StoredRef`) first, real bulkhead suffixes
  (`_armour_grade1..3`, `_armour_mirrored`, `_armour_reactive`), disabling unsupported
  empty-symbol catalogue sizes, plus `Strip slot`.
- [ ] What `astromech-045f` left for this item (it merged at `dfefff17`):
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
- [ ] Core arrival callouts (`shopping_set`) stay accurately synced with the active loadout:
  editing a draft never changes the active list; deactivating (`setActive(null)`), deleting,
  switching active loadouts, or clearing the last target updates/clears `shopping_set` with
  monotonic request ordering so stale replies cannot restore cleared lists (proven by browser
  test). Existing `Build.svelte` capabilities stay reachable until `astromech-12xl` replaces
  them.
- [ ] Matching `docs/guide/` ships/loadout pages and `DESIGN.md` updates plus before/after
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
