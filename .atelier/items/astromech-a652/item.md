---
schema: atelier.item
schema_version: 3
id: astromech-a652
title: Remove Setup wizard and upgrade Settings, Callouts, and Data Sharing with direct controls and toggles
status: open
mission: astromech-wrqb
labels: []
priority: high
blocked_by:
- astromech-r7l5
- astromech-brjl
implementers: []
ready: null
trivial: null
caused_by: null
created_at: 2026-12-26T03:26:10.576Z
---

## Goal

Remove the guided Setup / Onboarding wizard entirely so the window always opens directly on
`Now`, move every setup control (Elite folders, press-to-bind PTT and kill switch, microphone
selector + level check, calibration dialog) directly into `Settings`, upgrade `Settings`,
`Callouts` (preserving `main`'s `In-flight corner popups` switch from `astromech-4kli`), and
`Data Sharing` to `<Toggle>` controls with localized/toast feedback and clean copy, and update
tray routing and `scripts/onboarding_smoke.py` to match.

## Ready for review

*(Lead to refine checklist once `astromech-brjl` lands; must deliver the following toward the
mission Outcome:)*

- [ ] `app/src/lib/onboarding/` wizard screens are removed (preserving reusable calibration
  dialog components), `App.svelte` opens directly on `Now` even when `status.onboarded === false`,
  and `#/setup*` plus `crates/astromech-core/src/tray.rs` (`Id::Setup`) route directly to
  `settings`.
- [ ] `Settings` configures Elite folders (`find_elite`, `set_folders`), PTT and kill switch
  (inline press-to-bind capture with clash warning), microphone dropdown + level check, and
  calibration directly in place with zero wizard redirects.
- [ ] `Settings`, `Callouts` (including `In-flight corner popups`), and `Data Sharing` replace
  boolean `On`/`Off` button groups with `<Toggle>` switches (zero layout shift), fix the
  `"s quiet after it speaks"` cooldown wording, and use localized errors plus toast confirmations
  instead of far-away status text.
- [ ] `scripts/onboarding_smoke.py` and `app/journeys/harness.ts` are updated to verify fresh
  folder detection and PTT/kill-switch binding directly in `Settings`; Rust tests, `pnpm lint`,
  `pnpm check`, `pnpm test`, and `node --test 'app/journeys/*.journey.ts'` pass.

## Scope

In: deleting `app/src/lib/onboarding/*` wizard files, `crates/astromech-core/src/tray.rs`
(`Id::Setup` route + unit tests), `app/src/App.svelte` setup redirect removal,
`app/src/modules/settings/*`, `app/src/modules/datasharing/*`, `scripts/onboarding_smoke.py`,
`app/journeys/harness.ts`, and Settings/Callouts/DataSharing browser tests.

Out: deleting backwards-compatible `onboarding_done` / `onboarded` core API fields (kept
harmlessly for wire/fixture stability) and GPUI `crates/astromech-hud` layout changes.
