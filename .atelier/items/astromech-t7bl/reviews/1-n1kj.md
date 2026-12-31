---
schema: atelier.review
schema_version: 3
round: 1
commit: 2879340c9f1792c2b482d47ad9a6eb5ddad2be35
reviewers:
- thread:delegated-task:command%3Amcp%3Afb19b440-07eb-49b3-b3e6-2b03b7c6e426%3Adelegate-task%3A3a2fa218-b63d-46a1-bece-83d273a65ede
model: gemini-4-neon
verdict: approve
created_at: 2026-12-31T14:52:12.028Z
---

## Summary

- **Complexity:** low, a direct policy format translation plus a single CI workflow pin update and one line in `AGENTS.md`.
- **Value:** high, required so every Atelier command, commit, push, and CI check keeps working when the next Atelier build replaces the TOML reader.
- **Risk of merging it:** low, as long as it merges in the planned cutover sitting immediately before installing the next Atelier build (merging early breaks local 0.13.0 commands until the install completes).

The scope is minimal and matches the goal; no `Shrink:` or `Reject:` finding applies.

### What I checked

1. **Old policy against new (`origin/main:.atelier/config.toml` vs `astromech-t7bl:atelier.ts`):**
   - Slug: `astromech` -> `astromech`.
   - Base: `main` -> `main` (matches `origin/HEAD` = `refs/remotes/origin/main`).
   - Branch prefix: none -> none.
   - Forge: none -> none.
   - Merge checks: none -> none.
   - No components, handlers, guidance overrides, or extra fields were added.
   - Commit `9e5f433f` adds `atelier.ts` and deletes `.atelier/config.toml` together.
2. **Full diff (`git diff origin/main...astromech-t7bl`):**
   - `.atelier/config.toml`, `atelier.ts`, `.atelier/items/astromech-t7bl/item.md`, and `AGENTS.md` (1 line updated) all belong.
   - `.github/workflows/atelier.yml`: verified in `spadaval/atelier` that `0d839dc10e1a6144f0c13706f7c07dc051a2d9ff` is on `master`, reads policy from `atelier.ts` with no `config.toml` reader, and has `ts/.bun-version` = `1.4.5` (matching `ATELIER_BUN_VERSION`). `ATELIER_TRUST_EXTENSIONS: "1"` is scoped only to the `atelier check` step, not job-wide or on the install step. No other workflow in `.github/workflows/` expects `.atelier/config.toml`.
   - Verified GitHub Actions run `52983529778` concluded `success` on `9e5f433f` (later commits on the branch touched only `item.md`).
3. **Next Atelier build validation:**
   - Built `spadaval/atelier` at `origin/atelier-mob2` (`c2c52dbea`) in a scratch worktree and ran `ATELIER_TRUST_EXTENSIONS=1 atelier check --at HEAD` on a detached worktree at `2879340c`: exited 0 (`Every record reads.` / `The atelier.ts of 2879340c9f1792c2b482d47ad9a6eb5ddad2be35 is valid (0 components).`).
4. **Remaining references and diff hygiene:**
   - `git grep` across `astromech-t7bl` (excluding `.atelier/items` and `.atelier/missions`) found no remaining instructions or scripts pointing at `.atelier/config.toml`, `workflow.toml`, or old TOML policy keys.
   - `git diff --check origin/main...astromech-t7bl` exited 0.

### What I did not check

- Did not re-trigger GitHub Actions on `2879340c` because only `item.md` changed after the passing run on `9e5f433f` and local `atelier check --at HEAD` validated `2879340c`. There are no merge checks to run.

No findings.
