---
schema: atelier.item
schema_version: 3
id: astromech-iqnh
title: Final multi-resolution UI verification, CI check, and fresh-agent usability walkthrough
status: open
mission: astromech-wrqb
labels: []
priority: medium
blocked_by:
- astromech-a652
- astromech-12xl
implementers: []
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

*(Lead to refine checklist once `astromech-a652` and `astromech-12xl` land; must deliver the
following toward the mission Outcome:)*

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
- [ ] A fresh agent given only player goals (without the mission brief or source code) walks
  through the rendered app and reports what each screen is for and where it got stuck; every
  blocking confusion or dead end is fixed and rechecked by a fresh reader before this item
  submits.

## Scope

In: final `docs/guide/` / `DESIGN.md` consistency audit, full repository verification,
`gh run list --branch main` check, multi-resolution screenshot sweep, and fresh-agent
usability walkthrough + fixes for any blocking finding.

Out: cutting a GitHub release tag or hardware-only real-mic / real-Elite checks (explicitly
listed in `mission.md` under `not-proven-at-close`).
