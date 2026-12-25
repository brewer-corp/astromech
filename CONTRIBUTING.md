# Contributing

Thanks for your interest! astromech is an alpha, so expect big changes. Players should start at
the [README](README.md) and the [user guide](docs/guide/index.md); this page is for people changing
the code.

## Where things are

- [docs/V1-DESIGN.md](docs/V1-DESIGN.md): what v1 is, and the copy rules for what astromech says (§6.5).
- [DESIGN.md](DESIGN.md): the window's design system, binding for UI changes.
- [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md): architecture, crates, dependency rules and spike
  results. Open an issue before large changes.
- [docs/PLOTTING.md](docs/PLOTTING.md): routes: the next waypoint on the clipboard, "paste" in the galaxy map, and the plotting macro to come.
- [docs/KEYBINDS.md](docs/KEYBINDS.md): the keybinds module and the health check.
- [docs/REPORT.md](docs/REPORT.md) and [docs/COMPETITORS.md](docs/COMPETITORS.md): the research.
- [docs/diagrams/](docs/diagrams/): Mermaid sources and rendered PNGs. [spikes/](spikes/): the
  feasibility spikes.

```
crates/         the Rust crates (astromech-core is the core and its command line; astromech-app builds
                astromech-core.exe, the GPU-free daemon with its tray icon and supervisors for the
                Electron window and GPUI HUD helper; astromech-hud builds astromech-hud.exe, the
                isolated GPUI 0.3 tray popover and corner callout helper; astromech-gpui-probe is a
                non-shipped GPUI enabler probe; the rest are libraries)
app/            the window's page: Svelte 5 + TypeScript + Vite; one folder per page in src/modules/*;
                app/dev/ the dev bridge to a headless core and its Node control client
shell/          the window: a thin Electron shell around the page the core serves (astromech-window.exe)
installer/      the NSIS script of the Windows installer
data/           player-visible game data and the device sheets
docs/           design documents, and the user guide in docs/guide/
spikes/         spike tools (own code only)
worlds/         scripted worlds the headless core runs in (`astromech-core --world`)
scripts/        CI helpers (dependency-rule check); `scripts/ui` drives the Vite shell in headless Chrome
```

## Building

Requirements: Rust (pinned in `rust-toolchain.toml`), Node 22+ and pnpm 10 for the app.

```sh
cargo build --workspace          # all crates; Windows-only code compiles to stubs elsewhere
cargo test --workspace
python3 scripts/check-deps.py    # dependency rules and no-Tauri check
cargo deny check                 # licences, advisories, sources (default features)
cargo deny --features astromech-hud/gpui,astromech-gpui-probe/gpui,astromech-app/window --target x86_64-pc-windows-msvc check

cd app && pnpm install && pnpm build    # the window's page
cargo build -p astromech-app --features window    # the GPU-free daemon with its tray icon (Windows)
cargo build -p astromech-hud --features gpui --bin astromech-hud    # the GPUI 0.3 tray popover & corner callout helper (Windows)
cd shell && pnpm install && node scripts/stage.js ../target/debug/shell    # the window, beside the app
```

The daemon, `astromech-core` (package `astromech-app` in `crates/astromech-app`), has two features
that are off by default. `window` adds the Windows tray icon (`tray-icon` 0.29, native fallback
menu) and the supervisors for `astromech-hud.exe` and `shell/astromech-window.exe` while keeping
`astromech-core.exe` 100% GPU-free; without it `cargo build --workspace` and `cargo test --workspace`
build the app headless (the core with no tray), which is what the scripts and CI's gear-down step
run (`cargo build -p astromech-app --bin astromech-core`). `embed-assets` puts the built page
(`app/dist`) inside the exe, as a release has it; without it, start the app with
`--assets-dir app/dist`. `astromech-hud.exe` (package `astromech-hud`, opt-in `gpui` feature on
Windows) runs GPUI 0.3 in an isolated child process for the branded tray popover and
click-through in-flight corner callout cards (if it is not built beside `astromech-core.exe`, the
tray falls back to the native Win32 menu). The desk window is `shell/astromech-window.exe` beside
the app's exe (`shell/scripts/stage.js` puts it there), which the daemon starts on demand when
the window is opened and which exits completely when it is closed. Everything builds into the one
`target/` folder. A release is the install tree (`scripts/stage-install.py`), made into the
installer by `scripts/build-installer.py` (NSIS, `installer/astromech.nsi`) and into the split
update zips (`zip` full tree + optional slim `core_zip` with `shell_version`) by
`scripts/pack-update.py`; release.yml runs the three.

