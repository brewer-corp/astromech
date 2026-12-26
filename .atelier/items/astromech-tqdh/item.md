---
schema: atelier.item
schema_version: 3
id: astromech-tqdh
title: Time the logbook import on the real logs
status: done
mission: astromech-7q0z
labels:
- needs-human
- size-s
- validation
priority: high
blocked_by: []
implementers: []
ready:
  by: conversion
  at: 2026-10-17T21:32:14.420538427Z
trivial: null
caused_by: null
created_at: 2026-10-16T04:38:23.042533164Z
---

## Goal

Confirm the import is fast enough on a real journal folder.

## Done when

- [ ] A full import of Sumeet's journal folder is timed and the result recorded as evidence.

## Notes

- 2026-10-16 [note] Also check in the real logs whether Odyssey taxi/dropship and multicrew Loadouts add ships to the history ships ledger (review of aonb, R8), and whether a second commander or Legacy journals are present (R1 urgency).
- 2026-10-17 [note] From the yin0 replay of the real logs: one commander, no Legacy journals (R1 not urgent on this data). No taxi or dropship Loadouts (3 BookTaxi, the Loadout events are all owned ships) and no multicrew, so R8 didn't arise; LoadGame lines naming a suit (on foot) or an SRV were not added to the ships ledger. The ships ledger has a different problem: the game reuses a traded-in ship's id for the new ship (astromech-vett).

## Report

Done on 17 Oct 2026, recorded in commit 341ba05b. A copy of a real journal folder (22 journals, 3 to 16 Oct, 35,955 lines, 15.5 MB) imported in 0.34 to 0.41 s over four release-build runs, with 0 malformed lines. The side questions are answered in this item's notes. Limits: it ran on Linux, on two weeks of play. If a first import feels slow on Windows, file that as a bug.
