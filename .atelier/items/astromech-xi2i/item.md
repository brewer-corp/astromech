---
schema: atelier.item
schema_version: 3
id: astromech-xi2i
title: 'Voice: T0, lookup and unavailable phrases below 95% on the synthetic eval'
status: ready
mission: null
labels:
- needs-human
- size-s
priority: medium
blocked_by: []
implementers: []
ready:
  by: conversion
  at: 2026-10-22T22:50:00.522320929Z
trivial: null
caused_by: null
created_at: 2026-10-17T21:41:11.975557061Z
---

## Goal

Look at the commands below 95% on the synthetic eval (astromech-yil0, docs/evidence/astromech-yil0/report.md); every family is at or above 95%, so these are per-command shortfalls. The T1 and ship-control ones are filed separately as alpha (throttle.zero, confirm, galaxy_map.paste).

Once the clips of astromech-cgrw exist, an agent checks how "rebuy", "handbrake off" and "drive assist on" were heard, then adds an alias or MISHEARD entry, or uses the longer phrase "rebuy cost" if "rebuy" also fails on real clips. Never map "goodbye". Then rerun scripts/voice-eval.sh and record the result.

## Done when

- [ ] Each is fixed (alias, MISHEARD entry or a better phrase) or judged acceptable against real clips (astromech-cgrw), and `scripts/voice-eval.sh` is rerun.

## Context

- status.legal 87.5%: "notoriety" heard "No toriety." (bm_george), nearest is cancel, NoMatch.
- status.fuel, status.credits, status.shields 93.8%: "fuel status" heard "Fuel state Ursa.", "rebuy" heard "Raban" / "Goodbye.", "shields" heard "She ultimate." (noise).
- status.ship 93.8%: "current ship" heard "Current Scheber", asks status.location.
- hyperspace_jump 90.6%: "engage frameshift drive" heard "Engage frames of drive", asks find.module twice. Not alpha: the command is in UNAVAILABLE and only answers "I can't do that yet", so nothing is pressed.
- Family / condition: status / noise 94.6%, unavailable / cockpit+noise 93.8%.

## Notes

- 2026-10-22 [note] 2026-10-22: Fixed from the synthetic eval on feature/astromech-uuqt (awaiting review): normalise folds 'no toriety' -> notoriety, 'frames of' -> frameshift, 'and gauge' -> engage, and status.fuel gains the phrase 'fuel state'. scripts/voice-eval.sh rerun (docs/evidence/astromech-xi2i/report.md): 3123/3136, 0 wrong executes; status.legal, status.fuel, hyperspace_jump and unavailable/cockpit+noise now 100%, status/noise 96.7%, status.shields and status.ship 96.9%. Left: status.credits 93.8% - 'rebuy' heard 'Raban' and 'Goodbye.' only with noise (am_michael, bm_george); a MISHEARD 'goodbye' would make an everyday word ask, so judge it on real clips (astromech-cgrw), or pick a longer phrase ('rebuy cost') if real clips miss it too. Also seen, outside this issue: srv_handbrake.off 87.5% ('Handbrake often/Austin' -> handbrake on) and srv_drive_assist.on 93.8% in noise.
- 2026-10-22 [note] 2026-10-22: moved out of astromech-uuqt so the group can merge; what remains (rebuy at 93.8%, handbrake off 87.5%, drive assist on 93.8% with noise) needs Sumeet's real clips (astromech-cgrw) or his call on the rebuy phrase.
