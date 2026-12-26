---
schema: atelier.item
schema_version: 3
id: astromech-brjl
title: "Rebuild app frame: clustered top nav, contextual sidebar, route drawer, status bar, and station polish"
status: approved
mission: astromech-wrqb
labels: []
priority: high
blocked_by:
- astromech-r7l5
implementers:
- thread:delegated-task:command%3Amcp%3A166000f3-a676-4965-b908-dd31da68ad27%3Adelegate-task%3Aa65571ec-e434-43cb-9cdc-cba42376207b
ready: null
trivial: null
caused_by: null
created_at: 2026-12-26T03:26:05.339Z
---

## Goal

Replace the flat top bar and persistent route strip/sidebar with the two-tier domain navigation,
responsive narrow-window frame, contextual `NavSidebar`, slide-over Route Drawer (eliminating
the persistent `Route finished` banner), bottom `StatusBar`, smoked `Station` and `Now` panel
framing, and human-friendly timestamps from `spike/ui-overhaul` (`9e29594a`), while preserving
`main`'s `hydrateWindowState()` and `binds.syncShown()` startup wiring and updating `DESIGN.md`
frame sections, matching guide pages, and frame/route journeys.

## Ready for review

*(Refined by the lead after `astromech-r7l5` landed at `fda4f816`; reasons in the mission's
`notes.md`.)*

- [x] Single-row clustered top bar (`Now` | `Fleet · Engineering` | `Trade · Exploration ·
  Galaxy`, plus `Controls` and `Settings`) and contextual `NavSidebar` (`app/src/lib/nav.ts`,
  `app/src/lib/ui/NavSidebar.svelte`) own all app routing with Fleet's fixed ship selector in
  the sidebar.
- [x] Narrow-window and high-scale responsiveness (`design.md` §2): top bar compacts gracefully
  and `NavSidebar` collapses cleanly at narrow widths (`875x971` at 100% and `1100x700` at 130%)
  with zero clipped controls and zero sideways scroll, verified with before/after captures of
  the frame at `875x971`, `1100x700`, `1920x1080` and `3840x2160` attached to the Report. Every
  page and finder reachable on `main` stays reachable, and the hash routes `main` uses keep
  opening their page.
- [x] Persistent `Route finished` banner and always-docked route sidebar are replaced by a
  compact top-bar route chip opening a dismissible slide-over Route Drawer (`Escape`/close).
  The Route Drawer joins `app/src/lib/ui/layers.ts` at height `frame` (`DESIGN.md` Escape); no
  component adds its own `window` Escape listener.
- [x] On a `3840x2160` window at 100% an open inspector drawer (`Split.svelte`) sits beside the
  content it describes, not across an empty screen: `astromech-r7l5`'s capture
  (`docs/design/revision-6/materials-drawer-3840x2160-after.png`) shows it about 1,500 px from
  the Materials grid. Settle where the page area and its drawer sit in a very wide window as
  part of the frame, write the rule in `DESIGN.md`, and attach a Materials capture with the
  drawer open at `3840x2160`. The drawer still never squeezes a grid.
- [x] At `1100x700` a page gets at least the 480 px of height it had before `astromech-r7l5`
  (it has 431 px now, because the top tabs wrap onto a second row).
- [x] Live system, ship, and game status render in the bottom `StatusBar`; `Station` drops
  redundant `"up to large"` and raw `"links"` labels and adds faction/state/service icons;
  human-friendly timestamps replace raw UTC stamps across `logbook`, `station`, `session`,
  `mining`, `exploration`, and `trade`.
- [x] `DESIGN.md` frame, header, route-drawer, and narrow-window sections plus matching
  `docs/guide/` navigation pages are updated; `App.svelte` preserves `hydrateWindowState()` and
  `binds.syncShown()`; and `pnpm --dir app lint`, `pnpm --dir app check`, `pnpm --dir app build`,
  `pnpm --dir app test`, `python3 scripts/check-guide.py`, and
  `node --test 'app/journeys/*.journey.ts'` (including updated `route.journey.ts` and
  `window-state.journey.ts`) pass.

