---
schema: atelier.review
schema_version: 3
round: 2
commit: c03da1cf3179299e603982c167a06ae5846cb17c
reviewers:
- thread:delegated-task:command%3Amcp%3A2aed509e-f003-4f7a-a617-8f101ffe90a9%3Adelegate-task%3A948afc7f-5017-4209-8054-a57e91023603
model: null
verdict: approve
created_at: 2026-12-26T06:29:39.346Z
---

## Summary

I reviewed `main...c03da1cf3179` as a fresh round-2 reviewer, focusing on commit `b478f216` (the rebuttal and fixes from round 1) as well as the full `ActiveQuests` context, `quests.ts`, every quest-aware view (`Now`, `Materials`, `Material Traders`, `Faction States`, `Outfitting`, `Stored Modules`, `Engineers`, Route Drawer, and `Fleet`), the Rust changes in `astromech-engineering` and `astromech-station`, `scripts/gen-engineering.py`, `data/catalog/engineering.json`, docs, and revision-6 captures at 1920x1080 and 875x971.

I ran `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo test --workspace --locked`, `pnpm --dir app lint`, `pnpm --dir app check`, `pnpm --dir app build`, `python3 scripts/check-dist.py app/dist`, `python3 scripts/check-guide.py`, all 14 added and modified frontend test files via `vitest` (188 tests), and `node --test app/journeys/quests.journey.ts` against the real core. All passed. I did not re-run the other nine journey files or the untouched frontend test files.

Both carried findings are resolved:
- **1-3clw.1 (withdrawn):** The rebuttal holds. Before `b478f216`, `ModuleInfo::display()` matched `"F"`, `"G"`, and `"T"`, while `data/catalog/engineering.json` stored `"Fixed"`, `"Gimballed"`, and `"Turreted"`, so the core never appended a mount and `Outfitting.svelte` did not double it. `b478f216` fixes the underlying cause with a typed `Mount` enum in `crates/astromech-engineering/src/data.rs`, corrects the two bad rows in `data/catalog/engineering.json` and `scripts/gen-engineering.py`, verifies every weapon and non-weapon in the catalogue in `crates/astromech-engineering/src/lib.rs`, updates `OutfittingBook` (`crates/astromech-station/src/book.rs`) to read current catalogue names with a regression test in `tests/dock.rs`, updates `app/src/lib/moduleCatalog.ts`, removes the manual mount suffixes from `Outfitting.svelte` and `Loadout.svelte`, and covers a gimballed weapon chip in `Outfitting.browser.test.ts`.
- **1-3clw.2 (fixed):** `app/src/modules/materials/View.svelte` filters `groups` before rendering `<Tiles>`, renders `"The active loadouts need no <kind> materials."` without orphaned grade headers when a kind has nothing needed, opens `#/materials?needed=1` on the first kind with needed materials, and preserves hash routing when switching kinds or toggling `All materials`. Verified in `Needed.browser.test.ts` and the new `quests-needed-none-{1920x1080,875x971}-after.png` captures.
- Round 1's deferred finding (fleet metadata refresh when switching or renaming ships with no material changes) is also fixed and tested in `app/src/lib/activeQuests.svelte.ts` and `app/src/lib/activeQuests.browser.test.ts`.

No new findings; ready to merge.

## Finding 1: Important: Outfitting buy chips print a weapon's mount twice
Recommendation: fix now
Was: 1-3clw.1
Response: rebutted: No name was doubled: ModuleInfo::display() matched "F", "G" and "T", but data/catalog/engineering.json stores "Fixed", "Gimballed" and "Turreted", so the core never added a mount and the chip added the only one. Fixed that cause instead: display() now reads the catalogue values through a Mount enum, a Rust test checks the name of every weapon in the catalogue, and the Outfitting chips and Fleet cards use the core name without adding a mount. Outfitting.browser.test.ts covers a gimballed purchase.
Now: withdrawn

## Finding 2: Important: Materials Needed by loadouts leaves orphaned column headers when a kind has nothing needed
Recommendation: fix now
Was: 1-3clw.2
Response: fixed in b478f21610aef8a8bd5b0e08f86f37b10375d660
Now: fixed
