---
schema: atelier.item
schema_version: 3
id: astromech-g5ba
title: Build thin on-demand Electron desktop shell and stdin/stdout window supervisor
status: approved
mission: astromech-p6lu
labels:
- feature
priority: high
blocked_by:
- astromech-ydr6
implementers:
- thread:delegated-task:command%3Amcp%3A77f9c02d-5bc9-4c92-a889-c55aa3210361%3Adelegate-task%3Aimpl-astromech-g5ba-r1
ready: null
trivial: null
caused_by: null
created_at: 2026-12-25T06:23:36.461Z
---

## Goal

Create the thin, pinned Electron window shell (`shell/`) that loads the Svelte app directly
from `astromech-core`'s localhost HTTP + SSE server, and build the Rust stdin/stdout JSON
supervisor that spawns, focuses (with `AllowSetForegroundWindow` across the 3-process chain),
routes, tracks `UiState` (`window`, `page`, `window_pid`), and cleanly tears down Electron on
demand so zero Chromium processes exist when the window is closed.

## Ready for review

- [x] A minimal Electron shell package (`shell/`) communicates with the Rust supervisor over
  bidirectional stdin/stdout JSON lines (matching `astromech-voice-worker.exe`): receives
  `{"cmd": "init", "http_port", "token", "route", "debug_port"}` over stdin (token never in
  argv), handles `{"cmd": "focus", "route"}` (`win.restore(); win.show(); win.focus()` + route
  navigation) and `{"cmd": "quit"}`, and emits `ready` (with PID), `page_loaded` (route + ms),
  `route`, and `closed` events on stdout.
- [x] Renderer security is locked down: `contextIsolation: true`, `nodeIntegration: false`,
  `sandbox: true`; preload exposes only `Object.freeze({ token })` on
  `window.__ASTROMECH_SHELL__`; `webContents.setWindowOpenHandler` denies popups and
  `will-navigate` blocks navigation outside `http://127.0.0.1:<http_port>`;
  `render-process-gone` logs and reloads (or exits cleanly on repeated crash so the supervisor
  can reopen).
- [x] The window enforces `DESIGN.md`'s minimum size (`1100 × 700` logical px, refitted down to
  the display work area on smaller screens and on display/DPI changes, matching
  `app/src-tauri/src/window_size.rs`), dark Windows titlebar, and `--remote-debugging-port`
  forwarding when requested for CI smoke tests.
- [x] Closing the window (`WM_CLOSE` / X) exits Electron cleanly with zero lingering
  Electron/Chromium child processes. Opening again while already open passes
  `AllowSetForegroundWindow` along the process chain (second-start → daemon → Electron) and
  focuses the existing window (verified by checking the Electron window becomes foreground).
- [x] `UiState` exposes `window_pid: Option<u32>` alongside `window`, `tray`, and `page`, and
  the Rust supervisor detects unexpected Electron exit via stdout EOF so the daemon, tray,
  voice, and Raw Input keep running and the next Open respawns cleanly. Covered by automated
  supervisor protocol/lifecycle tests.
- [x] Electron licence files (`LICENSE`, `LICENSES.chromium.html`) are wired to travel with
  the packaged `shell/` tree.

## Scope

In: `shell/` Electron package, preload bridge, navigation/crash hardening, window-size/DPI
rules, stdin/stdout JSON control protocol, `AllowSetForegroundWindow` chain, `UiState::window_pid`,
and Rust supervisor module + tests.

Out: deleting Tauri or cutting over CI/NSIS/updater (`astromech-0enr`), GPUI surfaces
(`astromech-swgv`, `astromech-4kli`), or rewriting Svelte screens.

## Context

Completes the Electron half of Phase 1 so `astromech-0enr` can switch `astromech-app`, CI,
packaging, and smoke harnesses cleanly in one atomic cutover.

## Report

The headless `astromech-core` now opens its window as an Electron shell that it starts on demand
and that leaves no process behind when the window closes. On Windows CI, with the real core, the
staged shell and the built page, the first page loaded 810 to 884 ms after the shell started
(three runs), the window closed with no shell process left within 0.3 s, and a second start
brought the open window to the front where a request with no foreground right passed along left
it behind.

The Tauri build is untouched apart from `UiState.window_pid`, and still builds and passes clippy
on Windows. Nothing ships the shell yet: the installer, the updater and the cutover are
`astromech-0enr`.

What was built:

- **Shell** (`shell/`, about 560 lines of plain JS checked with `tsc --checkJs`): Electron pinned
  at exactly 45.8.2 (Chromium 156) in `package.json` and `pnpm-lock.yaml`. Only `src/main.js`
  touches Electron. What it decides with is in `protocol.js`, `window-size.js`, `crashes.js` and
  `lines.js`, which the unit tests run in Node.
