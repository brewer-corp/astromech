---
schema: atelier.item
schema_version: 3
id: astromech-045f
title: Support module swaps and strips in astromech-engineering and astromech-ship
status: approved
mission: astromech-wrqb
labels: []
priority: high
blocked_by: []
implementers:
- thread:delegated-task:command%3Amcp%3Aaf437703-d300-405e-849d-27ce191c35b9%3Adelegate-task%3Ac038a558-3733-4612-826a-3ca3dd660b94
ready: null
trivial: null
caused_by: null
created_at: 2026-12-26T03:25:57.090Z
---

## Goal

Extend `astromech-engineering`, `astromech-ship`, and `astromech-api` so a `Plan` can represent
module swaps (including server-resolved `StoredRef` hardware from `Fleet.stored_modules`) and
stripped/empty slots, expose all supported engineering module groups and canonical item-to-group
mappings, reconcile completed swaps against subsequent journal `Loadout`/`EngineerCraft` events,
and evaluate combined multi-ship inventory without double-spending surplus, while staying 100%
backwards compatible with legacy `Plan` JSON and existing TypeScript callers.

## Ready for review

- [x] `crates/astromech-engineering/src/fleet.rs` extends `Stored` with `storage_slot:
  Option<i64>`, `blueprint: Option<String>` (canonical blueprint id), and a deterministic
  `key: String` distinguishing identical stored copies; populates `Fleet.groups` for **all**
  supported engineering module groups (not only fitted fleet groups); and exposes canonical
  item-to-group resolution so swapping into a group absent from the fleet (e.g. Pulse Laser ->
  Beam Laser) still provides full blueprints and experimentals.
- [x] `crates/astromech-engineering/src/plan.rs` defines `StoredRef` and `ModuleSwap` (`slot`,
  `item: Option<String>`, `stored: Option<StoredRef>`) and adds
  `#[serde(default)] #[ts(optional)] pub swaps: Vec<ModuleSwap>` to `Plan`. Legacy `Plan` JSON
  without `swaps` deserializes unchanged, and existing TS callers/fixtures without `swaps`
  continue to typecheck.
- [x] Swap application and reconciliation (`planned_modules`, `cost_target`, `evaluate`,
  `trip::plan_trip`, and `crates/astromech-api/src/lookups.rs:461`):
  - Resolves `swap.stored` server-side against `fleet.stored_modules` (treating stored roll
    quality as full `1.0` for stats, charging `grade + 1..=target.grade`, charging requested
    `experimental` because stored experimental is unknown, and flagging the estimate in
    `TargetCost.note`).
  - Reconciles against the journal's fitted slot: once the requested `item` is fitted (and no
    distinct unequipped stored copy remains), the swap is satisfied so actual `Loadout` /
    `EngineerCraft` progress is preserved (never wiped back to G1); pending strips remove the
    slot and skip target costs cleanly; unknown slots, duplicate slot entries (last wins), and
    oversized items are handled deterministically without panicking.
  - `engineering_trip` (`lookups.rs:461` -> `trip.rs:83,128`) uses the effective swapped module
    name and new engineering group for stop jobs and eligible engineers.
- [x] `astromech_ship::compare` (and `engineering_stats` in `crates/astromech-api/src/commands.rs`)
  evaluates `planned` stats with reconciled `plan.swaps` applied.
- [x] `astromech_engineering::evaluate_many` + `engineering_plans` command sums recipe material
  needs across multiple active ship plans first, reserves inventory **once**, and runs
  `trade_surplus` + `farm_route` on the combined remainder so two active ships never
  double-spend inventory or surplus.
- [x] Unit tests in `astromech-engineering` and `astromech-ship` prove:
  1. Legacy `Plan` JSON without `swaps` deserializes and evaluates identically.
  2. Reference-loadout equivalence: `compare` on a ship with slot S swapped to Y equals
     `stats` on a journal loadout with Y actually fitted in S (using `coriolis.rs` fixtures),
     and similarly for a strip against a loadout omitting S.
  3. All five real bulkhead suffixes on a known hull (`_armour_grade1..3`, `_armour_mirrored`,
     `_armour_reactive`) resolve and update armour/resistance stats accurately, while an
     unsupported/empty-symbol item reports cleanly via `unresolved`.
  4. Swapping to a module group absent from the fleet (e.g., Beam Laser) produces valid
     `Fleet.groups` choices, `engineering_plan` costs, and `engineering_trip` stops/jobs.
  5. Recorded `StoredModule` end-to-end selection and evaluation continues from stored grade
     with estimate note; post-fit `Loadout` + `EngineerCraft` retires the swap and preserves
     crafted progress.
  6. Combined `evaluate_many` across two ships sharing a material and a trade donor reserves
     inventory once without double-spending.
