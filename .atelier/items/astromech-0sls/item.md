---
schema: atelier.item
schema_version: 3
id: astromech-0sls
title: 'Onboarding smoke test: check the health step and cover the mic steps where possible'
status: dropped
mission: null
labels:
- alpha
priority: low
blocked_by: []
implementers: []
ready: null
trivial: null
caused_by: null
created_at: 2026-10-17T20:10:24.727472731Z
---

## Goal

The onboarding smoke test passes the mic and calibration steps with Next (the runner has no mic) and doesn't check what the Health step shows. Assert the Health step's expected state (everything but the speech models and calibration ready), and cover the mic steps if a virtual audio device can be installed on the runner.

## Done when

- [ ] scripts/onboarding_smoke.py fails when the Health step shows an unexpected problem.

## Context

Review of astromech-flru (R6).

## Report

Dropped: The need is gone: b648372c (astromech-a652) removed the setup wizard and its Health step. scripts/onboarding_smoke.py now sets the app up in Settings, and fails if the status bar's setup cue does not name push-to-talk first or Elite's folders are not found. It still leaves the microphone rows alone because the runner has no microphone, and its header says so.
