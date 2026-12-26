---
schema: atelier.item
schema_version: 3
id: astromech-12xl
title: Add slim Now Active Quests tracker and make Materials, Traders, Faction States, Outfitting, and Stored Modules quest-aware
status: in_review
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

- [x] What `astromech-ez6p` left for this item:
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

- [x] Shared `ActiveQuestContext` (`app/src/lib/activeQuests.svelte.ts`) provided once at
  `App.svelte` level uses `engineering_plans` (`astromech-045f`) so multiple active ships never
  double-spend shared inventory or trade donors, refreshes on materials-only journal changes
  while staying on `Now` (not just fleet changes), and owns app-wide `shopping_set` syncing
  and clearing across deactivate/delete/switch/empty with monotonic request guards.
- [x] `Now > Active Quests` (`app/src/modules/now/QuestLog.svelte`, `app/src/lib/quests.ts`)
  tracks followed routes and active ship loadouts as compact 1-line-per-objective checklists
  with 1-click actions (`Outfitting` for pending purchases, `Stored Modules` for pending stored
  hardware, `Fleet` for pending strips, `Materials`, `Material Traders`, or `Follow trip` into
  the Route Drawer) and retires completed swaps automatically once the journal fits the module.
  Zero duplicated tables or essays inside `Now`.
- [x] Every capability from `Build.svelte` is re-homed before `Build.svelte` and `Materials >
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
- [x] Matching `docs/guide/` pages and before/after captures (`Now`, `Materials`, `Material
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

## Report

The `Materials and trip` tab is gone, and what it showed now sits where you act on it. `Now` lists each
active loadout as a quest with one line per thing left, and the Engineering pages, Outfitting and Stored
Modules mark what the loadouts need. All ships are worked out together, so two ships are no longer promised
the same materials.

### Changed in round 2

- **Weapons now say their mount wherever the core names a module:** "2F Pulse Laser (gimballed)" on the Fleet
  cards, Stored Modules, the module picker's stored list, the Outfitting buttons, trip jobs, refusal notes,
  Find or plot and the station pages. `ModuleInfo::display()` looked for "F", "G" and "T", but the catalogue says
  "Fixed", "Gimballed" and "Turreted", so no name ever had a mount. The mount is now a Rust enum, so a word it
  doesn't know fails to load. The two places in the window that added a mount themselves no longer do.
- **Two catalogue rows were wrong**, and `scripts/gen-engineering.py` now gets them right: the medium Rail Gun
  had no mount, and a Mk II booster had the mount "mount". No other row changed.
- **Stations seen before this change** show today's names too, because the outfitting book now takes names from
  the catalogue when it is read. One gap: searching that book for the word "gimballed" finds only stations
  visited from now on. "gimbal" finds all of them.
- **Nothing spoken changed.** Voice lookups have their own names, which already had the mount.
- **`Needed by loadouts` on a kind with nothing needed** says so in one line, without the empty column heads. The
  Materials link on a loadout opens the first kind it needs something of.
- **Ship names and the ship flown** stay current on `Now` when nothing else changes: the fleet is read each
  second while a loadout is active.
- **This does the mount half of `astromech-ipz0`.** Its other half stays open: 22 standard modules still have
  the name of their pre-engineered variant.

### The one narrowed capability

A **draft** loadout no longer shows its materials, trades and trip in detail. It has one line on the
loadout page, such as "14 materials short · 7 trades · 2 engineers", and "0 materials short" when nothing is.
The mission lead agreed to this, for this reason: drafts are new in this mission. Before it, a ship had one
plan, and that plan migrates to an active loadout, which keeps its full materials, trades and trip detail in
Materials, Material Traders, Engineers and Now. A draft's detail existed only between `astromech-ez6p` and
this item, so no capability a commander had before the mission is lost.

The lead set two conditions:

1. *The line comes from the core's evaluation of that draft.* It does: `engineering_plan` and
   `engineering_trip` for that loadout, counted and not estimated.
2. *Compare with the spike (`9e29594a`).* Ours differs by saying more. The spike shows a draft only
   "Draft loadout · N module swaps · click Set as active when ready", with nothing on materials, trades or trip.

### Where everything in `Build.svelte` went