- [x] `ts-rs` bindings under `app/src/lib/api/types/` are regenerated (`Plan.ts`,
  `ModuleSwap.ts`, `StoredRef.ts`, `Stored.ts`, `CombinedPlanResult.ts`),
  `crates/astromech-app/tests/every_window_command.rs` covers `engineering_plans` and a plan
  with `swaps`, and `app/src/preview/shell.ts` updates `samePlan` to compare `swaps` and handles
  `engineering_plans` without throwing.
- [x] `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`,
  `cargo test --workspace`, `python3 scripts/check-deps.py`, `cargo deny check`, and
  `pnpm --dir app check` pass.

## Scope

In: `crates/astromech-engineering/src/{fleet,plan,trip,lib}.rs`,
`crates/astromech-ship/src/lib.rs`, `crates/astromech-api/src/{commands,lookups}.rs`,
`crates/astromech-app/tests/every_window_command.rs` (engineering section around line 368),
generated `app/src/lib/api/types/*`, and `app/src/preview/shell.ts` (`samePlan` and
`engineering_plans` preview handling).

Out: regenerating empty unequipped hull bay templates in `data/catalog/ships.json` from an
external `EDCD/coriolis-data` clone, and Fleet UI changes (`astromech-ez6p`).

## Report

A build plan can now swap modules (new, or a copy in storage) and empty slots, and costs, stats and
the engineer trip are all worked out on the ship with that done. `engineering_plans` costs several
ships' plans against one inventory. No page uses either yet (`astromech-ez6p`, `astromech-12xl`).

**For the lead**

- `savedPlan` in `app/src/lib/engineering.ts` still drops `swaps` when it reads a saved plan.
  Nothing on `main` saves any yet; `astromech-ez6p` has to carry them when it rewrites that store.
- The journal leaves an emptied slot out of `Loadout`, so its row disappears from `Ship.modules`.
  The core remembers the slot and accepts a swap into it, but does not send the list to the window.
  If `astromech-ez6p` should show such a slot, expose `Ship.slots`.

**How it works**

- `refit` in `plan.rs` is the one place swaps are applied and reconciled. `evaluate`,
  `evaluate_many` and `astromech_ship::compare` use it. `plan_trip` no longer takes the ship: the
  module name and group come from `TargetCost`, so it cannot read the old module.
- `PlanResult.swaps` says where each swap stands (`buy`, `stored`, `strip`, `done`, `ignored`) with
  a note, so the quests can list only what is still to do.
- `CombinedPlanResult` has the shared materials, trades and farming, each ship's own costs, swaps
  and `shopping` list (in the form `shopping_set` takes), and `not_in_fleet` for plans of ships
  that are gone. A stored module two plans name goes to the first.
- `Fleet.module_groups` maps each module symbol that can be engineered to its group.

**Choices to check**

- When the same module model is already fitted, a copy found by its `StorageSlot` counts as still to
  fit. One that only looks the same (slot gone, or stored since the last `StoredModules`) counts as
  done if the fitted module has at least its engineering, so crafted grades are never wiped.
- Core and military slots don't name their size and there is no hull bay data, so an oversize
  module there is not caught, except in life support and sensors, which are always full size. The
  deferred `ships.json` bay templates would supply the sizes.
- A module that is the wrong kind for the slot, or another hull's armour, is ignored with a note,
  like an oversized one.

**Different from the item's text**

- ts-rs refuses `#[ts(optional)]` on a `Vec`. `skip_serializing_if` gives the same
  `swaps?: Array<ModuleSwap>`.
- `samePlan` is in `app/src/lib/engineering.ts`, not `preview/shell.ts`, so it changed there.
- Also touched outside Scope: `data.rs` (module class and blueprint id lookups);
  `modules/engineering/palette.ts` with a line in `palette.test.ts` (with every group in the fleet,
  Find would have offered blueprints for modules no ship has); `preview_fixtures.rs` and the three
  fixtures holding a fleet, regenerated from the core (about 8,900 generated lines).

**Checks**, all on this machine: `cargo fmt --all -- --check`; `cargo clippy --workspace
--all-targets --locked -- -D warnings`; `cargo test --workspace --locked` (1501 passed, 0 failed, 3
ignored); `check-deps.py`; `cargo deny check`; `check-guide.py`; `pnpm --dir app check` (0 errors),
`lint` and `test` (932 passed). The new tests are `crates/astromech-engineering/tests/swaps.rs` and
the last three in `crates/astromech-ship/tests/coriolis.rs`. Not run: the Windows-only features and
the journeys, which the item doesn't list.

### Responses

- 1-4ei0.1: fixed in 35c21876a0f46e05ec98bc160b1a56b4557012b3
