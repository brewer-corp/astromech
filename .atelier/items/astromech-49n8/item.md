---
schema: atelier.item
schema_version: 3
id: astromech-49n8
title: Each material picked up makes the core reread every journal while a loadout is active
status: open
mission: null
labels: []
priority: high
blocked_by: []
implementers: []
ready: null
trivial: null
caused_by: null
created_at: 2026-12-26T07:57:15.583Z
---

## Goal

While a loadout is active, every material the commander picks up makes the core rebuild its
journal state by reading all the journals again. `astromech-iqnh`'s implementer measured it on
26 Dec 2026: about 2.3 seconds of CPU per pickup with 1,500 journals (153 MB) in a debug build.
It was so before mission `astromech-wrqb`, but then it took an open Engineering page to set it
off; since `astromech-12xl` the shared quest context (`app/src/lib/activeQuests.svelte.ts`)
follows the loadouts on every page, so it now happens all through play, beside Elite.

A pickup costs the core work in proportion to what changed, not to the size of the journal
folder.

## Ready for review

- [ ] The cause is named in the Report: which command or watcher rereads the journals, and why
  a materials-only change needs it today.
- [ ] A materials-only journal change updates the ledger and the `engineering_revision` the
  window asks about without rereading journals already read, proven by a Rust test that counts
  the reads (or the bytes read) for one appended `MaterialCollected` line.
- [ ] Measured again as `astromech-iqnh` did (headless core, 1,500 journals, two active
  loadouts, the window on `Now`): CPU per pickup before and after, in the Report.
- [ ] `cargo test --workspace`, the journeys and `python3 scripts/app_cost.py --checks-only`
  pass.

## Scope

In: the core's journal state and its engineering ledger, the commands the quest context calls
(`engineering_revision`, `engineering_plans`), and matching tests.

Out: changing what the quest context asks for or how often (settled in `astromech-iqnh`).
