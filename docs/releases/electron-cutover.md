# The first release with the Electron window: what its notes and its tag need

Not a release's notes. This is the checklist for whoever writes `docs/releases/vX.md` for the
first release after v1.0.0-alpha.6, the last one built with Tauri and WebView2 (mission
astromech-p6lu). Delete this file once that release is published.

## Its notes must say

1. **Five things you saved in the window are reset once.** Paste this, or say the same:

   > **Updating from alpha.6 or earlier resets five things once.** Your saved ship engineering
   > plans, your Odyssey suit picks, the controller preset you picked, the Controller page's
   > activity filter and whether the route sidebar is folded were kept by the old window, inside
   > its browser storage, and the new window can't read that. After this update, set them
   > again. From this release on astromech keeps them in its own data folder (`ui-state.json`),
   > so they survive every later restart and update. Everything else carries over untouched:
   > your settings, bindings and device layouts, history, routes, search filters, text size,
   > microphone calibration, learned phrases and speech models.

   This is decision Fork 7 of the mission (`.atelier/missions/astromech-p6lu/decisions.md`):
   the old values sit in WebView2's LevelDB profile, which nothing reads reliably.

2. **The window is a separate program now, and the download is larger.** The app in the tray
   (`astromech-core.exe`) no longer contains a browser. Opening the window starts
   `shell\astromech-window.exe` (Electron); closing it ends every process of it. The installer
   and the first update are larger for it (the release run's smoke test prints the install's
   size; the workflow artifact lists the zips' sizes). Later updates that keep the same
   Electron version download only the small zip.

3. **How to update.** From alpha.4 or later: tray, **Check for updates**, then **Restart to
   update**, as before. The update is the full zip once. Running the new setup.exe over the
   install works too. Windows no longer needs WebView2.

4. **What was not checked in the game**, as every release's notes list: at least the window in
   front of Elite on the desktop and in VR, and the frame-time cost next to Elite
   (astromech-7ck3), whose step now names `scripts/app_cost.py`.

## Before the tag

- **Sumeet decides about `ffmpeg.dll`.** Electron's `shell\ffmpeg.dll` is Chromium's FFmpeg,
  LGPL-2.1-or-later (stock Electron already builds it with open codecs only, without
  patent-encumbered H.264/AAC), and it ships unchanged as Electron provides it, with its notice
  in `shell\LICENSES.chromium.html` and the terms in `NOTICE.md`. Electron also publishes a
  separate `ffmpeg-v<version>-win32-x64.zip` library for users who want to replace it. The
  window can't start with `ffmpeg.dll` missing. The mission's Authority leaves this to him.
- **He should also know what else Electron brings.** Chromium itself contains LGPL and MPL
  code inside `astromech-window.exe` (WebKit's parts of the rendering engine, hunspell,
  Symphonia, NSPR), which no Electron app can take out. `NOTICE.md` says so. The mission's
  Authority reserves "other copyleft dependencies" for him, and these arrived with the
  decision to use Electron.
- **The release run is green on the tag's commit**, with the `upgrade` job from
  v1.0.0-alpha.6: that job is the only test of the route every existing install takes.
- **`latest.json` is signed and verifies** (`sign-update --verify`, which the run does when the
  key is set): installs of alpha.6 check it against the key built into them.
- **Leftover the update does not remove:** the old window's browser profile,
  `%LOCALAPPDATA%\io.github.spadaval.astromech`. It is harmless. The uninstaller removes it
  when its "Settings, logs and speech models" box is ticked.
