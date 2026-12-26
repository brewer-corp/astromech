# Getting started

This page takes you from download to "gear down" by voice, and says how updates work.

## What you need

- Windows, with Elite Dangerous played on the same PC. astromech reads the game's journal
  and its files, so it cannot see a game running on another machine.
- About 800 MB of free space for the speech models, and a microphone. A headset mic is fine.
- A network connection for the first model download, for lookups (Spansh, Ardent Insight,
  EDSM) and for updates. Voice commands, callouts, keybinds and your history work without one.
- A keyboard key in Elite for each action you want to say by voice. astromech presses keys,
  not stick buttons. Settings checks this for you.

## Install

1. Download `astromech_<version>_x64-setup.exe` from the
   [latest release](https://github.com/brewer-corp/astromech/releases/latest).
2. Run it. It installs for your account only, with no administrator prompt, into
   `%LOCALAPPDATA%\astromech`.
3. The installer is not signed. Windows SmartScreen will say "Windows protected your PC".
   Choose **More info**, then **Run anyway**. Each release lists a SHA-256 checksum if you want
   to check the file first.

astromech then starts in the tray (the icons by the clock) and opens its window.

Run Elite and astromech normally. If one of them runs as administrator, Windows blocks the
key presses and astromech tells you so.

## First run

The window opens on **Now**. Until voice can work, the bar at the foot of the window names the first
thing missing, such as "Setup: push-to-talk not set". Click it to open [Settings](settings.md), where
everything is set in its own row. The rows it counts are marked with an orange "!"; "(recommended)" is
advice, and voice works without it.

1. **Push-to-talk.** Click **Set**, press the button, hat direction or key you will hold to speak, and
   **Save**. Do the same for the **kill switch** with a button Elite does not use. It is optional but
   recommended: it stops everything astromech is doing (see [Voice](voice.md#the-kill-switch)).
2. **Speech models.** Click **Download** (about 800 MB). They are checked against a SHA-256 hash and
   kept in astromech's data folder (see below). You can carry on while they download.
3. **Microphone.** Pick the mic you speak into while flying. This matters in VR, where Windows may
   switch its default to the headset. **Check level** says whether it hears you. Then **Calibrate**: a
   moment of silence and three phrases, so quiet speech is heard and room noise is not.
4. **Elite.** Both folders should say Found. They appear after Elite has run once on this Windows
   account; if yours are somewhere else, paste them in. Under **Keybindings**, **Show** lists each voice
   action with no keyboard key, and **Bind a key** gives it one.

When the line at the foot of the window is gone, start Elite, get into your ship in normal space, hold
push-to-talk and say "gear down". Try it somewhere an unexpected gear change cannot hurt.

If Elite is already running when you set push-to-talk or the kill switch, they take effect the next
time it starts; astromech says so when you save. [Settings](settings.md#general) describes every row.

## The tray icon

astromech lives in the tray and uses little memory until Elite starts. Closing the window ends
the window process completely, so it uses no browser memory while you fly; astromech stays in
the tray with push-to-talk, the kill switch and [callouts](callouts.md) still working. It loads
the speech models only while Elite (or its launcher) is running, and unloads them after Elite
has gone.

- Left-click the icon to open or bring up the window.
- Right-click to open the tray popover. Click outside or press **Esc** to close it. If Windows
  graphics are unavailable, astromech falls back to a standard Windows menu with the same
  actions.
  - **Header strip:** shows what astromech is doing ("Waiting for Elite", "Starting voice…",
    "Active · Voice ready", "Paused", "Kill switch on", or "Voice tester"). While Elite is
    running or you are following a route, a second line shows your current system, your ship and
    the next stop (`Next: <system>`, stop `n of N`).
  - **Attention rows** appear only when needed: **Save diagnostics…** if astromech crashed last
    time, **Finish setup** while something is missing, and **Restart to update** when a new
    version is ready.
  - **OPEN ASTROMECH** opens the window.
  - **Pause voice** / **Resume voice** turns push-to-talk listening off or back on. Spoken
    [callouts](callouts.md) carry on.
  - **Kill switch** appears while Elite is running. When the kill switch is on it reads
    **Re-arm**.
  - **Check for updates** asks GitHub straight away, the same as **Check now** in Settings. While a
    check, download or install is running it says so and does nothing. When a new version is found
    it downloads, and **Restart to update** appears (unless `apply` is `never`, which only reports that one is available).
  - **Quit astromech** stops the whole thing.

By default astromech starts with Windows, quietly in the tray, without opening its window. Turn
that off in [Settings](settings.md#window-and-startup).

## Updates

astromech checks GitHub for a new version about once a day, including while you play, and
downloads it when found. Updates are signed; astromech checks the signature before using one.

- **Settings, Updates and files** shows the version and whether an update is available. **Check now**
  asks straight away. When an update is ready, **Install and restart** closes astromech for a few
  seconds and reopens it. Elite can keep running.
- The tray popover has **Check for updates**, and shows **Restart to update** when one is ready.
- The first install is the setup.exe. Later versions are zips that replace astromech's files
  only. When the window's runtime has not changed, astromech downloads only the smaller core
  zip; otherwise it downloads the full zip. Your settings, saved window choices, history, logs
  and speech models are never replaced.
- In `astromech.toml` the `[update]` table has `check` (true or false), and `apply`: `ask`
  (the default, wait for you), `on_quit` (install when astromech quits) or `never`. Open the
  file from Settings, Updates and files, **Open**. With no file yet, that writes the sample, which
  changes no setting: its examples (push-to-talk, kill switch, paste) are comments you can uncomment.

If an update does not install, Settings says why. Run the setup.exe from the release page
instead; it keeps your data.

## Where things are kept

Everything astromech writes is in `%LOCALAPPDATA%\astromech\data`: the settings file
`astromech.toml`, your saved window choices (`ui-state.json`), the models, the journal history,
the star map, caches and logs. It never
writes to the game's folders. The one exception is your keybindings, and only when you ask
(see [Controls](controls.md)), with a backup first.

Uninstall from Windows Settings. The uninstaller keeps your data unless you tick the box to
delete it.

## If something is wrong

- While voice is missing something, the foot of the window says what ("Setup: ..."). Click it to fix it.
- **Settings** shows push-to-talk, the models, the microphone and calibration at a glance.
- **Diagnostics** shows whether astromech sees Elite, the voice state and the kill switch.
  **Save diagnostics** makes a zip of the logs for a bug report.
- If a page says astromech didn't answer and the message stays, open Diagnostics, or look in
  `data\logs`.
- Hold push-to-talk, say "gear down", and nothing happens: [Voice](voice.md#when-nothing-happens)
  has a checklist.

Next: [Voice](voice.md).
