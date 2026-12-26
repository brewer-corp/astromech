---
schema: atelier.review
schema_version: 3
round: 2
commit: 940dca310b1c926d1e4a8776e6402b34eb85e985
reviewers:
- thread:delegated-task:command%3Amcp%3A424e8ca3-2986-412e-879a-f1bcf192fc0f%3Adelegate-task%3Ae2a00b9c-b618-404b-88ed-0e87df249db7
model: null
verdict: approve
created_at: 2026-12-26T08:39:09.351Z
---

## Summary

Round 1's blocking finding (`1-rnoy.1`) and its deferred finding on `Split.svelte` are both fixed with regression tests, and the second walkthrough's fixes (unified jump-range formulas matching the game's `MaxJumpRange`, Fleet's loadout summary matching Now's full objective list, quest ship links, `cutTip` for clipped material names, and base module naming over `mercgear` variants) are sound and verified. No new issues block merge.

**What I checked and how:**
- Read the full round 2 diff (`git diff 6ba92491..940dca31`, excluding binary screenshots) across `crates/`, `app/`, `scripts/`, `data/catalog/engineering.json`, `worlds/`, `DESIGN.md`, and `docs/guide/ships.md`, plus the full surrounding implementations of `crates/astromech-ship/src/lib.rs`, `app/src/lib/ui/tip.ts`, `app/src/lib/ui/layout/Split.svelte`, `app/src/lib/quests.ts`, `app/src/lib/activeQuests.svelte.ts`, `app/src/modules/engineering/View.svelte`, `app/src/modules/now/QuestLog.svelte`, `app/src/modules/unlocks/View.svelte`, and `scripts/gen-engineering.py`.
- Verified `1-rnoy.1` (`004a42a6`): `Tree.svelte` and `Panel.svelte` now key by `w.href` (unique per ship and loadout), and `app/src/modules/unlocks/View.browser.test.ts` pins two active loadouts whose ships share a name stopping at the same engineer.
- Verified the new `crates/astromech-ship/tests/fixtures/` JSONs (`game_asp.json`, `game_krait_phantom.json`) contain no commander names, personal data, or Frontier assets.
- Ran `python3 scripts/check-guide.py` (23 pages, 0 problems), `python3 scripts/check-deps.py` (OK), `cargo fmt --all -- --check`, `pnpm --dir app lint`, `pnpm --dir app check` (0 errors, 0 warnings), `pnpm --dir app build`, `python3 scripts/check-dist.py` (101 files, clean), `pnpm --dir app exec tsc -p journeys`, `cargo test` across all modified Rust crates (`astromech-ship`, `astromech-engineering`, `astromech-api`, `astromech-materials`, `astromech-gamestate`, `astromech-journal`, `astromech-exploration`, `astromech-announce`) plus `astromech-app` (`preview_fixtures`, `every_window_command`), the full `pnpm --dir app test` suite (`113` files, `1023` tests passed with `TMPDIR` on disk), and `node --test app/journeys/quests.journey.ts` (pass).
- Inspected retaken captures in `docs/design/revision-6/final/` (`now-875x971-100.png`, `now-3840x2160-100.png`, `fleet-fitted-875x971-100.png`, `fleet-loadout-875x971-100.png`, `fleet-loadout-1920x1080-100.png`, `materials-drawer-875x971-100.png`, `engineers-875x971-130.png`) confirming aligned jump ranges (`27.2 ly` / `33.2 ly +6.0`), matching Fleet and Now quest lines, quest ship links, full-width Fleet layout, drawer slide clearance, and clean `130%` Engineers layout.
- Checked `gh run list --branch main` and `gh run list --branch astromech-iqnh`: Windows CI and App window cost are green on `main` and on earlier branch heads, while the new CI and App window cost runs on `940dca31` were still running at review time.
- Could not check live on Windows: the `scripts/upgrade_smoke.py` and `scripts/onboarding_smoke.py` wait edits wait on the next Windows release run, and the `940dca31` Windows CI runs were still in progress.

## Finding 1: Important: Engineers page crashes if two active loadouts share a ship name
Recommendation: fix now
Was: 1-rnoy.1
Response: fixed in 004a42a687add84855c2fc4676b2b13b2279100e
Now: fixed
