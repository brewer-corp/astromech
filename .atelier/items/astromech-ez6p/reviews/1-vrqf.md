---
schema: atelier.review
schema_version: 3
round: 1
commit: 0148bd1b9cc17b9a9b5e3b4875a6f19b31d0065b
reviewers:
- thread:delegated-task:command%3Amcp%3A803bff83-e179-456b-bd0c-7bb99c41ca76%3Adelegate-task%3A46161a64-d9c2-4418-81b2-5d6411d69234
model: null
verdict: conditional
created_at: 2026-12-26T05:33:20.648Z
---

## Summary

Checked the diff (`main...0148bd1b9cc17b9a9b5e3b4875a6f19b31d0065b`) across Rust (`crates/astromech-engineering/src/fleet.rs`, `tests/swaps.rs`), TypeScript bindings and logic (`app/src/lib/engineering.ts`, `app/src/lib/moduleCatalog.ts`, `app/src/modules/engineering/plan.svelte.ts`), Svelte UI (`View.svelte`, `Loadout.svelte`, `Engineer.svelte`, `ModulePicker.svelte`, `Stats.svelte`, `Build.svelte`, `Hexes.svelte`), tests, `DESIGN.md`, `docs/guide/ships.md`, and the revision-6 before/after screenshots at 875x971, 1920x1080, and 3840x2160.

Audited `moduleCatalog.ts` against `data/catalog/ships.json`, `data/catalog/outfitting.json`, and `data/catalog/engineering.json` for duplicate keys, bulkhead suffixes, and slot compatibility. Verified all checks locally: `pnpm lint`, `pnpm check`, `python3 scripts/check-guide.py`, `python3 scripts/check-deps.py`, `python3 scripts/check-dist.py app/dist`, `tsc -p journeys`, `cargo test -p astromech-engineering --locked`, `cargo test -p astromech-core --lib bindings --locked`, `cargo test -p astromech-app --test preview_fixtures --locked`, Vitest (`src/lib/engineering.test.ts`, `src/lib/moduleCatalog.test.ts`, `src/modules/engineering/`, `src/tabrows.browser.test.ts`, `src/App.browser.test.ts`, and `src/lib/ui/*` browser tests: 271 passed), and `node --test journeys/window-state.journey.ts`. Did not run the full workspace test suite or test live Windows Electron/HUD integration.

Every Done when item holds, including `Hexes.svelte` taking `onpick` to keep one shared hexagon component per `DESIGN.md`. One concrete UI/core mismatch on gone stored modules needs a small fix before merging.

### Sizing

- **Complexity:** high. Introduces multi-loadout state (`ShipBuilds`), inline engineering and module-swapping workshops, `moduleCatalog.ts` slot filtering, a serialized `Ship.slots` contract, and monotonic `shopping_set` synchronization across 56 files.
- **Value:** high. Delivers the core Fleet ship workflow required by the mission outcome: read-only Fitted ground truth, persistent named loadouts, inline direct-manipulation engineering, real Rust-backed module swaps/strips, and unified Coriolis telemetry.
- **Risk of merging it:** low. Failures are visible in the window, legacy single-plan entries migrate transparently without data loss, and the change is clean to revert.

The value justifies the scope; no shrink or rejection is needed.

## Finding 1: Important: Gone stored module still renders its old engineering and locks out lower grades

Recommendation: fix now

In `app/src/modules/engineering/plan.svelte.ts` (`arriving` and `baysOf`, lines 69 to 89), when a loadout swaps a slot to an engineered stored module and that stored copy later disappears (sold, fitted on another ship, or claimed by another slot), the core (`crates/astromech-engineering/src/plan.rs:376-379`) returns `SwapStatus { state: "buy", stored: null, note: "That stored module is gone or already used; counted as a new one." }` and computes costs and stats from an unengineered new module.

`Loadout.svelte` correctly shows `Buy`, the `Find to buy` link, and the core's note. However, `baysOf` still passes `swap` (with its stale `swap.stored`) into `arriving()`, which ignores `status?.state` and attaches `swap.stored.blueprint` and `swap.stored.grade` as the bay's `engineering`. As a result:

1. The card still draws orange fitted hexagons and the old blueprint right next to `Buy` and "counted as a new one".
2. In `Engineer.svelte` (line 48), `from={fitted ? (e?.grade ?? 1) : 1}` disables grades below the gone copy's grade, preventing the commander from planning lower grades on the replacement module and contradicting the cost breakdown underneath (which starts at G1).

**Required fix:** In `baysOf` / `arriving` (`app/src/modules/engineering/plan.svelte.ts`), only attach `swap.stored`'s engineering when `!status || status.state === "stored"` (omit it when `status.state === "buy"`). Add a test covering a gone stored engineered module (with `state: "buy"` and a note) verifying that its card shows no fitted engineering and its Engineering workshop enables grade 1.

## Finding 2: Useful: Loadout card hides a fitted experimental when a same-blueprint target clears `experimental`

Recommendation: defer
Dropped by mcp:launch:f902cb12a58b42d3864f56de813602c498df36df45062f180b12b169a77825c8: fixed in 3fbf023a before merge: plannedEngineering follows the core and is pinned by planned-modules.json

In `app/src/modules/engineering/Loadout.svelte` (line 86), `work()` computes `const x = t ? t.experimental : (e?.experimental ?? null)`. When a module already has an experimental and a target on the same blueprint has `experimental: null` (for instance, after clicking the fitted experimental chip off, or from a legacy saved plan without an experimental field), the card drops the experimental from its second line.

In `crates/astromech-engineering/src/plan.rs` (`planned_modules`, lines 322 to 326), the core keeps the fitted experimental whenever `t.experimental` is `None` on the same blueprint, matching the game's rule. Using `const x = t ? (t.experimental ?? (same ? (e?.experimental ?? null) : null)) : (e?.experimental ?? null)` would keep the card aligned with the core's planned stats.
