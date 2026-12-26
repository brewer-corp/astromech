---
schema: atelier.item
schema_version: 3
id: astromech-r7l5
title: Update DESIGN.md, tokens, text scale, shared UI primitives, and right Inspector Drawers
status: approved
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

- [x] `DESIGN.md` is updated (revision 6, token/typography/primitive/drawer/hexagon sections) to
  match `astromech-wrqb`'s `design.md`: flat matte smoked charcoal surfaces, white primary text,
  Elite orange installed/action accent, steel-blue planned accent (`--plan`, `--plan-icon`,
  `--plan-soft`, `--plan-border`), expanded spacing scale including `--sp-5`, 100% default text
  scale with `[90, 100, 110, 120, 130]` steps, delayed tooltips, `<Toggle>`, opaque
  `<Dropdown>`, toast stack, and non-blocking right Inspector Drawer.
- [x] `crates/astromech-core/src/config.rs` (`TEXT_SIZE_STEPS`), `app/src/preview/fakecore.ts`,
  and `app/src/lib/scale.svelte.ts` use `[90, 100, 110, 120, 130]`. `scale.svelte.ts` (`settle`)
  is the single migration owner: `null` -> `100`, numeric `> 130` (`145`, `160`, `180`) -> `100`,
  other numbers -> nearest step (`115` -> `110`; `100` and `130` stay), legacy words
  (`smaller`/`normal`/`larger` -> `90`/`100`/`110`), saving once via `set_window` when changed.
  `crates/astromech-app/tests/every_window_command.rs:297` is updated to write a valid new step
  (e.g. `110`) while preserving coverage for reading legacy saved percentages (`145`, `115`),
  and unit/browser tests verify every migration branch.
- [x] `app/src/design/tokens.css` defines every new surface, panel, border, plan-accent, and
  spacing token (`--sp-5`, `--surface-solid`, `--panel-bg`, `--panel-border`, `--plan*`), and
  zero raw CSS colours, font sizes, or non-token lengths are introduced outside `tokens.css`
  and existing valid `TOKENS_EXEMPT` rules.
- [x] Shared UI primitives are ported and token-cleaned from `spike/ui-overhaul` (`9e29594a`):
  `Glyph.svelte` (domain, faction, state, service, and UI icons), `ShipIcon.svelte` +
  `shipIcon.ts` (case-insensitive PNG lookup, SVG silhouettes for post-2024 hulls, broken-image
  fallback), `Hexes.svelte` (Elite orange installed, steel-blue planned), `Toggle.svelte`
  (fixed-width two-state switch with no layout shift), `Dropdown.svelte` (opaque popover using
  `--surface-solid`), `Button.svelte` (subtle top-right chamfer on primary), `Toasts.svelte`,
  and delayed `tip.ts`.
- [x] `Split.svelte`, `Board.svelte`, and `ListDetail.svelte` render main content at full width
  with a non-blocking right-docked Inspector Drawer (`×` button and `Escape` close via
  `onclose`), wired into `materials`, `unlocks`, `stored`, `exploration`, and `suits` so grids
  are never squeezed in half when inspecting an item.
- [x] `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`,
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

## Report

The window now has the look settled on `spike/ui-overhaul`: flat charcoal, white data, orange for
what acts and what is installed, steel-blue for what is planned. Selecting a row or tile opens its
details in a drawer over the page's right edge, so the grid keeps its full width. Text starts at 100
percent on every display. The code is in `386da69d`; `DESIGN.md`, the guide and the captures are in
`d213c2e6`.

### Before and after

| Materials, Iron selected | Before | After |
|---|---|---|
| 1920 x 1080 | [before](../../../docs/design/revision-6/materials-drawer-1920x1080-before.png) | [after](../../../docs/design/revision-6/materials-drawer-1920x1080-after.png) |
| 3840 x 2160 | [before](../../../docs/design/revision-6/materials-drawer-3840x2160-before.png) | [after](../../../docs/design/revision-6/materials-drawer-3840x2160-after.png) |
| 875 x 971 (Fold inner display) | [before](../../../docs/design/revision-6/materials-drawer-875x971-before.png) | [after](../../../docs/design/revision-6/materials-drawer-875x971-after.png) |
| 1100 x 700 at 130 percent | [before](../../../docs/design/revision-6/materials-drawer-1100x700-130-before.png) | [after](../../../docs/design/revision-6/materials-drawer-1100x700-130-after.png) |

