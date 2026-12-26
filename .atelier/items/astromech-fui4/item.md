---
schema: atelier.item
schema_version: 3
id: astromech-fui4
title: The sample Asp's jump range does not add up in the route worlds
status: open
mission: null
labels: []
priority: low
blocked_by: []
implementers: []
ready: null
trivial: null
caused_by: null
created_at: 2026-12-26T08:39:28.378Z
---

## Goal

The sample Asp Explorer in the route worlds states a `MaxJumpRange` of 30.0 or 31.5 ly while
the route form works out 36.48 ly with a full tank from the same `Loadout`, which no real ship
can show (a full tank never jumps further than the maximum). `astromech-iqnh` made every range
come from one set of functions and matched them to real `Loadout` events, and its implementer
found this leftover on 26 Dec 2026: the sample ship's invented figures disagree with each
other. It touches `worlds/journeys/plot`, `worlds/journeys/lookup-retry`,
`worlds/preview/route`, `worlds/preview/sol`, `worlds/preview/sol-nov` and `every-command`, not
real ships.

The sample ships in every world state figures the game could have written for them.

## Ready for review

- [ ] The sample Asp's `Loadout` in those worlds has modules, masses, fuel and `MaxJumpRange`
  that agree with the ship crate's own calculation, as the Krait and Anaconda do since
  `astromech-iqnh`.
- [ ] Spansh's recorded route for those worlds is recorded again for the corrected range, not
  edited by hand, and the preview fixtures are refreshed with
  `ASTROMECH_UPDATE_FIXTURES=1 cargo test -p astromech-app --test preview_fixtures`.
- [ ] A test walks every world's last `Loadout` and fails when its `MaxJumpRange` differs from
  the calculated one by more than rounding, so an invented figure cannot come back.
- [ ] `cargo test --workspace`, `pnpm --dir app test` and the journeys pass.

## Scope

In: the worlds named above, their recorded network answers, the preview fixtures, and the new
test.

Out: the range formulas themselves (settled in `astromech-iqnh`).
