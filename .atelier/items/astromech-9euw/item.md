---
schema: atelier.item
schema_version: 3
id: astromech-9euw
title: Fix cargo-deny advisories and Atelier CI pin
status: changes_requested
mission: null
labels: []
priority: medium
blocked_by: []
implementers:
- mcp:launch:a3e10a57d02477eedee85024d924da48c4fda6afae4ab3f81416d6019379109d
ready: null
trivial: null
caused_by: astromech-imwc
created_at: 2026-12-25T05:29:34.622Z
---

## Goal

Unblock both `CI` (`cargo-deny`) and `Atelier` (`atelier check`) workflows on `main` before tagging `v1.0.0-alpha.6`.

## Ready for review

- [x] `serde_json` (`>= 1.0.157`), `url` (`>= 2.5.9`), and yanked `serde` (`1.0.230`) updated in `Cargo.lock` so `RUSTSEC-2026-0649`, `RUSTSEC-2026-0650`, `RUSTSEC-2026-0659`, and `RUSTSEC-2026-0592` are resolved.
- [x] `RUSTSEC-2026-0620` (`curve25519-dalek 4.1.3` nightly-only AVX-512 bug) documented and ignored in `deny.toml` because astromech pins stable Rust (`1.99.0`), and `cargo deny check` exits 0 cleanly.
- [x] `.github/workflows/atelier.yml` updated from the old Rust `v0.7.0` pin to the Bun `0.13.0` build (`c035faa61c513d44b541c644adc5b2d289cf9159`, Bun `1.4.5`) so CI parses `## Ready for review` and `verdict: conditional` records written by local Atelier `0.13.0` (resolves deferred finding `astromech-imwc/1-xp42.3`).
- [x] Workspace builds and tests still pass with the updated `Cargo.lock`, and `atelier check --at HEAD` passes.

## Scope

- `Cargo.lock`
- `deny.toml`
- `.github/workflows/atelier.yml`

## Report

### What changed
- Updated `Cargo.lock` via `cargo update -p serde_json -p url` and `cargo update -p serde` (`serde_json 1.0.152 -> 1.0.157`, `url 2.5.8 -> 2.5.9`, `form_urlencoded 1.2.2 -> 1.2.3`, `serde`/`serde_core`/`serde_derive 1.0.229 -> 1.0.230`). This resolves `RUSTSEC-2026-0649`, `RUSTSEC-2026-0650`, `RUSTSEC-2026-0659`, `RUSTSEC-2026-0592`, and the yanked `serde 1.0.229` warning.
- Added `RUSTSEC-2026-0620` to `deny.toml` `[advisories].ignore`: `curve25519-dalek 4.1.3` (via `ed25519-dalek 2.2.0`, no compatible `>= 5.1.0` upgrade) only enables the affected AVX-512 backend on nightly Rust, and the advisory's stated workaround is compiling on stable (`rust-toolchain.toml` pins `1.99.0`).
- Updated `.github/workflows/atelier.yml` to build and cache `atelier` from `spadaval/atelier@c035faa61c513d44b541c644adc5b2d289cf9159` (`0.13.0`) with Bun `1.4.5` (`oven-sh/setup-bun@v2` + `bun scripts/build.ts atelier`) and run `atelier check --at HEAD`.

### Checks
- `python3 -c "import yaml; d = yaml.safe_load(open('.github/workflows/atelier.yml')); print(d['jobs']['check']['steps'][-1])"`: parsed cleanly to the intended `atelier check --at HEAD` command.
- `cargo deny check`: passed (`advisories ok, bans ok, licenses ok, sources ok`, 0 warnings).
- `cargo check --workspace --locked`: passed.
- `cargo test -p astromech-eddn --locked`: 155 unit + 2 integration tests passed.
- `atelier check --at HEAD`: passed.

### Responses

- 1-rgen.1: fixed in 41d929ebdd7d1fb4953988494c24603934d94022
