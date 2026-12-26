---
schema: atelier.review
schema_version: 3
round: 1
commit: 54b880c713ac15ff48a151beab162f8b0e6930cb
reviewers:
- thread:delegated-task:command%3Amcp%3A2aed509e-f003-4f7a-a617-8f101ffe90a9%3Adelegate-task%3Af01bfbfa-0ddd-4d9f-af74-45471dae3a7e
model: null
verdict: conditional
created_at: 2026-12-26T06:13:35.818Z
---

## Summary

I reviewed the diff `main...54b880c713ac` against every Done-when item, `DESIGN.md`, the removed `Build.svelte`, and the core Rust contracts (`crates/astromech-engineering/src/{plan,trip,data}.rs`, `crates/astromech-api/src/lookups.rs`). I inspected the revision-6 screenshots at 875x971, 1920x1080, and 3840x2160, and ran `pnpm --dir app lint`, `pnpm --dir app check`, `python3 scripts/check-guide.py`, `pnpm --dir app build`, `python3 scripts/check-dist.py app/dist`, the full `pnpm --dir app test` suite (113 files, 1013 tests passed), and `node --test app/journeys/quests.journey.ts` against the real core (passed). I did not re-run the full Rust workspace test suite or the other nine journey files, since the only Rust change is adding the `quests.json` fixture generator in `crates/astromech-app/tests/preview_fixtures.rs`.

- **Complexity:** high. Adds the app-wide `ActiveQuests` context and sole `shopping_set` owner, wires seven surfaces to combined multi-ship evaluation, removes `Build.svelte` and `Nearby.svelte`, and updates docs, tests, fixtures, and captures.
- **Value:** high. Delivers the core outcome of separating `Now` from dedicated tools and evaluating active loadouts across the whole fleet without double-spending materials.
- **Risk of merging it:** low. All UI and journey checks pass, `shopping_set` ordering and failure retry are guarded and tested, and UI-only defects are easy to spot and fix.

Every capability from `Build.svelte` is re-homed (with the narrowed draft summary explicitly agreed by the lead), `shopping_set` has one owner (`app/src/lib/activeQuests.svelte.ts`) with monotonic turn guards and serialized sends, and all quest and quest-aware views read the core's `SwapStatus` directly without recomputing swap state. Two small UI defects need fixing before merge; both have exact, local fixes, so conditional approval is appropriate.

## Finding 1: Important: Outfitting buy chips print a weapon's mount twice

Recommendation: fix now

In `app/src/modules/places/Outfitting.svelte` (line 43), each pending purchase button builds its label as:

```ts
const name = `${swap.name}${w.mount ? ` ${w.mount}` : ""}`;
```

`swap.name` comes from `astromech_engineering::data::ModuleInfo::display()` (`crates/astromech-engineering/src/data.rs`), which already appends `" (fixed)"`, `" (gimballed)"`, or `" (turreted)"` to weapon names. Appending `w.mount` on top causes every mounted weapon swap to display its mount twice, such as `2F Pulse Laser (gimballed) Gimballed`.

**Fix:** Drop the appended `w.mount` and use `swap.name ?? w.name` directly, and add a test case in `app/src/modules/places/Outfitting.browser.test.ts` with a mounted weapon purchase verifying the button text does not duplicate the mount.

## Finding 2: Important: Materials Needed by loadouts leaves orphaned column headers when a kind has nothing needed

Recommendation: fix now

In `app/src/modules/materials/View.svelte` (lines 239-259), when `Needed by loadouts` is active and the selected kind has no materials in `wanted`, `<Tiles>` still renders the `Grade 1 · max 300` through `Grade 5 · max 100` column headers with empty space beneath and no message explaining why the grid is blank. This happens in normal use whenever a commander clicks the `Materials` link on an active loadout (`#/materials?needed=1`, which defaults to `Raw`) whose only needed materials are Manufactured or Encoded, or clicks any kind tab with zero needed materials while `Needed by loadouts` is on.

**Fix:** Compute the visible groups (`const shownGroups = $derived(kind ? kind.groups.filter((g) => !filtered || g.cells.some((c) => wanted.has(c.id))) : [])`). When `shownGroups.length === 0`, render a plain empty-state line (such as `No ${kind.title.toLowerCase()} materials needed by your active loadouts.`) instead of the empty `<Tiles>` header row. Also, when `filtered` is true and no explicit `wantKind` or `selId` is in the URL (`#/materials?needed=1`), default `kindId` to the first kind that has a wanted material so clicking `Materials` from a loadout lands on materials the loadout actually needs. Add a test in `app/src/modules/materials/Needed.browser.test.ts` covering a kind with nothing needed under `Needed by loadouts`.

## Finding 3: Useful: ActiveQuests does not refresh fleet metadata when switching ships without material changes

Recommendation: defer
Dropped by mcp:launch:f902cb12a58b42d3864f56de813602c498df36df45062f180b12b169a77825c8: fixed in b478f216 before merge: the fleet is re-read while a loadout is active

`app/src/lib/activeQuests.svelte.ts` only calls `#readFleet()` on mount, when `CombinedPlanResult` JSON changes, or when an active loadout's ship ID is missing from `this.fleet`. If a commander has active loadouts on two ships and switches which ship they are flying in-game (or renames a ship) while staying on `Now`, `CombinedPlanResult` is unchanged, so `ActiveQuests.active` keeps sorting the previous ship first and showing its old name until a material or swap changes. Refreshing `fleet` periodically or tying it to ship-change events would keep the ordering and names current.
