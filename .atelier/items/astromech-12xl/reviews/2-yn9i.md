---
schema: atelier.review
schema_version: 3
round: 2
commit: c03da1cf3179299e603982c167a06ae5846cb17c
reviewers:
- thread:delegated-task:command%3Amcp%3A2aed509e-f003-4f7a-a617-8f101ffe90a9%3Adelegate-task%3A948afc7f-5017-4209-8054-a57e91023603
model: null
verdict: null
created_at: 2026-12-26T06:29:39.346Z
---

## Summary

<!-- What you checked and how, and what you could not check. -->

## Finding 1: Important: Outfitting buy chips print a weapon's mount twice
Recommendation: fix now
Was: 1-3clw.1
Response: rebutted: No name was doubled: ModuleInfo::display() matched "F", "G" and "T", but data/catalog/engineering.json stores "Fixed", "Gimballed" and "Turreted", so the core never added a mount and the chip added the only one. Fixed that cause instead: display() now reads the catalogue values through a Mount enum, a Rust test checks the name of every weapon in the catalogue, and the Outfitting chips and Fleet cards use the core name without adding a mount. Outfitting.browser.test.ts covers a gimballed purchase.
Now: kept
<!-- Set Now: to fixed, withdrawn or kept. To keep it for later work instead, set Recommendation: to defer or no action and add a line that says why. -->

## Finding 2: Important: Materials Needed by loadouts leaves orphaned column headers when a kind has nothing needed
Recommendation: fix now
Was: 1-3clw.2
Response: fixed in b478f21610aef8a8bd5b0e08f86f37b10375d660
Now: kept
<!-- Set Now: to fixed, withdrawn or kept. To keep it for later work instead, set Recommendation: to defer or no action and add a line that says why. -->
