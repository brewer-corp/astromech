---
schema: atelier.item
schema_version: 3
id: astromech-l7pn
title: "Keep what the window saves across app starts: its localStorage is lost when the core's port changes"
status: building
mission: astromech-p6lu
labels: []
priority: high
blocked_by: []
implementers:
- thread:delegated-task:command%3Amcp%3A15f3364d-4627-44db-bb99-7f6a17c8e764%3Adelegate-task%3Aimpl-astromech-l7pn-r1
ready: null
trivial: null
caused_by: null
created_at: 2026-12-25T09:10:46.609Z
---

## Goal

A commander's engineering plans, Odyssey picks and picked controller preset are still there
after the app restarts, once the window is the Electron shell.

The page keeps them in `localStorage`, which Chromium keeps per origin. The shell loads the page
from `http://127.0.0.1:<http_port>`, and the core takes a new port from the OS on every start
(`crates/astromech-core/src/http/mod.rs`), so each start of the app is a new origin with empty
storage. Under Tauri the origin never changed, so this is a regression that arrives with the
cutover (`astromech-0enr`). Nothing carries the Tauri window's storage over to the shell either,
so the first start after the update loses it whatever is done about the port.

What is kept there today:

- engineering plans, one per ship (`app/src/lib/engineering.ts`);
- Odyssey picks (`app/src/lib/odyssey.ts`);
- the picked controller preset (`app/src/lib/store.svelte.ts`);
- the Controller page's activity filter (`app/src/modules/controller/View.svelte`);
- whether the route's sidebar is collapsed (`app/src/modules/route/follow.svelte.ts`).

Two ways to fix it, found while building `astromech-g5ba`:

1. Keep this state in the core, which already keeps settings in its data folder, and have the
   page read and write it over the API. It also survives a cleared Chromium profile, and it is
   the only one of the two that can carry the Tauri window's saved state over, if the page hands
   what it has to the core in the last Tauri release.
2. Have the core remember its HTTP port and ask for it again on the next start. Smaller, but the
   port can be taken by then, and the state is lost that time.

## Ready for review

- [ ] Engineering plans, Odyssey picks and the picked controller preset made in the Electron
  window are there after the app is quit and started again, covered by a test that restarts the
  core.
- [ ] The item says what happens to state saved in the Tauri window before the cutover: carried
  over, or lost once and said so in the release notes.

## Scope

In: where the page's saved state lives and how it survives a restart of the core.

Out: the shell and its supervisor (`astromech-g5ba`), and the cutover itself (`astromech-0enr`).
