---
schema: atelier.review
schema_version: 3
round: 2
commit: 7492ca0ff28ca37f20bcdd0097c0f919e9d1ef78
reviewers:
- thread:delegated-task:command%3Amcp%3A859303f0-be3f-4be8-9769-aa538d523a0f%3Adelegate-task%3A411f4342-c6bb-4f64-aebf-aef6b2728d1f
model: claude-opus-5-6
verdict: approve
created_at: 2026-12-25T04:58:07.870Z
---

## Summary

Both round 1 blockers are fixed, and the two deferred findings were taken up as well. Nothing blocks the merge.

I read the whole diff again, with most attention on what changed since round 1 (62e17402), and ran the submitted commit.

Checks that pass:
- `pnpm check`, `pnpm lint`, `pnpm build`, `check-dist.py`, `check-guide.py`, `check-deps.py`, `test_check_release_notes.py`, `test_gen_eddn_outfitting.py`.
- `cargo test -p astromech-eddn --locked` (155 + 2 tests).
- All 922 frontend tests: 368 in the node project and 554 in the browser project, run separately with `--maxWorkers=3` for the browser. A plain `pnpm test` did not finish for me; see finding 3.

I drove the browser preview in Chrome at 2560 x 1440 (145%), 1920 x 1080 (115%) and 1100 x 700 (100%) on Plan, Sell my cargo and Biology. No page scrolled sideways. I looked at the captures of Plan at 2560 and 1100 and Biology at 1920.

The two deferred round 1 findings:
- Plan's shopping list: all 20 rows now carry the chevron, DESIGN.md names Plan, and the panel stays beside the list at all three sizes.
- Biology: the reported value is now hidden only when the right column is that same single figure. I checked this by reading the condition against `bodyCards`; I did not render the genus-range case.

Not checked again: the pages untouched since round 1 (their code is the same, and round 1 captured them), 3840 x 2160, and the Windows app. I did not rerun `gen-eddn-outfitting.py --check`: the list is unchanged since round 1 ran it, and FDevIDs is still at 87e3d79. The preview has no same-system result, so finding 2 rests on the code and its unit test.

## Finding 1: Critical: Plan's "Nearest" rows carry a chevron but open no panel
Recommendation: fix now
Was: 1-6zg4.1
Response: fixed in 62e174029921b32881fbbc18177f01658a65201a
Now: fixed

`PanelBoundary` clears the list's detail context for everything `Split` draws in its side panel, so the leak is closed for every page, not only Plan. With Datamined Wake Exceptions selected, the list in the panel has no chevron and no selectable row at any of the three sizes. The sideways scroll at 1100 x 700 is gone too: 1,090 px of content in a 1,090 px column, from 1,273. `Build.browser.test.ts` covers it.

## Finding 2: Critical: same-system results still read "~0 jumps" on Sell my cargo and Now
Recommendation: fix now
Was: 1-6zg4.2
Response: fixed in 62e174029921b32881fbbc18177f01658a65201a
Now: fixed

`jumps()` in app/src/lib/galaxy.ts now calls `jumpsFigure`, so the rule has one home. A search of `app/src` finds no other place that writes the `~`. The unit test covers `jumps(0, false)`, and Sell my cargo still shows `~2 jumps` and `1 jump` correctly.

## Finding 3: Useful: `pnpm test` can hang at its default worker count
Recommendation: defer

On this 12-core machine the full `vitest run` hung twice: once run alone, stopped after more than 10 minutes with 8 s of CPU used, and once beside the static checks, stopped at 280 s with every reported test passing but no browser file finished. The browser project then passed in 30 s with `--maxWorkers=3`. Round 1 and the author both finished a plain run, so it is intermittent. I did not run it on `main` or find the cause, and nothing points to this change. It is worth its own item, because a hang gives no failing test to look at.
