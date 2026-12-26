---
schema: atelier.item
schema_version: 3
id: astromech-7ck3
title: Measure the app window's and corner popups' cost with Elite running
status: ready
mission: astromech-610m
labels:
- needs-human
- size-s
- validation
priority: high
blocked_by: []
implementers: []
ready:
  by: conversion
  at: 2026-10-16T04:38:23.124797037Z
trivial: null
caused_by: null
created_at: 2026-10-16T04:38:23.124797037Z
---

## Goal

Run scripts/app_cost.py on Sumeet's PC, then compare Elite's frame time with the app in the tray only, with the Electron window open, with corner popups firing (Borderless), and after closing the window, on desktop and in VR. WebView2 is gone since v1.0.0-alpha.7.

## Done when

- [ ] A report gives frame time for each state, desktop and VR, no astromech-window.exe process after closing, and any VRR hitching.
