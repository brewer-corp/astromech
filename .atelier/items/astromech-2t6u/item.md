---
schema: atelier.item
schema_version: 3
id: astromech-2t6u
title: Make the Nav type class match DESIGN.md
status: in_review
mission: astromech-wrqb
labels: []
priority: medium
blocked_by: []
implementers:
- mcp:launch:f902cb12a58b42d3864f56de813602c498df36df45062f180b12b169a77825c8
ready: null
trivial: null
caused_by: null
created_at: 2026-12-26T09:07:22.962Z
---

## Goal

The mission's closing check found one place where `DESIGN.md` and `app/src/design/tokens.css`
disagree: `DESIGN.md` gives the Nav role 0.84 rem at weight 500 (the front matter and the
Hierarchy table), and `.type-nav` in `tokens.css` still said `--fs` (0.9 rem) at weight 400
from before revision 6. Nothing uses the class today (the top bar's domains set the same
values `DESIGN.md` gives), so no pixel changes, but the mission's first Success criterion is
that the two files match.

## Ready for review

- [x] `.type-nav` sets `--fs-s` and weight 500, as `DESIGN.md`'s Nav role and the top bar's
  `.domain` in `App.svelte` do.
- [x] `pnpm --dir app lint` and `pnpm --dir app check` pass.

## Scope

In: one line of `app/src/design/tokens.css`.

## Report

One line changed. No page names `.type-nav`, so nothing on screen changes; no capture.
`pnpm --dir app lint` exited 0 and `pnpm --dir app check` reported 0 errors and 0 warnings.
Merged without a review round: the closing verifier spelled the fix out and it sets two values
to what `DESIGN.md` already says.
