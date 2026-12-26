---
schema: atelier.item
schema_version: 3
id: astromech-ez6p
title: "Rebuild Fleet ship view: read-only Fitted ground truth, named loadouts, inline workshop, and module swapper"
status: open
mission: astromech-wrqb
labels: []
priority: high
blocked_by:
- astromech-r7l5
- astromech-045f
- astromech-brjl
implementers: []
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
direct-manipulation blueprint hexes + experimental chip rack, and `ModulePicker` pulling
compatible `Stored Modules` first.

## Ready for review

*(Lead to refine checklist once `astromech-045f` and `astromech-brjl` land; must deliver the
following toward the mission Outcome:)*

- [ ] Named loadouts (`ShipBuilds`: `activeId`, `builds[]` with `targets`, `swaps`, `rolls`)
  persist via `getWindowState` / `setWindowState` (`ui-state.json`, never `localStorage`) with
  transparent migration of legacy single-`Plan` entries, verified across a core restart in a
  journey test.
- [ ] `Fitted` renders static read-only 2-row cards (Elite orange installed hexes + quality `%`,
  zero click handlers or edit chevrons); Loadout mode supports `+ New loadout`, `Rename`,
  `Duplicate`, `Delete`, and a calm smoked-outline `Set as active` toggle.
- [ ] Unified Outfitting Telemetry Card displays headline gauges (`Jump`, `Shields`, `Speed`,
  `Power`) and expands a 3x2 `Stats.svelte` comparison (with `%` resistance units and real Rust
  `engineering_stats` deltas for both engineering targets and module swaps/strips).
- [ ] Inline Workshop Drawer has generous top padding, one unified top bar (`Engineering | Swap
  module` + contextual `Find to buy` / `Reset slot`, no `Engineers` button), direct-manipulation
  clickable blueprint rows with `G1-G5` hexes + experimental chips (zero `<select>` dropdowns;
  selected state preserved on hover), and `ModulePicker.svelte` listing compatible `Stored
  Modules` first plus `Strip slot`.
- [ ] `pnpm --dir app lint`, `pnpm --dir app check`, `pnpm --dir app build`, `pnpm --dir app
  test` (updated `engineering/*.browser.test.ts`), and journeys pass.

## Scope

In: `app/src/lib/engineering.ts`, `app/src/lib/moduleCatalog.ts`,
`app/src/modules/engineering/{View,Loadout,ModulePicker,Stats,Build,plan.svelte.ts}*`,
related `engineering` browser tests and `window-state.journey.ts` coverage.

Out: `Now` Active Quests and quest-aware Materials/Traders/Faction States/Outfitting/Stored
views (`astromech-12xl`).
