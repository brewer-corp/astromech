---
schema: atelier.item
schema_version: 3
id: astromech-ipz0
title: Standard modules are named after their pre-engineered variant, and weapon names lack their mount
status: open
mission: null
labels: []
priority: low
blocked_by: []
implementers: []
ready: null
trivial: null
caused_by: null
created_at: 2026-12-26T05:33:24.864Z
---

## Goal

`scripts/gen-engineering.py` named 22 standard modules after their pre-engineered variant (a
plain 5E Cargo Rack read "Extended Cargo Rack"). `astromech-iqnh` fixed the script and
regenerated `data/catalog/engineering.json` (`2302f2ad`), and `astromech-12xl` fixed weapon
names lacking their mount (`b478f216`). Nothing yet stops the next regeneration from bringing
the wrong names back.

A wrong standard module name fails a test before it reaches a commander.

## Ready for review

- [ ] A Rust test over the catalogue checks that no standard module carries a pre-engineered
  variant's name: it lists the symbols that share a group with such a variant and the name each
  must have, and fails on the catalogue as it was before `2302f2ad`.
- [ ] `cargo test --workspace` passes.

## Scope

In: one test in `crates/astromech-engineering`.

Out: adding hull bay sizes or the modules `ships.json` has no figures for (size 8 standard
frame shift drive, some Mk II modules, pre-engineered variants), which the module picker lists
as disabled.
