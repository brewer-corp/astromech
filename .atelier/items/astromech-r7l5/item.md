---
schema: atelier.item
schema_version: 3
id: astromech-r7l5
title: Update DESIGN.md, tokens, text scale, shared UI primitives, and right Inspector Drawers
status: building
mission: astromech-wrqb
labels: []
priority: high
blocked_by: []
implementers:
- thread:delegated-task:command%3Amcp%3Aaf437703-d300-405e-849d-27ce191c35b9%3Adelegate-task%3Acd64e3d6-9b1c-4172-8cb8-6dceec7c7e13
ready: null
trivial: null
caused_by: null
created_at: 2026-12-26T03:25:55.854Z
---

## Goal

Establish the smoky-grey Elite visual system, balanced 100% default text scaling, shared UI
primitives, icon library, ship silhouettes, and non-blocking right-docked Inspector Drawers
referenced from `spike/ui-overhaul` (`9e29594a`), with every colour, size, and spacing value
expressed through `DESIGN.md` and `app/src/design/tokens.css` so ESLint's token and page-sizing
checks stay strictly green.

## Ready for review

- [ ] `DESIGN.md` is updated (revision 6, token/typography/primitive/drawer/hexagon sections) to
  match `astromech-wrqb`'s `design.md`: flat matte smoked charcoal surfaces, white primary text,
  Elite orange installed/action accent, steel-blue planned accent (`--plan`, `--plan-icon`,
  `--plan-soft`, `--plan-border`), expanded spacing scale including `--sp-5`, 100% default text
  scale with `[90, 100, 110, 120, 130]` steps, delayed tooltips, `<Toggle>`, opaque
  `<Dropdown>`, toast stack, and non-blocking right Inspector Drawer.
- [ ] `crates/astromech-core/src/config.rs` (`TEXT_SIZE_STEPS`), `app/src/preview/fakecore.ts`,
  and `app/src/lib/scale.svelte.ts` use `[90, 100, 110, 120, 130]`. `scale.svelte.ts` (`settle`)
  is the single migration owner: `null` -> `100`, numeric `> 130` (`145`, `160`, `180`) -> `100`,
  other numbers -> nearest step (`115` -> `110`; `100` and `130` stay), legacy words
  (`smaller`/`normal`/`larger` -> `90`/`100`/`110`), saving once via `set_window` when changed.
  `crates/astromech-app/tests/every_window_command.rs:297` is updated to write a valid new step
  (e.g. `110`) while preserving coverage for reading legacy saved percentages (`145`, `115`),
  and unit/browser tests verify every migration branch.
- [ ] `app/src/design/tokens.css` defines every new surface, panel, border, plan-accent, and
  spacing token (`--sp-5`, `--surface-solid`, `--panel-bg`, `--panel-border`, `--plan*`), and
  zero raw CSS colours, font sizes, or non-token lengths are introduced outside `tokens.css`
  and existing valid `TOKENS_EXEMPT` rules.
- [ ] Shared UI primitives are ported and token-cleaned from `spike/ui-overhaul` (`9e29594a`):
  `Glyph.svelte` (domain, faction, state, service, and UI icons), `ShipIcon.svelte` +
  `shipIcon.ts` (case-insensitive PNG lookup, SVG silhouettes for post-2024 hulls, broken-image
  fallback), `Hexes.svelte` (Elite orange installed, steel-blue planned), `Toggle.svelte`
  (fixed-width two-state switch with no layout shift), `Dropdown.svelte` (opaque popover using
  `--surface-solid`), `Button.svelte` (subtle top-right chamfer on primary), `Toasts.svelte`,
  and delayed `tip.ts`.
- [ ] `Split.svelte`, `Board.svelte`, and `ListDetail.svelte` render main content at full width
  with a non-blocking right-docked Inspector Drawer (`×` button and `Escape` close via
  `onclose`), wired into `materials`, `unlocks`, `stored`, `exploration`, and `suits` so grids
  are never squeezed in half when inspecting an item.
- [ ] `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`,
  `pnpm --dir app lint`, `pnpm --dir app check`, `pnpm --dir app build`,
  `python3 scripts/check-dist.py`, and `pnpm --dir app test` pass, and before/after captures
  of a grid+drawer page (e.g., `Materials`) are attached to the Report.

## Scope

In: `DESIGN.md` (tokens, typography, primitives, drawer, hexes),
`crates/astromech-core/src/config.rs` (`TEXT_SIZE_STEPS`),
`crates/astromech-app/tests/every_window_command.rs` (text-size write assertion around line 297),
`app/src/design/tokens.css`, `app/src/lib/scale.svelte.ts`, `app/src/preview/fakecore.ts`
(text-size step validator), `app/src/lib/shipIcon.ts`, `app/src/lib/ui/*`,
`app/src/lib/ui/layout/{Split,Board,ListDetail,Tiles}.svelte`, inspector-drawer `onclose`
wiring in `materials`, `unlocks`, `stored`, `exploration`, and `suits`, and matching tests.

Out: top-level navigation and frame sections of `DESIGN.md` (`astromech-brjl`), Setup wizard
removal and Settings controls (`astromech-a652`), Fleet named loadouts (`astromech-ez6p`), and
Active Quests (`astromech-12xl`).
