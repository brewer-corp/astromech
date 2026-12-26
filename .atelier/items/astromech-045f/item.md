---
schema: atelier.item
schema_version: 3
id: astromech-045f
title: Support module swaps and strips in astromech-engineering and astromech-ship
status: building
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

- [ ] `crates/astromech-engineering/src/fleet.rs` extends `Stored` with `storage_slot:
  Option<i64>`, `blueprint: Option<String>` (canonical blueprint id), and a deterministic
  `key: String` distinguishing identical stored copies; populates `Fleet.groups` for **all**
  supported engineering module groups (not only fitted fleet groups); and exposes canonical
  item-to-group resolution so swapping into a group absent from the fleet (e.g. Pulse Laser ->
  Beam Laser) still provides full blueprints and experimentals.
- [ ] `crates/astromech-engineering/src/plan.rs` defines `StoredRef` and `ModuleSwap` (`slot`,
  `item: Option<String>`, `stored: Option<StoredRef>`) and adds
  `#[serde(default)] #[ts(optional)] pub swaps: Vec<ModuleSwap>` to `Plan`. Legacy `Plan` JSON
  without `swaps` deserializes unchanged, and existing TS callers/fixtures without `swaps`
  continue to typecheck.
- [ ] Swap application and reconciliation (`planned_modules`, `cost_target`, `evaluate`,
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
- [ ] `astromech_ship::compare` (and `engineering_stats` in `crates/astromech-api/src/commands.rs`)
  evaluates `planned` stats with reconciled `plan.swaps` applied.
- [ ] `astromech_engineering::evaluate_many` + `engineering_plans` command sums recipe material
  needs across multiple active ship plans first, reserves inventory **once**, and runs
  `trade_surplus` + `farm_route` on the combined remainder so two active ships never
  double-spend inventory or surplus.
- [ ] Unit tests in `astromech-engineering` and `astromech-ship` prove:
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
- [ ] `ts-rs` bindings under `app/src/lib/api/types/` are regenerated (`Plan.ts`,
  `ModuleSwap.ts`, `StoredRef.ts`, `Stored.ts`, `CombinedPlanResult.ts`),
  `crates/astromech-app/tests/every_window_command.rs` covers `engineering_plans` and a plan
  with `swaps`, and `app/src/preview/shell.ts` updates `samePlan` to compare `swaps` and handles
  `engineering_plans` without throwing.
- [ ] `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`,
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
