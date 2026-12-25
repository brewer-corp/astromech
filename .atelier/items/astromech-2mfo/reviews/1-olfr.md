---
schema: atelier.review
schema_version: 3
round: 1
commit: 3d449ae7e1883f7e58089fa59b5c6ef301b63bdc
reviewers:
- thread:delegated-task:command%3Amcp%3A77f9c02d-5bc9-4c92-a889-c55aa3210361%3Adelegate-task%3Areview-astromech-2mfo-r1
model: claude-fable-5-2
verdict: conditional
created_at: 2026-12-25T08:03:27.615Z
---

## Summary

- **Complexity:** medium. One new crate (a 1,100-line Win32 and GPUI probe), one workflow, a toolchain bump for the whole workspace and a lock re-resolve. Nothing new ships to users.
- **Value:** high. `astromech-swgv` and `astromech-4kli` are blocked on these answers, and Fork 6 fixes the process layout for Phase 2.
- **Risk of merging it:** medium. The probe is not shipped, but the toolchain bump and the lock change reach the release build: `tokio` 1.53.2 to 1.55.0, `mio`, `libc`, `icu_*` and `toml` 0.8 all moved. A failure there shows in CI and one revert undoes it.

The value is worth the size. The change stays inside the item's scope.

The platform findings hold and the Fork 6 decision is sound. I approve on three conditions: two gaps in what the probe proves or hands to Sumeet, and one in what was checked before merge.

What I checked, and how:

