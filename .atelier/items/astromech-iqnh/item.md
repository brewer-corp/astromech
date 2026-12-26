---
schema: atelier.item
schema_version: 3
id: astromech-iqnh
title: Final multi-resolution UI verification, CI check, and fresh-agent usability walkthrough
status: building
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

- [ ] What the lead carried here from the earlier items, each checked in the running app and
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

- [ ] `python3 scripts/check-guide.py` passes with zero broken links and `docs/guide/` +
  `docs/V1-DESIGN.md` + `DESIGN.md` are fully consistent with the shipped UI.
- [ ] Full verification suite passes cleanly at HEAD: `cargo fmt --all -- --check`,
  `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`,
  `python3 scripts/check-deps.py`, `cargo deny check`, `pnpm --dir app lint`,
  `pnpm --dir app check`, `pnpm --dir app build`, `python3 scripts/check-dist.py`,
  `pnpm --dir app test`, `pnpm --dir app exec tsc -p journeys`, and
  `node --test 'app/journeys/*.journey.ts'`.
- [ ] `gh run list --branch main` confirms the latest Windows CI job (including shell e2e and
  `app_cost.py --checks-only`) is green on the pushed changes.
- [ ] Screenshots across key screens (`Now`, `Station`, `Fleet` Fitted + Loadout workshop +
  Swap module, `Materials`, `Material Traders`, `Outfitting`, `Engineers`, `Settings`) at
  `1100x700`, `1920x1080`, `3840x2160`, and `875x971` (at both `100%` and `130%` text size)
  confirm zero clipping, zero sideways scroll, zero crushed grids, readable text, and rendered
  ship icons/silhouettes.
- [ ] `scripts/onboarding_smoke.py` passes live on Windows on the assembled `main`: the lead
  dispatches `gh workflow run release.yml --ref main` and records the run in the mission's
  Result (the run on `astromech-a652`'s branch predates the Fleet and quest items).
- [ ] A fresh agent given only player goals (without the mission brief or source code) walks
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
