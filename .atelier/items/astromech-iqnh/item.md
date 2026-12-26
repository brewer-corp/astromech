---
schema: atelier.item
schema_version: 3
id: astromech-iqnh
title: Update user guide, capture 4K and Fold inner display screenshots, and run fresh-agent usability check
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

Update the user guide to reflect the overhauled UI (clustered navigation, direct Settings with
no Setup wizard, Fleet named loadouts + module swapping, slim `Now` Active Quests, and
quest-aware Materials/Traders/Outfitting), verify the full Rust + frontend + journey test suite
end-to-end, capture multi-resolution screenshots (including Sumeet's 3840x2160 desktop window
and 875x971 Fold inner display), and run a fresh-agent usability check before closing the
mission.

## Ready for review

*(Lead to refine checklist once `astromech-a652` and `astromech-12xl` land; must deliver the
following toward the mission Outcome:)*

- [ ] User guide pages under `docs/guide/` are updated for all player-visible changes and
  `python3 scripts/check-guide.py` passes with zero broken links.
- [ ] Full verification suite passes cleanly at HEAD: `cargo fmt --all -- --check`,
  `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`,
  `python3 scripts/check-deps.py`, `cargo deny check`, `pnpm --dir app lint`,
  `pnpm --dir app check`, `pnpm --dir app build`, `python3 scripts/check-dist.py`,
  `pnpm --dir app test`, `pnpm --dir app exec tsc -p journeys`, and
  `node --test 'app/journeys/*.journey.ts'`.
- [ ] Screenshots across key screens (`Now`, `Station`, `Fleet` Fitted + Loadout workshop +
  Swap module, `Materials`, `Material Traders`, `Outfitting`, `Settings`) at `1100x700`,
  `1920x1080`, `3840x2160`, and `875x971` confirm zero clipping, zero crushed grids, readable
  text at 100% scale, and rendered ship icons/silhouettes.
- [ ] A fresh agent given only player goals (without the mission brief or source code) walks
  through the rendered app and reports what each screen is for and whether any flow caused
  confusion or dead ends; any blocking usability issue found is fixed or filed cleanly.

## Scope

In: `docs/guide/*`, full repository verification, screenshot captures, and fresh-agent
usability check report.

Out: cutting a release tag or running Windows hardware-only checks (explicitly listed in
`mission.md` under `not-proven-at-close`).
