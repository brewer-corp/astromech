# Settings

Settings has four pages: **General**, **Data sharing**, **Diagnostics** and **Voice tester**.
This page covers General and Diagnostics. See [Data sharing](data-sharing.md) and
[Voice tester](voice-tester.md) for the others.

Each row is a label on the left and its value on the right, with the action beside it. A switch or a
choice takes effect when you click it, and a short message in the corner confirms it. If a change is
refused, the reason stays under its row and the row keeps its old value. If the window cannot reach
astromech's background process it says so, and nothing can be shown; it starts with the window, so
open Diagnostics if that stays.

## General

If something in `astromech.toml` could not be used, a line at the top says so, with **Open the file**.

### Window and startup

- **Text size.** The size of all text in the window, from **90%** to **130%**, applied at
  once. It starts at 100% on every screen and only changes when you change it. Making the
  window bigger shows more; it never makes the text bigger. If you used an earlier version, a
  size of 145% or more goes back to 100%, 115% becomes 110%, and Smaller, Normal or Larger
  becomes 90%, 100% or 110%.
- **Start with Windows.** On by default after install. astromech starts quietly in the tray and
  waits for Elite, so voice is ready when you launch the game.

### Voice

- **Push-to-talk** and **Kill switch.** Click **Set** or **Change**, press the button, hat direction or
  key you want, then **Save**. **Press again** takes another press, and **Cancel** or **Esc** leaves the
  button as it was. The two cannot be the same button. If Elite already uses it, the row says for what.
  astromech only listens to the press; it sends nothing to the game. If push-to-talk is not set, voice
  cannot listen and the row is marked with an orange "!". If Elite is running, voice uses the new button
  the next time Elite starts, and the message says so.
- **Speech models.** "Installed", the download progress, or "Not downloaded (about 800 MB)"
  with a **Download** button.
- **Listen while Elite runs.** Off, astromech ignores push-to-talk, the same as **Pause voice** in the
  tray. [Callouts](callouts.md) keep going.

### Microphone

- **Device.** "Windows default", or a microphone by name. astromech records that one even when Windows
  changes its default, as it can when you put on a VR headset. **Check level** records two seconds and
  says whether the level is good, quiet or silent. A chosen microphone that is unplugged stays in the
  list as "(not connected)".
- **Calibration.** "Ignores clips quieter than -45 dBFS" for example, or "Not calibrated (recommended)". **Calibrate** (or **Run again**)
  opens a dialog: a moment of silence, then three phrases. It measures the room and your voice on this
  mic, so quiet speech is not dropped and background noise is not heard as words. Do it again after
  changing mic or headset.

### Elite

- **Bindings folder** and **Journal folder.** Where the game keeps your keybindings (Options\\Bindings,
  under Frontier Developments) and its journals (Saved Games), each marked Found or Not found. Both
  appear after Elite has run once on this Windows account. If yours are somewhere else, type or paste the
  folder and **Save**; empty the box and save to go back to the usual place.
- **Game install.** Optional: without it, Elite's built-in presets are not listed, but your own are.
  **Check again** looks for the folders and the install, and reads your presets again.
