---
schema: atelier.item
schema_version: 3
id: astromech-iqnh
title: Final multi-resolution UI verification, CI check, and fresh-agent usability walkthrough
status: approved
mission: astromech-wrqb
labels: []
priority: medium
blocked_by:
- astromech-a652
- astromech-12xl
implementers:
- thread:delegated-task:command%3Amcp%3A2aed509e-f003-4f7a-a617-8f101ffe90a9%3Adelegate-task%3A586fa1cc-141e-446c-ad4a-09275fefcf47
ready: null
trivial: null
caused_by: null
created_at: 2026-12-26T03:26:21.602Z
---

## Goal

Run the end-to-end verification pass across the assembled UI overhaul before closing
`astromech-wrqb`: confirm guide consistency and full Rust + frontend + journey suites at HEAD,
verify Windows CI green on `main`, capture multi-resolution screenshots including Sumeet's
3840x2160 desktop window and 875x971 Fold inner display at 100% and 130% scale, and complete a
fresh-agent goal-only usability walkthrough with every blocking issue fixed and rechecked.

## Ready for review

*(Refined by the lead after `astromech-12xl` landed at `0a75affc`; reasons in the mission's
`notes.md`.)*

- [x] What the lead carried here from the earlier items, each checked in the running app and
  either fixed or answered in the Report with what was seen:
  - At `875x971` the Fleet module cards stopped about 200 px short of the window's right edge
    (`docs/design/revision-6/ship-swap-875x971-after.png`); a page uses the width it has.
  - `Engineering > Materials` still shows a raw UTC stamp ("journal snapshot
    2026-10-14T13:30:03Z"); find every raw ISO time left on a page and show it the way the
    rest of the app now does.
  - The shared quest context (`app/src/lib/activeQuests.svelte.ts`) asks the core for
    `engineering_plans`, the fleet and the engineers once a second on every page while a
    loadout is active. Measure it on the real headless core with two active loadouts and the
    window left on `Now`: requests per second, and the core's CPU over a minute against the
    same minute with no active loadout. If the core spends more than a few percent of one CPU
    on it, stop asking when nothing changed (one cheap change signal, then the three reads)
    and measure again. `python3 scripts/app_cost.py --checks-only` still passes.
  - With an inspector drawer open at `875x971` and `1100x700`, the drawer covers part of the
    grid by design. Confirm the covered item can still be reached (scroll or close) and that
    nothing is clipped without a way to it.

- [x] `python3 scripts/check-guide.py` passes with zero broken links and `docs/guide/` +
  `docs/V1-DESIGN.md` + `DESIGN.md` are fully consistent with the shipped UI.
- [x] Full verification suite passes cleanly at HEAD: `cargo fmt --all -- --check`,
  `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`,
  `python3 scripts/check-deps.py`, `cargo deny check`, `pnpm --dir app lint`,
  `pnpm --dir app check`, `pnpm --dir app build`, `python3 scripts/check-dist.py`,
  `pnpm --dir app test`, `pnpm --dir app exec tsc -p journeys`, and
  `node --test 'app/journeys/*.journey.ts'`.
- [x] `gh run list --branch main` confirms the latest Windows CI job (including shell e2e and
  `app_cost.py --checks-only`) is green on the pushed changes.
- [x] Screenshots across key screens (`Now`, `Station`, `Fleet` Fitted + Loadout workshop +
  Swap module, `Materials`, `Material Traders`, `Outfitting`, `Engineers`, `Settings`) at
  `1100x700`, `1920x1080`, `3840x2160`, and `875x971` (at both `100%` and `130%` text size)
  confirm zero clipping, zero sideways scroll, zero crushed grids, readable text, and rendered
  ship icons/silhouettes.
- [x] `scripts/onboarding_smoke.py` passes live on Windows on the assembled `main`: the lead
  dispatches `gh workflow run release.yml --ref main` and records the run in the mission's
  Result (the run on `astromech-a652`'s branch predates the Fleet and quest items).
- [x] A fresh agent given only player goals (without the mission brief or source code) walks
  through the rendered app and reports what each screen is for and where it got stuck; every
  blocking confusion or dead end is fixed and rechecked by a fresh reader before this item
  submits. The lead starts that agent and passes its findings to this item's implementer,
  who gives the lead the command that serves the app on the real headless core with a
  sample world first.

## Scope

In: final `docs/guide/` / `DESIGN.md` consistency audit, full repository verification,
`gh run list --branch main` check, multi-resolution screenshot sweep, and fresh-agent
usability walkthrough + fixes for any blocking finding.

Out: cutting a GitHub release tag or hardware-only real-mic / real-Elite checks (explicitly
listed in `mission.md` under `not-proven-at-close`).

## Report

The sweep found three layout faults and two raw or unlocalised dates, now fixed, and the quest check on every
page costs the core less than half of what it did. The walkthrough's eight real findings are fixed too. One change drops
something: a stored ship whose station has no name in the kept journals has no Spansh station link (E).

### What the lead carried here

- **Fleet stopped about 200 px short at 875x971.** Fixed. The page and the loadout columns were capped at 40 rem
  in one-column windows; they now take the width. It also happened at 1100x700.
- **Raw UTC stamp on Materials.** Fixed: it reads "journal snapshot Today, 9:30 AM". I opened every page in the
  navigation in every sample world, and this was the only raw ISO time. Presets showed its backup and file times
  as "2026-12-26 01:40", so those now read like the rest of the app. Two dates stay as they were: Powerplay's
  "Ends Thursday 07:00 UTC", which is how the game tells it, and the date of the suit data.
- **The once-a-second quest check.** Changed to one cheap question, "has the journal state been rebuilt?"
  (`engineering_revision`), and the three reads only when it has. Measured on a debug build of the headless core
  with 1,500 journals (153 MB), the window on `Now`, 60 seconds each, old and new side by side:

  | | Requests per second | Core, share of one CPU |
  |---|---|---|
  | No active loadout | 2.34 | about 1.5% |
  | Two active loadouts, before | 5.34 | 6.30% |
  | Two active loadouts, now | 3.34 | 2.90% |

  With a small journal, two loadouts took 1.27% before the change.
- **Items under an open drawer.** Fixed, after the lead's ruling below: the drawer covered the very item it
  described. That item now slides clear of it. Escape and × close the drawer, which uncovers the rest.

### The walkthrough's findings

A fresh agent tried ten player goals and managed nine. The recheck by a fresh reader comes after this submit, as the
lead asked; everything below was seen fixed in the running app.

- **A. Empty box on Docked Station.** Real. With no facts the section now says "The journal gave no faction,
  government, economy or landing pads for this station." No other framed panel in the mission's pages can be empty.
- **B. Quest counts.** Real, two faults. The head counted the loadout's changes over a list of lines; it now counts the
  lines ("6 to do"), and the changes made are the bar and the count's tip. Fleet counted the loadout alone and called
  the result "short"; an active loadout there now shows Now's own lines, from the same answer ("Collect 10
  materials · Trade for 6 materials · Visit 2 engineers"). One that isn't active still counts alone. One material can
  be in both counts because part of it is collected and part traded for; the guide says so. Pinned by a test that
  draws both pages from the recorded quests.
- **C. "+1" against four marks.** Real. I changed Settings, not the cue: calibration reads "Not calibrated
  (recommended)" and the keybindings check has no "!" unless the bindings can't be read, since voice works without
  either. Making the cue count them would have kept "Finish setup" in the tray for advice. A folder, microphone or
  update that is broken still shows a "!" the cue doesn't count. A test holds the marked rows to the cue's list.
- **D. Engineers the loadouts need.** Real. Each one a trip stops at has a steel-blue "For Long Way Round" on its
  node, one for each ship, and the drawer lists the work under "For your loadouts" with a link to the loadout.
- **E. Station link with no name.** Real. The journal gives a stored ship's station only as a number, so the core
  now remembers the name of every station docked at. The header says "stored at Jameson Memorial" with its links, then
  the system with its own. With no name kept there is no station link, so a ship whose station isn't in the kept
  journals loses the Spansh link it had.
- **F. Names cut on tiles at 875x971.** Real. Names take two lines, in a tile 2 px taller. One name of all the
  materials is still cut there, "Exceptional Scrambled Emission Data", which needs three; the drawer has it whole.
- **G. Quest cards cut their lists.** Real. Lists wrap and are never cut, and cards start at 40 rem wide, not 30.
- **H. Small ones.**
  - *Jump range:* both figures are the maximum with one jump's fuel and no cargo. The status bar's is the game's
    own, from the last `Loadout`; Fleet's was worked out from the modules. They differ here because the sample
    world's 32.5 is made up. In play they part only after an engineering roll, until the ship re-docks. Fitted now
    shows the game's figure too, and after a roll its own, with a tip that says why the bar differs.
  - *Population:* the core read a missing population as 0. It now says "population unknown", and "uninhabited" only
    for a real 0.
  - *Journal stamp:* already fixed above.
  - *"Nothing matches":* its line spacing is normal.
- **I. Tooltips on icon buttons.** A false reading. I hovered every button in the top bar at 875x971: each one that
  shows only an icon has an accessible name and shows its tip, the idle route icon too ("Show the route", tip
  "No route").
- **The drawer over the page** stays, by the lead's ruling. The selected item failed the test at 875x971 and 1100x700,
  so the content now slides left just far enough to clear it and goes back on closing (`Split.svelte`, with a test).
  The drawer does read as lying over the page: a lighter surface with an orange line down its open edge.

### The second walkthrough

A fresh reader went over `6ba92491` and left four groups of points. I checked each in the code and the running app.

- **Fleet told a shorter story than Now.** Real. Fleet listed only materials and engineers. Its line now has the
  module changes too, in the same words and from the same function (`left` in `app/src/lib/quests.ts`): "Buy 2F
  Multi-Cannon (gimballed) · Fit 5A Frame Shift Drive from storage · Empty Utility 1 · Collect 10 materials · Trade
  for 6 materials · Visit 2 engineers". A loadout that isn't active says all of its own work the same way.
- **Jump range read three ways.** Real, with three causes:
  - *Our maximum was not the game's.* It counted the fuel in the reservoir, as Coriolis does; the game's
    `MaxJumpRange` leaves it out. Against 14 real `Loadout` events from public repositories ours was 0.01 to 0.08 ly
    low, and now equals the game's to four decimals. A fifteenth, from 2018, contradicts its own figures and was left
    out. Two of the 14 are fixtures now, from repositories licensed MIT and WTFPL, stripped of names, idents and values.
  - *The route form had a formula of its own.* It ignored the size of the tank, so a drive that can burn more than
    the tank holds was promised too much: 13.68 ly with a 2 t tank, where the truth is 11.15. All ranges now come
    from one set of functions in `crates/astromech-ship/src/lib.rs`.
  - *The sample ships were impossible.* They had no fuel tank, hence 0.00 ly, and an invented `MaxJumpRange`. The
    sample Krait and Anaconda now have every core module and the mass and range the game would write for them.

  Now Fitted and the status bar say 27.2 ly, and the loadout says 33.2 with +6.0. Compare says 27.24 and 33.20. With
  a full tank Fleet and the route form both say 25.99. This replaces what H says above about 32.5.
- **The setup cue has no tooltip.** A false reading. The tip was there at `6ba92491`; it opens after 550 ms, like
  every tip, and the screenshot was taken sooner. It reads "push-to-talk not set, speech models not downloaded".
- **Two "No route" tips at once.** A false reading. One is the tip. The other is the hidden description a screen
  reader reads (`aria-describedby`), which is never on screen.
- **A quest's ship name** is now a link to that loadout. The status bar's station name stays plain, because none of
  the bar's other places, ships or figures is a link.
- **"Exceptional Scrambled Emission Data" cut at 875x971.** Real. A material name that is cut now shows whole in a
  tip, and only while it is cut: one tile at 875x971, none at 1920x1080.

I also found that 22 plain modules had the name of a rare variant: every size 5 and 6 cargo rack was "Extended Cargo
Rack". `scripts/gen-engineering.py` let the variant's row win; it no longer does, and the catalog is regenerated.

`DESIGN.md`'s Inspector drawer section describes the slide and when it is worked out again. All 88 captures were
retaken.

### The third walkthrough

A fresh reader went over `940dca31` at three sizes. These were fixed after the approval, as the lead spelled out:

- **A ship's quest card gave amounts for every ship.** "10 Datamined Wake Exceptions" stood on both cards, for 10 in
  all. The Collect line now names the materials only; Materials has the amounts, counted once.
- **"Unlock an engineer for Lightweight G1 → G4" named no module.** It now reads "Sensors: Lightweight G1 → G4".
- **The loadout's name on a quest** is in the same link as the ship's.
- **Docked Station's section rules ran to the window's edge** at 3840x2160. The page is now as wide as its content.
  It also said "1 outfitting files".

The `now` and `station` captures were retaken.

### The upgrade smoke that failed once (release run 51910024927)

The script was wrong, not the app. The core says the window is `open` from the moment it starts the shell process,
as `Supervisor::window` in `crates/astromech-core/src/window.rs` documents, and Electron makes the window a little
later. The Settings routes hid this because they wait for the page to be `settings`, which only a window can report.
The Start-menu route names no page, so it looked for the window at once.

`scripts/upgrade_smoke.py` now waits for the visible window in `close_window`, and `window_open` checks that it is
on screen, which no route proved before. `close_window` in `scripts/onboarding_smoke.py` had the same single look,
behind a fixed 3 second sleep, and waits too. `scripts/app_cost.py` already waited. With a stand-in core that says
`open` two seconds before the window exists, the old script fails with the same message and the new one closes it.
On Windows this is proven only by the next release run.

### The sweep

88 captures in `docs/design/revision-6/final/`: eleven views, four sizes, two text sizes, from the built page on the
real headless core. Each was checked by script for sideways scroll, clipped or tiny text, raw dates and missing
pictures, and looked at. Besides Fleet's width it found, both fixed:

- **Engineers scrolled sideways** at 875x971 and 130%. The tree now shrinks to the page.
- **A long microphone name was cut mid-letter** in Settings at 875x971 and 130%. Dropdowns now end it in "…".

All 88 were taken again after each walkthrough's fixes.

### Documentation

I read `docs/guide/`, `DESIGN.md` and `docs/V1-DESIGN.md` against the app. The guide still sent people to a "build
planner" and "build plan" that are gone, called the Mining Run page "Mining" and described an old Help link;
`DESIGN.md` still listed steel-blue as to come; `docs/V1-DESIGN.md` said the window opens on My controller. All fixed.

### Checks

| Check | Result |
|---|---|
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0 |
| `cargo test --workspace` | 1507 passed, 0 failed, 3 ignored |
| `python3 scripts/check-deps.py` | dependency rules OK (35 workspace crates, 809 packages, no Tauri) |
| `cargo deny check` | advisories ok, bans ok, licenses ok, sources ok |
| `pnpm --dir app lint` | exit 0 |
| `pnpm --dir app check` | 1033 files, 0 errors, 0 warnings |
| `pnpm --dir app build` | built |
| `python3 scripts/check-dist.py` | 101 files, no browser preview or dev bridge |
| `pnpm --dir app test` | 113 files, 1024 passed |
| `pnpm --dir app exec tsc -p journeys` | exit 0 |
| `node --test 'app/journeys/*.journey.ts'` | 10 tests, 10 pass, 0 fail |
| `python3 scripts/check-guide.py` | checked 23 guide pages: 0 problem(s) |
| Windows CI on `main` (`0a75affc`, the last code merge) | CI 51909873572 and App window cost 51909873565 green |
| Windows CI on this branch | CI 51916347831 and App window cost 51916348883 green on `271d1c80`, the last code commit of round 1; a new run on round 2's head is started at submit |
| `scripts/onboarding_smoke.py` on Windows | green in release run 51910024927 on `5117892a`, before this item's edit to it |

On `buildbot` the browser tests can fail at random with `ERR_INSUFFICIENT_RESOURCES`: `/tmp` has a quota per user and
other sessions' files had nearly filled it. With `TMPDIR` on the disk, four full runs of four passed.

### Left over

- **Every material you pick up makes the core read all your journals again** while a loadout is active: about 2.3
  seconds of CPU at 1,500 journals in a debug build. It was so before this item, but Now and every other page
  follow the quests now, so it no longer takes an open Engineering page to set it off. Worth an item of its own.
- **Docked Station says "Could not compare the market"** in alarm red when the commander has only not opened the
  market yet. It is a next step, not a failure.
- **The sample Asp's jump range still doesn't add up.** The worlds `journeys/plot`, `journeys/lookup-retry`,
  `preview/route`, `preview/sol`, `preview/sol-nov` and `every-command` give it a power plant, a drive and a tank
  only, so the route form says 36.48 ly there against a `MaxJumpRange` of 30.0 or 31.5. Real ships are not affected.
  Fixing it needs Spansh's route recorded again, because the recorded request asks for 36.48.

### Responses

- 1-rnoy.1: fixed in 004a42a687add84855c2fc4676b2b13b2279100e
