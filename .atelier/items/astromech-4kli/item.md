---
schema: atelier.item
schema_version: 3
id: astromech-4kli
title: Add non-activating, click-through GPUI in-flight corner callout popups
status: open
mission: astromech-p6lu
labels:
- feature
priority: medium
blocked_by:
- astromech-swgv
implementers: []
ready: null
trivial: null
caused_by: null
created_at: 2026-12-25T06:23:37.698Z
---

## Goal

Render compact, non-activating, click-through GPUI corner callout popups during flight when
entering a system on an active route (and for non-HUD callout reactions), giving commanders
instant visual route/system summaries without running Chromium or stealing focus from Elite.

## Ready for review

- [ ] On `FSDJump` while following a route (and for eligible `astromech-announce` non-HUD
  reactions), the GPUI daemon displays a compact corner card styled to `design.md` and
  `DESIGN.md` (route stop progress, next stop system, scoopable/neutron/refuel/off-route
  markers, clipboard-copied note, auto-dismissing cleanly with 0% idle CPU/GPU afterwards; new
  callouts replace the active card rather than stacking).
- [ ] The popup window uses `WS_EX_NOACTIVATE | WS_EX_TOPMOST | WS_EX_TRANSPARENT` (no focus
  steal, click-through); verified on Windows against `mockgame.exe` that showing and dismissing
  the popup leaves `mockgame.exe` in the foreground so `SendInput` keeps working uninterrupted.
- [ ] A persisted Settings toggle (default on) lets commanders disable desktop corner popups
  (exposed through `astromech-api` and Settings UI, with tests covering off/on persistence).
- [ ] Pure state/view-model logic (route summary card selection, auto-dismiss timing on the
  injected clock, replacement behaviour) is covered by deterministic Rust unit tests with no
  sleeps or wall-clock reads.

## Scope

In: GPUI corner callout popup view and window lifecycle, route-arrival + callout subscription
wiring, Settings toggle, and focus-safety verification against `mockgame.exe`.

Out: SteamVR OpenVR overlay rendering (future mission), custom user positioning/themes, or
duplicating prominent Elite HUD warnings (heat, shields, interdiction).

## Context

Completes the `gpui-daemon-and-surfaces` criterion of mission `astromech-p6lu` and proves the
GPUI daemon surface pattern that a future SteamVR overlay mission can build on.
