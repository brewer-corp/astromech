---
schema: atelier.item
schema_version: 3
id: astromech-4kli
title: Add non-activating, click-through GPUI in-flight corner callout popups
status: building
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

- [ ] Structured `CalloutCard` (`RouteArrival { ... }` | `Notice { category, text }`) sink seam
  is wired through `Ui` / `Boundaries` so unit and world tests assert exact emitted cards
  deterministically without GPUI.
- [ ] Route-arrival GPUI cards fire on `FSDJump` for external/plotted routes (stop `n` of `N`,
  remaining jumps, next stop system, scoopable/neutron/refuel/off-route tags, copied note, leg
  distance) and are **explicitly suppressed when `route.from_game()` is true** (galaxy-map
  routes already show the next jump on Elite's HUD).
- [ ] Eligible non-HUD `astromech-announce` rules (explicit allowlist in `design.md §2`:
  arrival briefing / shopping-list hit, high-value exploration/biology/mapping, prospector ore
  hit, docking pad position, HGE/material-cap notice) render through the GPUI corner card,
  **superseding `WindowsNotifier`** on desktop builds so no duplicate PowerShell WinRT toast
  fires (headless/disabled builds keep `LogNotifier`).
- [ ] The GPUI popup anchors to the top-right of Elite's monitor work area (`MonitorFromWindow`
  on Elite's HWND with primary fallback), auto-dismisses after 6 s on the injected clock
  (replacing in place on newer callouts; 0% idle CPU/GPU afterwards), and is verified on
  Windows against `mockgame.exe` to **both** leave `mockgame.exe` as the foreground window
  **and** pass a synthetic mouse click at the card's coordinates through to `mockgame.exe`.
- [ ] A persisted Settings toggle (**In-flight corner popups**, default on) lets VR-only or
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
