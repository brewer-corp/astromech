---
schema: atelier.item
schema_version: 3
id: astromech-a652
title: Remove Setup wizard and upgrade Settings, Callouts, and Data Sharing with direct controls and toggles
status: in_review
mission: astromech-wrqb
labels: []
priority: high
blocked_by:
- astromech-r7l5
- astromech-brjl
implementers:
- thread:delegated-task:command%3Amcp%3A77dac41b-6e14-40b5-82b9-66eb6064ad1d%3Adelegate-task%3Aec69ce10-b0a8-44a5-a884-3fba4857ae10
ready: null
trivial: null
caused_by: null
created_at: 2026-12-26T03:26:10.576Z
---

## Goal

Remove the guided Setup / Onboarding wizard entirely so the window always opens directly on
`Now` with an actionable frame cue whenever `setup_needed` is non-empty, move every setup
control (Elite folders, press-to-bind PTT and kill switch, microphone selector + level check,
calibration dialog) directly into `Settings`, upgrade `Settings`, `Callouts` (preserving
`main`'s `In-flight corner popups` switch from `astromech-4kli`), and `Data Sharing` to
`<Toggle>` controls with localized/toast feedback and clean copy, update `scripts/onboarding_smoke.py`,
`.github/workflows/release.yml`, and docs, and verify the rewritten Windows smoke test live via
`workflow_dispatch`.

## Ready for review

*(Lead to refine checklist once `astromech-brjl` lands; must deliver the following toward the
mission Outcome:)*

- [x] `app/src/lib/onboarding/` wizard screens are removed (preserving reusable calibration
  dialog components), `App.svelte` opens directly on `Now` even when `status.onboarded === false`,
  and `#/setup` / `#/setup/*` resolve to `settings`. (`crates/astromech-core/src/tray.rs`
  `Id::Setup => "setup"` action id is NOT renamed because `astromech-hud` sends `"setup"` and
  `crates/astromech-app/src/tray.rs:139` already opens `"settings"`.)
- [x] From a fresh core where `status.setup_needed` is non-empty, the app frame (`StatusBar`)
  surfaces an actionable setup cue naming the first missing item whose single click opens
  `Settings`, verified by a browser test.
- [x] `Settings` configures Elite folders (`find_elite`, `set_folders`), PTT and kill switch
  (inline press-to-bind capture with clash warning), microphone dropdown + level check, and
  calibration directly in place with zero wizard redirects.
- [x] `Settings`, `Callouts` (including `In-flight corner popups`), and `Data Sharing` replace
  boolean `On`/`Off` button groups with `<Toggle>` switches (zero layout shift), fix the
  `"s quiet after it speaks"` cooldown wording, and use localized errors plus toast confirmations
  instead of far-away status text.
- [x] `scripts/onboarding_smoke.py`, `.github/workflows/release.yml` (replacing
  `app/src/lib/onboarding/**` path trigger with `app/src/modules/settings/**`), `CONTRIBUTING.md`,
  `DESIGN.md` (onboarding reference), `docs/V1-DESIGN.md` (direct Settings meeting the 5-minute
  first-run target), `docs/guide/`, and `app/journeys/harness.ts` are updated.
- [x] `pnpm --dir app lint`, `pnpm --dir app check`, `pnpm --dir app test`,
  `python3 scripts/check-guide.py`, and `node --test 'app/journeys/*.journey.ts'` pass; before/after
  captures of `Settings`/`Callouts`/`Data Sharing` are attached; and pushing the item branch and
  dispatching `gh workflow run release.yml --ref <branch>` verifies the rewritten
  `scripts/onboarding_smoke.py` live on Windows CI, with the run result recorded in the Report.

## Scope

In: deleting `app/src/lib/onboarding/*` wizard files, `app/src/App.svelte` (removing wizard
hijack + `#/setup*` redirect + `setup_needed` cue wiring), `app/src/lib/ui/StatusBar.svelte`
(setup cue), `app/src/modules/settings/*`, `app/src/modules/datasharing/*`,
`scripts/onboarding_smoke.py`, `.github/workflows/release.yml`, `CONTRIBUTING.md`,
`DESIGN.md` (onboarding line), `docs/V1-DESIGN.md`, matching `docs/guide/` pages,
`app/journeys/harness.ts`, and Settings/Callouts/DataSharing browser tests.

Out: renaming `Id::Setup` in `crates/astromech-core/src/tray.rs`, deleting backwards-compatible
`onboarding_done` / `onboarded` core API fields, and GPUI `crates/astromech-hud` layout changes.

## Report

A fresh install now opens on Now instead of a six-step wizard, and one click on "Setup: push-to-talk not
set" in the status bar opens Settings, where everything the wizard did has its own row. On the Windows
runner, a fresh install reached a verified "gear down" in 24.6 s this way, against the 5 minute budget
(machine time: nobody reading or speaking).

### Before and after

| Page | Before | After |
|---|---|---|
| Settings, 3840 x 2160 | [before](../../../docs/design/revision-6/settings-3840x2160-before.png) | [after](../../../docs/design/revision-6/settings-3840x2160-after.png) |
| Settings, 1920 x 1080 | [before](../../../docs/design/revision-6/settings-1920x1080-before.png) | [after](../../../docs/design/revision-6/settings-1920x1080-after.png) |
| Settings, 875 x 971 (Fold) | [before](../../../docs/design/revision-6/settings-875x971-before.png) | [after](../../../docs/design/revision-6/settings-875x971-after.png) |
| Callouts, 1920 x 1080 | [before](../../../docs/design/revision-6/callouts-1920x1080-before.png) | [after](../../../docs/design/revision-6/callouts-1920x1080-after.png) |
| Callouts, 875 x 971 | [before](../../../docs/design/revision-6/callouts-875x971-before.png) | [after](../../../docs/design/revision-6/callouts-875x971-after.png) |
| Data sharing, 1920 x 1080 | [before](../../../docs/design/revision-6/datasharing-1920x1080-before.png) | [after](../../../docs/design/revision-6/datasharing-1920x1080-after.png) |
| Data sharing, 875 x 971 | [before](../../../docs/design/revision-6/datasharing-875x971-before.png) | [after](../../../docs/design/revision-6/datasharing-875x971-after.png) |
| Fresh install, 1920 x 1080 | [before](../../../docs/design/revision-6/first-run-1920x1080-before.png) | [after](../../../docs/design/revision-6/first-run-1920x1080-after.png) |
| Fresh install, 875 x 971 | [before](../../../docs/design/revision-6/first-run-875x971-before.png) | [after](../../../docs/design/revision-6/first-run-875x971-after.png) |

New: [a button being bound](../../../docs/design/revision-6/settings-press-to-bind-1920x1080-after.png) in its row. All are the real
window in headless Chromium on the sample data. I also looked at Settings at 130 percent, 875 px wide.

### Where each part of the wizard went

| Wizard step | In Settings |
|---|---|
| Find Elite: both folders, paste a folder, game install, check again | Elite. The journal folder can be set too; the wizard only took the Bindings folder |
| Controllers: the list, the button limit, check again, last press | Controllers, with **Test** for the last press |
| Push-to-talk and kill switch: press to bind, clash and in-game use warnings | Voice, in the two rows themselves |
| Microphone: pick by name, not connected, level check | Microphone, Device |
| Calibration | Microphone, Calibration (the same dialog as before) |
| Health check: each fix, download the models, bind a key | Each row's own "!" and action; Elite, Keybindings, **Show** lists actions with **Bind a key** |

Three things have no direct replacement, and none is a control: the closing line "Ready. Start Elite, hold
push-to-talk and say gear down" (the cue going away is the sign now, and Getting started has the words),
the numbered order, and the wizard's own Help link (Settings' **?** opens the Settings guide).

