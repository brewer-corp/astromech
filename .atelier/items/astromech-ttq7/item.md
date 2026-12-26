---
schema: atelier.item
schema_version: 3
id: astromech-ttq7
title: Comments in astromech-api still say a shell proxy forwards the window's calls
status: draft
mission: null
labels: []
priority: low
blocked_by: []
implementers: []
ready: null
trivial: null
caused_by: null
created_at: 2026-11-08T15:37:54.152132500Z
---

## Goal

The comments at crates/astromech-api/src/lib.rs:10-12 and commands.rs:261 say the window's calls come through the shell's proxy. The core's HTTP server now takes them and stamps the origin (control::window_request). The clock-lint and cost-harness parts of this item are done.

## Done when

- [ ] Both comments describe the HTTP server.

## Links

Relationships of the old record that the new format has no field for.

- discovered_from review: astromech-3rf9
