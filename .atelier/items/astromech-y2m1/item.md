---
schema: atelier.item
schema_version: 3
id: astromech-y2m1
title: V1-DESIGN 7.5 still says an interactive setup.exe upgrade turns Start with Windows off
status: ready
mission: null
labels: []
priority: low
blocked_by: []
implementers: []
ready:
  by: conversion
  at: 2026-11-07T19:48:53.597847230Z
trivial: null
caused_by: null
created_at: 2026-11-07T19:36:31.297883100Z
---

## Goal

V1-DESIGN section 7.5 still describes this defect, which went with Tauri's installer. installer/astromech.nsi (99ea4736) never runs the old uninstaller and never writes the Run value, and it has one install section for silent and interactive runs. upgrade_smoke.py checks the value on the silent route; nobody has watched an interactive upgrade on Windows.

## Done when

- [ ] Section 7.5 says every upgrade route leaves the value as it was, and uninstalling deletes it.

## Links

Relationships of the old record that the new format has no field for.

- discovered_from: astromech-9lh3 (Installer, updater and Start with Windows on the one executable; upgrade from the last two-process release on Windows CI)
