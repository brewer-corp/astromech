---
schema: atelier.review
schema_version: 3
round: 1
commit: 68e1ed453c9278dc96ac956db42458bfb821ee60
reviewers:
- thread:delegated-task:command%3Amcp%3A77dac41b-6e14-40b5-82b9-66eb6064ad1d%3Adelegate-task%3A76f6cd30-4386-4817-862a-db2a33b1e647
model: null
verdict: conditional
created_at: 2026-12-26T04:53:19.602Z
---

## Summary

- **Complexity:** high. Replaces the window shell, navigation model, route chrome, inspector drawer anchoring, status bar, and local timestamp formatting across 147 files, and introduces the `nav.ts` and `.beside` anchor contracts.
- **Value:** high. Recovers 175 px of page height at 1100 x 700 (606 px vs 431 px), keeps every domain and page reachable down to 875 x 971 and 130 percent Text size without sideways scroll, removes the persistent route strip and finished banner, and docks the inspector drawer beside the content on 3840 x 2160.
- **Risk of merging it:** low. Every part is UI chrome with automated layout, routing, Escape-layer, and journey tests, and no persisted data format or Rust behaviour changes.

The value is well worth the cost and scope.

### What I checked

- Read the full diff (`main...68e1ed453c92`) across `App.svelte`, `nav.ts`, `NavSidebar.svelte`, `StatusBar.svelte`, `modules/route/{Chip,Drawer,PlotBar,follow.svelte.ts}`, `lib/ui/layout/{Split,Tiles,layout.ts}`, `tokens.css`, `eslint.config.js`, `lib/logbook.ts`, `modules/station/*`, `modules/now/Block.svelte`, all touched pages, `DESIGN.md`, `docs/guide/`, and tests.
- Inspected the attached screenshots at 875 x 971, 1100 x 700 (100 and 130 percent), 1920 x 1080, and 3840 x 2160 (Materials with open drawer, Fleet ship selector, Route Drawer, Station, Now, Logbook, Session, Manufactured materials).
- Verified `hydrateWindowState()` and `binds.syncShown()` startup wiring in `App.svelte`, Escape listener centralization in `layers.ts`, `.beside` anchoring across all `Board` and `ListDetail` pages, and local timestamp formatting across `logbook`, `station`, `session`, `mining`, `exploration`, `trade`, `materials`, `suits`, `engineering`, and `datasharing`.
- Ran locally in this worktree:
  - `pnpm --dir app lint`: exit 0
  - `pnpm --dir app check`: 0 errors, 0 warnings
  - `python3 scripts/check-guide.py`: 23 pages, 0 problems
  - `pnpm --dir app test`: 107 files, 959 tests passed
  - `pnpm --dir app build` and `python3 scripts/check-dist.py app/dist`: 95 files, clean
  - `pnpm --dir app exec tsc -p journeys`: exit 0
  - `node --test 'app/journeys/*.journey.ts'` against an existing debug `astromech-core`: 9 passed, 0 failed (only comments changed in Rust).

## Finding 1: Important: Compact Find or plot overlay does not join layers.ts, so Escape stops closing it once focus leaves the input

Recommendation: fix now

Below `TOP_BAR.find` (1245 px at 100 percent, which includes the default 1200 x 800 window, the 1100 x 700 minimum window, and the 875 x 971 Fold display), `app/src/modules/route/PlotBar.svelte` renders a search icon that opens `.box` across the whole top bar (`out = true`, `z-index: 21`), covering every domain button, the route chip, Controls, Settings, and Help.

`PlotBar.svelte` registers `panel` and `open` with `layer("popover", ...)` (lines 200 to 206), but only clears `out` on Escape inside `<Input>`'s `onkeydown={key}` handler (lines 191 to 194). In normal use on a 1200 x 800, 1100 x 700, or 875 x 971 window:

1. Open the compact Find or plot bar, open a system's plot panel (`panel`), and interact with a control inside `.panel` (for example, click the `Plotter` picker or `Plot route`), moving focus out of `<Input>`.
2. Press Escape once. `layers.ts` calls `close()` and unmounts `.panel`, which drops `document.activeElement` to `document.body` while `out` stays `true`.
3. Press Escape again. Because focus is no longer on `<Input>`, `key()` never runs. The compact search bar stays stuck covering the top bar (it has no close button), and `layers.ts` instead closes any Inspector Drawer or Route Drawer open underneath it.

The same happens if the user tabs from `<Input>` to the Clear (`×`) button and presses Escape.

**Condition to merge:** Register `compact && out` as a `layer("popover", ...)` in `app/src/modules/route/PlotBar.svelte` before the `paneled` and `open` layer effects (so the suggestions list and plot panel always sit above it in the stack). Its close callback should leave `out` alone while `plot?.plotting()` is true, and otherwise blur the input, set `out = false`, and restore focus to `before`. Capture `before = document.activeElement` (instead of `null`) in the compact search icon's `onclick` so Escape returns focus to the search icon. Add a browser test verifying that Escape closes an open plot panel and then closes the compact search bar without closing an Inspector Drawer or Route Drawer underneath.