`docs/design/revision-6/` has the same pairs for Suits, Stored modules, Exploration and Engineers.
The captures ask for their Text size by hand. A real 2160p display opened at 180 percent before.

### Worth a look before merging

- **On a 3840 px wide window the drawer opens far from what was clicked**, about 1,500 px from the
  Materials grid. That follows from docking it at the window's right edge, as the mission design
  says, but this is the main screen the window is used on.
- **In a narrow window the drawer covers the rightmost tiles** until it is closed (875 px and
  1100 px wide). Nothing under it moves.
- **At 1100 x 700 a page has 431 px of height, down from 480.** The wider capitals wrap the ten top
  tabs onto a second line. The one-row header in astromech-brjl gives it back. `DESIGN.md` records
  the shortfall.
- **The route sidebar docks from 1,880 px** at 100 percent (it was 1,667), so a 1920 x 1080 window
  docks it at 90 and 100 percent only. I widened the sidebar from 20 to 22 rem because the wider
  type wrapped its controls.
- **Ported but not used by a page yet:** `Toggle`, `notify` (toasts from the window itself), the
  `.framed` panel, and the service, state and faction icon pickers. Later items in the mission use
  them.

### Choices I made

- Where the mission's `design.md` and the spike differ, I followed `design.md`: `#ff7100`, no
  gradients or shadows, titles in mixed case.
- The kind summary that filled the Materials side panel with nothing selected is gone. The line
  beside the kind buttons still gives the total held and the trader.
- `DESIGN.md` keeps its surface names (Void, Hull, Seam). It adds Overlay for what opens over a page
  and calls the old "ember cell" a cell.
- `PRODUCT.md` allowed no hue but orange, grey and red, so it now allows steel-blue for plans.

### Files outside the Scope list

These had to follow the change: `setup.rs` (tests only), `astromech.sample.toml` and the every-command
world's `astromech.toml`; one anchor line and a comment in `App.svelte`; `View`, `Build` and `Loadout`
in `modules/engineering`, for closing the drawer and planned colours; the origin inputs and the Find or
plot box; value colours in Settings, Data sharing and Presets; `PRODUCT.md`, `docs/V1-DESIGN.md` and
nine guide pages. Eight more files only change "side panel" to "drawer" or a colour's name in a
comment. `layout.test.ts` is deleted, because the panel-stacking rule it tested is gone.
Nothing astromech-045f owns was touched, apart from the text-size part of
`every_window_command.rs` that this item asks for.

`.impeccable/design.json`, a generated copy of `DESIGN.md`, has been out of date since revision 4.
Nothing in the repository reads it, and I left it alone.

### Checks

| Command | Result |
|---|---|
| `cargo test --workspace --locked` | 1487 passed, 0 failed |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | exit 0 |
| `cargo fmt --all -- --check` | exit 0 |
| `pnpm --dir app lint` | exit 0, with no new `TOKENS_EXEMPT` entry |
| `pnpm --dir app check` | 1008 files, 0 errors, 0 warnings |
| `pnpm --dir app test`, run as two shards | 541 + 395 = 936 passed, 105 files |
| `pnpm --dir app build` | built |
| `python3 scripts/check-dist.py app/dist` | 97 files, no browser preview or dev bridge |
| `python3 scripts/check-guide.py`, `check-deps.py`, `tsc -p journeys` | pass |

The Rust checks ran before `386da69d` was committed, and no file under `crates/` has changed since.

### Responses

- 1-cvqc.1: fixed in c339d440eca9c74411f2c5104bc8fd92a51cdecc
- 1-cvqc.2: fixed in c339d440eca9c74411f2c5104bc8fd92a51cdecc
