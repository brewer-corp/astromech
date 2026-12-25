---
schema: atelier.item
schema_version: 3
id: astromech-ydr6
title: "Walking skeleton: serve astromech-api, SSE pushes, and app/dist over localhost HTTP"
status: approved
mission: astromech-p6lu
labels:
- feature
priority: high
blocked_by: []
implementers:
- thread:delegated-task:command%3Amcp%3A77f9c02d-5bc9-4c92-a889-c55aa3210361%3Adelegate-task%3Aimpl-astromech-ydr6-r1
ready: null
trivial: null
caused_by: null
created_at: 2026-12-25T06:23:28.411Z
---

## Goal

Stand up the localhost `axum` HTTP + SSE API and static `app/dist` server inside
`astromech-core`, wire the HTTP + SSE transport into `app/src/lib/transport.ts`, and migrate
`app/journeys/harness.ts` off the Vite TCP dev bridge onto the daemon's own HTTP + SSE server
so the walking skeleton proves the real Svelte 5 app works end-to-end against `astromech-core`
with zero Tauri and zero Vite proxy.

## Ready for review

- [x] `astromech-core` (keeping `astromech-api` free of `astromech-input`, `astromech-policy`,
  and `astromech-core` per `scripts/check-deps.py`) starts an embedded `axum` server bound
  strictly to `127.0.0.1:0` and publishes `http_port` alongside `port` and `token` in
  `core.json` (with `#[serde(default)]` for backwards compatibility) and in `--world` stdout
  contact JSON. Legacy TCP `control.rs` stays working for CLI/world clients.
- [x] `HttpServer::drop` shuts down the `axum` server and its `tokio` runtime thread cleanly
  via a shutdown channel so parallel `world_mode.rs` tests leak no sockets/threads and remove
  temp world folders cleanly.
- [x] `POST /api/call` dispatches into `astromech-api::Registry` with `Origin::AppWindow`
  (refusing `Exposure::Local` commands `quit` and `open_window`), streams NDJSON
  `{"progress": V}\n` lines followed by `{"ok": true, "value": V}\n` or `{"ok": false,
  "error": ...}\n` on a blocking thread, and preserves `catch_unwind` and `after_reply`.
- [x] `GET /api/events?topics=<csv>` streams Server-Sent Events (`event: <topic>\ndata:
  <json>\n\n`) for `route`, `status`, `callout`, and **opt-in** `input` (never streaming
  system-wide key/stick presses unless the client explicitly subscribes to `input`; subscriber
  count triggers an injected hook so the Raw Input press listener runs only while at least one
  `input` subscriber is active).
- [x] Security guard on `/api/*` enforces loopback `Host` matching this server's port,
  constant-time `Authorization: Bearer <token>` matching `core.json`, and `Content-Type:
  application/json` + same-origin `Sec-Fetch-Site` / `Origin` checks on `POST /api/call`.
  Automated Rust tests cover missing/bad token, bad `Host`, cross-origin `Origin` /
  `Sec-Fetch-Site`, `Exposure::Local` refusal, progress streaming, SSE topic filtering (`input`
  not sent unless requested), and an `every_window_command` HTTP test calling every
  `Exposure::Window` command over `POST /api/call`.
- [x] `GET /*` serves `app/dist/` with CSP `default-src 'self'; connect-src 'self'; style-src
  'self' 'unsafe-inline'`, using `--assets-dir` in dev/world/journey runs and `rust-embed`
  gated behind an opt-in `embed-assets` feature on `astromech-app` (OFF in default `--workspace`
  builds so `cargo clippy/test --workspace` in `ci.yml` never requires prebuilt `app/dist/`).
- [x] `app/src/lib/transport.ts` and `app/src/main.ts` implement the HTTP + SSE transport
  (using `fetch` streaming with `Authorization: Bearer <token>` for both `/api/call` and
  `/api/events`, never putting the token in URLs) with explicit selection precedence:
  `setTransport` → Vite dev bridge → `window.__ASTROMECH_SHELL__` (HTTP+SSE) → preview →
  Tauri (until removed in `astromech-0enr`).
