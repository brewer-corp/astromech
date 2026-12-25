---
schema: atelier.item
schema_version: 3
id: astromech-imwc
title: Write v1.0.0-alpha.6 release notes
status: approved
mission: null
labels: []
priority: medium
blocked_by: []
implementers:
- mcp:launch:a3e10a57d02477eedee85024d924da48c4fda6afae4ab3f81416d6019379109d
ready: null
trivial: null
caused_by: null
created_at: 2026-12-25T05:21:32.435Z
---

## Goal

Write the `v1.0.0-alpha.6` release notes (`docs/releases/v1.0.0-alpha.6.md`), point `README.md` at them, and align `astromech-9s25/item.md`'s heading (`## Done when`) with the Atelier v0.7.0 CI pin so the Atelier workflow passes.

## Done when

- [x] `docs/releases/v1.0.0-alpha.6.md` covers what changed and moved for the player since alpha.5, lists every open `needs-human` item honestly without claiming it was tested in game, and contains no personal details or Frontier assets.
- [x] `README.md` points its Release notes link at `docs/releases/v1.0.0-alpha.6.md`.
- [x] `python3 scripts/check-release-notes.py docs/releases/v1.0.0-alpha.6.md`, `python3 scripts/check-guide.py`, and `atelier check` all exit 0.
- [x] `.atelier/items/astromech-9s25/item.md` uses `## Done when` so `.github/workflows/atelier.yml` (pinned at Atelier v0.7.0) passes.

## Scope

In: `docs/releases/v1.0.0-alpha.6.md`, `README.md`, `.atelier/items/astromech-9s25/item.md`.
Out: code changes.

## Report

Wrote `docs/releases/v1.0.0-alpha.6.md` in the style of alpha.5's notes covering the Glow-up redesign (Now home page, persistent route sidebar, Ships split and On foot dissolved, calmer palette, commander-chosen Text size, Engineers module search, rebuilt screens, and refreshed EDDN module list), updated `README.md` to link to it, and renamed `## Ready for review` to `## Done when` in `astromech-9s25/item.md` to satisfy `.github/workflows/atelier.yml`'s v0.7.0 check.

Verified `python3 scripts/check-release-notes.py docs/releases/v1.0.0-alpha.6.md` (47 open needs-human issues, 0 problems), `python3 scripts/check-guide.py`, and `atelier check`.

### Responses

- 1-xp42.1: fixed in ed3e84eaee81dfaedf5b1f25f7727d127b90c14f
- 1-xp42.2: fixed in ed3e84eaee81dfaedf5b1f25f7727d127b90c14f
