---
schema: atelier.review
schema_version: 3
round: 1
commit: e9281e5f432b10e2f18c5477ad5e63b15c39eecd
reviewers:
- thread:delegated-task:command%3Amcp%3A15f3364d-4627-44db-bb99-7f6a17c8e764%3Adelegate-task%3Areview-astromech-l7pn-r1
model: claude-fable-5-2
verdict: conditional
created_at: 2026-12-25T09:59:55.913Z
---

## Summary

- **Complexity:** medium. It adds one persisted file with a command pair in the core, a page-side cache with hydration and a write queue, moves five call sites onto it, and teaches the journey harness and world mode to restart a core on a kept folder.
- **Value:** high. The mission's outcome names this state as kept across restarts, and without the change every start of the Electron window shows empty plans, picks and preset.
- **Risk of merging it:** medium. It reaches commanders at the cutover, but a failure shows (a plan or preset is missing) and a revert undoes it; the file it writes holds nothing the core depends on.

The value is worth the size. The smaller option, remembering the HTTP port, loses the state whenever the port is taken or the Chromium profile is cleared, so I record no `Shrink:`.

The change does what the item asks. Both Ready for review lines hold. I approve on two conditions, neither in the code that keeps the state: the cutover item must carry the release-notes duty this item creates (Finding 1), and three sentences in the docs are now false (Finding 2).

What I checked, and how:

- Read the whole diff `main...e9281e5f432b` (44 files) against the Outcome, the Scope and both Ready for review lines, and read around it: `app/src/lib/core.ts` (`coreCall` never throws), `app/src/lib/scale.svelte.ts`, `app/src/lib/frame.svelte.ts` (the 2 s status poll), `crates/astromech-keybinds/src/{api,profile,edit}.rs`, `.atelier/items/astromech-0enr/item.md` and the mission's `decisions.md`.
- Checked that a read of a key that is not there yet still updates when the key arrives. `getWindowState` asks `Object.hasOwn` on a `$state` object, and in the installed Svelte 5.57.2 that trap (`getOwnPropertyDescriptor` in `proxy.js`) calls `has`, which tracks the missing key. The journey's first Mining click on a fresh core shows the same thing in the built page.
- Built the reviewed commit in a detached checkout on Linux and ran:
  - `cargo test --locked -p astromech-core --lib ui_state`: 4 passed.
  - `cargo test --locked -p astromech-app --test world_mode --test every_window_command`: all passed, `window_state_survives_a_core_restart_on_a_new_http_port` among them.
  - `pnpm build`, then `node --test journeys/window-state.journey.ts` against the debug core: passed in 2 s. What it waits for after the restart (grade 4 planned, the Maverick at grade 2, the `Alt` preset, the Mining heading) differs from every default in its world, in a new browser context on a new port, so it cannot pass unless the core kept the state.
  - `pnpm lint` and `pnpm check`: 0 errors, 0 warnings.
  - The page tests the change touches, a file at a time: `windowState`, `controller/View`, `suits/View`, `engineering/Build`, `engineering/View`, `App`, `ui/emptystates` and `route/Sidebar` (115 tests, all passed).
- Wrote a throwaway browser test for Finding 3 and ran it (5 `binds.syncShown()` calls gave 5 full reloads). It is not in the branch.
- CI on `main` is green at `76df081e` (run 51764421427). The branch is not pushed, so no CI run covers it.

What I could not check:

- The report's `pnpm test` 929 of 929. On this machine today a whole-suite run does not finish cleanly: 12 of 102 files failed to load (`Failed to import test file src/test/setup.ts`, `Failed to fetch dynamically imported module`), with 747 tests run and none failing an assertion. The same 11 files fail to load, or hang, the same way on `main` at `76df081e` in all three runs I made there, so this is the machine and not the change. CI will be the first clean whole-suite run of this branch.
- Anything on Windows: the rename over `ui-state.json` on NTFS, and the state in the real Electron shell. The journey drives the same page over the same HTTP transport in Playwright's Chromium, not the shell's own binary.

Looked at and left alone: a commander's edit made after a failed first read of the state and before the next status poll writes that key's whole value over what the core holds. It needs `window_state` to fail on a core that has just served the page, so I do not file it.

## Finding 1: Important: nothing makes the cutover say the saved state is reset, so it can go out unannounced
Recommendation: fix now

The decision (Fork 7) is that plans, picks, the preset, the activity filter and the sidebar's fold are lost once at the cutover "and called out explicitly in the cutover release notes". Those notes do not exist yet. `astromech-0enr` writes them, and its item says nothing about it: `grep -n "release notes\|ui-state\|l7pn" .atelier/items/astromech-0enr/item.md` finds no line, and the only fork it cites is Fork 5. The duty is recorded in `decisions.md` and in this item's report, which the cutover's implementer has no reason to open.