- **Keybindings.** Whether your active preset gives voice what it needs. **Show** lists each action with a
  problem. An action with no keyboard key has **Bind a key**: press the key you want and astromech writes
  it into your preset (see [Controls](controls.md#the-bind-dialog)).

### Controllers

The sticks, throttles and pads Elite can see. **Check again** looks for one you have just plugged in.
**Test** shows the last button or key pressed, until you click **Stop**. Elite reads only buttons 1 to 32
on each device.

### Voice responses

- **Speaker.** British or American voices. **Preview** speaks a sample line.
- **Filter.** Natural, Cockpit (the default) or Harsh. See [Voice](voice.md#spoken-replies).
- **Speed.** 0.7 to 1.3 in steps of 0.1. "Normal" is the filter's own pace.

The next reply uses the change. Preview needs the speech models.

### Callouts

**In-flight corner popups** turns the [corner popup](callouts.md#in-flight-corner-popups) on or off: a
small card in the top right of the game's screen. It is on until you turn it off, and the switch applies
at once. Turn it off if you play in VR or want voice only. It is saved as `corner` under `[popups]` in
`astromech.toml`.

Under it, one row for each [callout](callouts.md): whether it is spoken, and its cooldown in seconds, how
long it stays quiet after it speaks. Type a new number (0 to 86400) and press Enter or click away;
**Reset** returns to the callout's own cooldown. The change is saved to `[callouts.<id>]` in
`astromech.toml` and applies from the next time Elite starts, not to a session already running. If you
also edit `astromech.toml` by hand, a hand-written value shows here too.

### Prospector callouts

One box per ore, in percent. When a prospector limpet reports a rock with at least this much of
an ore, astromech reads it out ("Platinum 34%."). An empty box turns that ore off, and **Reset**
returns to the default. A motherlode is always read out. The defaults are 20% for Platinum, 25%
for Low Temperature Diamonds, Painite and Osmium, 30% for Palladium, Bromellite and Tritium. Ores
without a default are only called out as a motherlode. See [Callouts](callouts.md#prospector).

### Updates and files

- **Version.** The installed version. **Release notes** opens the GitHub releases page.
- **Updates.** "Up to date", "<version> is available", "is ready to install" or an error.
  **Check now**, or **Install and restart** when one is ready. See
  [Getting started](getting-started.md#updates).
- **Config file.** The path of `astromech.toml`, with **Open**. If there is no config file yet, **Open** writes the sample one. It changes no
  setting: the button examples in it, including a Scroll Lock kill switch, are comments. Keep the name exactly
  `astromech.toml`: if Notepad saves it as `astromech.toml.txt`, astromech reports the file it
  found instead.
- **Logs.** The log folder, with **Open folder**.

## More in the config file

Some settings have no row yet and live in `astromech.toml`. Edit it with astromech closed, or
restart afterwards.

| Setting | What it does | Default |
|---|---|---|
| `[controls]` `rearm_hold_ms` | How long to hold the kill switch to re-arm | 1000 |
| `[voice]` `min_hold_ms` | Push-to-talk holds shorter than this are dropped | 300 |
| `[voice]` `min_level_dbfs` | Clips quieter than this are dropped (calibration sets it) | -45 |
| `[voice]` `tts` | `false` prints replies in the log instead of speaking them | true |
| `[voice]` `save_clips` | Keep your push-to-talk recordings in `data\clips` for debugging | false |
| `[actions]` `dry_run` | Log key presses instead of sending them | false |
| `[update]` `check`, `apply`, `feed` | Update behaviour | true, `ask` |
| `[game]` `game_dir` | Where the game is installed, if astromech cannot find it | empty |
| `data_dir` | Where history, caches and models are kept | `%LOCALAPPDATA%\astromech\data` |

A value that does not fit its setting (a word where a number goes, say) is ignored on its own: that
setting uses its default and the rest of the file applies. The log lists each one with its line, and
Settings (at the top) and Diagnostics say "These config values were ignored", with the keys and lines.
A `[callouts.<id>]` section whose id is not a callout is skipped the same way. A key astromech does not
know is skipped without a message, so check the spelling if a setting seems to do nothing. If the file is
not valid TOML at all (a missing bracket, an unclosed quote), astromech cannot read any of it and runs
with every default, including no push-to-talk and no kill switch, until you fix it. The foot of
the window then says "Setup: config file has an error (see logs)".

Fix the file and save it: you do not need to restart. The next time the window or tray checks, astromech
reads it again, uses what is in it and updates or clears the message. Its settings then apply as after a
change made in Settings (buttons and microphone from the next session).

## Diagnostics

What astromech sees right now, and a way to collect a bug report.

- **Version, Elite, State, Voice, Kill switch, Setup, Process.** "Elite" is Not running,
  Launcher open or Running. "State" is Idle until Elite starts, then Active. "Setup" lists what
  is still needed, or Done.
- **Save diagnostics.** Writes a zip with the logs, the last crash, the keybinds health report,
  your `astromech.toml` and a short system summary. Your Windows user name and profile paths are
  replaced in the text. It does not include your journals, speech recordings or history, but the logs record what you said, as text. The
  page shows where the zip was saved (a `diagnostics` folder in the data folder); attach it to a
  GitHub issue.
- **Open log folder.**
- If astromech crashed last time, a note says so, with the suggestion to save diagnostics.
- **EDDN.** Whether sharing is on and how many messages are waiting, the gateway's answers and
  the messages that were not sent, each with the reason. See [Data sharing](data-sharing.md).

The key tester is in [Controls](controls.md#key-tester).
