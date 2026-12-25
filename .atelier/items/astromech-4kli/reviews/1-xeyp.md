---
schema: atelier.review
schema_version: 3
round: 1
commit: 14e98aff71ac9f521ae62e80df85122f1fd0e1e9
reviewers:
- thread:delegated-task:command%3Amcp%3A4b575564-8b29-434e-a213-fbda5639c603%3Adelegate-task%3Areview-astromech-4kli-r1
model: gemini-4-neon
verdict: approve
created_at: 2026-12-25T15:58:39.795Z
---

## Summary

**Sizing:**
- **Complexity:** medium — introduces the core `Popups` policy/timer module, extends the `astromech-hud` JSON wire protocol and GPUI renderer with a click-through corner window, wires route-arrival and allowlisted callout delivery, deletes `WindowsNotifier`, and adds a persisted Settings toggle across Rust and Svelte.
- **Value:** high — delivers the Phase 2 in-flight corner callout surface of mission `astromech-p6lu` and removes the legacy PowerShell WinRT toast path.
- **Risk of merging it:** medium — renders a topmost Win32/GPUI surface over the live game on Windows, mitigated by process-isolated GPUI, an immediate Settings off-switch, and Windows CI verification of focus preservation, click-through, composited pixels, in-place replacement, and idle detach against `mockgame.exe`.

The value is clearly worth the complexity and risk; scope matches the five Done when lines and `.atelier/missions/astromech-p6lu/design.md §2` with no unnecessary additions.

**What was checked and how:**
- Read the full diff (`git diff main...14e98aff71ac9f521ae62e80df85122f1fd0e1e9`, 39 files) against the five Done when lines, `.atelier/missions/astromech-p6lu/design.md §2`, `.atelier/missions/astromech-p6lu/architecture.md`, `DESIGN.md`, and `CONTRIBUTING.md`.
- Cross-checked `crates/astromech-hud/src/win.rs` against the installed `gpui-0.3.0` and `gpui_platform_windows-0.3.0` sources in the Cargo registry: confirmed `WindowKind::PopUp` sets `WS_EX_TOOLWINDOW | WS_EX_TOPMOST | WS_EX_NOREDIRECTIONBITMAP` and `SW_SHOWNOACTIVATE` for `focus: false`, verified `callout_logical_origin` and `place_callout` coordinate math across primary, secondary, and scaled displays, verified `line_clamp` sets `overflow_hidden()`, and confirmed `make_click_through` preserves DirectComposition without `SetLayeredWindowAttributes`.
- Traced `Desk::arrive` / `arrival_card` against `timeline()`, `Route::from_game()`, and `route_follow`, and traced `callouts::router` + `Popups::show` ordering on live `FSDJump` (confirming why route cards hold their 6 s against notices fired on the same jump, and confirming `WindowsNotifier`, `Background`, `NOTIFY_GAP`, and `platform_notifier` are cleanly removed).
- Verified `atelier check` passes cleanly, verified `974a9931..14e98aff` only modifies `.atelier/items/astromech-4kli/item.md`, and inspected both green GitHub Actions runs at `974a9931` (`51808226922` Linux + Windows CI including `--ci-callout-test` pixel/focus/click-through/idle-CPU logs and real GPUI containment test, and `51808228952` Windows release app-cost run).

**What could not be checked:**
- Live run on Windows alongside Elite Dangerous itself, multi-monitor setups, >100% DPI scaling, and FreeSync/VRR behaviour (the Windows CI runner is single-monitor 1024x768 at 100% scale with WARP and `mockgame.exe`).

Every Done when line holds. Two minor non-blocking items are noted below.

## Finding 1: Useful: Callout card caps labels use 11 px text, below DESIGN.md's 12 px floor

Recommendation: defer

In `crates/astromech-hud/src/win.rs`, `caps(...)` renders the card's top line (`ROUTE · STOP n OF N`, remaining jumps, notice category) and route marks (`SCOOPABLE`, `NEUTRON`, `REFUEL`, `OFF ROUTE`) at `text_size(px(11.0))`. `DESIGN.md` sets a 12 px floor ("never by going below 12 px"; `Meta` is the smallest role at 12 px), which `design.md` applies to both GPUI surfaces and which `TrayPopoverView` in the same file obeys everywhere (`12.0`–`15.0`). Bumping `caps(...)` to `12.0` (with `TOP_H` adjusted from `14.0` to `15.0` or `16.0`) would keep the card strictly inside the design system's typography floor, though the current 11 px semibold caps are legible enough that merging is fine without it.

## Finding 2: Useful: Popups::show treats a route card as still active until the timer thread clears it

Recommendation: defer

In `crates/astromech-core/src/popups.rs`, `Popups::show` suppresses notices whenever `st.showing.as_ref().is_some_and(|c| c.route)` without checking whether `SHOWN_FOR` has already elapsed on `s.clock.now()`. Under `ManualClock` with `Popups::start()`, `advance()` runs the timer synchronously so tests do not observe a gap, but on `SystemClock` (or if a test calls `Popups::new` without `start()`) a notice arriving right at 6 s before the timer thread acquires `state` would still be dropped. Checking `c.route && s.clock.now().saturating_duration_since(c.since) < SHOWN_FOR` closes that race in one line.