- **Protocol**: the shell reads `init` from stdin synchronously, before Electron is ready, because
  Chromium takes its DevTools port and profile folder only then. It is started with no arguments
  at all, so the token is in no command line. `focus` and `quit` follow on stdin; `ready`,
  `page_loaded`, `route` and `closed` go out on stdout with `fs.writeSync`, so none is lost when
  the shell exits next. When stdin ends (the core quit or died) the window closes.
- **Lock-down**: `contextIsolation: true`, `nodeIntegration: false`, `sandbox: true`. The preload
  asks the main process for the token, which answers only the window's top frame while it is on
  the core's origin, and exposes `Object.freeze({ token })` as `window.__ASTROMECH_SHELL__`.
  New windows are denied, `<webview>` can't attach, and `will-navigate`, `will-frame-navigate` and
  `will-redirect` are stopped for anything off `http://127.0.0.1:<http_port>`. A page whose
  process dies is reloaded, up to three times in a minute; at the fourth the shell exits 1
  without reporting `closed`, and the next open starts a new one.
- **Window rules**: opens at 1200 x 800 with a minimum of 1100 x 700, both brought down to the
  display's work area where that is smaller, and the minimum is set again on a move to another
  display and on `display-metrics-changed`. The arithmetic follows
  `app/src-tauri/src/window_size.rs`. `nativeTheme.themeSource = "dark"` gives the dark title bar.
  `debug_port` becomes Chromium's `remote-debugging-port` switch.
- **Supervisor** (`crates/astromech-core/src/window.rs`): `Supervisor::open` starts the shell or
  sends `focus`, a reader thread follows its events, and the end of its stdout is the end of the
  window however it ended. The window counts as open from the start of the shell until its
  process has gone, so "no window" means no Electron or Chromium process. An open that arrives
  while the old shell is closing is queued and starts a new shell once it has gone. `close` sends
  `quit`, waits 5 s and then ends the process. The core logs
  `window: page loaded <ms> ms after start`, `window: closed`, or that the shell exited without
  closing the window. The shell's stderr goes to `astromech-window.log`.
- **Wiring** (`app.rs`): `Headless` holds a supervisor when `run()` builds it
  (`Shell::installed`: `<exe dir>/shell/astromech-window.exe`, profile in `<data>/window`), and
  `--webview-debug-port` reaches the shell. With no shell beside the exe, opening the window is
  an error that names the missing file and the core runs on. `UiState.window_pid` is the shell's
  pid; in the Tauri host it is the app's own pid while the window is open. `UiState.ts` is
  regenerated.
- **Foreground**: a second start calls `AllowSetForegroundWindow(<running core's pid>)` before it
  asks for the window (`app::begin`), and the core calls it for the shell's pid before `focus`
  and after starting a shell.
- **Licences and staging** (`shell/scripts/stage.js <out>`): makes the `shell/` folder that goes
  beside the core: the pinned Electron with its exe renamed `astromech-window`, its default app
  removed, and this package as `resources/app/`. It fails unless `LICENSE`,
  `LICENSES.chromium.html`, `version` (the Electron version) and the exe are there. CI's Windows
  job stages to `target/debug/shell` this way; `astromech-0enr` can point the installer at the
  same command.

Tests:

- `crates/astromech-core/tests/window.rs`, 7 tests against a stand-in shell
  (`tests/support/fake_window.rs`, a real child process on real pipes): the `init` line and the
  empty argv, `focus` at a page, a closed window opened again, a dead shell noticed and
  replaced, an open that arrives while the old shell is closing, a shell that ignores `quit`,
  and the refusals with no server or no shell. The stand-in writes noise on stdout before
  `ready`, as Electron does on Windows. I ran the file 40 times in a row with no failure.
- `shell/test/`, 18 unit tests of the protocol, the size rules, the crash count and line reading.
- `shell/e2e/shell.test.js`, 5 tests of the staged shell against a stand-in for the core that
  serves a page under the core's CSP: the page sees `{token}`, frozen, and no Node globals; a
  popup is denied; a navigation off the server never reaches a second server; the token is in no
  process's command line; `quit` gives `closed`, exit 0 and no process left; the core going
  closes the window; a page that keeps being killed is reloaded three times and then the
  shell exits 1. Each of three
  mutations (Node in the page, popups allowed, navigation not blocked) made it fail.
- `scripts/window_smoke.py`, the real core with the staged shell and the built page. On Windows
  it also checks the minimum size against the work area, the dark title bar
  (`DWMWA_USE_IMMERSIVE_DARK_MODE`), `WM_CLOSE`, and the foreground. For the foreground it puts
  a decoy window in front and sends it a key, so the last input is the harness's and Windows'
  foreground lock applies. Then a second start of `astromech-core.exe` with the window open, one
  with it minimised, and one through the `astromech-shell.exe` forwarder each bring the window
  to the front. A last open over the control API alone, which passes no right along, leaves it
  behind. That last line is reported, not gated, since a session may keep no lock.

