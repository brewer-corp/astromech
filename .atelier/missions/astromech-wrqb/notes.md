# Notes — astromech-wrqb

Lead rulings and the reasons items changed, newest last.

## 2026-12-26: astromech-045f, slot size limit (review 1-4ei0.1)

Ruled for the reviewer. `data/catalog/ships.json` has no hull bay sizes, so the core cannot know
the real class of a core or military slot. Capping at the largest module the journal had shown
refused valid upsizes (a downsized power plant could not be planned back up). The core now
limits only life support and sensors, which cannot be downsized in game, plus sized optional and
hardpoint slots. Cost: an oversized module in a power plant, thrusters, FSD, distributor or
military slot gives optimistic stats instead of a refusal. The deferred hull bay catalogue item
(mission Out of Scope) would close that.

## 2026-12-26: astromech-r7l5, Escape (review 1-cvqc.1)

The reviewer proposed that `Split` ignore Escape under a scrim. Ruled to fix the cause instead:
`app/src/lib/ui/layers.ts` is the window's one Escape listener and a press closes only the
topmost open layer. The route drawer (`astromech-brjl`) joins at `frame`, the workshop drawer
(`astromech-ez6p`) at `page`. Behaviour that came with it: the calibration dialog closes on
Escape, and Escape that clears a search no longer also closes the drawer. The lead read the fix
commit (`c339d440`) before merging; no second review round ran on it.

## 2026-12-26: astromech-brjl checklist refined

- Route Drawer must join `layers.ts`, so the Escape bug cannot return with it.
- Added the wide-window drawer line: at 3840x2160 the inspector drawer opened about 1,500 px
  from the grid it describes. 3840x2160 is one of Sumeet's two screens, and the frame item owns
  where the page area sits.
- Added the 1100x700 page-height line: `astromech-r7l5`'s wider capitals wrapped the top tabs
  and cost a page 49 px of height; the single-row header is where that is fixed.
- Added that every page and hash route on `main` stays reachable, since the item regroups all
  navigation.

## 2026-12-26: astromech-ez6p checklist, from astromech-045f's report

Added the three things the backend item left for the Fleet item: `savedPlan` drops `swaps`,
emptied slots have no row (`Ship.slots` is not sent to the window), and the core has no size
limit for most core and military slots. Scope gained `fleet.rs` for exposing known slots only.
