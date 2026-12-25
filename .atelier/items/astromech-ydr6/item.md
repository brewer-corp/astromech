---
schema: atelier.item
schema_version: 3
id: astromech-ydr6
title: "Walking skeleton: serve astromech-api, SSE pushes, and app/dist over localhost HTTP"
status: building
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

- [ ] `astromech-core` (keeping `astromech-api` free of `astromech-input`, `astromech-policy`,
  and `astromech-core` per `scripts/check-deps.py`) starts an embedded `axum` server bound
  strictly to `127.0.0.1:0` and publishes `http_port` alongside `port` and `token` in
  `core.json` (with `#[serde(default)]` for backwards compatibility) and in `--world` stdout
  contact JSON. Legacy TCP `control.rs` stays working for CLI/world clients.
- [ ] `HttpServer::drop` shuts down the `axum` server and its `tokio` runtime thread cleanly
  via a shutdown channel so parallel `world_mode.rs` tests leak no sockets/threads and remove
  temp world folders cleanly.
- [ ] `POST /api/call` dispatches into `astromech-api::Registry` with `Origin::AppWindow`
  (refusing `Exposure::Local` commands `quit` and `open_window`), streams NDJSON
  `{"progress": V}\n` lines followed by `{"ok": true, "value": V}\n` or `{"ok": false,
  "error": ...}\n` on a blocking thread, and preserves `catch_unwind` and `after_reply`.
- [ ] `GET /api/events?topics=<csv>` streams Server-Sent Events (`event: <topic>\ndata:
  <json>\n\n`) for `route`, `status`, `callout`, and **opt-in** `input` (never streaming
  system-wide key/stick presses unless the client explicitly subscribes to `input`; subscriber
  count triggers an injected hook so the Raw Input press listener runs only while at least one
  `input` subscriber is active).
- [ ] Security guard on `/api/*` enforces loopback `Host` matching this server's port,
  constant-time `Authorization: Bearer <token>` matching `core.json`, and `Content-Type:
  application/json` + same-origin `Sec-Fetch-Site` / `Origin` checks on `POST /api/call`.
  Automated Rust tests cover missing/bad token, bad `Host`, cross-origin `Origin` /
  `Sec-Fetch-Site`, `Exposure::Local` refusal, progress streaming, SSE topic filtering (`input`
  not sent unless requested), and an `every_window_command` HTTP test calling every
  `Exposure::Window` command over `POST /api/call`.
- [ ] `GET /*` serves `app/dist/` with CSP `default-src 'self'; connect-src 'self'; style-src
  'self' 'unsafe-inline'`, using `--assets-dir` in dev/world/journey runs and `rust-embed`
  gated behind an opt-in `embed-assets` feature on `astromech-app` (OFF in default `--workspace`
  builds so `cargo clippy/test --workspace` in `ci.yml` never requires prebuilt `app/dist/`).
- [ ] `app/src/lib/transport.ts` and `app/src/main.ts` implement the HTTP + SSE transport
  (using `fetch` streaming with `Authorization: Bearer <token>` for both `/api/call` and
  `/api/events`, never putting the token in URLs) with explicit selection precedence:
  `setTransport` → Vite dev bridge → `window.__ASTROMECH_SHELL__` (HTTP+SSE) → preview →
  Tauri (until removed in `astromech-0enr`).
- [ ] `app/journeys/harness.ts` is migrated off the Vite TCP bridge to serve built `app/dist/`
  directly from `astromech-core --world --assets-dir` (injecting `window.__ASTROMECH_SHELL__`
  via Playwright `addInitScript` in the exact shape Electron's preload will use, inspecting
  `/api/call` for `calls(cmd)`), and all `app/journeys/*.journey.ts` tests pass in CI.
- [ ] `cargo test --workspace --locked`, `cargo clippy --workspace --all-targets --locked -- -D warnings`,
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
