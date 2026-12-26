---
schema: atelier.item
schema_version: 3
id: astromech-12xl
title: Add slim Now Active Quests tracker and make Materials, Traders, Faction States, Outfitting, and Stored Modules quest-aware
status: open
mission: astromech-wrqb
labels: []
priority: high
blocked_by:
- astromech-brjl
- astromech-ez6p
implementers: []
ready: null
trivial: null
caused_by: null
created_at: 2026-12-26T03:26:16.417Z
---

## Goal

Deliver the clean separation between `Now` and the dedicated tools settled on `spike/ui-overhaul`
(`9e29594a`): a slim, 1-line-per-objective `Active Quests` tracker on `Now` (zero nested tables
or farming essays) that launches directly into quest-aware `Materials` grids (removing the
standalone `Shopping list` tab), `Material Traders`, `Faction States`, `Outfitting`, and
`Stored Modules`, backed by one shared reactive `ActiveQuestContext`.

## Ready for review

*(Lead to refine checklist once `astromech-ez6p` lands; must deliver the following toward the
mission Outcome:)*

- [ ] Shared `ActiveQuestContext` (`app/src/lib/activeQuests.svelte.ts`) provided once at app
  shell level aggregates modules to buy, earmarked stored modules, material shortages, trader
  swaps, HGE/wake faction needs, and engineer trips across all active ship loadouts without
  duplicate polling timers per mounted view.
- [ ] `Now > Active Quests` (`app/src/modules/now/QuestLog.svelte`, `app/src/lib/quests.ts`)
  tracks followed routes and active ship loadouts as compact 1-line-per-objective checklists
  with 1-click actions (`Outfitting`, `Materials`, `Material Traders`, or `Follow trip` into
  the Route Drawer) and zero duplicated tables or essays.
- [ ] `Engineering > Materials` deletes standalone `Shopping list` / `Build Plans` views and
  shows pure `Raw | Manufactured | Encoded | On foot` grids with tab shortage counts, desired
  counts (`4 / 12`) in distinct colour on each tile, steel-blue highlight frames on tiles still
  short (even at `0` held), and a `Needed by loadouts` filter.
- [ ] `Material Traders` shows swap counts on `Raw`/`Manufactured`/`Encoded` buttons plus active
  swaps above the nearest-trader finder; `Faction States` shows 1-click needed faction chips;
  `Outfitting` shows 1-click swapped-module buy chips; `Stored Modules` tags earmarked hardware
  with a steel-blue `For <Ship>` badge.
- [ ] `pnpm --dir app lint`, `pnpm --dir app check`, `pnpm --dir app build`, `pnpm --dir app
  test` (including browser tests for quest handoff and quest-aware views), and journeys pass.

## Scope

In: `app/src/lib/{activeQuests.svelte.ts,quests.ts}`, `app/src/modules/now/{View,QuestLog}.svelte`,
`app/src/modules/materials/*` (including removing standalone shopping list view),
`app/src/modules/places/{Traders,FactionStates,Outfitting}.svelte`, `app/src/modules/stored/*`,
and corresponding browser tests.

Out: user guide documentation and final multi-resolution visual sweep (`astromech-iqnh`).
