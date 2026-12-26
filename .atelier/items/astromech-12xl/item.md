---
schema: atelier.item
schema_version: 3
id: astromech-12xl
title: Add slim Now Active Quests tracker and make Materials, Traders, Faction States, Outfitting, and Stored Modules quest-aware
status: building
mission: astromech-wrqb
labels: []
priority: high
blocked_by:
- astromech-brjl
- astromech-ez6p
implementers:
- thread:delegated-task:command%3Amcp%3A2aed509e-f003-4f7a-a617-8f101ffe90a9%3Adelegate-task%3A63c44cce-a4ee-410e-822b-45619cde02fd
ready: null
trivial: null
caused_by: null
created_at: 2026-12-26T03:26:16.417Z
---

## Goal

Deliver the clean separation between `Now` and the dedicated tools settled on `spike/ui-overhaul`
(`9e29594a`) without losing any existing planning capability: a shell-level `ActiveQuestContext`
backed by combined multi-ship evaluation (`engineering_plans`), a slim 1-line-per-objective
`Active Quests` tracker on `Now`, deletion of standalone `Build.svelte` and `Materials >
Shopping list` once every capability is re-homed, and quest-aware `Materials`, `Material
Traders`, `Faction States`, `Outfitting`, `Stored Modules`, `Engineers`, and Route Drawer stops.

## Ready for review

*(Refined by the lead after `astromech-ez6p` landed at `192cd66c`; reasons in the mission's
`notes.md`.)*

- [ ] What `astromech-ez6p` left for this item:
  - What remains of `Build.svelte` is the `Materials and trip` tab inside a loadout on the
    Fleet ship view (its stats and rolls already moved up the page). That tab goes only once
    each thing it shows has its place in the list below; the editable rolls per grade stay on
    the loadout header.
  - `shopping_set` is synced per ship by the Fleet view (`modules/engineering/plan.svelte.ts`)
    with a request-ordering guard and a browser test that fails without it. The shared context
    takes that over for the whole app; the guard and its test move with it, and the Fleet view
    stops syncing by itself so there is one owner.
  - The window reads what the core decided about a swap (done, refused, bought, which stored
    copy) from the core's reply, and `plannedEngineering` follows the core's rule, pinned by
    the 12 cases in `crates/astromech-engineering/tests/planned-modules.json`. Quests and the
    quest-aware views read the same replies and do not work a swap's state out again.
  - Anything added that opens and closes with Escape joins `app/src/lib/ui/layers.ts`.

- [ ] Shared `ActiveQuestContext` (`app/src/lib/activeQuests.svelte.ts`) provided once at
  `App.svelte` level uses `engineering_plans` (`astromech-045f`) so multiple active ships never
  double-spend shared inventory or trade donors, refreshes on materials-only journal changes
  while staying on `Now` (not just fleet changes), and owns app-wide `shopping_set` syncing
  and clearing across deactivate/delete/switch/empty with monotonic request guards.
- [ ] `Now > Active Quests` (`app/src/modules/now/QuestLog.svelte`, `app/src/lib/quests.ts`)
  tracks followed routes and active ship loadouts as compact 1-line-per-objective checklists
  with 1-click actions (`Outfitting` for pending purchases, `Stored Modules` for pending stored
  hardware, `Fleet` for pending strips, `Materials`, `Material Traders`, or `Follow trip` into
  the Route Drawer) and retires completed swaps automatically once the journal fits the module.
  Zero duplicated tables or essays inside `Now`.
- [ ] Every capability from `Build.svelte` is re-homed before `Build.svelte` and `Materials >
  Shopping list` are removed:
  - **`Engineering > Materials`**: pure `Raw | Manufactured | Encoded | On foot` grids with
    combined shortage counts on tabs, desired amounts (`4 / 12`) in distinct colour on each
    tile, `over_cap` batch warnings on tiles and inspector drawer, steel-blue highlight frame
    on tiles still short (even at `0` held), and `Needed by loadouts` filter.
  - **`Engineering > Material Traders`**: swap counts on `Raw`/`Manufactured`/`Encoded` buttons
    plus `"Swaps for active loadouts"` split clearly into ready-now `trades` and post-farm
    `FarmStep.then` trades right above the nearest-trader finder.
  - **`Engineering > Faction States`**: 1-click needed faction chips.
  - **`Engineering > Engineers`**: surfaces blocked/locked jobs (`Trip.blocked`) from active
    loadouts with unlock requirements.
  - **Route Drawer**: engineer trip stops display their per-stop crafting jobs (`Trip.stops[].jobs`).
  - **`Galaxy > Outfitting`**: 1-click pending swapped-module buy chips.
  - **`Fleet > Stored Modules`**: tags only the specific earmarked stored module copy (by
    `StoredRef`) with a steel-blue `For <Ship>` badge.
- [ ] Matching `docs/guide/` pages and before/after captures (`Now`, `Materials`, `Material
  Traders` and `Engineers` at `875x971`, `1100x700`, `1920x1080` and `3840x2160`) are included; `pnpm --dir app
  lint`, `pnpm --dir app check`, `pnpm --dir app build`, `python3 scripts/check-guide.py`,
  `pnpm --dir app test` (covering combined multi-ship inventory, swap retirement, `shopping_set`
  lifecycle, quest handoff, and quest-aware views), and journeys pass.

## Scope

In: `app/src/lib/{activeQuests.svelte.ts,quests.ts}`, `app/src/App.svelte` (providing
`ActiveQuestContext`), `app/src/modules/now/{View,QuestLog}.svelte`,
`app/src/modules/engineering/Build.svelte` (removal once replaced),
`app/src/modules/materials/*` (removing standalone shopping list view),
`app/src/modules/places/{Traders,FactionStates,Outfitting}.svelte`, `app/src/modules/stored/*`,
`app/src/modules/unlocks/*` (blocked jobs), `app/src/modules/route/*` (per-stop engineer jobs),
matching `docs/guide/` pages, and browser tests.

Out: final cross-screen 4K/Fold capture sweep and fresh-agent usability walkthrough
(`astromech-iqnh`).
