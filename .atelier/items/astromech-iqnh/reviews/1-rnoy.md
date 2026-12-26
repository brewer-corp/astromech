---
schema: atelier.review
schema_version: 3
round: 1
commit: 6ba92491dae3007082168b17f1bfe88b5353879b
reviewers:
- thread:delegated-task:command%3Amcp%3A2aed509e-f003-4f7a-a617-8f101ffe90a9%3Adelegate-task%3A814bc148-f8b5-482c-b82b-669ea8a90a43
model: null
verdict: conditional
created_at: 2026-12-26T07:56:46.584Z
---

## Summary

- **Complexity:** medium, spanning a new `engineering_revision` command, `Option<i64>` population parsing, stored-ship station tracking, several UI fixes from the walkthrough and sweep, smoke-script waits, docs, and 88 captures, with each piece small and self-contained.
- **Value:** high, closing every carried check from the mission and fixing eight real usability issues found by the fresh walkthrough plus the `upgrade_smoke.py` window race.
- **Risk of merging it:** low, because failures are visible and cheap to revert, and the core logic changes are covered by unit, browser, and journey tests.

The value easily outweighs the cost and risk; one small Svelte keying bug on `Engineers` should be fixed before merge.

**What I checked and how:**
- Read the full non-binary diff (`git diff main...6ba92491dae3007082168b17f1bfe88b5353879b`) across `crates/`, `app/`, `scripts/`, `DESIGN.md`, `docs/V1-DESIGN.md`, and `docs/guide/`, plus the surrounding code in `activeQuests.svelte.ts`, `Split.svelte`, `App.svelte`, `Stats.svelte`, `logbook.ts`, `astromech-api/src/state.rs`, `astromech-api/src/commands.rs`, `astromech-core/src/window.rs`, `astromech-engineering/src/fleet.rs`, `astromech-materials/src/hge.rs`, `astromech-keybinds`, `scripts/upgrade_smoke.py`, and `scripts/onboarding_smoke.py`.
- Verified `python3 scripts/check-guide.py` (23 pages, 0 problems), `python3 scripts/check-deps.py`, `cargo fmt --all -- --check`, `pnpm --dir app lint`, `pnpm --dir app check` (0 errors, 0 warnings), `pnpm --dir app exec tsc -p journeys`, `node --test 'app/journeys/quests.journey.ts'` (pass), `cargo test` on all 7 modified Rust crates (all pass), and all 8 affected browser test files (`107 passed`).
- Audited Svelte views for remaining raw timestamps (`when`/`clock`/`ageCell` used consistently; `astromech-keybinds` writes local timestamps that `when()` parses in local time).
- Checked `gh run list --branch main`, `gh run list --branch astromech-iqnh`, and `gh run view 51910024927` (Windows CI and App window cost green on both `main` and `astromech-iqnh`; `Release build` 51910024927 green on `main` before the smoke-script edit).
- Inspected 12 of the 88 final captures in `docs/design/revision-6/final/` across `875x971`, `1100x700`, and `3840x2160` at `100%` and `130%` text size (`materials`, `materials-drawer`, `fleet-fitted`, `fleet-loadout`, `fleet-swap`, `now`, `engineers`, `settings`, `station`, `traders`, `outfitting`).
- Could not check live on Windows: the `scripts/upgrade_smoke.py` and `scripts/onboarding_smoke.py` edits wait on the next Windows release run, and the fresh-reader recheck of the walkthrough fixes is sequenced by the lead after this submit as noted in the Report.

## Finding 1: Important: Engineers page crashes if two active loadouts share a ship name

Recommendation: fix now

`app/src/modules/unlocks/Tree.svelte` renders engineer loadout badges with `{#each ships as ship (ship)}` and `app/src/modules/unlocks/Panel.svelte` renders the drawer list with `{#each wants as w (w.ship)}`. `ActiveQuests.shipName(id)` returns `s.name ?? s.type_name ?? "Ship " + id`. In Elite Dangerous it is normal to own two unnamed ships of the same hull (for example two `Krait MkII`s or two `Python`s) or two ships with the same name. When both have active loadouts stopping at the same engineer (such as Felicity Farseer for FSD range), `wanted[key]` holds two entries with the same `ship` string and Svelte 5 throws `each_key_duplicate`. Because `Tree.svelte` has no error boundary, opening `Engineering > Engineers` breaks the page, and selecting that engineer throws in `Panel.svelte`.

Fix: in `app/src/modules/unlocks/Tree.svelte`, iterate `wanted[engineerKey(n.name)] ?? []` directly and key the loop by `w.href` (which encodes `shipId` and is unique across `quests.active`); key `{#each wants as w (w.href)}` in `app/src/modules/unlocks/Panel.svelte` the same way. Add a regression case to `app/src/modules/unlocks/View.browser.test.ts` with two active loadouts whose ships share a name stopping at the same engineer.

## Finding 2: Useful: Widening the window with an inspector drawer open leaves the page slid off the left edge

Recommendation: defer
Dropped by mcp:launch:f902cb12a58b42d3864f56de813602c498df36df45062f180b12b169a77825c8: fixed in e4a05e7c before merge: Split works the shift out afresh when the width or text size changes, with a test

In `app/src/lib/ui/layout/Split.svelte`, `$effect` computes `slid = Math.max(0, Math.min(Math.max(slid, least), most))`. If a commander selects a rightmost tile (such as a Grade 5 material) in a narrow window (`875x971`), `slid` shifts the content left by about 250 px so the tile clears the drawer. If the commander then widens the window (for example maximizing it or unfolding to a wider display) or lowers Text size while keeping the drawer open, `least` becomes negative because the drawer now fits beside the grid, but `Math.max(slid, least)` retains the old `slid` and `most` (`item.left - split.left`) does not pull it back. The grid stays shifted 250 px off the left edge, clipping the left columns and filter buttons until the drawer is closed. Resetting `slid` when `width` or `scale.step` changes (or clamping it to the content's rightmost overlap with the drawer) would avoid that.
