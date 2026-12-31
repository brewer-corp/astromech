---
schema: atelier.item
schema_version: 3
id: astromech-t7bl
title: Move the Atelier policy from config.toml to atelier.ts, so the next atelier can read it
status: approved
mission: null
labels: []
priority: medium
blocked_by: []
implementers:
- thread:delegated-task:command%3Amcp%3Af35d4c81-c9aa-47c6-9e68-cf63780045b0%3Adelegate-task%3A50592cc3-1b6a-47fb-a08d-bf6c89406820
- thread:delegated-task:command%3Amcp%3A9a608d33-fc40-494b-a503-a32a4760df64%3Adelegate-task%3A0fd8e73f-fb15-4012-bfc6-f6a5cb6e7a5c
ready: null
trivial: null
caused_by: null
created_at: 2026-12-31T14:30:36.341Z
---

## Goal

The next Atelier build reads a project's policy from `atelier.ts` at the root and has no reader for
`.atelier/config.toml`. One installed `atelier` serves every repository on a host, so this one has to
move before that build is installed, or every Atelier command, commit and push here is refused. What
is enforced on a merge must not change.

## Ready for review

- [x] `atelier.ts` declares the same slug, base, branch prefix, forge and merge checks as `.atelier/config.toml` did, with each check the same string in the same order, and nothing else.
- [x] `.atelier/config.toml` is deleted in the same commit.
- [x] The next build's `atelier check --at HEAD` passes on that commit.
- [x] CI's Atelier job installs a build that reads `atelier.ts`, is allowed to run it, and passes on this branch.

## Scope

In: `atelier.ts`, `.atelier/config.toml`, `.github/workflows/atelier.yml`, and the line of `AGENTS.md` that named the old file.

Out: CONTRIBUTING.md's paragraph on the Atelier workflow. It still describes `atelier doctor` and `atelier land`, which that workflow stopped running before this change.

## Report

Atelier enforces here exactly what it did. **Do not merge this on its own.** After it merges, the
installed 0.13.0 refuses every command, base commit and push in this clone until the next build is
installed and `atelier trust` is run here. It is to be merged in the sitting that installs that
build, and `main` is pushed after the install, because the old pre-push hook refuses it.

`scripts/cutover/convert_policy.ts` of `spadaval/atelier` wrote `atelier.ts`.

### Old beside new

| Setting | `.atelier/config.toml` | `atelier.ts` |
| --- | --- | --- |
| Slug | `astromech` | `astromech` |
| Base | `main` | `main` |
| Branch prefix | none | none |
| Forge | none | none |
| Merge checks | none | none |

I also parsed the old file at `origin/main` and evaluated the new one, and a strict comparison
of the two found them equal, with no field left over on either side.

### The next build's check

Built from `atelier-mob2` of `spadaval/atelier` at `c2c52dbea`, run as
`ATELIER_TRUST_EXTENSIONS=1 atelier check --at HEAD` on `9e5f433f`:

```
Every record reads.
The atelier.ts of 9e5f433fe42d8c01cb1f3468c256f3285987c0a0 is valid (0 components).
```

It exited 0. Until this merges, `--at HEAD` is needed, because the base has no `atelier.ts` yet.

### CI

Three workflow files contain the word `atelier`; only one runs it.

| File | What it does with `atelier` | Changed |
| --- | --- | --- |
| `atelier.yml` | Builds `spadaval/atelier` at the pinned `ATELIER_REV` and runs `atelier check --at HEAD` | Pin moved from `c035faa6` to `0d839dc1`; `ATELIER_TRUST_EXTENSIONS: "1"` set on the check step alone |
| `ci.yml` | Skips changes that touch only `.atelier/**` | No |
| `app-cost.yml` | A comment | No |

The old pin reads only `config.toml`, so it would fail on this tree. The new one is a commit of
that repository's `master`. The cache key holds the pin, so no old build is reused.

Nothing here opens pull requests, so I pushed the branch and ran
`gh workflow run atelier.yml --ref astromech-t7bl`. Run 52983529778 passed on `9e5f433f`. The `CI`
workflow was not run on the branch: it will run on `main` after the push, because this change is
not confined to the paths it skips. No app code changed.

### Merge checks

There are none, before or after.
