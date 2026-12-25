---
schema: atelier.item
schema_version: 3
id: astromech-4kli
title: Add non-activating, click-through GPUI in-flight corner callout popups
status: in_review
mission: astromech-p6lu
labels:
- feature
priority: medium
blocked_by:
- astromech-swgv
implementers:
- thread:delegated-task:command%3Amcp%3A7d202a95-5868-42a1-abed-9c770dae0cdc%3Adelegate-task%3Aimpl-astromech-4kli-r1
ready: null
trivial: null
caused_by: null
created_at: 2026-12-25T06:23:37.698Z
---

## Goal

Render compact, non-activating, click-through GPUI corner callout popups during flat-screen
flight (Borderless/Windowed) when entering a system on a plotted external route and for
eligible non-HUD `astromech-announce` callouts, superseding `WindowsNotifier` on desktop builds
with zero Chromium running and zero focus steal.

## Ready for review

- [x] Structured `CalloutCard` (`RouteArrival { ... }` | `Notice { category, text }`) sink seam
  is wired through `Ui` / `Boundaries` so unit and world tests assert exact emitted cards
  deterministically without GPUI.
- [x] Route-arrival GPUI cards fire on `FSDJump` for external/plotted routes (stop `n` of `N`,
  remaining jumps, next stop system, scoopable/neutron/refuel/off-route tags, copied note, leg
  distance) and are **explicitly suppressed when `route.from_game()` is true** (galaxy-map
  routes already show the next jump on Elite's HUD).
- [x] Eligible non-HUD `astromech-announce` rules (explicit allowlist in `design.md §2`:
  arrival briefing / shopping-list hit, high-value exploration/biology/mapping, prospector ore
  hit, docking pad position, HGE/material-cap notice) render through the GPUI corner card,
  **superseding `WindowsNotifier`** on desktop builds so no duplicate PowerShell WinRT toast
  fires (headless/disabled builds keep `LogNotifier`).
- [x] The GPUI popup anchors to the top-right of Elite's monitor work area (`MonitorFromWindow`
  on Elite's HWND with primary fallback), auto-dismisses after 6 s on the injected clock
  (replacing in place on newer callouts; 0% idle CPU/GPU afterwards), and is verified on
  Windows against `mockgame.exe` to **both** leave `mockgame.exe` as the foreground window
  **and** pass a synthetic mouse click at the card's coordinates through to `mockgame.exe`.
- [x] A persisted Settings toggle (**In-flight corner popups**, default on) lets VR-only or
  audio-only commanders disable desktop popups, exposed through `astromech-api` and Settings UI
  with persistence tests.

## Scope

In: `CalloutCard` sink seam, route-arrival + allowlisted callout wiring, `from_game()`
suppression, superseding `WindowsNotifier`, GPUI corner card UI + auto-dismiss, Settings
toggle, and Windows focus + click-through verification against `mockgame.exe`.

Out: SteamVR OpenVR overlay rendering (future mission), Exclusive Fullscreen hooking, custom
user positioning/themes, or prominent Elite HUD warnings (heat, shields, interdiction).

## Context

Completes `gpui-daemon-and-surfaces` in mission `astromech-p6lu`. Sumeet can test
`astromech-2mfo`'s published probe exe beside Elite (Borderless) for FreeSync/VRR behaviour
while Phase 1 runs; if VRR hitching is unacceptable, the lead can default the toggle off or
reshape this item before starting it.

## Report

A commander following a plotted route now sees each next stop on a small card over the game,
top right, for six seconds, and seven callouts the HUD has no place for show on the same card.
The card never takes focus and clicks pass through it to the game. Real Windows CI proves that
against `mockgame.exe`. Both workflows are green at `974a9931`:

- CI (Linux + Windows): https://github.com/brewer-corp/astromech/actions/runs/51808226922
- App window cost (Windows release): https://github.com/brewer-corp/astromech/actions/runs/51808228952

The commit that adds this Report changes only `.atelier/`, which both workflows ignore.

### What changed

- **The card seam (`crates/astromech-core/src/popups.rs`, new).** `CalloutCard` is
  `RouteArrival { stop_index, total_stops, remaining_jumps, next_system, scoopable, neutron,
  refuel, off_route, copied, leg_ly }` or `Notice { category, text }`. It is defined once, in
  `astromech-hud`'s protocol, and re-exported by the core. `Ui` gained `show_callout` and
  `hide_callout`, which do nothing by default, so a headless build shows nothing. `Popups` owns
  the policy: one card at a time, a newer card replaces the one showing, and a thread on the
  injected clock sends the hide six seconds after the last show. In world mode `WorldUi`
  records `callout` and `callout_hide` in `Observed`.
- **Route cards (`route.rs`).** `Desk::on_system` builds the card from the same `timeline()`
  the window reads and sends it after releasing its lock. `arrival_card` returns `None` when
  `route.from_game()` is true, so a galaxy-map route gets no card. A route that has just
  finished gets none either.
- **Notice cards (`callouts.rs`).** The router sends the allowlisted reactions of one delivery
  to the card and skips the notifier for the ones the card showed. `WindowsNotifier`,
  `Background`, `NOTIFY_GAP` and `platform_notifier()` are deleted, so no PowerShell toast can
  fire. Every build now uses `LogNotifier`.
- **The helper (`crates/astromech-hud`).** New commands `ShowCallout { card }` and
  `HideCallout`, new events `CalloutShown { x, y, width, height }` and `CalloutHidden`, and
  `Init` now carries the game window's title. The card is a 340 px `WindowKind::PopUp`, 24 px
  in from the top and right of the work area of the monitor Elite's window is on
  (`FindWindowW` + `MonitorFromWindow`, primary when Elite is not open), with
  `display_id` set and DPI-scaled logical bounds. It has a 1 px Seam border, a 2 px Orange
  left accent, a Void body at 92%, square corners and Saira Semi Condensed. Its window adds
  `WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_NOACTIVATE | WS_EX_TOPMOST` to GPUI's styles,
  keeps `WS_EX_NOREDIRECTIONBITMAP` and never calls `SetLayeredWindowAttributes`. A newer card
  updates the same window. The GPU detaches (`WindowingRequest::Headless`) once neither the
  card nor the tray popover is open.
- **The supervisor and host (`hud.rs`, `astromech-app/src/host.rs`).** `HudSupervisor` gained
  `show_callout` and `hide_callout`, and `TrayUi` forwards to them. The supervisor is now
  created before the core boots, because the core's cards go through it.
- **The switch.** `[popups] corner` in `astromech.toml`, default `true`. The window command is
  `set_popups { corner }`, it applies at once, and the `callouts` reply reports it as
  `corner_popups`. Settings > Callouts has a new first row, **In-flight corner popups**, On or
  Off. TypeScript bindings, `core-replies.json`, the preview fake core, `docs/guide/settings.md`
  and a new section in `docs/guide/callouts.md` are updated. `docs/V1-DESIGN.md` and
  `docs/ARCHITECTURE.md` no longer describe Windows notifications.
- **CI.** `ci.yml` runs `astromech-hud.exe --ci-callout-test mockgame.exe` on Windows.
  `app-cost.yml` now also triggers on `crates/astromech-core/src/popups.rs`.

### Verification

Local, on Linux, with `TMPDIR=$PWD/target/tmp`:

- `cargo fmt --all --check`: pass.
- `cargo clippy --workspace --all-targets --locked -- -D warnings`: pass.
- `cargo test --workspace --locked`: pass, exit 0, no failures.
- `cargo deny check` and the Windows-target `cargo deny ... check`: both
  `advisories ok, bans ok, licenses ok, sources ok`.
- `python3 scripts/check-deps.py`: `dependency rules OK (35 workspace crates, 809 packages, no Tauri)`.
- `python3 scripts/check-guide.py`: `checked 23 guide pages: 0 problem(s)`.
- In `app/`: `pnpm lint`, `pnpm check` (0 errors, 0 warnings), `pnpm build`,
  `check-dist.py` (97 files), `pnpm test` (102 files, 930 tests), `tsc -p journeys` and the
  journeys (9 of 9) all pass.
- A capture of Settings with the preview core shows the new row above the per-callout rows,
  with the same On/Off control as the rows under it.

The tests, by Done when line:

1. Seam: `popups.rs` has seven cases on a `ManualClock` and a recording `Ui` (hide at 6 s,
   replacement restarts the 6 s, a notice waits out a route card, off shows nothing, a headless
   `Ui` shows nothing, the allowlist, merged lines).
   `world_steps.rs::a_jump_on_a_followed_route_shows_the_corner_card_for_six_seconds` asserts
   the exact card JSON in `Observed`, that it is still up at 5999 ms and hidden at 6 s.
2. Route cards: `route.rs::an_arrival_on_our_own_route_sends_the_corner_card`,
   `the_corner_card_says_only_what_the_route_knows` and
   `a_galaxy_map_route_sends_no_corner_card`.
3. Notices: `popups.rs::only_the_allowlisted_callouts_make_a_card` checks every rule in the
   catalog. `callouts.rs::a_callout_the_corner_card_showed_is_not_notified_too` asserts zero
   notifier calls.
4. The popup: `tests/hud.rs` drives show, replace and hide through `fake-hud`, and the real
   helper in the ignored Windows test. The Windows CI step printed:

   ```
   mockgame: client area 252,-49 to 1016,472; work area right 1024 top 0; scale 1
   route card painted at 660,24 340x86: CardPixels { accent: 82, rows: 82, body: 25355, game: 0, white: 579, all: 29240 }
   click passed through the card to mockgame: click button=left x=578 y=115
   notice card replaced it in place, 340x76: CardPixels { accent: 72, rows: 72, body: 24125, game: 0, white: 38, all: 25840 }
   helper CPU over 2 idle seconds with no card: 0 ms
   ALL ASTROMECH-HUD CORNER CALLOUT CHECKS PASSED
   ```

   It fails unless mockgame is the foreground window after the helper starts and after the
   card shows, is clicked, is replaced and hides. It also checks the five extended styles,
   that `WindowFromPoint` at the card's centre is mockgame, that the card's window is the same
   one after a replacement, that the game's pixels are back after the hide, and that a card
   shows again from idle. Pixels are read with `BitBlt(SRCCOPY | CAPTUREBLT)`.
5. The switch: `setup.rs::the_corner_popup_switch_persists`,
   `app.rs::the_corner_popup_switch_applies_at_once_and_survives_a_restart`,
   `every_window_command.rs` (`set_popups` reads back) and
   `Callouts.browser.test.ts` ("turns the in-flight corner popups off and on again").

### What CI found

- **The card sat 20 px from the top, not 24.** GPUI's popup keeps an unseen frame on its left,
  right and bottom, and GPUI splits that frame's height evenly above and below the bounds it is
  given. `place_callout` in `win.rs` now measures the frame and sets the window around the
  client area with its own `SetWindowPos`. The tray popover from `astromech-swgv` has the same
  bias, about 4 px upward at 100% scale. I left it alone: it is anchored to a click, so the
  shift is hard to see, and it is outside this item.
- **The first click check could never pass.** `SendInput`'s 0..65535 coordinates round y=67
  down to 66 on a 768-line screen. The check now reads the pointer after the click, requires it
  to be on the card, and waits for mockgame to log that point.

### Choices I made, each easy to change

- **The allowlist is `arrival`, `biology`, `discovery`, `prospector`, `docking`, `hge` and
  `materials_cap`.** `known_bodies` and every other rule stay off the card.
- **`Notice.category` is an enum, not `&'static str`** as `architecture.md` sketched, so one
  type crosses the pipe. Its values are Arrival, Exploration, Mining, Docking and Materials.
- **A route card keeps its six seconds against notices.** The arrival briefing from the same
  jump is spoken but not shown. A route card replaces anything. Lines delivered together share
  one card.
- **A jump that leaves the plotted leg also gets a route card**, marked `OFF ROUTE`.
- **Turning the route follower off turns route cards off**, since the card comes from it.
- **The marks are words** (`SCOOPABLE`, `NEUTRON`, `REFUEL`, `OFF ROUTE`), not symbols.
- **The card's size is set by the helper's own `SetWindowPos`.** GPUI's `Window::resize` has
  no `SWP_NOACTIVATE` and could take the foreground from the game.
- **The toast notifier is deleted, not kept for when the switch is off.** With the cards off,
  a commander gets voice only. This makes `astromech-g80r` (Check callout notifications on
  Windows) moot; the lead may want to drop it.

### Not checked

- Nothing here ran beside Elite itself. The check uses `mockgame.exe` on a 1024x768 runner at
  100% scale, so a scaled display, a second monitor and FreeSync/VRR are untested.
- The idle bound is CPU time (0 ms over 2 s). GPU use is not measured; the helper detaches its
  D3D11 device when no window is open, as it did for the popover.

### Tip for the next implementer

`astromech-hud --features gpui` type-checks for Windows on this Linux host if `RC` points at a
script that prints `GNU windres` for `-V` and writes an empty `--output` file:
`RC=/path/to/fake-windres cargo clippy -p astromech-hud --features gpui --all-targets --target
x86_64-pc-windows-msvc --locked -- -D warnings`. `astromech-app --features window` still needs
an MSVC C compiler, so only CI compiles `host.rs`.
