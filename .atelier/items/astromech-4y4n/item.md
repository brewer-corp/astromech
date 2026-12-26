---
schema: atelier.item
schema_version: 3
id: astromech-4y4n
title: Docked Station shows an alarm-red error when the market just has not been opened yet
status: open
mission: null
labels: []
priority: medium
blocked_by: []
implementers: []
ready: null
trivial: null
caused_by: null
created_at: 2026-12-26T07:57:16.200Z
---

## Goal

`Now > Docked Station` opens with "! Could not compare the market: no market seen here yet:
open the commodity market once." in alarm red, with CHECK AGAIN, when the commander has simply
not opened the market at this station yet
(`docs/design/revision-6/final/station-1100x700-130.png`). That is a next step, not a failure,
and DESIGN.md keeps red for what is wrong. Found by `astromech-iqnh`'s implementer on 26 Dec
2026; it predates mission `astromech-wrqb`.

The page tells a commander who has not opened the market what to do, in the tone of a hint.

## Ready for review

- [ ] With no market seen at the station, the Market section says what to do in the page's
  ordinary empty-state style (DESIGN.md states), with no "!" and no red; a real failure to read
  or compare the market still shows as an error.
- [ ] The same split holds for the Outfitting section of the page.
- [ ] Where the journal's `Docked` line named no services at all, the Market and Outfitting
  sections say the journal did not say, as The station section does since `astromech-iqnh`, and
  no longer claim "This station has no market." or "This station has no outfitting." (both
  goal-only walkthroughs of mission `astromech-wrqb` were misled by this at Jameson Memorial;
  a real journal always names the services, so it shows only in hand-made worlds).
- [ ] Before and after captures at `875x971` and `1920x1080`; `pnpm --dir app lint`, `check`,
  `test` and the journeys pass.

## Scope

In: `app/src/modules/station/*`, the reply the core gives for a market not yet seen if it does
not already tell the two cases apart, and matching tests.

Out: the rest of the Station page.
