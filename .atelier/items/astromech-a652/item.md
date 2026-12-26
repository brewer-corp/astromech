---
schema: atelier.item
schema_version: 3
id: astromech-a652
title: Remove Setup wizard and upgrade Settings, Callouts, and Data Sharing with direct controls and toggles
status: building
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

- [ ] `app/src/lib/onboarding/` wizard screens are removed (preserving reusable calibration
  dialog components), `App.svelte` opens directly on `Now` even when `status.onboarded === false`,
  and `#/setup` / `#/setup/*` resolve to `settings`. (`crates/astromech-core/src/tray.rs`
  `Id::Setup => "setup"` action id is NOT renamed because `astromech-hud` sends `"setup"` and
  `crates/astromech-app/src/tray.rs:139` already opens `"settings"`.)
- [ ] From a fresh core where `status.setup_needed` is non-empty, the app frame (`StatusBar`)
  surfaces an actionable setup cue naming the first missing item whose single click opens
  `Settings`, verified by a browser test.
- [ ] `Settings` configures Elite folders (`find_elite`, `set_folders`), PTT and kill switch
  (inline press-to-bind capture with clash warning), microphone dropdown + level check, and
  calibration directly in place with zero wizard redirects.
- [ ] `Settings`, `Callouts` (including `In-flight corner popups`), and `Data Sharing` replace
  boolean `On`/`Off` button groups with `<Toggle>` switches (zero layout shift), fix the
  `"s quiet after it speaks"` cooldown wording, and use localized errors plus toast confirmations
  instead of far-away status text.
- [ ] `scripts/onboarding_smoke.py`, `.github/workflows/release.yml` (replacing
  `app/src/lib/onboarding/**` path trigger with `app/src/modules/settings/**`), `CONTRIBUTING.md`,
  `DESIGN.md` (onboarding reference), `docs/V1-DESIGN.md` (direct Settings meeting the 5-minute
  first-run target), `docs/guide/`, and `app/journeys/harness.ts` are updated.
- [ ] `pnpm --dir app lint`, `pnpm --dir app check`, `pnpm --dir app test`,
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
