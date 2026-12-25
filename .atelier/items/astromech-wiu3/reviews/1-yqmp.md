---
schema: atelier.review
schema_version: 3
round: 1
commit: 3971569d8372a3ba352723b8478b6ae1970a5631
reviewers:
- thread:delegated-task:command%3Amcp%3A61df86f6-1445-4d8c-9ce7-738ecd5cf74b%3Adelegate-task%3Areview-astromech-wiu3-r1
model: claude-fable-5-2
verdict: conditional
created_at: 2026-12-25T21:43:20.364Z
---

## Summary

**Sizing:**
- **Complexity:** low. One line of `deny.toml`, one README link, one paragraph of an internal checklist and one new Markdown file. No code and no new moving part.
- **Value:** high. The Release build fails on a tag with no `docs/releases/<tag>.md`, so alpha.7 cannot ship without the notes, and the `deny.toml` line closes a real gap in the licence audit.
- **Risk of merging it:** low. The notes become the GitHub release body, but a wrong sentence shows on reading and the body can be edited. The `deny.toml` change only widens what is checked.

The value is worth the cost. Two of the three parts are right as built. The third part, the `ffmpeg.dll` edit, should not be made at all (Finding 1).

**What I checked and how**, in a detached checkout of `3971569d`:

- `deny.toml`. Both commands in Done when line 1 pass (`advisories ok, bans ok, licenses ok, sources ok`). To see that the change does what it says, I temporarily banned `muda`, `dpi` and `keyboard-types` in a copy of each config. With the new config the Windows run fails on all three (`muda = 0.22.3`, `dpi = 0.1.2`, `keyboard-types = 0.8.3`). With `main`'s config it passes, so those three crates were not checked before and are now. The default run does not see them under either config, which is right: `tray-icon` is an optional Windows-only dependency of `astromech-app`, as the corrected comment says. Line 1 holds.
- `docs/releases/electron-cutover.md`. I read Electron's build arguments at the pinned tag `v45.8.2` (`shell/package.json` pins 45.8.2). The new sentence is false. See Finding 1. Line 2 does not hold.
- `docs/releases/v1.0.0-alpha.7.md`. `python3 scripts/check-release-notes.py` reports 47 open needs-human issues and 0 problems, `python3 scripts/check-guide.py` reports 23 pages and 0 problems, and `python3 scripts/check-deps.py` passes. I compared the file word by word with `v1.0.0-alpha.6.md`: no known limit was dropped, and every step that changed was changed for the cutover. `git log --first-parent v1.0.0-alpha.6..main` holds only the `astromech-p6lu` items, so nothing else merged since alpha.6 is missing from the notes. The four things `electron-cutover.md` says the notes must say are all there, and the Fork 7 paragraph is the checklist's text. Claims I checked against sources, which held:
  - The sizes come from Release build run 51814404183 on `main` at `84d55cf4`: setup.exe 127.5 MB, full zip 174.8 MB, core zip 23.6 MB, install size 417 MB.
  - The popover's contents, left and right click, and the fallback menu match `docs/guide/getting-started.md` and `crates/astromech-app/src/tray.rs` (`dark_menus`). The helper starts at boot (`host.rs`, `hud.start()`), so the astromech-k5s5 step is right to look for `astromech-hud.exe` in Task Manager.
  - The corner card's callout list, six seconds, top right of the game's monitor and the settings switch match `docs/guide/callouts.md` and `docs/guide/settings.md`. `WindowsNotifier` is gone from `crates/`.
  - The astromech-d0zh step now names `astromech-core.log`. That is right: `crates/astromech-api/src/state.rs` passes `astromech_log::log` to `astromech_odyssey::journal_state`.
  - The leftover WebView2 profile folder and its removal match `installer/astromech.nsi` (`un.Settings, logs and speech models`). The 45 second wait matches `update.rs`. `scripts/app_cost.py` exists.
  - `README.md` links to the new file.

  Line 3 holds.