## Scope

In: `app/src/lib/nav.ts`, `app/src/lib/logbook.ts`, `app/src/lib/ui/{NavSidebar,StatusBar}.svelte`,
`app/src/App.svelte`, `app/src/modules/route/*` (drawer integration), `app/src/modules/station/*`,
`app/src/modules/now/Block.svelte`, timestamp formatting across live/history views,
`app/eslint.config.js` frame exemptions if required, `DESIGN.md` (frame sections), matching
`docs/guide/` pages, frame/route browser tests, and `app/journeys/{route,window-state}.journey.ts`.

Out: deleting the Setup wizard (`astromech-a652`), Fleet loadout editor (`astromech-ez6p`), and
Active Quests (`astromech-12xl`).

## Report

A page now has 606 px of height at 1100 x 700, up from 431, because the frame is one top bar and one
status bar instead of four bands. The pages of the open area are in a sidebar with their neighbours in
view, the route is a chip in the top bar that opens a drawer, and at 3840 x 2160 the details open next
to the tile that was pressed instead of about 2,000 px away.

### Before and after

| Materials, Iron selected, a route followed | Before | After |
|---|---|---|
| 875 x 971 (Fold inner display) | [before](../../../docs/design/revision-6/frame-875x971-before.png) | [after](../../../docs/design/revision-6/frame-875x971-after.png) |
| 1100 x 700 | [before](../../../docs/design/revision-6/frame-1100x700-before.png) | [after](../../../docs/design/revision-6/frame-1100x700-after.png) |
| 1100 x 700 at 130 percent | [before](../../../docs/design/revision-6/frame-1100x700-130-before.png) | [after](../../../docs/design/revision-6/frame-1100x700-130-after.png) |
| 1920 x 1080 | [before](../../../docs/design/revision-6/frame-1920x1080-before.png) | [after](../../../docs/design/revision-6/frame-1920x1080-after.png) |
| 3840 x 2160, drawer open | [before](../../../docs/design/revision-6/frame-3840x2160-before.png) | [after](../../../docs/design/revision-6/frame-3840x2160-after.png) |

| Page at 1920 x 1080 | Before | After |
|---|---|---|
| Station | [before](../../../docs/design/revision-6/station-1920x1080-before.png) | [after](../../../docs/design/revision-6/station-1920x1080-after.png) |
| Now | [before](../../../docs/design/revision-6/now-1920x1080-before.png) | [after](../../../docs/design/revision-6/now-1920x1080-after.png) |
| Logbook | [before](../../../docs/design/revision-6/logbook-1920x1080-before.png) | [after](../../../docs/design/revision-6/logbook-1920x1080-after.png) |
| Session | [before](../../../docs/design/revision-6/session-1920x1080-before.png) | [after](../../../docs/design/revision-6/session-1920x1080-after.png) |

New: the ship selector ([1920 x 1080](../../../docs/design/revision-6/frame-fleet-1920x1080-after.png)), the route drawer
([1920 x 1080](../../../docs/design/revision-6/route-drawer-1920x1080-after.png), [875 x 971](../../../docs/design/revision-6/route-drawer-875x971-after.png)) and
Manufactured materials with the sidebar beside them ([1100 x 700](../../../docs/design/revision-6/manufactured-1100x700-after.png)).
All are the real window in headless Chromium on the sample data.

| Window | Page height before | after | Drawer's left edge before | after |
|---|---|---|---|---|
| 875 x 971 | 702 px | 829 px | 459 px | 459 px |
| 1100 x 700 | 431 px | 606 px | 684 px | 684 px |
| 1100 x 700 at 130 percent | 351 px | 516 px | 559 px | 559 px |
| 1920 x 1080 | 937 px | 986 px | 1504 px | 1414 px |
| 3840 x 2160 | 2017 px | 2066 px | 3424 px | 1414 px |

