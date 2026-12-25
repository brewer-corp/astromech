---
schema: atelier.review
schema_version: 3
round: 1
commit: 2aaf63316147787c5b6a720052a60731b55b1aa7
reviewers:
- thread:delegated-task:command%3Amcp%3A859303f0-be3f-4be8-9769-aa538d523a0f%3Adelegate-task%3A8c8ab9ed-30dc-4df5-9c09-13d594ddb9b6
model: null
verdict: changes
created_at: 2026-12-25T05:31:39.861Z
---

## Summary

The dependency half is right and the workflow half cannot run: `.github/workflows/atelier.yml` is
not valid YAML, so the `Atelier` workflow would stay red on `main`. The fix is one line.

- **Complexity:** low. Four files, with no new product code.
- **Value:** high. Both workflows block the `v1.0.0-alpha.6` tag.
- **Risk of merging it:** low. A failure shows in the first CI run and a revert undoes it.

What I checked:

- **Workflow file:** parsed it with PyYAML, which rejects line 58 (finding 1). With that line
  quoted correctly in memory, the file parses to the intended command.
- **Install steps:** ran them by hand on Linux with Bun 1.4.5, which is what `ts/.bun-version`
  names at `c035faa6`. The build reports `atelier 0.13.0`, and `atelier check --at HEAD` passes
  with it on a depth-1 clone of this branch, as `actions/checkout` makes.
- **Advisories:** read all five in the local advisory database. The locked `serde_json` 1.0.157 and
  `url` 2.5.9 meet the patched versions. `cargo deny check` (0.20.2) passes with no warnings.
- **The RUSTSEC-2026-0620 ignore:** the advisory says 4.0.0 to 4.1.3 are affected only when compiled
  with nightly, and the crate's `build.rs` sets its `nightly` cfg only on that channel.
  `rust-toolchain.toml` pins stable 1.99.0. The reason in `deny.toml` holds.
- **Tests:** the whole workspace with `--locked`: 920 unit and 512 integration tests pass, 3 ignored.
  A first run failed two tests in `world_steps` while `/tmp` was over its disk quota (one with
  `os error 122`); both pass with `TMPDIR` on the main disk.

Not checked: the workflow on GitHub itself, since the branch is not pushed, and the Windows build.

## Finding 1: Critical: `atelier.yml` is invalid YAML, so the Atelier workflow cannot start

Recommendation: fix now

Line 58 of `.github/workflows/atelier.yml` is:

    run: "$HOME/.local/bin/atelier" check --at HEAD

The value opens with a double quote, so YAML ends the string at the second quote and rejects the
text after it. PyYAML fails with `expected <block end>, but found '<scalar>'` at line 58,
column 41. GitHub cannot load a workflow file that does not parse, so no job would run.

This breaks the third Done when line (CI reads the records with 0.13.0) and the Goal of unblocking
`Atelier`. The report's checks ran `atelier check` locally, which never reads this file.

A block scalar fixes it, as the install step above already does:

    run: |
      "$HOME/.local/bin/atelier" check --at HEAD

Parse the file before resubmitting, for example with
`python3 -c "import yaml; yaml.safe_load(open('.github/workflows/atelier.yml'))"`, and add that to
the report's checks.
