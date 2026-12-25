---
schema: atelier.item
schema_version: 3
id: astromech-a41k
title: Update developer docs, architecture docs, and user guide
status: building
mission: astromech-p6lu
labels:
- docs
priority: medium
blocked_by:
- astromech-swgv
- astromech-4kli
implementers:
- thread:delegated-task:command%3Amcp%3A4b575564-8b29-434e-a213-fbda5639c603%3Adelegate-task%3Aimpl-astromech-a41k-r1
ready: null
trivial: null
caused_by: null
created_at: 2026-12-25T06:23:38.977Z
---

## Goal

Bring the project's architecture, design, contributor, and user documentation completely into
line with the new GPUI-capable daemon + localhost HTTP/SSE + on-demand Electron architecture,
removing all stale Tauri and WebView2 references.

## Ready for review

- [ ] `docs/ARCHITECTURE.md` records the decision superseding `astromech-6i8s`, documents the
  daemon / HTTP+SSE / Electron / GPUI process model, security model, and split updater layout,
  and explicitly notes that Spike S1 (`§17.4`), `crates/astromech-overlay` (egui), and its VR
  backlog items (`astromech-d4p9`, `astromech-iw0s`, `astromech-um0g`) remain unchanged.
- [ ] `docs/V1-DESIGN.md`, `CONTRIBUTING.md`, `AGENTS.md`, `README.md`, and `docs/guide/`
  (including tray popover, in-flight corner popups setting, local dev workflow, and build
  checks) reflect the shipped architecture with zero stale Tauri or WebView2 instructions.
- [ ] `scripts/check-guide.py`, `scripts/preview-publish`, `scripts/check-dist.py`, and the
  full CI suite pass cleanly at the mission's closing commit.

## Scope

In: architecture, contributor, and user documentation updates and link/guide checks.

Out: journey harness migration (completed in `astromech-ydr6`), release notes for a future tag,
or LAN/tablet pairing docs.

## Context

Final wrap-up item for mission `astromech-p6lu` before end-to-end mission verification and
close.
