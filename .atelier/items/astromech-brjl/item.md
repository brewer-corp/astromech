---
schema: atelier.item
schema_version: 3
id: astromech-brjl
title: "Rebuild app frame: clustered top nav, contextual sidebar, route drawer, status bar, and station polish"
status: open
mission: astromech-wrqb
labels: []
priority: high
blocked_by:
- astromech-r7l5
implementers: []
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

*(Lead to refine checklist once `astromech-r7l5` lands; must deliver the following toward the
mission Outcome:)*

- [ ] Single-row clustered top bar (`Now` | `Fleet · Engineering` | `Trade · Exploration ·
  Galaxy`, plus `Controls` and `Settings`) and contextual `NavSidebar` (`app/src/lib/nav.ts`,
  `app/src/lib/ui/NavSidebar.svelte`) own all app routing with Fleet's fixed ship selector in
  the sidebar.
- [ ] Narrow-window and high-scale responsiveness (`design.md` §2): top bar compacts gracefully
  and `NavSidebar` collapses cleanly at narrow widths (`875x971` at 100% and `1100x700` at 130%)
  with zero clipped controls and zero sideways scroll, verified with captures attached to the
  Report.
- [ ] Persistent `Route finished` banner and always-docked route sidebar are replaced by a
  compact top-bar route chip opening a dismissible slide-over Route Drawer (`Escape`/close).
- [ ] Live system, ship, and game status render in the bottom `StatusBar`; `Station` drops
  redundant `"up to large"` and raw `"links"` labels and adds faction/state/service icons;
  human-friendly timestamps replace raw UTC stamps across `logbook`, `station`, `session`,
  `mining`, `exploration`, and `trade`.
- [ ] `DESIGN.md` frame, header, route-drawer, and narrow-window sections plus matching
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
