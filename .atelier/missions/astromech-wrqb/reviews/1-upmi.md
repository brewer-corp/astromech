---
schema: atelier.review
schema_version: 3
round: 1
commit: bed45ab5ab9791f52639f2adc36828c9b32b1ca5
reviewers:
- thread:delegated-task:command%3Amcp%3A83ea969b-cc48-465c-aa73-6c09549e7144%3Adelegate-task%3Areview-wrqb-r1-astra
model: gpt-6.3-astra
verdict: changes
created_at: 2026-12-26T03:28:20.683Z
---

## Summary

The design is worth shipping. I recommend changes because a player can pick a module the workshop cannot engineer, see the wrong cost for a stored module, or get conflicting shopping advice for two active ships. The plan also puts fixes for broken checks after the items that break them.

- **Complexity:** high. Seven items change a Rust wire format, saved plans, live game calculations and the routes that share them.
- **Value:** high. The window, direct setup and the path from planning a ship to finding its parts are central to the requested outcome.
- **Risk of merging it:** high. Wrong grades, omitted module stats and double-counted inventory can look plausible until a commander travels or spends materials.

I read the mission, architecture, decisions, design and all seven items at `bed45ab5ab97`. I compared them with `edd2ab89` and the reference at `9e29594a`, traced the journal, planning, window, test and release paths, and counted symbol coverage in the two checked-in catalogues. I did not read the other round-one review before my verdict. This is a plan review. I did not build the proposed implementation or run Windows hardware checks.

## Finding 1: Critical: The stored-module contract needs information the journal does not supply
Recommendation: fix now

The `rust-loadout-swaps-and-scale` criterion and the backend item's stored-grade test depend on `stored_engineering: Option<Applied>`. In `crates/astromech-engineering/src/fleet.rs:529` the window receives a display name and grade. Even the underlying `StoredModule` in `crates/astromech-journal/src/lib.rs:302` lacks roll quality and experimental. `Applied` requires quality and a blueprint ID, and currently derives only serialization for serde. `cost_target` uses quality to charge remaining rolls. Assuming a complete grade or starting over both give wrong costs. A unit test that constructs a full `Applied` would miss this.

Have the backend and Fleet items agree on one representation of known stored facts, including the canonical blueprint ID. Specify how to flag estimates or unavailable results for missing facts. Reconcile Fork 2's `from_stored` with the architecture and test a recorded stored module through selection, persistence and evaluation. Keep enough identity to distinguish copies where possible. The spike tags every copy with the same item and system, even when their grades differ.

## Finding 2: Critical: Swapping to a group absent from the fleet leaves the workshop without blueprints
Recommendation: fix now

The Fleet workshop must offer engineering on the replacement. `FleetBuilder::build` in `crates/astromech-engineering/src/fleet.rs` populates `Fleet.groups` only from fitted modules. The spike's `Loadout.svelte` reads the replacement's choices from that map. A commander with no beam lasers who swaps a pulse laser for a beam laser has no beam choices there. Validating targets in Rust cannot make those controls appear.

Give the backend item ownership of group lookup for all supported replacements and expose canonical module-to-group mappings to Fleet. Cover a group absent from every fitted ship. Check the resulting engineer job too. `crates/astromech-api/src/lookups.rs:461` passes the original ship to `plan_trip`, and `trip.rs:83,128` reads its original name and group. Include that command path in the backend scope and prove the new group determines the job and eligible engineers.

## Finding 3: Important: Two armour choices and 23 catalogue sizes have no symbol under the proposed mapping
Recommendation: fix now

Architecture sections 1 and 3 assume `<ship_type>_armour_grade1..5`. I counted 47 each of `_armour_mirrored` and `_armour_reactive`, and zero `_armour_grade4` or `_armour_grade5` in `data/catalog/ships.json`. In `outfitting.json`, 23 sizes have empty symbol arrays. Iterating existing symbols misses every empty array and the spike's synthetic armour options. The spike's fallback fabricates an item from the label. `astromech_ship::stats` omits unknown items from the totals.

Make the Fleet picker use the real hull suffixes and define what is selectable when a size lacks a usable symbol. Test the actual picker-to-plan mapping for all five bulkheads on a known hull, including the two special resistances, and one unsupported size. Require a visible incomplete state when a genuine unresolved item affects the comparison.

## Finding 4: Important: Two active ships can spend the same inventory twice
Recommendation: fix now

The quest item aggregates across active loadouts. The spike sums desired quantities in Materials but evaluates each ship against the entire ledger for trades and farming. If two ships need four units each and the commander has five, both quests can report enough while Materials shows three short. Two trade lists can also spend the same surplus. Sharing a reader alone leaves these results unchanged.

