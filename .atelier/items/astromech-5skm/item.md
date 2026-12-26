---
schema: atelier.item
schema_version: 3
id: astromech-5skm
title: 'Release builds start with a cold cache: save the release cache from main'
status: done
mission: null
labels:
- size-s
priority: medium
blocked_by: []
implementers: []
ready:
  by: conversion
  at: 2026-11-07T00:48:43.854501772Z
trivial: null
caused_by: null
created_at: 2026-11-07T00:48:43.854501772Z
---

## Goal

A tag build can restore only caches saved on its own ref or on main, and release.yml's `release` cache is saved only from PR branches, so every release compiles from scratch (the alpha.4 baseline's 17 minutes). Let tag builds start warm.

## Done when

- [ ] A tag build restores a cache saved from main (its Swatinem/rust-cache step reports a hit), and the next release's build time is recorded against astromech-jdks's measurements.

## Context

Options: a release-profile build on pushes to main that touch Cargo files (costs Windows minutes per push), or a scheduled or manual cache-warming run. Finding astromech-swp9 on astromech-jdks.

## Links

Relationships of the old record that the new format has no field for.

- discovered_from review: astromech-swp9

## Report

Met by the v1.0.0-alpha.7 tag build, run 51858070447: its rust-cache step restored v0-rust-release-installer-Windows_NT-x64-61dc0e4d-2bdac9bd with a full match, after the manual Release build on main (run 51814404183) had started with no cache. The installer job took 19 min 47 s, against 25 min 22 s for v1.0.0-alpha.6 (run 51735666765), which restored no Rust cache. A tag starts warm only if a Release build ran on main since the cache was last evicted or its key changed, so run one before tagging.
