---
schema: atelier.item
schema_version: 3
id: astromech-3fpi
title: Sumeet follows a neutron route with it in game
status: dropped
mission: null
labels:
- needs-human
- loose_end
priority: high
blocked_by:
- astromech-ok29
implementers: []
ready:
  by: conversion
  at: 2026-11-07T15:10:12.818348629Z
trivial: null
caused_by: null
created_at: 2026-11-07T15:10:12.818348629Z
---

## Goal

Run, once astromech-ok29 (Route page redesign: the title is the plotter, the route a timeline) is merged, the check its After merge line held; `atelier migrate after-merge` moved it here. It waits for the merge because of: needs the game.

## Done when

- [ ] Sumeet follows a neutron route with it in game.

## Report

Dropped: Duplicate of astromech-rk4s, which already has a neutron route plotted in the app flown with the follower. The one thing only this item held, checking the redesigned route timeline, is now a Done when line there. Its blocker astromech-ok29 is done.