Assign a combined calculation to the backend or quest item. Sum recipe needs first, reserve inventory once and use the existing trade and farm logic on the remainder. Define how per-ship objectives reflect the combined shortage. Test overlapping needs and a shared trade input. Include a materials-only journal change while staying on Now. Architecture section 1.6's route, fleet and plan triggers miss that change because `engineering_fleet` excludes the ledger.

## Finding 5: Important: A completed hardware swap can keep sending the player to buy the same part
Recommendation: fix now

The spike's `quests.ts` and `activeQuests.svelte.ts` count every saved swap indefinitely. After the journal reports the requested FSD fitted, the same purchase stays pending. Reapplying that swap also clears the actual engineering on every evaluation, so later crafts can be charged again. A strip alone currently links to Stored Modules as an acquisition. The plan defines how to create swaps but leaves fulfillment undefined.

Define reconciliation against later Loadout and craft events, retaining the named design. Distinguish a satisfied replacement, an intentionally different copy of the same item and a pending strip. Add a case where the new part is fitted and engineered, then verify the shopping objective retires and remaining costs follow journal progress.

## Finding 6: Critical: Removing the Plan screen leaves existing planning capabilities without a destination
Recommendation: fix now

The mission's Authority requires an in-place replacement for lost capabilities. On main, `app/src/modules/engineering/Build.svelte` exposes editable rolls per grade, over-cap warnings, what to trade after farming (`FarmStep.then`), jobs at each stop and reasons jobs are blocked. The reference no longer mounts Build. Persisting `rolls` does not let a player edit them. Rendering only `PlanResult.trades` misses exchanges that require collecting an anchor material first. Following a list of waypoints omits the work at each stop.

Assign the controls and details to Fleet, Materials, Traders and the trip details in the relevant items. Keep Now compact. Move the existing behavioral coverage with those features. Sequence the replacement with removal so Fleet can land without dropping the planner before the quest item ships.

## Finding 7: Important: Deactivating a loadout can leave its arrival callouts running after restart
Recommendation: fix now

The spike's `plan.svelte.ts` sends `shopping_set` only after evaluating a viewed active plan with targets. Clearing the last target or deleting the last build produces no replacement list. `crates/astromech-core/src/callouts.rs:167-225` persists the old list until explicitly cleared. The spike also promotes a remaining draft on deletion, contrary to the design's explicit activation rule.

Make the shared active-plan owner responsible for updating and clearing arrival needs independently of the viewed build. Specify deletion and deactivation, and ensure an older response cannot restore cleared needs. Test that editing a draft leaves the active list alone and removing the active build clears its list without activating a draft.

## Finding 8: Important: The first independent merges can break checks owned by later items
Recommendation: fix now

The scale item changes the accepted steps, but `crates/astromech-app/tests/every_window_command.rs:297` still requires a successful write of 145. The backend item already owns that same file. The scale item's core-only test misses this failure. The preview validator in `app/src/preview/fakecore.ts` also hardcodes the old steps. Meanwhile serde defaulting a vector does not make the generated TS property optional. The existing defaulted `rolls` is required in `Plan.ts`. Main constructs plans without swaps in `lib/engineering.ts` and `modules/engineering/View.svelte` and types legacy fixture inputs as Plan. Those callers sit outside the backend item's scope. The frame item also changes the route strip and Suits navigation used by `route.journey.ts` and `window-state.journey.ts` before either downstream item can update them.

Move each affected caller, fixture compatibility change and journey update into the item that first changes the contract. Record the shared test-file ownership and run the affected checks there. Distinguish reading old percentages, including 115, from accepting new writes. Preserve legacy plan input coverage and check a swap-only plan cannot match an unswapped preview sample via `samePlan`.

## Finding 9: Important: The final verification item can pass with a known blocking dead end
Recommendation: fix now

The mission requires no blocking confusion, while the final item's last checkbox lets a blocker be filed and left open. It also defers all guide work and screenshots until after the visible changes land. `CONTRIBUTING.md:159,314` calls for guide updates with the visible change and before-and-after captures. A final-only pass loses that baseline. The Windows note also implies an ordinary push runs the installed smoke. `.github/workflows/release.yml` runs on version tags, matching PRs and manual dispatch. It watches the old onboarding directory but omits the Settings directory that will own capture.

Put matching guide changes and before/after evidence with each visible item. Keep the final cross-screen walkthrough and require blocking issues resolved and rechecked before closure. Have the Settings item move the release workflow's path coverage with the controls and state which Windows run remains unproven. No release tag is needed for this review.