| It showed or did | Now |
|---|---|
| Shopping list: need, have and short | Materials: "2 / 8" on the tile, "8 needed · 6 short" in the drawer, how many are short on each kind |
| Shopping list: held-of-needed fill | the figures on the tile; the tile's track is still how full storage is |
| Shopping list: `Trade +N` | "+6 trade" in the tile's corner |
| Shopping list: over-cap mark | "! over cap" on the tile, and a sentence in the drawer |
| Trader rates (Tip) | Tip on "Swaps for active loadouts", and the guide |
| Trade at a material trader | Material Traders, "Ready now", with counts on the kinds; and the material's drawer |
| Still to collect: amount and source | Materials: the tile, and the drawer's sources; the count on `Now` |
| Still to collect: trade afterwards (`FarmStep.then`) | Material Traders, "After collecting"; the drawers of both materials |
| Still to collect: more than the cap, in batches | "in batches" on Material Traders; the tile and drawer |
| Used by (slot and blueprint) | the drawer, by ship, linking to its loadout |
| Nearby systems inside the drawer | "Find the nearest systems", which opens Faction States; that page has one button per state needed |
| "You have everything" | "0 materials short" on the loadout; no collect line on `Now`; "Everything is fitted" when all is done |
| "Nothing to engineer in this loadout yet" | the loadout's own cards; it makes no quest |
| Engineer trip: Follow, "Replaced …", Resume, Try again | `Follow trip` on the ship's quest on `Now` |
| Engineer trip: start, range, total jumps, "~" | Tip on `Follow trip` |
| Engineer trip: stops, hops, rank, jobs and notes | the route drawer, at each stop; crafted jobs get a check |
| Jobs that need an unlock, with who and how far along | Engineers, "Needs an unlock", with the next step for each engineer; one line on `Now` |
| Engineer progress or trip that could not be read | the quest on `Now`; engineer progress also on Engineers |
| Rolls per grade | still beside the loadout's name |
| `shopping_set` for the arrival callouts | `ActiveQuests`, from whatever page is open |

The per-stop jobs show once the trip is followed. Before that, `Now` names the engineers.

### Before and after

Two ships' active loadouts, one with a swap to buy, one in storage and one slot to empty.

| Now | Before | After |
|---|---|---|
| 875 x 971 | [before](../../../docs/design/revision-6/quests-now-875x971-before.png) | [after](../../../docs/design/revision-6/quests-now-875x971-after.png) |
| 1100 x 700 | [before](../../../docs/design/revision-6/quests-now-1100x700-before.png) | [after](../../../docs/design/revision-6/quests-now-1100x700-after.png) |
| 1920 x 1080 | [before](../../../docs/design/revision-6/quests-now-1920x1080-before.png) | [after](../../../docs/design/revision-6/quests-now-1920x1080-after.png) |
| 3840 x 2160 | [before](../../../docs/design/revision-6/quests-now-3840x2160-before.png) | [after](../../../docs/design/revision-6/quests-now-3840x2160-after.png) |

| Materials | Before | After |
|---|---|---|
| 875 x 971 | [before](../../../docs/design/revision-6/quests-materials-875x971-before.png) | [after](../../../docs/design/revision-6/quests-materials-875x971-after.png) |
| 1100 x 700 | [before](../../../docs/design/revision-6/quests-materials-1100x700-before.png) | [after](../../../docs/design/revision-6/quests-materials-1100x700-after.png) |
| 1920 x 1080 | [before](../../../docs/design/revision-6/quests-materials-1920x1080-before.png) | [after](../../../docs/design/revision-6/quests-materials-1920x1080-after.png) |
| 3840 x 2160 | [before](../../../docs/design/revision-6/quests-materials-3840x2160-before.png) | [after](../../../docs/design/revision-6/quests-materials-3840x2160-after.png) |

