---
schema: atelier.item
schema_version: 3
id: astromech-ipz0
title: Standard modules are named after their pre-engineered variant, and weapon names lack their mount
status: open
mission: null
labels: []
priority: high
blocked_by: []
implementers: []
ready: null
trivial: null
caused_by: null
created_at: 2026-12-26T05:33:24.864Z
---

## Goal

`data/catalog/engineering.json` names 22 standard modules after their pre-engineered variant,
so a plain 5E Cargo Rack reads "Extended Cargo Rack" on the Fleet ship view and wherever else
the core's module name shows (found by `astromech-ez6p`'s implementer on 26 Dec 2026). A
commander reads the same name for a module that the game's outfitting screen shows.

The other fault first filed here, weapon names lacking their mount, was fixed in
`astromech-12xl` (`b478f216`).

## Ready for review

- [ ] Each of the 22 standard modules carries its own name; the fix is in
  `scripts/gen-engineering.py` and the catalogue is regenerated, and a test lists the standard
  symbols that share a group with a pre-engineered variant and checks the name of each.
- [ ] Swapped module cards on the Fleet ship view read the core's name and drop the window's
  own catalogue name (`astromech-ez6p` kept it only because the core's names were wrong).
- [ ] `cargo test --workspace`, `pnpm --dir app check`, `pnpm --dir app test` and the journeys
  pass.

## Scope

In: `scripts/gen-engineering.py`, `data/catalog/engineering.json`, the Fleet module cards in
`app/src/modules/engineering/`, regenerated preview fixtures, and matching tests.

Out: adding hull bay sizes or the modules `ships.json` has no figures for (size 8 standard
frame shift drive, some Mk II modules, pre-engineered variants), which the module picker lists
as disabled.