- [x] `app/journeys/harness.ts` is migrated off the Vite TCP bridge to serve built `app/dist/`
  directly from `astromech-core --world --assets-dir` (injecting `window.__ASTROMECH_SHELL__`
  via Playwright `addInitScript` in the exact shape Electron's preload will use, inspecting
  `/api/call` for `calls(cmd)`), and all `app/journeys/*.journey.ts` tests pass in CI.
- [x] `cargo test --workspace --locked`, `cargo clippy --workspace --all-targets --locked -- -D warnings`,
  `cargo deny check`, `scripts/check-deps.py`, `scripts/check-dist.py`, `pnpm check`,
  `pnpm lint`, and `pnpm test` all pass.

## Scope

In: `axum` localhost HTTP + SSE server in `astromech-core`, clean `tokio` shutdown,
`embed-assets` / `--assets-dir` static serving, security guards + `every_window_command` HTTP
test, `transport.ts` / `main.ts` HTTP+SSE transport, and migrating `app/journeys/harness.ts`
onto the daemon HTTP+SSE server.

Out: removing Tauri (`astromech-0enr`), building the Electron shell (`astromech-g5ba`),
human plain-browser / LAN login UI, or GPUI surfaces.

## Context

Walking skeleton for Phase 1 of mission `astromech-p6lu`. Proves the entire browser/Electron
data path against the real core in CI immediately.

## Report

The built page now runs against the core with no Tauri and no Vite in between: `astromech-core`
serves `app/dist`, the window's calls and its pushes on one localhost port, and the journeys run
that way (8 of 8 pass, in about 2.5 s for the suite where each used to start a Vite server).

What was built:

- **Server** (`crates/astromech-core/src/http/`): `axum` on one `http` thread with a
  single-threaded `tokio` runtime, bound to `127.0.0.1:0`. `app::start` starts it inside the new
  `control::serve_with`, so it shares the control API's token and its port is written as
  `http_port` in the same `core.json` write and in the world's endpoint line. `Endpoint.http_port`
  is `Option<u16>` with `#[serde(default)]`: a file an older core wrote still reads (tested).
  `astromech-api` gained no dependency.
- **Stopping**: `Server::drop` sends on a oneshot channel and joins the thread, which drops the
  runtime and every connection. It is not axum's graceful shutdown, which would wait for event
  streams that never end. A test checks the port refuses connections and an open stream ends once
  the drop returns.
- **`POST /api/call`**: runs on a thread of its own through `Registry::dispatch_then` with
  `control::window_request`, so `quit` and `open_window` are refused and a handler's panic is the
  call's error. Lines are sent as they are made. `after_reply` work runs once the response body
  has been taken or the client has gone.
