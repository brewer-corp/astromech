---
schema: atelier.item
schema_version: 3
id: astromech-ydr6
title: "Walking skeleton: serve astromech-api, SSE pushes, and app/dist over localhost HTTP"
status: open
mission: astromech-p6lu
labels:
- feature
priority: high
blocked_by: []
implementers: []
ready: null
trivial: null
caused_by: null
created_at: 2026-12-25T06:23:28.411Z
---

## Goal

Stand up the localhost HTTP + SSE API and static frontend server in `astromech-core` and wire
a matching HTTP+SSE transport in `app/src/lib/transport.ts`, proving that the real Svelte 5
app can run end-to-end directly in a local browser against `astromech-core` with zero Tauri
and zero Vite dev-bridge proxy.

## Ready for review

- [ ] `astromech-core` starts an embedded `axum` server bound strictly to `127.0.0.1:0` and
  publishes `http_port` alongside `port` and `token` in `core.json` (and in `--world` stdout
  contact JSON), keeping the existing TCP `control.rs` wire intact and backwards-compatible.
- [ ] `POST /api/call` dispatches into `astromech-api::Registry` with `Origin::AppWindow`
  (refusing `Exposure::Local` commands such as `quit` and `open_window`), streams NDJSON
  `{"progress": V}` lines followed by `{"ok": true, "value": V}` or `{"ok": false, "error": ...}`
  on a blocking thread, and preserves `catch_unwind` and `after_reply` semantics.
- [ ] `GET /api/events` streams Server-Sent Events (`event: <topic>\ndata: <json>\n\n`) for
  daemon push topics (`input`, `route`, `status`, `callout`), with an event-bus seam in core
  that tracks active SSE subscriber count so the Raw Input press listener can run only while
  a UI client is connected.
- [ ] Security guard on `/api/*` enforces: loopback `Host` matching this server's port,
  constant-time `Authorization: Bearer <token>` matching the per-run token in `core.json`,
  `Content-Type: application/json` + same-origin `Sec-Fetch-Site` / `Origin` checks on
  `POST /api/call`. Automated Rust tests cover missing/bad token, bad `Host`, cross-origin
  `Origin`/`Sec-Fetch-Site`, `Exposure::Local` refusal, progress streaming, and SSE push delivery.
- [ ] `GET /*` serves the built Svelte `app/dist/` bundle (embedded via `rust-embed` when built
  with assets, or from a configured/dev directory) with strict CSP (`default-src 'self';
  connect-src 'self'; style-src 'self' 'unsafe-inline'`), and `scripts/check-dist.py` still
  verifies no preview fixtures leak into `app/dist`.
- [ ] `app/src/lib/transport.ts` adds the HTTP + SSE transport (using `fetch` streaming for
  both `/api/call` and `/api/events` so the bearer token is sent in `Authorization` and never
  in a URL), reading bootstrap config from `window.__ASTROMECH_SHELL__` (Electron) or a clean
  local-browser auth bootstrap, while keeping Tauri, Vite dev-bridge, and preview transports
  working until Tauri is removed in `astromech-swgv`.
- [ ] `cargo test --workspace --locked`, `cargo clippy --workspace --all-targets --locked -- -D warnings`,
  `cargo deny check`, `scripts/check-deps.py`, `pnpm check`, `pnpm lint`, `pnpm test`, and
  `app/journeys/*.journey.ts` all pass.

## Scope

In: `axum` localhost HTTP + SSE server, embedded/static `app/dist` serving, `core.json`
`http_port` extension, security guards and tests, and `app/src/lib/transport.ts` HTTP+SSE
transport.

Out: removing Tauri, building the Electron shell (`astromech-g5ba`), LAN / `0.0.0.0` binding,
or GPUI surfaces.

## Context

Walking skeleton for mission `astromech-p6lu`. Reuses the NDJSON protocol and CSRF/DNS-rebinding
rules already proven in `app/dev/bridge.ts` and `app/src/lib/bridge.ts`.
