---
schema: atelier.item
schema_version: 3
id: astromech-9s25
title: Pre-alpha.6 polish sweep, EDDN module list, and release-notes checker
status: changes_requested
mission: null
labels: []
priority: medium
blocked_by: []
implementers:
- mcp:launch:a3e10a57d02477eedee85024d924da48c4fda6afae4ab3f81416d6019379109d
ready: null
trivial: null
caused_by: null
created_at: 2026-12-25T04:38:10.574Z
---

## Goal

Finish the pre-v1.0.0-alpha.6 polish sweep across the Glow-up redesign, update the stale EDDN module list that has failed the weekly workflow since 15 December, and fix `scripts/check-release-notes.py` (astromech-xj3u) so release notes can be verified against `.atelier/items/*/item.md`.

## Ready for review

- [x] `data/catalog/eddn-outfitting.json` is regenerated from latest EDCD/FDevIDs and `scripts/gen-eddn-outfitting.py --check` + `scripts/test_gen_eddn_outfitting.py` pass.
- [x] Clickable rows that open a side panel carry a quiet right-chevron cue on Ships (`Loadout.svelte`), Stored modules (`stored/View.svelte`), Suits (`suits/View.svelte`), System (`exploration/View.svelte`), and Finders/Colonisation (`SearchKit.svelte` when `detail` is present), while read-only rows carry none; `DESIGN.md` states the rule and `App.browser.test.ts` dock-width checks pass.
- [x] Same-system results (`jumps === 0`) display `0 jumps` instead of `~0 jumps`, and the `~ = straight-line estimate` legend omits rows at 0 jumps, with a unit test in `app/src/lib/search.test.ts`.
- [x] Sell my cargo's side panel reads `takes all 600 t` (prefix qualifier) instead of `all 600 t takes`.
- [x] Exploration > System's unsold-data counts handle singular/plural (`1 body`, `1 system`, `1 sample`).
- [x] Materials keeps its side panel beside the grid at 2560 x 1440 (145%) for Raw and On foot/Other by measuring `min` for the displayed kind rather than the widest kind.
- [x] Biology does not repeat the reported value next to a single-species genus name when the right column already shows it.
- [x] Ships > Module side panel gives `G5` clear spacing before the blueprint name and draws `Need` in Prose Grey (matching Build and Suits) so only short `Have` values with `!` are Orange.
- [x] `scripts/check-release-notes.py` reads `.atelier/items/*/item.md` (matching `atelier list --label needs-human`), has a unit test `scripts/test_check_release_notes.py`, and CI runs it.
- [x] Frontend lint, typecheck, build, `check-dist.py`, unit + browser tests, and Python checks pass, with before/after verification of the affected screens.

## Scope

In: `data/catalog/eddn-outfitting.json`, `app/src/` polish fixes and tests, `DESIGN.md` note for the clickable-row chevron, `scripts/check-release-notes.py`, `scripts/test_check_release_notes.py`, `.github/workflows/ci.yml`.
Out: new features, preview-only fixture bugs (`astromech-zqqx`, `astromech-dyyh`), release notes content (separate commit after CI).

## Report

Swept all 40 pages of the running browser preview at 2560 x 1440 (145%) and 3840 x 2160 (180%), fixed the visible polish bugs and the clickable-row affordance gap, updated the stale EDDN module list, and fixed `scripts/check-release-notes.py` (astromech-xj3u).

- Regenerated `data/catalog/eddn-outfitting.json` from `EDCD/FDevIDs@87e3d79` (1,037 station, 195 commander symbols; adds the 14 new modules and 6 station->commander moves that broke the weekly EDDN workflow on 15 and 21 Dec). `cargo test -p astromech-eddn --locked` (155 unit + 2 integration) and `scripts/test_gen_eddn_outfitting.py` pass.
- Added a quiet 12 px right-pointing chevron cue on rows that open a side panel (`Loadout.svelte`, `stored/View.svelte`, `suits/View.svelte`, `exploration/View.svelte`, and `SearchKit.svelte` when `detail` is present; read-only rows carry none), updated `DOCK` in `layout.ts` from 1659 to 1667 (+8 px, still docking 1920 x 1080 at 115%), tightened `exploration/View.svelte` column gap to `--sp-4` so the System side panel stays beside the tree at 2560 x 1440, and recorded the rule in `DESIGN.md`.
- Fixed `jumpsFigure` in `search.ts` so `jumps === 0` renders `0` instead of `~0`, and omitted `jumps === 0` from the `~ = straight-line estimate` legend in `SearchKit.svelte`.
- Added `Column.prefix` in `search.ts`/`SearchKit.svelte` and enabled it on `cargoResults` (`trade.ts`) so Sell my cargo's side panel reads `takes all 600 t` instead of `all 600 t takes`.
- Fixed singular/plural counts in `exploration/View.svelte` (`11 bodies in 1 system`), Materials `min` width calculation for Raw and On foot/Other (`materials/View.svelte`), duplicate reported value on single-species Biology rows (`exobiology/View.svelte`), and spacing + `Need` Prose Grey colour in `engineering/ModulePanel.svelte`.
- Updated `scripts/check-release-notes.py` to read `.atelier/items/*/item.md`, added `scripts/test_check_release_notes.py`, and wired it into `.github/workflows/ci.yml`.
- Verified: `pnpm lint`, `pnpm check`, `pnpm build`, `pnpm test` (100/100 files, 922/922 tests), `check-dist.py`, `check-guide.py`, `check-deps.py`, `test_check_release_notes.py`, `test_gen_eddn_outfitting.py`, `cargo test -p astromech-eddn --locked`, and before/after screenshots at 2560 x 1440 (0 sideways/clipped/overlaps/small/contrast/far).

### Responses

- 1-6zg4.1: fixed in 62e174029921b32881fbbc18177f01658a65201a
- 1-6zg4.2: fixed in 62e174029921b32881fbbc18177f01658a65201a