Three faults CI found that Linux could not show, each fixed at its cause:

- Electron writes a blank line to stdout as it starts on Windows. The supervisor and the e2e
  now read an event from the first `{` of a line and pass over anything else.
- In Electron's main process on Windows `process.stdin` is a stream that has already ended, so
  the shell took the core for gone and closed its window at once. It now reads fd 0 as a pipe
  (`net.Socket`).
- The e2e staged under `target/`, which CI's Rust cache saves and prunes. The run after the
  first green one found a half-removed tree there, which the stage script won't replace. It now
  stages under `shell/node_modules/.cache`.

I also found my own foreground check too weak and fixed it. The Alt tap that puts the decoy in
front lands on the app's window when that is in front, and Windows lets the process that took the
last input come forward unaided, so the control case came forward too (run 51757166383). With the
key sent to the decoy the control stays behind (run 51759213209).

Where this departs from the item's wording:

- `focus` calls `win.restore()` only when the window is minimised, then `show()` and `focus()`.
  Restoring a maximised window would shrink it.
- `init` carries one more optional field, `user_data_dir`, so Chromium's profile sits with the
  app's data (`<data>/window`), also in the portable layout.
- No permission handlers were added. Denying all would break the page's
  `navigator.clipboard.writeText`; the page is our own and can't leave its origin.

For the lead, outside this item:

- **Filed `astromech-l7pn` (high), on this branch.** The page keeps engineering plans, Odyssey
  picks and the picked preset in `localStorage`, which is per origin, and the core's HTTP port
  changes on every start. Once the window is the shell that state is lost on each restart. It
  should land with or before `astromech-0enr`.
- For `astromech-0enr`: the staged exe still has Electron's icon and version resource. The
  staged tree's `version` file is there for `shell_version`. `astromech-window.log` is started
  over with each window and is not in the diagnostics zip. The NOTICE and third-party credits
  don't mention Electron yet, and Electron's `ffmpeg.dll` is LGPL.
- `scripts/window_smoke.py` needs `psutil`. CI installs it in the Windows job.
- I pushed `astromech-g5ba` to `origin` to run CI on it, and used a throwaway branch
  `astromech-g5ba-ci` with a trimmed workflow for the Windows-only runs. That branch is deleted.
- `main` (with `astromech-2mfo`) is merged in, with no conflicts.

Checks, on Linux at the merged tree unless said:

- `cargo fmt --all --check`: clean.
- `cargo clippy --workspace --all-targets --locked -- -D warnings`: clean.
- `cargo test --workspace --locked`: exit 0, 1457 passed, 0 failed, 3 ignored.
- `cargo deny check`: advisories, bans, licenses, sources ok.
- `python3 scripts/check-deps.py`: OK (34 crates). `python3 scripts/check-guide.py`: 0 problems.
- `shell/`: `pnpm install --frozen-lockfile`, `pnpm lint`, `pnpm check` clean; `pnpm test` 18
  pass; `ASTROMECH_SHELL_ARGS="--ozone-platform=headless --no-sandbox" pnpm e2e` 5 pass.
- `app/`: `pnpm lint` clean, `pnpm check` 0 errors, `pnpm build` ok, `pnpm test` 927 of 927.
  Two earlier runs of `pnpm test` failed 3 and then 1 browser tests by timeout while other work
  had this machine's load average at 47; none fails at a load of 20.
- `python scripts/window_smoke.py --app target/debug/astromech-core --page app/dist`: 7 checks
  pass here, with the shell under `--ozone-platform=headless`. The Windows-only checks are
  skipped here and run in CI.
- CI, full `ci.yml`, both jobs green at `52888b85` (this branch with `main` merged in):
  https://github.com/brewer-corp/astromech/actions/runs/51759957147. It covers the Linux
  checks above with the shell's e2e under `xvfb`, and on Windows clippy, build, tests, the
  shell's e2e sandboxed, the window smoke, and the Tauri `window` build and clippy. The commits
  after it change only Atelier records.
- One limit of that run: the runner's display leaves 1008 x 681, so on Windows the smoke saw the
  minimum refitted to the work area, not the full 1100 x 700. The full size is covered by the
  unit tests of `window-size.js` only.

### Lead merge note

- Fixed conditional finding `1-1x2d.1`: `sizes()` in `shell/src/main.js` now returns `null`
  when `w.isMinimized()` is true, and `win.on("restore", refitMinimum)` re-checks the display
  minimum on restore. Verified `shell/`: `pnpm lint`, `pnpm check`, `pnpm test` (18/18), and
  headless `pnpm e2e` (5/5) pass.
