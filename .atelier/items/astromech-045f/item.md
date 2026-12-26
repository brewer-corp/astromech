---
schema: atelier.item
schema_version: 3
id: astromech-045f
title: Support module swaps and strips in astromech-engineering and astromech-ship
status: open
mission: astromech-wrqb
labels: []
priority: high
blocked_by: []
implementers: []
ready: null
trivial: null
caused_by: null
created_at: 2026-12-26T03:25:57.090Z
---

## Goal

Extend `astromech-engineering` and `astromech-ship` so a `Plan` can represent module swaps
(including fitting from `Stored` hardware) and stripped/empty slots in addition to engineering
targets, giving `engineering_stats`, `engineering_plan`, and `engineering_trip` real Coriolis
numbers, material costs, and engineer routes for swapped loadouts while staying 100% backwards
compatible with legacy `Plan` JSON.

## Ready for review

- [ ] `crates/astromech-engineering/src/plan.rs` defines `ModuleSwap` (`slot: String`,
  `item: Option<String>` where `None` means stripped/empty, and optional
  `stored_engineering: Option<Applied>`) and adds `#[serde(default)] pub swaps: Vec<ModuleSwap>`
  to `Plan`. Existing serialized `Plan` JSON without `swaps` deserializes unchanged.
- [ ] `planned_modules` applies `swaps` before `targets`: stripped slots are removed from the
  effective module list; swapped slots replace `item`, clear journal `Modifiers`, and start
  unengineered unless `stored_engineering` carries applied state; engineering `targets` validate
  blueprint and experimental eligibility against the effective (swapped) module's group.
- [ ] `cost_target`, `evaluate`, and `trip` honour `swaps`: a target on a freshly swapped
  module calculates full costs from grade 1; a target on an engineered stored module continues
  from `stored_engineering`; a target on a stripped slot is skipped with zero cost.
- [ ] `astromech_ship::compare` (and `engineering_stats` in `crates/astromech-api/src/commands.rs`)
  evaluates `planned` stats with `plan.swaps` applied so swapping an FSD, shield generator,
  booster, bulkhead, or weapon or stripping a slot produces accurate Coriolis stat deltas.
- [ ] Unit tests in `astromech-engineering` and `astromech-ship` verify: (1) legacy `Plan` JSON
  without `swaps`, (2) swapping an FSD/bulkhead/utility changes Coriolis jump range/armour/mass
  as expected, (3) stripping a slot removes its mass/power draw and skips target costs, (4)
  targeting a freshly swapped module costs from grade 1 while a stored engineered module
  continues from its existing grade, and (5) `data/catalog/outfitting.json` symbols resolve
  cleanly against `data/catalog/ships.json` (or surface cleanly via `unresolved` without failing
  `compare`).
- [ ] `ts-rs` bindings under `app/src/lib/api/types/` are regenerated (`Plan.ts`, `ModuleSwap.ts`)
  and `app/src/preview/shell.ts` handles `Plan` payloads with `swaps` without throwing.
- [ ] `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`,
  `cargo test --workspace`, `python3 scripts/check-deps.py`, `cargo deny check`, and
  `pnpm --dir app check` pass.

## Scope

In: `crates/astromech-engineering/src/{plan,trip,lib}.rs`, `crates/astromech-ship/src/lib.rs`,
`crates/astromech-api/src/commands.rs`, `crates/astromech-app/tests/every_window_command.rs`,
generated `app/src/lib/api/types/*`, and `app/src/preview/shell.ts` compatibility for `swaps`.

Out: regenerating empty unequipped hull bay templates in `data/catalog/ships.json` from an
external `EDCD/coriolis-data` clone, and Fleet UI changes (`astromech-ez6p`).
