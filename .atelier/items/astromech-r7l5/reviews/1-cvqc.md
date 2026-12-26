---
schema: atelier.review
schema_version: 3
round: 1
commit: a0a4dbad71522f7b6b93ec241a52342e59ee1ff9
reviewers:
- thread:delegated-task:command%3Amcp%3A166000f3-a676-4965-b908-dd31da68ad27%3Adelegate-task%3A466c7dbe-e743-4778-9128-6b83684a1270
model: gemini-4-neon
verdict: conditional
created_at: 2026-12-26T04:08:06.922Z
---

## Summary

Checked the full diff `main...a0a4dbad71522f7b6b93ec241a52342e59ee1ff9` against the item brief, `.atelier/missions/astromech-wrqb/design.md`, `.atelier/missions/astromech-wrqb/decisions.md`, and `spike/ui-overhaul` (`9e29594a`), and inspected the revision-6 screenshots in `docs/design/revision-6/` across 1920x1080, 3840x2160, 875x971, and 1100x700 at 130%.

Verified locally:
- `pnpm --dir app lint` (exit 0, no new `TOKENS_EXEMPT` or `PAGE_SIZING_EXEMPT` entries)
- `pnpm --dir app check` (0 errors, 0 warnings)
- `pnpm --dir app build` and `python3 scripts/check-dist.py app/dist`
- `python3 scripts/check-guide.py`, `python3 scripts/check-deps.py`, and `pnpm --dir app exec tsc -p journeys`
- `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo test -p astromech-core --locked`, and `cargo test -p astromech-app --test every_window_command --locked`
- Vitest unit and Chromium browser tests for all 11 directly affected test files (`scale`, `Toggle`, `Toasts`, `ShipIcon`, `tip`, `Split`, `settings/View`, `materials/View`, `exploration/View`, `places/MarketPanel`, `App`: 96 passed)
- Live Chromium reproduction of both `Escape` precedence bugs in Finding 1

Not re-run: tests for untouched Rust crates and the remaining unmodified Vitest suites beyond the 11 changed test files.

- **Complexity:** high — establishes revision 6 of `DESIGN.md` and `tokens.css`, migrates text scaling across Rust and TypeScript, ports the shared UI primitives and icon/silhouette libraries, and replaces the side panel with right-docked inspector drawers across 108 files.
- **Value:** high — provides the visual foundation, 100% default text scale, primitives, and drawer layout that every remaining item in `astromech-wrqb` builds on.
- **Risk of merging it:** low — guarded by strict token and page-sizing ESLint rules, Rust config tests, and Chromium browser tests; regressions are visible immediately and cheap to fix or revert.

The value justifies the scope and complexity. Approving conditionally on two concrete, self-contained fixes below.

## Finding 1: Important: Escape in open SearchFilters or over an open route overlay closes the inspector drawer instead

Recommendation: fix now

`app/src/lib/ui/layout/Split.svelte` registers `<svelte:window onkeydown={key} />` before rendering `{@render children()}`, and checks `e.defaultPrevented` to yield to nearer controls (`Split.svelte:55-63`). Because `window` listeners run in registration order, `Split`'s listener fires before two nearer Escape handlers and steals `Escape` from both (each reproduced live in headless Chromium against `App.svelte`):

1. **Open `SearchFilters` inside a `ListDetail` finder (`Sell`, `Buy`, `Outfitting`, `Services`, `Mining hotspots`, etc.):** Select a result row so the inspector drawer is open, click `Change` to expand `SearchFilters`, focus `Done` (or any filter control), and press `Escape`. `Split` runs before `SearchFilters.svelte`'s `<svelte:window onkeydown={keydown} />`, calls `e.preventDefault()`, and closes the inspector drawer while leaving `SearchFilters` open. This breaks both `DESIGN.md` Inspector drawer ("closes on Escape when ... nothing nearer wants the key") and Collapsed filters ("They close on DONE, on Escape or on CHANGE again").
2. **Route sidebar overlay in a narrow window (`< DOCK`, e.g. 1100x700 or 875x971):** With a route active and an inspector drawer open, click `Show the route` to open the route sidebar over the page, blur focus to `document.body` (for example by clicking non-focusable text inside the route sidebar), and press `Escape`. Because `App.svelte:107` attaches its overlay `window` `keydown` listener inside an `$effect` after `Split` mounted, `Split` runs first, allows `at === document.body`, calls `e.preventDefault()`, and closes the drawer behind the dimmed scrim while leaving the route sidebar overlay open.

Fix:
- Move `SearchFilters.svelte`'s `keydown` handler from `<svelte:window onkeydown={keydown} />` onto `<div class="search-filters" bind:this={root} onkeydown={keydown}>` so DOM bubbling lets `SearchFilters` handle `Escape` before it reaches `window`.
- In `Split.svelte`'s `key`, bail out when a route overlay scrim covers the page (e.g. `document.querySelector("dialog:modal, .scrim")`, or mark `<main inert={over}>` in `App.svelte` and ignore `Escape` when `split?.closest("[inert]")` is truthy).
- Add browser regression tests covering both cases.

## Finding 2: Important: OK toasts render the clipboard-copy icon instead of a plain check

Recommendation: fix now

`app/src/lib/ui/Toasts.svelte:57` renders `<Glyph name="copied" />` for `t.kind === "ok"`. In `app/src/lib/ui/Glyph.svelte:200-203`, `"copied"` is the two-page clipboard icon with a small check inside the front page, not a plain check mark, while `DESIGN.md` (Toasts) specifies "Done has a White check and goes after 3.5 s". Every confirmation toast (`notify("Saved")`, and all settings confirmations added in `astromech-a652`) will show a copy-to-clipboard icon next to unrelated actions.

Fix:
- Add a standalone `"check"` glyph to `app/src/lib/ui/Glyph.svelte` (plain checkmark path on the 16x16 grid) and use `<Glyph name="check" />` in `app/src/lib/ui/Toasts.svelte` for `t.kind === "ok"`.

## Finding 3: Useful: DESIGN.md still says unlocked engineer rank hexagons are White in one table row

Recommendation: defer
Dropped by mcp:launch:f902cb12a58b42d3864f56de813602c498df36df45062f180b12b169a77825c8: fixed in c339d440 before merge: the DESIGN.md row says orange

In `DESIGN.md:322` under `Colours that carry a meaning`, the `An engineer's state` row still reads `unlocked: name Options Grey, rank hexagons White.`, contradicting the very next row (`Engineer rank and blueprint grade`: `reached (a rank held...) the full mark Orange`), `app/src/lib/ui/Hexes.svelte`, `docs/guide/engineering.md`, and `docs/design/revision-6/unlocks-1920x1080-after.png`. Updating that cell to `rank hexagons Orange` keeps `DESIGN.md` self-consistent for downstream items in `astromech-wrqb`.
