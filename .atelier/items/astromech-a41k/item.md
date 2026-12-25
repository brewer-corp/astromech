---
schema: atelier.item
schema_version: 3
id: astromech-a41k
title: Update developer docs, architecture docs, and user guide
status: open
mission: astromech-p6lu
labels:
- docs
priority: medium
blocked_by:
- astromech-swgv
- astromech-4kli
implementers: []
ready: null
trivial: null
caused_by: null
created_at: 2026-12-25T06:23:38.977Z
---

## Goal

Align the journey test harness, local dev workflow, and project documentation with the new
GPUI daemon + HTTP/SSE + on-demand Electron architecture so contributors, agents, and users
have one accurate picture with no lingering Tauri or WebView2 references.

## Ready for review

- [ ] `app/journeys/` runs cleanly against the real core's localhost HTTP + SSE server (or
  documents/simplifies the Vite dev bridge cleanly where HMR is desired), passes all journeys
  in CI with zero sleeps/wall-clock reads/retries, and `scripts/preview-publish` +
  `scripts/check-dist.py` continue to pass.
- [ ] `docs/ARCHITECTURE.md` (recording the decision superseding `astromech-6i8s`),
  `docs/V1-DESIGN.md`, `CONTRIBUTING.md`, `AGENTS.md`, `README.md`, and `docs/guide/` are
  updated to describe the GPUI daemon, custom tray popover, in-flight corner callout popups,
  localhost HTTP + SSE API, and on-demand Electron shell, with all stale Tauri/WebView2
  references removed.
- [ ] `scripts/check-guide.py` and the full CI suite pass cleanly at the mission's closing
  commit.

## Scope

In: journey harness cleanup, `scripts/preview-publish` verification, and documentation updates.

Out: writing release notes for a future tag or implementing LAN/tablet pairing.

## Context

Final cleanup item for mission `astromech-p6lu` before end-to-end mission verification and
close.