- **`GET /api/events?topics=`**: `route` (from `Core::open_window`), `status` (the full `status`
  reply, from a `status-push` thread woken by `Core::notify`, only while someone subscribes),
  `callout` (each toast) and `input`. The press listener (`http/presses.rs`, a port of the Tauri
  host's) is started by the first `input` subscriber and stopped by the last, through the
  injected `InputFeed`. In a world the feed records `input_feed {on}` and publishes nothing.
- **Guard**: as the item says, and two checks wider than it asks. The `Host` check also covers the
  static page, and the same-origin checks also cover `GET /api/events`. A token in the URL is
  refused like no token.
- **Page**: `--assets-dir <dir>`, or `--features embed-assets` on `astromech-app` (`rust-embed`,
  off by default). A world refuses to start on a folder with no `index.html`; the installed app
  logs it and serves no page. A path with `..`, a backslash or a colon is a 404.
- **Frontend**: `app/src/lib/http.ts` is the transport; `lib/transport.ts` picks it in the order
  the item gives. One event stream per topic while it has a subscriber, reopened 2 s after a
  drop and not after a refusal. `lib/bridge.ts` now shares its NDJSON reader with it.
- **Journeys**: `harness.ts` starts `astromech-core --world <w> --assets-dir app/dist` and
  defines `window.__ASTROMECH_SHELL__` as a frozen, non-writable `{token}` in an init script.
  It refuses to run on a missing `app/dist` or one older than a file under `app/src/`.
  `astromechBridge` lost its `core` option, which only the harness used. The dev bridge itself
  (`ASTROMECH_WORLD=… pnpm dev`) and the legacy TCP control API are unchanged.

Two things I did beyond the listed boxes, both from the mission's decisions:

- **Presses are listened for only while a page shows them.** `Binds.start()` subscribed to
  `input` once and never unsubscribed, so over HTTP the stream would have stayed open from the
  first Controls visit on. The five pages that read presses now call `binds.listen()` from an
  effect. A new journey, `app/journeys/pushes.journey.ts`, covers it in the browser: the tray's
  page request moves the open page (the `route` push), the Key tester turns the core's listener
  on, and leaving turns it off. I checked it fails (after `world_wait`'s 30 s) when a page keeps
  its subscription.
- **`cargo deny check` failed on `tokio` 1.53.2** (RUSTSEC-2026-0386) once the core depended on
  it directly; until now it was only reached through the `window` feature, which cargo-deny
  doesn't check. `Cargo.lock` moves `tokio` to 1.54.2 and the yanked `pin-project-lite` 0.2.17
  to 0.2.19. The Tauri window build shares that lockfile.

Smaller changes: `scripts/check-dist.py`'s dev-bridge marker is now `"the dev bridge"` (the old
string moved into the shared reader); `main.ts` tests its build-time constant first so Rollup
still drops the browser preview; `app/eslint-rules/imports.test.js` removes the temp folder it
left on every `pnpm test`.

Checks, all on Linux at this commit:

- `cargo fmt --all --check`: clean.
- `cargo clippy --workspace --all-targets --locked -- -D warnings`: clean. Also clean with
  `-p astromech-app --features embed-assets`, and that build served `/` and a script from the
  embedded page.
- `cargo test --workspace --locked`: exit 0, 1448 passed, 0 failed, 3 ignored.
- `cargo deny check`: advisories, bans, licenses, sources ok.
- `python3 scripts/check-deps.py`: OK (33 crates). `python3 scripts/check-guide.py`: 0 problems.
- `pnpm lint`, `pnpm check` (0 errors, 0 warnings), `pnpm build`, `python3 scripts/check-dist.py`
  (99 files, no preview or dev bridge): pass.
- `pnpm test`: 101 files, 926 tests pass.
- `pnpm exec tsc -p journeys`: clean. `node --test 'journeys/*.journey.ts'`: 8 pass, run three
  times. `pnpm bridge-check`: exit 0.
- The HTTP unit tests ran 320 more times (120 of them three at a time) with no failure, after I
  fixed a race in my own refusal test, which read a counter before the handler's thread had run.
  `world_mode` and `every_window_command` ran 8 times each with no failure.

Not verified here, for the reviewer and CI's Windows job:

- Nothing Windows-only was compiled. `http/presses.rs`'s listener is `#[cfg(windows)]`; it is a
  line-for-line port of `press_listener` in `app/src-tauri/src/host.rs`, read against it.
  Cross-checking for `x86_64-pc-windows-msvc` stops at a C dependency that needs `lib.exe`.
- The `window` feature (Tauri) build. `host.rs` is untouched and uses none of the signatures I
  changed, but it was not built.

One thing about this machine: `/tmp` has a per-user quota and was within about 70 MB of it.
Journeys run side by side crashed Chromium with "Disk quota exceeded" in its font service, and
passed one file at a time. I ran the test commands above with `TMPDIR` set to a folder under
`target/`; nothing in the change depends on it. Most of what fills `/tmp` belongs to other
sessions, so I left it.

### Lead merge note

- Fixed conditional finding `1-i388.1` in `22ce46a9` (`$effect(() => binds.listen())` in
  `BindDialog.svelte` + mount/unmount subscription browser test in `BindDialog.browser.test.ts`;
  4/4 pass, plus `pnpm lint`, `pnpm check`, `pnpm build`, `scripts/check-dist.py`, and 8/8
  journeys pass).
- Full GitHub Actions CI (Linux + Windows MSVC build, tests, Raw Input test, gear-down mockgame
  test, and Tauri `window` feature build + clippy) passed on `astromech-ydr6`:
  https://github.com/brewer-corp/astromech/actions/runs/51747343587.