| Material Traders | Before | After |
|---|---|---|
| 875 x 971 | [before](../../../docs/design/revision-6/quests-traders-875x971-before.png) | [after](../../../docs/design/revision-6/quests-traders-875x971-after.png) |
| 1100 x 700 | [before](../../../docs/design/revision-6/quests-traders-1100x700-before.png) | [after](../../../docs/design/revision-6/quests-traders-1100x700-after.png) |
| 1920 x 1080 | [before](../../../docs/design/revision-6/quests-traders-1920x1080-before.png) | [after](../../../docs/design/revision-6/quests-traders-1920x1080-after.png) |
| 3840 x 2160 | [before](../../../docs/design/revision-6/quests-traders-3840x2160-before.png) | [after](../../../docs/design/revision-6/quests-traders-3840x2160-after.png) |

| Engineers | Before | After |
|---|---|---|
| 875 x 971 | [before](../../../docs/design/revision-6/quests-engineers-875x971-before.png) | [after](../../../docs/design/revision-6/quests-engineers-875x971-after.png) |
| 1100 x 700 | [before](../../../docs/design/revision-6/quests-engineers-1100x700-before.png) | [after](../../../docs/design/revision-6/quests-engineers-1100x700-after.png) |
| 1920 x 1080 | [before](../../../docs/design/revision-6/quests-engineers-1920x1080-before.png) | [after](../../../docs/design/revision-6/quests-engineers-1920x1080-after.png) |
| 3840 x 2160 | [before](../../../docs/design/revision-6/quests-engineers-3840x2160-before.png) | [after](../../../docs/design/revision-6/quests-engineers-3840x2160-after.png) |

| Other views | Before | After |
|---|---|---|
| The tab that went, 1920 x 1080 | [before](../../../docs/design/revision-6/quests-plan-1920x1080-before.png) | removed |
| A material's drawer, 1920 x 1080 | [before](../../../docs/design/revision-6/quests-material-drawer-1920x1080-before.png) | [after](../../../docs/design/revision-6/quests-material-drawer-1920x1080-after.png) |
| Raw materials, 1920 x 1080 | [before](../../../docs/design/revision-6/quests-materials-raw-1920x1080-before.png) | [after](../../../docs/design/revision-6/quests-materials-raw-1920x1080-after.png) |
| Active loadout, 1920 x 1080 | [before](../../../docs/design/revision-6/quests-loadout-1920x1080-before.png) | [after](../../../docs/design/revision-6/quests-loadout-1920x1080-after.png) |
| Draft loadout, 1920 x 1080 | [before](../../../docs/design/revision-6/quests-draft-1920x1080-before.png) | [after](../../../docs/design/revision-6/quests-draft-1920x1080-after.png) |
| Route drawer, 1920 x 1080 | [before](../../../docs/design/revision-6/quests-route-drawer-1920x1080-before.png) | [after](../../../docs/design/revision-6/quests-route-drawer-1920x1080-after.png) |
| Stored Modules, 1920 x 1080 | [before](../../../docs/design/revision-6/quests-stored-1920x1080-before.png) | [after](../../../docs/design/revision-6/quests-stored-1920x1080-after.png) |
| Outfitting, 1920 x 1080 | [before](../../../docs/design/revision-6/quests-outfitting-1920x1080-before.png) | [after](../../../docs/design/revision-6/quests-outfitting-1920x1080-after.png) |
| Faction States, 1920 x 1080 | [before](../../../docs/design/revision-6/quests-faction-1920x1080-before.png) | [after](../../../docs/design/revision-6/quests-faction-1920x1080-after.png) |
| Needed by loadouts, 1920 x 1080 | new | [after](../../../docs/design/revision-6/quests-needed-1920x1080-after.png) |
| Needed by loadouts, nothing needed, 1920 x 1080 | new | [after](../../../docs/design/revision-6/quests-needed-none-1920x1080-after.png) |
| Needed by loadouts, nothing needed, 875 x 971 | new | [after](../../../docs/design/revision-6/quests-needed-none-875x971-after.png) |
| A material's drawer, 875 x 971 | not kept | [after](../../../docs/design/revision-6/quests-material-drawer-875x971-after.png) |
| Needed by loadouts, 875 x 971 | not kept | [after](../../../docs/design/revision-6/quests-needed-875x971-after.png) |
| Active loadout, 875 x 971 | not kept | [after](../../../docs/design/revision-6/quests-loadout-875x971-after.png) |
| Route drawer, 875 x 971 | not kept | [after](../../../docs/design/revision-6/quests-route-drawer-875x971-after.png) |
| Stored Modules, 875 x 971 | not kept | [after](../../../docs/design/revision-6/quests-stored-875x971-after.png) |
| Outfitting, 875 x 971 | not kept | [after](../../../docs/design/revision-6/quests-outfitting-875x971-after.png) |
| Faction States, 875 x 971 | not kept | [after](../../../docs/design/revision-6/quests-faction-875x971-after.png) |

