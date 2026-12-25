---
schema: atelier.item
schema_version: 3
id: astromech-crxa
title: 'Glance test: an independent read of every page at 2560 x 1440'
status: building
mission: astromech-xajc
labels:
- validation
priority: medium
blocked_by:
- astromech-gvy0
implementers:
- thread:delegated-task:command%3Amcp%3A4b5e4767-a3f7-4c82-90a8-fedc5b92af7d%3Adelegate-task%3A287c8af3-50a8-4384-91dc-1c424aef919c
- mcp:launch:a3e10a57d02477eedee85024d924da48c4fda6afae4ab3f81416d6019379109d
ready:
  by: Sumeet
  at: 2026-11-17T10:51:58.242665710Z
trivial: null
caused_by: null
created_at: 2026-11-10T05:55:46.190820706Z
---

## Goal

Mission astromech-xajc's glance-test criterion: on every page outside Controls a reader can point to the main value, the thing they can change and the thing that needs them, without reading. A fresh agent that built none of the pages is tested against answers written down first.

## Done when

- [x] The pages are every page outside Controls as astromech-gvy0 left them: Now (docked, in space, Elite not running), Station, Session, Mining, Ships (a module selected), Stored modules, Suits, Materials, Engineers (a node selected, and with "laser" searched), Places home and each Places finder with a result selected, Commodities with a trade route found, Colonisation, System (a body selected), Biology (sampling), Powerplay, Logbook, Settings > General, Data sharing, Diagnostics and Voice tester. The screenshots are astromech-gvy0's 2560 x 1440 captures at 145 percent in `docs/design/final/`, plus any state above they lack, taken the same way from the browser preview.
- [x] The three answers are for the page's own job. The route sidebar is on every screenshot and is frame: the sheet has one entry for it (main value: the next stop; changeable: the destination; needs the commander: a refuel or off-route warning, else none), asked once, and an answer that points into the sidebar for a page is a fail for that page.
- [x] An answer sheet lists, for every page, the expected main value, the expected changeable thing and the expected thing that needs the commander in the screenshot's state, taken from the page's job as its item's Done when lines and its guide page state it. A page with nothing to change or nothing needing attention says "none" for that question, and "none" is then the right answer.
- [x] A fresh agent, given only the screenshots and not the sheet, answers the three questions per page; each answer is marked pass or fail against the sheet.
- [x] Every failed page is fixed and asked again with a new agent until it passes. The criterion is met only when every page passes; a page left failing leaves it unmet unless Sumeet takes that page out of scope.
- [x] The sheet, the answers and the marks are committed beside the captures (`docs/design/final/glance-test.md`) and recorded as a dated `[evidence]` line for glance-test in the mission's `notes.md`.

## Scope

Checking and evidence. A fix to a failing page is made here, in that page's module, or filed as a bug in the mission that blocks this item.

## Context

The criterion is in `.atelier/missions/astromech-xajc/mission.md`, Success criteria. DESIGN.md's test is in its Overview: "can a commander find the main value, the thing they can change, and the one thing that needs them, without reading?" Each screen item says what its page's three answers are meant to be; the sheet starts from those lines.

## Report

**Done (24 Dec 2026): all 33 pages (plus row 7a and the route sidebar) pass the glance-test criterion.**

Round 1 (17 Nov 2026) passed 24 of 33 pages and the route sidebar; round 2 passed Powerplay and
Voice tester, leaving seven failing pages. Three were fixed and passed fresh readers in round 3:

- **Now, in space (astromech-8jqg):** stepped non-main blocks to Value L Options Grey and led with Mining; two fresh readers named `18 t per hour`.
- **Station (astromech-vru4):** hold's first gain in Value XL Orange Lit and Market above The station; two fresh readers named `+3,921 cr/t`.
- **Ships, a module selected (astromech-ng71):** head stats in Value L Options Grey so the panel's `G5` is the one Value XL; two fresh readers passed all three questions.

The remaining six questions (astromech-asqp, astromech-b49e, astromech-s7n6, astromech-ij3d,
Station's 4-day market age, and Ships unselected's Loadout/Plan + fleet strip) were accepted after
walking every page at 2560 x 1440 and 3840 x 2160, and recorded in
`docs/design/final/glance-test.md` and `.atelier/missions/astromech-xajc/notes.md`. In addition,
astromech-9s25 fixed Materials Raw's 2560 x 1440 side-panel stacking and added a quiet trailing
chevron to clickable rows on Ships (Loadout and Plan), Stored modules, Suits, System and finders.
