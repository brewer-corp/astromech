---
schema: atelier.review
schema_version: 3
round: 1
commit: ed6dd148a51f43fef54e19ed6bc53c9a9d7f7e37
reviewers:
- thread:delegated-task:command%3Amcp%3A7d202a95-5868-42a1-abed-9c770dae0cdc%3Adelegate-task%3Areview-astromech-swgv-r1
model: claude-fable-5-2
verdict: conditional
created_at: 2026-12-25T13:52:07.678Z
---

## Summary

Two things in the popover will go wrong on real desktops, and both have small fixes: it opens as
a 1536 px wide window in the middle of the primary monitor when the tray is on any other
monitor, and its `OPEN ASTROMECH` button cannot bring the Electron window to the front. The rest
holds: the helper is isolated, the fallback works, and packaging, updater and CI are complete.
Approved on the condition that Findings 1 and 2 are fixed and Windows CI passes on the fixed
commit.

**Size:**
- **Complexity:** high. A new always-running process (`astromech-hud.exe`), a JSON-line wire
  protocol that `astromech-4kli` must keep, a supervisor with fallback state, and changes to
  the installer, updater and three workflows.
- **Value:** high. The mission's `gpui-daemon-and-surfaces` outcome needs it, and
  `astromech-4kli` builds on the helper.
- **Risk of merging it:** medium. Every user's tray right-click changes and a second process
  ships, but a failure is visible, the native menu fallback bounds it, and a revert undoes it.

**What I checked and how:**
- Read the whole diff `main...ed6dd148`: `crates/astromech-hud` (`protocol.rs`, `win.rs`,
  `main.rs`, `theme.rs`), `crates/astromech-core/src/{hud,tray,route,update}.rs`,
  `crates/astromech-app/src/{host,tray}.rs`, the fake helper and `tests/hud.rs`, the NSIS
  script, the five packaging and smoke scripts and the three workflows.
- Checked the popover against `design.md` §1 and `DESIGN.md` row by row, and `theme.rs`
  against `app/src/design/tokens.css` (all hex values match). Recomputed `popover_height` for
  the full state by hand from the render code: 423 px, the height CI read back.
- Read the sources the change depends on in the Cargo registry: `tray-icon` 0.29
  (`platform_impl/windows/mod.rs`: a right-button-up `Click` is sent whether or not a menu is
  attached, with `GetCursorPos` physical coordinates) and `gpui_platform_windows` 0.3.0
  (`window.rs`, `display.rs`, `events.rs`) and `gpui` 0.3.0 (`build.rs`, its manifest,
  `DisplayId`). `gpui`'s default `windows-manifest` feature makes the helper PerMonitorV2
  DPI-aware, the same as `astromech-core.exe`, so the click coordinates agree.
- Reproduced on Linux at `ed6dd148`: `cargo test -p astromech-hud --locked` (3 + 1 pass),
  `scripts/test_pack_update.py` (5 pass), `scripts/test_app_cost.py` (26 pass),
  `scripts/check-deps.py` (35 crates, 809 packages, no Tauri).
- Verified the three cited runs with `gh run view`: CI `51790629793`, App window cost
  `51790631184` and Release build `51790632447` all succeeded on `b69feac5`, and
  `b69feac5..ed6dd148` changes only `item.md`. In the CI log the self-test printed
  `pixels (300x423): orange=9111 hull=27757 seam=2655 void=81664` and `ALL ... CHECKS PASSED`,
  and `real_gpui_hud_lifecycle_and_device_loss_abort_containment` ran and passed (1 passed, 6
  filtered out).

**What I could not check:** I have no Windows machine. Findings 1 and 2 come from reading
GPUI's and this repository's source and Windows' foreground rules, not from a run. I did not
build `astromech-core` here (this machine does not take heavy builds); its tests are covered by
the CI run. Nobody, including CI, has looked at the popover: no capture of it exists.

## Finding 1: Important: the popover opens as a large centred window when the tray is not on the primary monitor

Recommendation: fix now

`popover_window_options` (`crates/astromech-hud/src/win.rs`) sets no `display_id`. GPUI then
validates the bounds against the primary monitor (`gpui_platform_windows-0.3.0/src/window.rs:527-533`),
and `retrieve_window_placement` (`window.rs:1616-1620`) replaces them with
`display.default_bounds()` when the popover's centre is not on that monitor
(`display.rs:104-119`). The default is `DEFAULT_WINDOW_SIZE` (1536 x 1095, clipped to the
display) centred on the primary monitor.

