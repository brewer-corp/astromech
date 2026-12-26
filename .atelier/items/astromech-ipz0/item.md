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

Two faults in the core's module names show on the Fleet ship view that `astromech-ez6p` rebuilt
(found by its implementer on 26 Dec 2026, not fixed there because both are outside that item):

- `data/catalog/engineering.json` names 22 standard modules after their pre-engineered variant,
  so a plain 5E Cargo Rack reads "Extended Cargo Rack".
- `ModuleInfo::display()` in `crates/astromech-engineering` never includes a weapon's mount
  (fixed, gimballed, turreted). The Fleet module cards work around it in the frontend.

A commander reads the same name for a module that the game's outfitting screen shows.

## Ready for review

- [ ] Each of the 22 standard modules carries its own name; a test lists the standard symbols
  that share a group with a pre-engineered variant and checks the name of each.
- [ ] `ModuleInfo::display()` (or a sibling the window uses) gives a weapon's mount, and the
  Fleet module cards drop their frontend workaround.
- [ ] `cargo test --workspace`, `pnpm --dir app check`, `pnpm --dir app test` and the journeys
  pass.

## Scope

In: `data/catalog/engineering.json` (and the script that builds it, if it is generated),
`crates/astromech-engineering/src/data.rs`, the Fleet module cards in
`app/src/modules/engineering/`, and matching tests.

Out: adding hull bay sizes or the modules `ships.json` has no figures for (size 8 standard
frame shift drive, some Mk II modules, pre-engineered variants), which the module picker lists
as disabled.