All are the real app and core in headless Chromium. The world has few recorded network answers, so the
finders' own results in Outfitting and Faction States are empty or wrong there; the needed buttons above
them are what to look at.

### Worth a look before merging

- **Outside the listed Scope, and changed because the item needs it:** `lib/engineering.ts`,
  `lib/windowState.svelte.ts` (says when the saved loadouts have been read), `modules/engineering/View.svelte`
  and `plan.svelte.ts` (the tab and its sync leave), and `lib/ui/NavSidebar.svelte` (no `/plan` link to keep).
  `App.svelte` changes by four lines.
- **`lib/ui/Nearby.svelte` is deleted.** Only `Build.svelte` used it. Its test cases moved to Faction States.
- **An old `/plan` link** opens the ship's active loadout.
- **The loadout page's line counts that loadout alone.** With two active ships wanting the same material,
  it can say fewer are short than Materials does. The guide says so.
- **`test/transport.ts`: `idle()` now also waits for calls that an answer leads to.** It returned too early
  for the read-loadouts-then-cost chain. All existing tests pass with it.
- **Rust, also outside the listed Scope:** `astromech-engineering` (`data.rs`), `astromech-station` (`book.rs`), the
  catalogue and its script, for the module names above. `preview_fixtures.rs` records the new `quests.json`.

### Tests

- Combined inventory, a materials-only change, and the `shopping_set` lifecycle (deactivate, delete, empty,
  switch, sold ship, late answer, failed send): `lib/activeQuests.browser.test.ts`. The late-answer case
  fails when the guard is taken out.
- What each state of the core's answer makes, finished and refused included: `lib/quests.test.ts`.
- Following a trip and parking a route: `now/QuestLog.browser.test.ts`; its jobs: `route/Drawer.browser.test.ts`.
- Materials, Material Traders, Faction States, Outfitting, Stored Modules and Engineers: one file each.
- Every weapon in the catalogue shows its own mount, and nothing else shows one: `astromech-engineering/src/lib.rs`.
  A station seen before a name changed: `astromech-station/tests/dock.rs`.
- `journeys/quests.journey.ts`: against the real core, a collected material and two finished swaps
  leave the quest while `Now` stays open, the trip opens in the drawer, and a jump says "Famine here. Datamined Wake
  Exceptions.", which needs the list the window sent.

### Checks

Run on this machine, on `main` at `87aa5270` merged in:

| Check | Result |
|---|---|
| `pnpm --dir app lint` | exit 0 |
| `pnpm --dir app check` | `1033 FILES 0 ERRORS 0 WARNINGS` |
| `pnpm --dir app build`, `scripts/check-dist.py app/dist` | `✓ built in 5.69s`; `101 files in app/dist, no browser preview or dev bridge` |
| `python3 scripts/check-guide.py` | `checked 23 guide pages: 0 problem(s)` |
| `pnpm --dir app test`, as two shards | `592 passed (592)` and `423 passed (423)` |
| `node --test 'app/journeys/*.journey.ts'` | `tests 10`, `pass 10`, `fail 0` |
| `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings` | exit 0 |
| `cargo test --workspace --locked` | 1504 passed, 0 failed, 3 ignored |

### Responses

- 1-3clw.1: rebutted: No name was doubled: ModuleInfo::display() matched "F", "G" and "T", but data/catalog/engineering.json stores "Fixed", "Gimballed" and "Turreted", so the core never added a mount and the chip added the only one. Fixed that cause instead: display() now reads the catalogue values through a Mount enum, a Rust test checks the name of every weapon in the catalogue, and the Outfitting chips and Fleet cards use the core name without adding a mount. Outfitting.browser.test.ts covers a gimballed purchase.
- 1-3clw.2: fixed in b478f21610aef8a8bd5b0e08f86f37b10375d660