The case: Windows 10 with the main taskbar dragged to a second monitor, both at 100%. A
right-click at (-100, 1060) gives a correct origin from `popover_logical_origin`, GPUI sees
the centre on the left monitor, not the primary, and opens a topmost 1536 x 1080 popover over
the primary monitor, which is usually the game's. With mixed scale factors the centre is also
multiplied by the wrong monitor's scale. The Done when line "anchored cleanly inside the
display work area" does not hold there, and case 4 of
`popover_anchor_clamps_inside_work_area_across_dpi_and_taskbar_edges` (the negative-coordinate
left monitor) tests arithmetic that GPUI then discards.

The fix: return the `HMONITOR` from `monitor_work_area_and_scale` and set
`display_id: Some(DisplayId::new(monitor as u64))` in the window options. GPUI builds its ids
the same way (`display.rs`, `display_id_for_monitor`), and `check_given_bounds` then passes
because the origin was divided by that monitor's own scale.

## Finding 2: Important: `OPEN ASTROMECH` in the popover cannot bring the window to the front

Recommendation: fix now

Windows lets a process take the foreground only if the last input went to it or a process
with that right passed it on; `crates/astromech-core/src/window.rs:376-379` says so, and a
second start passes the right to the core for this reason (`app.rs:2220-2222`). A click on a
popover row is input to `astromech-hud.exe`. The helper emits `Action` and never calls
`AllowSetForegroundWindow` for the core (`git grep AllowSetForegroundWindow` finds no call in
`crates/astromech-hud`). So when `Tray::execute` runs `core.open_window`, the core's
`allow_foreground(window_pid)` has nothing to pass on.

The case: the astromech window is open behind the game or a browser, the commander
right-clicks the tray and clicks `OPEN ASTROMECH` (or `Finish setup: ...`). Electron's
`win.focus()` is refused and the taskbar button flashes; a window that was closed starts
without the right too. This is the popover's primary action, the mission asks for "every tray
action working", and the native menu and the left-click do not have the problem because
their input goes to the core. No check covers it: the self-test only asserts that `Action`
was emitted.

The fix: in `TrayPopoverView::trigger_action`, before the action is emitted, call
`AllowSetForegroundWindow` for the core's pid (send it in `HudCmd::Init`, or pass `ASFW_ANY`).
The core's existing `allow_foreground` calls in `Supervisor::open` then work as they do after
a second start.

## Finding 3: Useful: nothing exercises a real tray right-click or outside-click dismissal, and nobody has seen the popover

Recommendation: defer

The Done when line names three ways to dismiss. CI proves `Esc` and an action click on real
GPUI. Outside-click (blur) is proven nowhere: the self-test never deactivates the window, and
`fake_hud.rs`'s `blur` and `esc` branches are selected by no test. If the popover is never
activated, `was_active` stays false and it stays topmost until an action is clicked. The path
from `icon_clicked` in `host.rs` through `AllowSetForegroundWindow` to an activated popover is
compiled on Windows but run by no check. The pixel counts show the blocks are painted at the
right sizes, not that the text is legible, and no image is kept.

Cheap additions: have the self-test click outside the popover and wait for
`PopoverClosed { reason: Blur }`; write the `BitBlt` it already takes to a PNG and upload it
as a CI artifact; delete the unused fake branches or use them. Add the tray popover to the
play check at Sumeet's PC (`astromech-k5s5`), which the mission already leaves the visual
sign-off to.

## Finding 4: Useful: the popover has no keyboard operation, and three type details differ from `DESIGN.md` without a note

Recommendation: defer

The Win32 menu it replaces took arrow keys and Enter. The popover handles only `Esc`: no row
has a tab stop and there is no focus outline, which `DESIGN.md` requires for keyboard users
(the Focus row of the states table). The wordmark and `OPEN ASTROMECH` are caps without
tracking, where `design.md` §1 says "tracked" and `DESIGN.md` gives 0.12em and 0.06em; GPUI
0.3.0 has no letter-spacing style, so this is a toolkit limit, but neither the report nor
`design.md` records it. The `Pause voice` and `Kill switch` rows are 14 px, a size the type
scale does not have (Label is 13, Name is 15).

## Finding 5: Useful: the shipped `astromech-hud.exe` carries its CI hooks

Recommendation: defer

`--ci-self-test` (about 350 lines of `win.rs`: a screen `BitBlt`, a synthetic `Esc` and a
synthetic mouse click at fixed screen coordinates) and `--test-abort-on-show` are compiled
into the release binary, because they sit behind the same `gpui` feature as the daemon. Put
them behind a feature that only `ci.yml` turns on.