**What I could not check:**
- The branch is not pushed, so no workflow ran on `3971569d`. CI runs `cargo deny` with the same two commands I ran here.
- The sizes are from a `0.0.0-dev` build of `main`, not from the tag's build, which will differ slightly.
- Nothing in the notes about behaviour on Windows was run here. I checked it against code and the guide only.

Verdict: conditional. The fix for Finding 1 is fully determined (restore one file to `main` and correct the item's record), so it needs no second round.

## Finding 1: Critical: the ffmpeg.dll edit makes a correct note false

Recommendation: fix now

Done when line 2 says `docs/releases/electron-cutover.md` "accurately states that stock Electron's bundled `ffmpeg.dll` is already open-codecs-only". It is not, so the line cannot hold, and the edit replaces a correct paragraph with a wrong one.

Evidence, from `electron/electron` at tag `v45.8.2`, the version `shell/package.json` pins:

- `build/args/all.gn`, which every Electron build imports: `ffmpeg_branding = "Chrome"` and `proprietary_codecs = true`.
- `build/args/ffmpeg.gn`, which builds only the separate `ffmpeg-v<version>-<platform>.zip`: `ffmpeg_branding = "Chromium"` and `proprietary_codecs = false`.
- `build/args/release.gn` says it in words: "By default, Electron builds ffmpeg with proprietary codecs enabled. In order to facilitate users who don't want to ship proprietary codecs in ffmpeg ... we build ffmpeg as a shared library."

So the `ffmpeg.dll` inside stock Electron does include the H.264 and AAC decoders, and the separate zip is the build without them. That is what the paragraph on `main` said.

The edit also removes the choice the paragraph exists to put to Sumeet before the tag. `main` describes two options: ship Electron's file as it is, or have `shell/scripts/stage.js` swap in the zip's build. The new text says the bundled file is already free of those codecs and that the zip is "for users who want to replace it", which reads as if there is nothing to decide.

Fix:
- Restore the paragraph to `main`'s text: `git checkout main -- docs/releases/electron-cutover.md`.
- In the item's record, remove the `ffmpeg.dll` clause from the Goal, strike Done when line 2 with the reason, and replace the Report's "Fixed the `ffmpeg.dll` codec wording" line with one that says the note was checked against Electron's build arguments and left unchanged.

The release notes file itself makes no codec claim (it says only "Chromium's dynamically linked LGPL-2.1 `ffmpeg.dll`"), so it needs no change for this.

## Finding 2: Useful: "or on a second monitor" in Known limits is not what the card does

Recommendation: defer

The new Known limits line reads: "They appear over Elite in Borderless or Windowed mode (or on a second monitor); desktop popups cannot appear over DX11 Exclusive Fullscreen".

The card goes on the monitor that holds Elite's window, and on the primary monitor only while no such window is open (`game_monitor` in `crates/astromech-hud/src/win.rs`). The guide says the same: "the top right of the screen Elite is on". A player with Elite in exclusive fullscreen on one monitor and a second monitor beside it can read the parenthesis as "the card shows on the other monitor instead", which it does not.

Fix: delete "(or on a second monitor)". It is four words in a file Finding 1's fix does not touch, so it is cheapest done in the same pass.

## Finding 3: Useful: astromech-g80r's record still describes the PowerShell notification check

Recommendation: defer

The notes give astromech-g80r a new step: check the corner popups in Borderless mode (focus, click-through, FreeSync/VRR, the switch). The item's own record was not changed. Its title is "Check callout notifications on Windows", and its Done when asks for a notification that appears, a logged "notification failed (PowerShell …)" line and the Do Not Disturb behaviour. `WindowsNotifier` was deleted in astromech-4kli, and both that item's report and the mission's record call astromech-g80r moot. No open needs-human item covers the popup check that the notes now describe.

The case: the notes ask for a result written down for each issue ID. Whoever records the popup result on astromech-g80r finds a Done when that no evidence can meet, so the item can never close.

This change did not cause it. The checker demands every open needs-human ID exactly once, and reusing the ID was a fair way to keep it green. The fix is planning work on `main`: either rewrite astromech-g80r's title, Goal and Done when to the corner popup check, or drop it and file a needs-human item for the popup check, then put that ID in the notes.