- Read the whole diff `main...3d449ae7` against each Done when line.
- Checked every cited GPUI source line against the 0.3.0 crates in the local cargo registry. All hold: `platform.rs:423` panics on a failed first `attach_gpu()`, and `WindowingRequest::Headless` returns before it. `platform.rs:483` panics on the `VSyncProvider` thread. `events.rs:1358` panics inside the window's `window_procedure` (`window.rs:1471`), an `extern "system"` function with no `catch_unwind`, so the process aborts. `try_to_recover_from_device_lost` makes 5 tries, 850 ms with the 350 ms sleep. `gpui_platform_windows` has no `RegisterRawInputDevices` or `WM_INPUT`. `direct_write.rs` passes `DWRITE_FONT_STRETCH_NORMAL` at the five lines named. A popup gets `WS_EX_TOOLWINDOW | WS_EX_TOPMOST` plus `WS_EX_NOREDIRECTIONBITMAP` (`window.rs:502`, `:523`).
- Downloaded the artifact of run 51750146145. Its `gpui-probe-report.txt` matches the Report line for line. The run was on `7e7ba63d`; the two later commits change only `.atelier/` files.
- Started a second probe run on the reviewed head, [51752625104](https://github.com/brewer-corp/astromech/actions/runs/51752625104). It passed with the same results (focus, click-through, Raw Input, containment, memory within 0.05 MB), so the focus-dependent checks are 2 for 2 on hosted runners.
- Started the full `CI` workflow on the reviewed head, because it had never run on this branch: [51752246424](https://github.com/brewer-corp/astromech/actions/runs/51752246424). Linux and Windows both passed on 1.101.0, including the Tauri build. The first probe run's log confirms the reason for the bump: `error[E0658]` on `str::trim_prefix` in `gpui-macros` under 1.99.0.
- In a checkout of `3d449ae7` on Linux: `cargo deny check` and `cargo deny --features astromech-gpui-probe/gpui --target x86_64-pc-windows-msvc check` both pass. With the feature the audited graph holds `gpui`, `gpui_platform_windows`, `gpui_renderer_d3d11`, `tray-icon` and `ttf-parser`; without it, none of them. No new licence appears: `GPL-2.0-only` is `self_cell` (`Apache-2.0 OR GPL-2.0-only`), already in the default graph. `cargo tree` shows the probe has no dependencies on Linux and the default workspace graph has no GPUI on either target. `scripts/check-deps.py`, `scripts/check-guide.py` and `cargo fmt --check` pass.
- Read the three TTFs with fontTools: weights 400, 500 and 600, `usWidthClass` 5, the WWS bit set, a `tnum` feature, no `fvar`, the 2020 copyright and OFL text embedded, no Reserved Font Name. The advance widths give the measured 26.00 px and 46.96 px exactly.
- The two scripts that read mockgame's `keys.log` (`scripts/mvp_criteria.py`, `scripts/onboarding_smoke.py`) ignore the new `click` line.

What I could not check: anything on a real GPU or a real display. I ran no Windows code myself. Findings 1 and 2 rest on reading the GPUI source and on how Windows treats layered windows, not on a run.

One thing a tool already reports and I did not file: the default `cargo deny check` now prints an `advisory-not-detected` warning for `RUSTSEC-2026-0192`, because `ttf-parser` is only in the feature graph.

## Finding 1: Important: the demo card is 1536×1095 and centred on any display scaled above 100%
Recommendation: fix now

The case: Sumeet runs `gpui-probe.exe` beside Elite on a monitor at 125% or 150%. The probe is the gate for `astromech-4kli`, and it would show a dark panel over three quarters of the screen instead of a corner card.

Why: `primary_work_area()` (`win.rs:423`) returns physical pixels, because the exe embeds GPUI's manifest and is PerMonitorV2 aware (the artifact's exe contains it). `run_demo` passes those numbers to `WindowOptions.window_bounds` (`win.rs:561`), which GPUI reads as logical pixels of the display. `retrieve_window_placement` in `gpui_platform_windows/src/window.rs:1604` first calls `display.check_given_bounds`, which multiplies the centre by the scale factor and asks `MonitorFromPoint`. At 2560×1440 and 125% the centre lands at x = 2957, off the monitor, so GPUI takes `display.default_bounds()`: `DEFAULT_WINDOW_SIZE`, 1536×1095 logical, centred. With a second monitor to the right the point lands on that monitor and the check fails the same way. The card is topmost, click-through and 92% opaque, and the default mode shows it for 6 s in every 15.

CI cannot see this: the hosted runner is at 100%.

Condition to merge:
1. Compute the corner in logical pixels: divide the work area by the primary display's scale factor, or take the bounds from GPUI's display. Put the arithmetic in a pure function with one unit test at a scale of 1.5, written to fail first.
2. Record in `architecture.md` assumption 4 that `WindowOptions` bounds are logical pixels of the target display and that out-of-display bounds fall back silently to a centred 1536×1095 window. `astromech-swgv` and `astromech-4kli` both place windows by screen coordinates.

## Finding 2: Important: nothing proves the popup still paints once it is made click-through
Recommendation: fix now

The case: the popup passes every assertion while drawing nothing. `architecture.md` and the Report both say "open & painted", and assumption 4 is marked verified.

Why: `make_click_through_popup` (`win.rs:293`) adds `WS_EX_LAYERED` to GPUI's window after creation and never calls `SetLayeredWindowAttributes` or `UpdateLayeredWindow`. Windows documents that a layered window is not shown until one of them is called. That may not apply to a `WS_EX_NOREDIRECTIONBITMAP` window drawn through DirectComposition, but that is the assumption this item exists to prove. The probe checks `IsWindowVisible` (`win.rs:984`), which reads only the `WS_VISIBLE` style, and the font checks measure text layout, not pixels. `WindowFromPoint` skipping the window and the click landing in mockgame say nothing about paint either.

Condition to merge:
1. In `--ci`, with the click-through styles applied, read screen pixels inside the popup's rect (`BitBlt` or `GetPixel` on the screen DC): the 2 px accent bar must be Orange `#ff7100` and the card body must differ from mockgame's background. Fail the run otherwise.
2. If the assertion fails, add `SetLayeredWindowAttributes(hwnd, 0, 255, LWA_ALPHA)` after setting the styles, rerun, and record in `architecture.md` and `decisions.md` which was needed.
3. If the hosted runner cannot capture the screen at all (mockgame's own window reads back blank too), say in `architecture.md` assumption 4 and the Report that paint under these styles is unverified on CI, and make "the card is visible, in the corner, in Saira" the first check in the README's list.
4. If the card cannot be made to paint while click-through, do not merge on this verdict: record it under the stop gate and send the item back for another round.

## Finding 3: Important: what will land on `main` has not been checked, and the Report does not say the lock moved shipped dependencies
Recommendation: fix now

The case: the branch does not merge. `Cargo.lock` conflicts with `main`, which is 8 commits ahead and added `axum`, `rust-embed` and `tokio` 1.54.2 in `astromech-ydr6`. Resolving it produces a lock that no run has built, and `atelier affected` shows 0 merge checks configured, so the merge itself checks nothing.

Two more gaps in the proof as submitted, both now closed for the branch head by the runs above:

- The Report's check list is Linux only, for a change that bumps the compiler of Windows-only code and of the release build. The `CI` workflow triggers on pushes to `main` and on pull requests, so it never ran here.
- The lock change is not additive. Against the branch point it moved `tokio` 1.53.2 to 1.55.0, `mio` 1.2.4 to 1.2.6, `libc` 0.2.190 to 0.2.192, the `icu_*` crates 2.3 to 2.4, `toml` 0.8.2 to 0.8.23, and `proc-macro-crate` 2.0.2 down to 2.0.0. These are in the shipped app. The Report says only that it added the probe's dependencies.

Condition to merge:
1. Merge `main` into the branch and resolve `Cargo.lock` by letting cargo re-resolve it (`cargo metadata`), not with `cargo update`.
2. On the synced head, run `CI` and `GPUI Windows WARP probe` by `workflow_dispatch`. Merge only with both green, and put both run links in the Report.
3. List in the Report which shipped dependencies the final lock moved.

## Finding 4: Useful: the three font files cannot be regenerated from the repository
Recommendation: defer

The TTFs are modified binaries: instanced at `wdth=87.5`, `usWidthClass` forced to 5, the WWS bit set, name IDs 16, 17, 21 and 22 rewritten. `decisions.md` describes the recipe in prose, but no script is committed, so nobody can reproduce or audit the bytes, and `astromech-swgv` will need the same files in the HUD crate. Commit the fontTools script beside them, with the source font's URL and version.

## Finding 5: Useful: Fork 6 puts the tray icon and the popover in different processes, and says nothing about foreground rights
Recommendation: defer

`decisions.md` keeps `tray-icon` in `astromech-core.exe` and opens the GPUI popover from `astromech-hud.exe` on a tray click. Windows gives the right to take the foreground to the process that received the click, which is core. Unless core calls `AllowSetForegroundWindow` for the HUD's process in the click handler, the popover cannot activate, so it cannot close on click-away or take keys. This is solvable and belongs to `astromech-swgv`, but it follows from this item's decision, so record it under Fork 6 for that item to find.

## Finding 6: Useful: nothing says when the probe is removed, and the crate list omits it
Recommendation: defer

`docs/ARCHITECTURE.md` lists every crate under `crates/` except `astromech-gpui-probe`. The probe and `gpui-probe.yml` also outlive their purpose once Sumeet's check is done and `astromech-4kli` carries its own tests, and the workflow costs a 10-minute Windows run on every push that touches `crates/astromech-input`. Add the crate's line to the list, saying it is not shipped, and name in `astromech-4kli` that it deletes the probe and its workflow.