I opened 37 pages and finders at 875 x 971, 1060 x 700, 1100 x 700 (100 and 130 percent) and 1240 x 800.
Three scrolled sideways: Manufactured, Encoded and Suits. The sidebar caused it at 1100 x 700; at 875 x 971
and at 130 percent the page is as wide as on `main`. Materials now puts each category over its tiles and a
Suits row wraps its words when the page is too narrow. A browser test holds Manufactured, Raw and Suits to
no sideways scroll at four widths and all five Text sizes.

### Worth a look before merging

- **The route's destination, and what to do at the next stop, are no longer always in view.** The strip
  showed them on every page; now they are in the chip's tip and in the drawer.
- **The open area is an orange underline, not a solid orange box.** The box was the loudest thing in the
  window. This follows the spike and changes a rule in `DESIGN.md`.
- **Between 1056 and about 1350 px wide the sidebar takes 244 px from the page**, so result rows go to
  their compact form in windows where they used to be whole.
- **At 1920 x 1080 an open drawer still covers the fifth grade of Manufactured and Encoded** until it is
  closed. The grid never moves.
- **Dates and times are in the PC's own time zone now**, where they were UTC. Powerplay still names the
  weekly cycle's end in UTC, because that is a game clock and it was not in this item.

### Choices I made

- `design.md` lists no home for the finders. I added **All Finders** as Galaxy's first entry, because the
  board of finder tiles and its remembered answers would otherwise only be reachable by its link.
- Station keeps the Market first. The spike moved the facts above it, but decision astromech-vru4 makes the
  first cargo gain the page's main value.
- A drawer stands beside whatever the page marks with the `.beside` class (`Split.svelte`). Where the
  content reaches too far right, it stops at the page's edge as before.
- Per-stop crafting jobs in the route drawer are left to astromech-12xl.

### Files outside the Scope list

- `Split`, `Tiles`, `layout.ts` and `tokens.css`, with one class in SearchKit, Stored modules, Suits,
  Exploration, Engineers and the ship pages, for where the drawer stands. Suits and Materials also have the
  narrow-window fix.
- `lib/modules.ts`, every `manifest.ts` and `lib/palette.ts`: a page's place in the navigation moved from
  the manifests to `nav.ts`. A page can be found by its sidebar name too.
- `modules/engineering/View.svelte` lost its strip of ships, `FinderPage` its Places link and Trade its line
  of finder links. The sidebar has all three.
- `Glyph.svelte` has icons for three more station services. Two Rust files change a comment that named the
  route strip or sidebar.
- `docs/ARCHITECTURE.md`, `docs/PLOTTING.md` and `docs/V1-DESIGN.md`, where they described the old header.
- `eslint.config.js` exempts `Chip` and `Drawer` from the page-sizing rule in place of the two frame
  components they replace.

### Checks

Run after merging `main` at `2018b6a6`.

| Command | Result |
|---|---|
| `pnpm --dir app lint` | exit 0 |
| `pnpm --dir app check` | 1020 files, 0 errors, 0 warnings |
| `pnpm --dir app test`, as `--shard=1/3` to `3/3` side by side | 107 files, 959 tests passed |
| `pnpm --dir app build`, then `scripts/check-dist.py app/dist` | exit 0; 95 files, no preview or dev bridge |
| `python3 scripts/check-guide.py` | 23 pages, 0 problems |
| `tsc -p journeys` | exit 0 |
| `node --test 'app/journeys/*.journey.ts'` | 9 passed, 0 failed, against a debug `astromech-core` |

An earlier full run, with lint beside it and the machine at a load of 40 on 12 cores, failed 8 tests: 5 timed
out and 3 did not find their element in time. The same 8 files passed alone (142 tests), and then the
whole suite passed. No Rust test was run, since only comments changed there.

### Responses

- 1-il1z.1: fixed in 4daabba1d5b4f08d8a62bfa27e22e99900e6883e