The case: `astromech-0enr` ships with release notes that do not mention the reset. A commander updates from `v1.0.0-alpha.6` and finds every ship's engineering plan and their Odyssey picks gone, with nothing saying it was expected. That is the half of Ready for review line 2 this item can only promise ("lost once and said so in the release notes"), so the promise needs an owner.

The fix: `astromech-0enr` gets a Ready for review line of its own, such as "The cutover's release notes say that updating from a Tauri alpha resets saved engineering plans, Odyssey picks, the picked controller preset, the Controller activity filter and the route sidebar's fold once (`decisions.md` Fork 7)". Add it on this branch if Atelier takes an edit to another open item there; otherwise give the line to the mission's lead to add on `main` before this merges. Nothing in this item's code changes.

The same reset happens at the first release that carries this change, whichever it is. If a Tauri hotfix is cut from `main` before the cutover, its page reads the core and ignores what its own `localStorage` still holds. The decision says none is planned; if one is, the notes line belongs in it too.

## Finding 2: Important: the architecture and design docs now say the wrong thing about where this state lives
Recommendation: fix now

The diff touches no file under `docs/`. Three sentences describe what it changed, and each is now false or incomplete:

- `docs/ARCHITECTURE.md:1816` lists what the data folder holds (`astromech.sqlite`, `galaxy.db`, `history.sqlite`, ... and the window's `device-overrides.json`). `ui-state.json` is not in it, and neither command is named anywhere in the file.
- `docs/V1-DESIGN.md:192` says "Picks are kept in the window". They are kept by the core now.
- `docs/ARCHITECTURE.md:857` says "`--world` takes no other option but `--record-net` and the session's `--dry-run`, `--no-voice` and `--debug-input`". It now takes `--world-dir` as well. (It already took `--assets-dir`, which the sentence also leaves out.)

The case: the next agent to work on the cutover, a settings reset or a backup reads the data folder's list to learn what is there and misses the file that holds a commander's plans. `AGENTS.md` names `docs/ARCHITECTURE.md` as the map, and its entries are written as built.

The fix: add `ui-state.json` to the data folder's list with one sentence on what it holds and the two commands that read and write it (`window_state`, `set_window_state`, both `window`); change the V1-DESIGN sentence to say the core keeps the picks; add `--world-dir` (and `--assets-dir`) to the world-mode sentence with what a kept folder skips on a second start (the copy and the config write).

## Finding 3: Useful: a picked preset that fails to open is reloaded every two seconds
Recommendation: defer

`App.svelte` calls `hydrateWindowState().then((ok) => ok && binds.syncShown())` in the effect that runs on each status poll. Once the state has loaded, `hydrateWindowState()` answers `true` every time, so `syncShown()` runs every 2 s for as long as the window is open (`frame.svelte.ts:33`). It reloads whenever the view shown is not the preset wanted.

Those differ for good when the picked preset is listed but its view fails: `load()` sets `error` and leaves the old view in place. Each poll then calls `binds_state` and `binds_view` again and replaces `binds.state`, which redraws the Controls page. Before this change a failed load stayed failed until the commander did something.

Reproduced with a browser test on the reviewed commit: with `binds_view` failing for the picked preset, 5 `syncShown()` calls made 5 `binds_state` calls. It needs a `.binds` file that the list can read and the view cannot, or a path `Api::allowed` refuses, so it is rare; when it happens the core rescans the Bindings folder every 2 s.

The fix is to call `syncShown()` once, when a late hydration actually lands, the way `sized` settles the text size beside it, instead of on every poll.

## Finding 4: Useful: a write the core refuses is dropped with no trace on either side
Recommendation: defer

`setWindowState` awaits `coreCall("set_window_state", ...)` and ignores the reply, and the command's handler returns the error without logging it. The page keeps showing the choice, and it is gone at the next start. The report's "retry-on-failure" is true of hydration only; a write is tried once.

`ui_state::set` fails when the rename over `ui-state.json` fails, which on Windows happens when another process (an antivirus or a backup tool) holds the file open at that moment, and when a bound is hit (256 entries, with one entry per ship ever planned). The next edit to the same key writes its whole value again, so only the last edit before a quit is at risk. When a commander reports a plan that did not stick, nothing in `astromech-core.log` says why.

One log line in the handler when `set` fails would make that report answerable. Retrying the write in the page is not needed.
