---
schema: atelier.item
schema_version: 3
id: astromech-7bo7
title: Fix the toast journey that astromech-r7l5 broke on main
status: in_review
mission: astromech-wrqb
labels: []
priority: high
blocked_by: []
implementers:
- thread:delegated-task:command%3Amcp%3Aaf437703-d300-405e-849d-27ce191c35b9%3Adelegate-task%3Acd64e3d6-9b1c-4172-8cb8-6dceec7c7e13
ready: null
trivial: null
caused_by: astromech-r7l5
created_at: 2026-12-26T04:42:43.378Z
---

## Goal

CI on `main` is green again, and the toast stack is a status region for assistive technology, as
it was before `astromech-r7l5` rewrote `Toasts.svelte`. The Linux job's `journeys` step failed on
`main` after that merge (run 51896000883): "the page's timers fire only on runFor" waited for a
`status` role that was no longer there.

## Ready for review

- [x] The cause is found by reproducing the failure on `main`'s tip, and the wrong side, component
  or journey, is the one that changes.
- [x] Every journey passes against a fresh build, with `app/journeys/` unchanged unless its locator
  is what is stale.
- [x] `pnpm --dir app lint`, `pnpm --dir app check`, `pnpm --dir app test` and
  `pnpm --dir app exec tsc -p journeys` pass.

## Scope

In: `app/src/lib/ui/Toasts.svelte`, or `app/journeys/harness.journey.ts` if its locator is stale.

Out: any other change to the toasts or the frame (`astromech-brjl` is building on `main` now).

## Report

The component was wrong, not the journey. When `astromech-r7l5` rewrote `Toasts.svelte`, the stack
kept `aria-live="polite"` but lost `role="status"`. The toast still showed and still went after its
8 s; the journey could not find it by role. No reason for dropping the role was recorded, so it was
an oversight. `aa938ae4` puts it back and leaves the journey alone.

The same line now says `aria-atomic="false"`. A status region is atomic by default, so without it a
screen reader is told to read the whole stack again each time a toast arrives or goes. This was not
tried with a real screen reader.

No new test: the journey is the regression test, and it failed before the fix. It got through
because `astromech-r7l5`'s checks did not include the journeys, although CONTRIBUTING.md's "Before
a PR" lists them.

| Check | Result |
|---|---|
| journeys on `main`'s tip, before the fix | 9 tests, 8 passed, 1 failed: the CI timeout |
| `node --test 'journeys/*.journey.ts'` in `app/`, after a fresh core and page build | 9 tests, 9 passed, 0 skipped |
| `pnpm --dir app lint` | exit 0 |
| `pnpm --dir app check` | `COMPLETED 1018 FILES 0 ERRORS 0 WARNINGS` |
| `pnpm --dir app test`, in two shards | 541 passed (541) and 400 passed (400) |
| `pnpm --dir app exec tsc -p journeys` | exit 0 |
| `python3 scripts/check-dist.py app/dist` | 97 files, no browser preview or dev bridge |

The Rust checks were not run: nothing under `crates/`, `worlds/` or `data/` changed.
