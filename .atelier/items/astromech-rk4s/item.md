---
schema: atelier.item
schema_version: 3
id: astromech-rk4s
title: Fly a plotted route in the real game
status: draft
mission: astromech-7q0z
labels:
- needs-human
- size-s
- validation
priority: high
blocked_by: []
implementers: []
ready: null
trivial: null
caused_by: null
created_at: 2026-10-16T04:38:23.030479865Z
---

## Goal

Confirm the in-app plotters end to end.

## Done when

- [ ] A neutron route and an exact route plotted in the app are flown with the follower (evidence), and paste ("paste" by voice and the `controls.paste` button) lands the next waypoint in the galaxy map's search box and runs the search, both on a flat screen and in VR (docs/PLOTTING.md, "Still to verify").
- [ ] On the neutron route, the route drawer's timeline (astromech-ok29, now in the drawer from astromech-brjl) marks the current and next stop, shows neutron and refuel notes, and moves on after each jump.