### Worth a look before merging

- **The status bar's cue covers push-to-talk, the speech models and a broken config file only**, because
  that is what the core's `setup_needed` lists. A missing Elite folder, no microphone or an action with no
  keyboard key is marked in Settings but not in the status bar. The wizard walked past all of them.
- **The tray popover still says "Finish setup".** It opens Settings. Its wording is in `astromech-hud`,
  which is out of Scope.
- **"Colour" is now "Filter"** for Natural, Cockpit and Harsh, which are sounds. The config key is unchanged.
- **Push-to-talk is not asked for by a full-screen page any more**, so a new player can ignore it. The timed
  human run is astromech-we0f.

### Choices I made

- A change that took says so in a toast. A refused one leaves the control at the saved value with the
  reason under its row. `rowErrors.svelte.ts` holds these and announces the same error twice.
- `Rows.svelte` replaces the same row styles copied into five files.
- The core listens for key and stick presses only while a row is waiting for one.
- The wizard's test cases now run against Settings, except the step order and Skip. `SETUP_HELP` went with
  the wizard, so `scripts/check-guide.py` no longer asks for it.
- The window no longer calls `onboarding_done`; the core command stays, as the Scope says.

### Files outside the Scope list

- `lib/ui`: `Rows`, `RowError`, `rowErrors` (new), `Form`, `Input` (a short box with a unit), `Calibration`
  and `CalibrationDialog` (one unused option removed).
- `lib/logbook.ts` (`when` also takes a Date), `lib/help.ts`, a comment in `lib/binds.ts`.
- `preview/fakecore.ts`: the sample core now remembers autostart, pause and the journal folder.
- `README.md`, `docs/ARCHITECTURE.md`, `scripts/check-guide.py`, `.impeccable/design.json`, and the Settings
  row and Status bar sections of `DESIGN.md`, where they described the wizard.

### Checks

Run after merging `main` at `8ed55b25`, except the Windows run.

| Command | Result |
|---|---|
| `pnpm --dir app lint` | exit 0 |
| `pnpm --dir app check` | 1026 files, 0 errors, 0 warnings |
| `pnpm --dir app test` | 109 files, 993 tests passed |
| `pnpm --dir app build`, then `scripts/check-dist.py app/dist` | 103 files, no preview or dev bridge |
| `python3 scripts/check-guide.py` | 23 pages, 0 problems |
| `tsc -p journeys` | exit 0 |
| `node --test 'app/journeys/*.journey.ts'` | 9 passed, 0 failed, against a debug `astromech-core` |
| `gh workflow run release.yml --ref astromech-a652` | [run 51902150563](https://github.com/brewer-corp/astromech/actions/runs/51902150563): success. Installer and smoke test passed, upgrade job passed, GitHub Release skipped |

The Windows run was at `b648372c`, which has all of this item's code. Later commits add captures, a list of
them in `DESIGN.md`, and the merge of `main` (astromech-ez6p's Fleet pages); I did not run Windows again on
the merged code. This item changes no Rust, so I ran no Rust tests.