The repository's version is the placeholder `0.0.0-dev`, which sorts below every release, so a
build from a checkout always accepts a published update. Don't bump it by hand: see
[Releasing](#releasing).

The local voice worker is behind a feature, because it downloads prebuilt sherpa-onnx libraries
and makes the binary GPL-3.0 (see NOTICE.md):
`cargo build -p astromech-voice --features sherpa --release`.

`scripts/voice-eval.sh` scores voice recognition on a synthetic 200-phrase set (Kokoro renders it,
Parakeet transcribes it; it downloads the models, about 830 MB, on first run). The report is
`results/voice-eval/report.md`; never commit the audio or the models.

Windows binaries can be cross-built from Linux with `cargo xwin build --target x86_64-pc-windows-msvc`.
They use a static CRT (`.cargo/config.toml`), so no DLLs are needed.

`astromech-core` also runs without the tray for debugging: `--console` (type commands), `--no-voice`,
`--dry-run` (log key presses instead of sending them), `--health` (the binds check), `--listen 20`
(print button names) and `--debug-input`. `astromech-core --help` lists them all.

## Running the app

Two loops for working on the window:

- **The real core in the browser**, on any host: `cargo build -p astromech-app`, then
  `cd app && ASTROMECH_WORLD=../worlds/<name> pnpm dev` and open http://127.0.0.1:5173/. The dev
  server's plugin (`app/dev/bridge.ts`) starts the headless core on that world
  (`astromech-core --world`, the binary `ASTROMECH_CORE` or `target/debug/astromech-core`), and
  every call the page makes goes to it through the dev bridge instead of the browser preview's
  fake. The core runs in a temp copy of the world and stops with the dev server. It answers from
  the world's journals and recorded network, so each page shows the real core's replies. Nothing
  moves the world's steps from the page: the bridge sends the window's calls, which can't call
  the `world_*` commands. The shell's own pushes (the raw-input presses for "press a control",
  the tray's page requests) don't come through the bridge. `pnpm bridge-check` (in CI) checks
  that the bridge gives the core's own reply. With no `ASTROMECH_WORLD`, `pnpm dev` is the
  browser preview's fake, as below.
- **The real window**, at the PC on Windows: build the page, the app with `--features window`,
  the GPUI HUD helper (`cargo build -p astromech-hud --features gpui --bin astromech-hud`,
  optional: without it the tray falls back to the native Win32 menu and corner popups stay off),
  and the staged shell as under [Building](#building), then start
  `target/debug/astromech-core --assets-dir app/dist`, with the game's own folders. Use it for
  what only the PC has: the window itself, the tray popover, in-flight corner popups, raw input.

`app/dev/core.ts` is the Node control client the bridge uses: `startWorld(<dir>)` spawns a world
core, reads its endpoint line and holds its stdin; its `callWindow`, `step` (`world_step`),
`wait` (`world_wait`), `observed` and `openWindow` speak the control API. Scripts and the
journeys ([Tests](#tests)) import it as it is (`node` runs it).

The core also serves the window's API over HTTP on 127.0.0.1 (`crates/astromech-core/src/http`):
`POST /api/call`, the event streams of `GET /api/events`, and the built page when it has one
(`--assets-dir app/dist`, or a build with `--features embed-assets`, which needs `pnpm build`
first). Its port is `http_port` in `core.json` and in a world core's endpoint line, and every
`/api/` request carries the run's token as `Authorization: Bearer`. The page uses it when its
shell sets `window.__ASTROMECH_SHELL__` (`app/src/lib/http.ts`); the journeys run this way.

## Before a PR

- Run `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`,
  `cargo test --workspace --locked`, `python3 scripts/check-deps.py`, `python3 scripts/check-guide.py` (guide links),
  `cargo deny check`, `cargo deny --features astromech-hud/gpui,astromech-gpui-probe/gpui,astromech-app/window --target x86_64-pc-windows-msvc check`,
  and in `app/`:
  `pnpm lint && pnpm check && pnpm build && pnpm test`, then `python3 scripts/check-dist.py app/dist` (the build carries no browser preview),
  then `pnpm exec tsc -p journeys` and the journeys, `node --test 'journeys/*.journey.ts'` (after `cargo test` or
  `cargo build -p astromech-app` has built the core, and `pnpm build` the page they run).
  `pnpm test` runs the UI tests in headless Chromium: install it once with
  `pnpm exec playwright install --only-shell chromium` (see [Tests](#tests)). On Windows, CI also
  checks `astromech-app --features window` and `astromech-hud --features gpui` (clippy, unit
  tests, `--ci-self-test`, `--ci-callout-test mockgame.exe`, and `cargo test -p astromech-core
  --test hud -- --ignored`).
- After a change to the window's Electron shell (`shell/`), run in `shell/`:
  `pnpm lint && pnpm check && pnpm test`, then `pnpm e2e`, which stages the shell as it ships
  (`scripts/stage.js`: the pinned Electron with its licence files, renamed `astromech-window`)
  and runs it against a stand-in for the core. `pnpm e2e` needs a display; on a machine without
  one, `ASTROMECH_SHELL_ARGS="--ozone-platform=headless --no-sandbox" pnpm e2e`. To see the
  window with the real core, stage the shell beside it and start the headless build:
  `node shell/scripts/stage.js target/debug/shell`, then
  `target/debug/astromech-core --assets-dir app/dist`. `scripts/app_cost.py --checks-only` runs
  that pair through open, focus, close, a killed shell and quit; CI's Windows job runs it.
- Tracker records: the **Atelier** workflow (`.github/workflows/atelier.yml`) runs
  `atelier doctor` on every PR and every push to `main`, record-only commits included. It
  checks every done claim and the whole review history as they will stand on `main`, with
  Atelier built at the commit the workflow pins (`ATELIER_REV`). On a push to `main` it also
  runs `atelier land` on `main` over the pushed commits (from the commit `main` was at before the
  push), so the job fails when a pushed commit changes code without recorded review
  (`land_base_unreviewed`) or marks an issue done outside review (`land_base_done_claim`), the
  same refusals `atelier land` on `main` gives before a push. That check comes after the push:
  the commits are on `main` by then, and the fix is a revert. Run `atelier land` on `main` and
  `atelier doctor` locally before pushing; the Stop hook's `atelier land` checks only what the
  session changed.
- **A change a player can see updates its guide page in the same PR.** That covers a new or
  changed page, setting, voice command, lookup or callout, and anything removed. The page for
  each app page is in [docs/guide/](docs/guide/index.md); the app's Help links point at them, and
  `scripts/check-guide.py` fails if a link target (or a help link's page or heading) is missing. Say what the feature does,
  how to use it, what it needs (network, settings, game data) and its limits, in plain short
  sentences like the app's own copy (docs/V1-DESIGN.md §6.5). Describe what the code does, not
  what is planned. A page you add goes in [docs/guide/index.md](docs/guide/index.md) too, and every
  link must resolve. A change with no visible effect needs no guide edit.
- UI changes follow [DESIGN.md](DESIGN.md), the window's design system: use its tokens
  (`app/src/design/tokens.css`, mapped in its Token map) and check the page against its rules.
  `pnpm lint` enforces the tokens in every `.svelte` and `.css` file under `app/src` except
  `tokens.css` and `mockups/`. A raw colour (a hex, `rgb()`, `hsl()` or a named colour) fails,
  and so does a font size that is not a size token or a type role. A margin, padding or gap
  written as a length other than 0 fails too: use `--sp-*`, `--gap` or `--gutter`. A file that
  must keep its own value goes in `TOKENS_EXEMPT` in `app/eslint.config.js`, with the reason
  and, for a page still to be rebuilt, the item that takes it off. The page-sizing check
  (`PAGE_SIZING`) also stops every page under `app/src/modules/` from setting its own width or
  font size, except the Controls pages and the route's frame parts (`PAGE_SIZING_EXEMPT`): a page
  is built on a layout in `app/src/lib/ui/layout/` and names type roles.
  Run the Vite app (`cd app && pnpm dev`) and check it with headless Chrome:
  `scripts/ui --url http://127.0.0.1:5173/#/materials --wait Iron --screenshot /tmp/materials.png --text`.
  Needs Google Chrome (or `CHROME` pointing at Chromium). `scripts/app-shots.sh` and
  `scripts/mockup-shots.sh` use the same binary; `scripts/mockup-shots.sh ds-sell ds-places`
  re-renders only the named mockups (the DESIGN.md ones are `ds-*`).
- Outside the app's window (`pnpm dev` with no world, the tests, a preview build) the page's one transport,
  `app/src/lib/transport.ts`, is answered by the browser preview's fake in `app/src/preview/`
  (`?core=ready`, `?route=exact`, `?game=running` for Elite running, `?docked=no` for in space,
  `?fail=`, `?slow=`, `?clock=` to start the clock at a fixed moment; the top of `app/src/preview/fakecore.ts` says what each does). App code reaches the backend only through
  `call`, `subscribe` and `previewOption` (lint enforces it); a new command or topic needs a fake
  handler (`app/src/preview/coverage.test.ts`), and a release build must carry none of the fake
  or the dev bridge (`scripts/check-dist.py app/dist` after `pnpm build`, run in CI).
- The fake's fixtures (`app/src/preview/fixtures/`) are the real core's replies, dumped from
  worlds under `worlds/preview/`. `crates/astromech-app/tests/preview_fixtures.rs` lists each
  file with the command and args that produce it, or why the core doesn't, and fails when one
  drifts. After a deliberate change to the core or one of those worlds, refresh them with
  `ASTROMECH_UPDATE_FIXTURES=1 cargo test -p astromech-app --test preview_fixtures`, check the
  diff, and run `pnpm check` and `pnpm test`. Don't edit a dumped fixture by hand.
- Every command's args, reply and progress types are exported to TypeScript from the Rust
  command layer (ts-rs): `app/src/lib/api/types/` (generated, so lint skips it) and
  `app/src/lib/api/commands.ts`, which maps each command name to `{ args, reply, exposure,
  progress? }`. After changing a command or a type it returns, update them with
  `ASTROMECH_UPDATE_BINDINGS=1 cargo test -p astromech-core --lib bindings` and commit the result.
  `cargo test -p astromech-core` fails while the checked-in files differ, and
  `cargo test -p astromech-api` while the command layer's own part does. A `serde_json::Value`
  (ts-rs's `JsonValue`) in a command's args or reply needs an entry with a reason in
  `JSON_VALUES` (crates/astromech-core/src/app.rs). Two types with one name need a
  `#[ts(rename = "…")]`; the test names them. The window's `call` and the browser preview's
  handlers are typed by the map, and each preview fixture is read through `recorded<ReplyType>()`
  (`app/src/preview/recorded.ts`), so `pnpm check` fails on a fixture missing a field the core
  sends. Take the field from the fixture's recorded input (or the example that dumps it).
- A new `window` command needs an entry in the table in
  `crates/astromech-app/tests/every_window_command.rs`: example args, what the call gives (ok, or
  the handler's own error) and the effect to check, in the reply or in what the world observed.
  The test starts the headless core in the world `worlds/every-command` and calls each one through
  its control API, as the shell sends it. It fails for a `window` command with no entry, and for an
  example field the command's args type drops (a misspelt field). A setter's entry reads its
  effect back with another command (`.reads`), and a lookup's reply must hold data from its
  recording (`.has`). A request the command makes needs an answer in that world's `net.json`: a
  recorded body (an existing fixture will do) or a fault; the test fails for an exchange no
  request used. Only `install_update` is in `NOT_RUN_FOR_REAL`, called with no update staged.
- To show a UI change to someone off this machine, work on the real page on its branch against the
  browser preview (add a fixture under `app/src/preview/fixtures/` when the change needs data the
  preview lacks), then `scripts/preview-publish --page route --query route=exact`. It builds the
  preview into `app/dist-preview/` with the scenario and start page baked in, since an artifact link
  carries neither, and lists the files to publish as one claude.ai artifact beside `index.html`. Republish the same `index.html` to update the link.
- Respect the dependency rules: actions go through `astromech-policy`; voice and tools never use
  the input executor directly.
- Player-visible game data (anything on the Elite Dangerous wiki) is fine in `data/`; credit its
  source in `NOTICE.md`. Never commit Frontier assets, copies of game files (default `.binds`),
  datamined data, models, or personal logs and results (journals, device paths, window titles).
  Use synthetic fixtures.
- The star map preload is not committed and not rebuilt per release. The manual **Star map
  preload** workflow (`.github/workflows/starmap.yml`) builds it from Spansh's systems dump and
  publishes `starmap.db.gz` on the `starmap` pre-release; tagged release builds download that.
  Refresh it only when it's worth it. Other builds ship an empty file (the app fills in
  from EDSM as you travel); for the real one, `gh release download starmap`, gunzip it and put
  it beside the app's exe as `starmap.db`.
- The neutron star file for the local neutron plotter is built the same way: the manual
  **Neutron star file** workflow (`.github/workflows/neutron.yml`) runs `scripts/gen-neutron.py`
  on Spansh's neutron dump and publishes `neutron.bin.gz` and its SHA-256 on the `neutron`
  pre-release. The app downloads it only when the user asks. The format is in the script's
  docstring; `python3 scripts/test_gen_neutron.py` checks the script against the reader's fixture.
- EDDN outfitting needs every module a station lists in `data/catalog/eddn-outfitting.json`: a
  module in neither of its lists makes astromech send nothing for that station
  (`crates/astromech-eddn/src/companion.rs`). The **EDDN module list** workflow
  (`.github/workflows/eddn-outfitting.yml`) runs `scripts/gen-eddn-outfitting.py --check` against
  EDCD/FDevIDs' latest commit every Monday and by hand, and fails naming each new, moved or gone
  symbol. When it fails, regenerate the file (`scripts/gen-eddn-outfitting.py <FDevIDs checkout>`),
  commit it and ship it in the next release. `python3 scripts/test_gen_eddn_outfitting.py` tests the
  check offline. The real-journal harness (`crates/astromech-core/tests/real_journals.rs`) also
  reports any module in your `Outfitting.json` the file doesn't know as a problem.
- The **Release build** also runs `scripts/onboarding_smoke.py` after the installer smoke test: a
  fresh silent install, the onboarding wizard driven in the real window, then "gear down" run live
  from the voice tester against the mock game, with each step's time. It opens the window with
  `astromech-core --webview-debug-port <port>`, which turns on the window's DevTools port on
  127.0.0.1 so the page can be driven; nothing else uses that flag.
  After it, `scripts/app_cost.py --checks-only` runs the window's lifecycle checks against a
  fresh install: no Electron process with no window, a second start opening the window in front
  of another program's, five closes that must each leave no Electron process within 15 s, the
  shell killed (the app, its tray icon and its key listener must stay, and the window reopen),
  and quit with the window open.
  Its `upgrade` job (`scripts/upgrade_smoke.py`) installs v1.0.0-alpha.6, the last release built
  with Tauri (pinned: every install in the field gets its Electron window by this upgrade),
  starts it as a player has it (the core with `--background`, then its window) and upgrades it
  to this build twice: with that release's own update helper applying this build's full zip,
  and with this build's `setup.exe /S`. After each, one `astromech-core.exe` of this build must
  run with its window in the installed `shell\astromech-window.exe`, the old one must have quit
  cleanly, the Run value must be unchanged and the old `astromech-shell.exe` shortcut must open
  the window. It then applies the small update zip to the upgraded install, installs over the
  running Electron window, and uninstalls with the app running: nothing but the data folder may
  be left. Any change to the installer, the update helper, `latest.json` or the executables'
  names has to keep it passing: the old release's code runs during the upgrade.
- The game-free MVP criteria (docs/ARCHITECTURE.md §14 Phase 1) are measured on Windows by
  `scripts/mvp_criteria.py`: the release core against the mock game window
  (`crates/astromech-mockgame`), with a report against each threshold. The
  **MVP criteria** workflow runs a 5-minute soak on PRs that change the core; the full 4 h run is
  manual (Actions → MVP criteria → Run workflow). Its analysis tests run anywhere:
  `python3 scripts/test_mvp_criteria.py`.
- What the app costs with its window, and that no Electron process exists without one, is
  measured by `scripts/app_cost.py`: the app with no window, with its window open, closed again
  five times and its shell killed, in a scratch profile. The **App window cost** workflow
  (`.github/workflows/app-cost.yml`) runs it on Windows when the app, the window or the harness
  change, and gates: no Electron process with no window or 15 s after a close, the window in
  front when opened, a median window open under 2 s, the app, its tray icon and its key
  listener alive through the shell's crash, and idle CPU of at most 1% of the machine with the
  window closed and open. Memory is reported, with no pass mark. Its judging tests run
  anywhere: `python3 scripts/test_app_cost.py`.
- New dependencies must pass `cargo deny` (permissive licences only).
- Contributions are accepted under the MIT licence.

## Tests

These rules come from decision astromech-1zhg. They apply to new tests and to any test you
change; [AGENTS.md](AGENTS.md) has the short form.

**What to fake.** Test doubles go only at true boundaries: the game's files, the network, the
clock, input devices, audio and the clipboard. The core's behaviour always runs for real.
Fixtures are recorded raw inputs (journals, Spansh and Ardent responses), dumped or recorded
from the real thing, never invented replies. A reply written in a test is fine only to set up a
failure, an empty or absent state, or a fault the fixtures don't hold (`answer("status", () =>
null)`, a rejected call); data the page shows comes from the recorded fixtures.

**Where a case goes.** Test each case once, at the lowest layer that fails without the fix.
Algorithms (parsers, jump range and fuel, plotters, engineering maths) are tested in Rust,
table-driven; add a row to an existing table before writing a new test. Don't repeat a case in a
wrapper, at each call site or in the page that shows it.

**What not to test.** Copy text, static markup, callback wiring, what the types already
guarantee, mock-call mirrors (a test that only checks a function called the function it calls)
and smoke renders. A behaviour test asserts what the commander sees or what reached the
backend after something happened.

**Bugs and visual changes.** A logic, data, state or protocol bug gets a failing test first: the
fewest cases that fail on `main` for that reason, in an existing case where one fits, then the
fix. A purely visual change (spacing, colour, alignment, a layout shift) is proven with
before-and-after captures (`scripts/ui ... --screenshot`, `scripts/app-shots.sh`), not a test;
don't add a UI test for it.

**Determinism.** Tests wait on events, never on time. No sleeps (`setTimeout`), no polling
loops, no wall-clock reads (`Date.now()`, `performance.now()`) and no retries. Wait for what the
page shows (`findBy…`, `waitFor`, `vi.waitFor`) or for the calls to answer (`idle()`, below).
Code that runs on a timer is driven with `vi.useFakeTimers` (fake only what it uses, such as
`toFake: ["setInterval", "clearInterval"]`, so the waits keep working) and `vi.setSystemTime` for
dates. A flaky test is fixed, not retried. Skipping one (`it.skip`, `describe.skip`) is a
quarantine: it needs an Atelier issue, named on the line above (`// quarantine: astromech-xxxx
<why>`). Lint rejects `setTimeout` and wall-clock reads in test files
(`app/eslint-rules/tests.js`, tested by `tests.test.js` beside it).

**The core's clock.** The core reads the time and waits through its clock
(`astromech_proto::clock`: `clock.now()`, `clock.utc()`, `clock.sleep`, a clock channel's
`recv_timeout`, `dyn Clock::wait_timeout`), so a world's manual clock moves it. Clippy rejects
`Instant::now`, `Instant::elapsed`, `SystemTime::now`, `SystemTime::elapsed`, `chrono::Utc::now`,
`chrono::Local::now`, `thread::sleep`, `Condvar::wait_timeout` and `mpsc::Receiver::recv_timeout`
(`clippy.toml`). A wait that must stay real (device timing, a short pacing wait that ends on its own,
a hang guard that decides nothing) carries `#[allow(clippy::disallowed_methods)]` with its reason.
Rust tests are exempt for now, by an `allow` at the top of each `tests/*.rs` file and on each
`#[cfg(test)]` module; astromech-c7lc removes those file by file. File watchers come from
`astromech_core::watch::watcher`, which drops the notifications Linux sends for reads; clippy rejects
`notify::recommended_watcher` elsewhere.

**The frontend's two test projects** (`app/vite.config.ts`):

- `node`: pure logic in `app/src/**/*.test.ts`, run in Node.
- `browser`: UI behaviour in `app/src/**/*.browser.test.ts`, run in real headless Chromium
  (Vitest browser mode with Playwright) at the app window's size. Name a test file
  `.browser.test.ts` when it needs a DOM, `window` or `location`.

`pnpm test` runs both. Run one file with `pnpm vitest run src/modules/route/Plot.browser.test.ts`,
or one project with `--project browser`. The browser project needs Playwright's Chromium:
`pnpm exec playwright install --only-shell chromium` (CI installs it with `--with-deps`). On a
Linux release Playwright doesn't know yet, it refuses to install; set
`PLAYWRIGHT_HOST_PLATFORM_OVERRIDE=ubuntu24.04-x64` for the install.

**UI tests fake only the transport.** A UI test renders the real page and lets the browser
preview's fake (`app/src/preview/`) answer its calls, as `pnpm dev` does. To change an answer,
use `app/src/test/transport.ts`, not `vi.mock` of an app module:

- `answer(cmd, (args) => reply)` answers a command (a rejected promise or a throw is a failed
  call). At a file's top level it holds for the whole file; in a test or `beforeEach`, for that
  test.
- `watch(cmd)` is a mock called with each call's args, for asserting what reached the backend.
- `previewAnswer(cmd, args)` is the fake's own answer: what the fake core holds now, or a reply
  to adjust inside an `answer`.
- `startPreview("/?core=ready&fail=route")` runs the preview under a query from a fresh fake core
  (the query switches are listed in "Before a PR"); before each test the helper empties the
  query and starts the fake core and the neutron file over.
- `idle()` resolves once every call has answered and the page has drawn the answers, for
  asserting that nothing more happens. `sent` records every call, for a call that never answers.

The fake world's own events come from `app/src/preview/fakecore.ts` (`fakeJump`,
`fakePlotInGame`, `fakeClipboard`, `fakePreviews`); lint allows only those from it in tests.
The preview's own tests (`app/src/preview/`) are exempt. The three tests of the page's own
path to the core (`coreCalls`, `staleCore`, `coreFailure`) run the real HTTP transport and fake
only `fetch`, through `app/src/test/core.ts`. A few older tests still
`vi.mock` an app module (the voice tester, colonisation, Powerplay targets, the route plot, the
stale-data and callout announcement tests, and `lib/mining.test.ts`); move one behind `answer`
when you change it. `vi.mock` of a module the preview imports deadlocks in the
browser, so never add one.

**Journeys** (`app/journeys/`). A journey is a user outcome that crosses the page, the real
core and a boundary: a lookup that fails and recovers, a route plotted and followed. It is never
a case a lower layer already tests: a parser, a plotter or a page's own states stay in Rust or in
a UI test. A journey is a `*.journey.ts` file that calls `journey(name, { world }, fn)` from
`app/journeys/harness.ts` on a committed world under `worlds/journeys/`. For each journey the
harness starts one world core with `--assets-dir app/dist`, whose own HTTP server serves the
built page and answers its calls and event streams (no dev server, no proxy), and a fresh
Chromium context at the app window's 1200×800 that gives the page the run's token as the
window's shell does (`window.__ASTROMECH_SHELL__`). `fn` gets:

- `open(route)`: past onboarding (the window's `onboarding_done`, what Skip setup sends), then
  the page loaded once at `#/<route>`;
- `page`, Playwright's page;
- `core`: the world core's `step` (`world_step`), `wait` (`world_wait`), `observed`,
  `callWindow` and `openWindow` (the tray's page request, pushed to the open page);
- `runFor(ms)`: the page's clock, which `open` installs at the world header's `start` and pauses
  there, so every timer in the page (the 2 s status and route polls, a toast's dismissal, the
  plot bar's and the searches' debounces) fires only on `runFor`. A journey that types into a
  debounced box calls `runFor` before it waits for the lookup;
- `calls(cmd)`, the window's calls of `cmd` posted to the core (`/api/call`), and `settled()`,
  which resolves once every request the page made before it has reached the harness;
- `subscribed(topic)`, which resolves once the page's event stream for `topic` is open, so a
  push sent after it reaches the page;
- `world`, the core's temp world folder.

The harness then closes the page and quits the core, which must exit 0 with its
home empty and its temp world gone, or the journey fails. A page that loads a second time or throws an error fails the journey too.
The journeys run the page as built: the harness refuses to start when `app/dist` is missing or
older than a file under `app/src/`, so run `pnpm build` after a change to the page. Run them in `app/` with `node --test 'journeys/*.journey.ts'`, or one with
`node --test journeys/lookup.journey.ts`, after building the core (`cargo build -p
astromech-app --bin astromech-core`; `ASTROMECH_CORE` names another binary) and the page (`pnpm build`); the glob is quoted so Node expands it,
and `journeys/harness.journey.ts`, the harness's own test, fails when the glob finds no
journey. A failed journey leaves its Playwright trace (`pnpm exec playwright show-trace`), a
screenshot and the core's log in `app/journeys/results/<journey>/`, which CI uploads. The
Determinism rules hold, and lint enforces them in `app/journeys/` (the two rules above, and
`astromech/no-playwright-time`: no `waitForTimeout`, no `polling` but `"mutation"`, no
`"networkidle"`, and outside the harness none of the page clock's `resume`, `setSystemTime`,
`setFixedTime` or `fastForward`: a journey moves the clock with `runFor` only). A
journey waits on what the core observed (`wait`, whose `world_wait` has its own hang guard) or
on the page (a locator, or `waitForFunction` with `polling: "mutation"`), and nothing retries:
the harness's timeouts and node:test's only stop a hang. `pnpm exec tsc -p journeys` typechecks
them (`app/journeys/tsconfig.json`). `scripts/ui` stays the tool for captures and agent checks.

**The core in a world.** A Rust test that needs the whole core starts it headless in a world:
`astromech-core --world <dir>` copies the world directory to a temp folder, runs the real core
there with fakes for the processes, opener, clipboard, notifications, Start with Windows and
secrets, and prints its control port and token on stdout. A world's `world.jsonl` moves the
game step by step (journal lines, companion files, Elite starting and exiting, the clock), and
`world_step` returns once the core has consumed each step, so a world test needs no sleeps. A
world's `net.json` answers every HTTP request the core makes (recorded bodies, statuses and
faults); a request it doesn't hold is refused and shows as unrecorded in `world_observed`.
Push-to-talk, the kill switch and the paste button are raw-input samples in `press` and
`release` steps, the microphone gets `audio` clips (mono 16 kHz WAVs rendered by the real
speech path, never a personal recording: `cargo run -p astromech-core --example render-voices --
--worker <worker> --models <models> --out <dir> --line 'Gear down.' --voices bm_george` writes
`<dir>/bm_george.wav` at 24 kHz in the default cockpit colour, and `ffmpeg -i <dir>/bm_george.wav
-ac 1 -ar 16000 <clip>.wav` converts it), speech-to-text hears
`say` steps, and keys sent and lines said show in `world_observed`. `--record-net <file>` records real answers into that form with keys and commander names
redacted, JSON-escaped echoes included. A recording committed here comes from public endpoints,
with no credentials, and is checked for redaction; never commit one holding a key, a commander
name or personal data. `crates/astromech-core/tests/committed_worlds.rs` fails for a world's
`secrets.json` value that isn't a placeholder (`not-a-real-key`; it must say `not-a-real`,
`fake` or `placeholder`, or be empty) and for a `net.json` holding an EDSM flight log with entries. The
format, the settle rules and the `world_*` commands are in the [world module's doc
comment](crates/astromech-core/src/world.rs); the worlds are in `worlds/`. `crates/astromech-app/tests/support/` starts one (`WorldCore`) and calls it over the
control API. The tests that start the binary live in `crates/astromech-app/tests/`, beside the package
that builds it (`astromech-app`), since cargo gives only that package's tests its path. Each world core is its own process, because the core keeps process-wide state. The
helper points every home variable (`HOME`, the `XDG_*` folders, `LOCALAPPDATA`, `APPDATA`,
`USERPROFILE`) at an empty folder that `quit()` checks is still empty, and holds the core's
stdin: world mode quits when its stdin closes, so a killed test leaves no core running. Started
by hand, keep its stdin open: `sleep infinity | astromech-core --world worlds/minimal`.

## Releasing

1. Write `docs/releases/vX.Y.Z[-pre].md` (the GitHub release body, as published) and point
   README's release-notes link at it. `python3 scripts/check-release-notes.py <file>` checks
   that every open `needs-human` issue is a test step once and that guide links resolve.
   The first release with the Electron window also has
   [docs/releases/electron-cutover.md](docs/releases/electron-cutover.md) to follow: what its
   notes must say and what Sumeet decides before the tag.
2. Get it reviewed and merged like any change (`atelier merge`). It touches only Markdown, so
   no CI runs for it.
3. Tag `main` (`git tag -a vX.Y.Z[-pre]`) and push the tag. The **Release build** stamps the
   tag's version into the version files (`scripts/set-version.py`), builds and smoke-tests the
   installer, tests the upgrade from the last Tauri release, and publishes the release with the signed update. It fails before publishing if
   the notes file is missing or any step fails.
