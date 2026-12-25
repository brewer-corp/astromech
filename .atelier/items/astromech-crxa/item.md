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
- [ ] Every failed page is fixed and asked again with a new agent until it passes. The criterion is met only when every page passes; a page left failing leaves it unmet unless Sumeet takes that page out of scope.
- [ ] The sheet, the answers and the marks are committed beside the captures (`docs/design/final/glance-test.md`) and recorded as a dated `[evidence]` line for glance-test in the mission's `notes.md`.

## Scope

Checking and evidence. A fix to a failing page is made here, in that page's module, or filed as a bug in the mission that blocks this item.

## Context

The criterion is in `.atelier/missions/astromech-xajc/mission.md`, Success criteria. DESIGN.md's test is in its Overview: "can a commander find the main value, the thing they can change, and the one thing that needs them, without reading?" Each screen item says what its page's three answers are meant to be; the sheet starts from those lines.

## Report

**Not done: seven pages fail the glance test twice, so the fifth Done when line is unmet and this item is not submitted.** Each of the seven is drawn as its screen item says, so the fix is a design decision, not a page fix. Each is filed as a draft bug in astromech-xajc for the lead or Sumeet: change the design, or take the page state out of the criterion. Their Context says they block this item. I could not set this item's `blocked_by` because it is building.

| Page | Failed on | Bug |
|---|---|---|
| Now, in space | main value: the orange 18 t/h against the larger white cargo total | astromech-8jqg |
| Now, Elite not running | needs you: both readers named the "Elite isn't running" title | astromech-b49e |
| Station | main value: For sale here's +52,506 cr/t outshouts the hold's +3,921 cr/t | astromech-vru4 |
| Ships, a module selected | main value: the head's 32.9 ly jump range over the panel's G5 | astromech-ng71 |
| Materials | main value: a grid of 28 counts, no single one | astromech-asqp |
| Engineers, "laser" | needs you: "None unlocked yet" | astromech-s7n6 |
| System, a body selected | needs you: the Worth mapping badges and the unsold total | astromech-ij3d |

The other 26 pages and the route sidebar pass. That includes Powerplay and Voice tester, which failed on needs you in round 1 and passed unchanged in round 2.

What was done, all in `docs/design/final/glance-test.md`:

- **Captures.** The 30 states astromech-gvy0 took at 2560 x 1440. Three it lacked are in `docs/design/final/glance/`, from `glance-plan.json` with `scripts/browser/audit.mjs`: Now in space (`?game=running&docked=no`), Now with Elite not running, and Engineers `?q=laser`. All three measure clean. The plan lives beside `final/`, not inside `glance/`, because audit.mjs resolves the repository root three levels up from the plan.
- **Answer sheet first.** It was committed in 89fa4fda before any reader ran. It gives each page's expected answers, the item line each comes from, the marking rules and the reader's prompt.
- **Round 1.** A fresh agent with only the 33 renamed copies passed 24 pages and the sidebar (decbffcb).
- **Marking notes.** These were added after round 1 and are dated in the file. A main value marked "unclear" fails. A list for can change or needs you passes when it contains the sheet's element.
- **Prompt fault.** The prompt had not said that page links don't count as things you can change. That fault failed Now (Elite not running)'s can change in round 1, so the prompt was amended before round 2.
- **Round 2.** A new agent re-read the nine failed pages, unchanged, with the amended prompt (b149d304, ff3402ce). The seven above failed again on the same question.

Not done:

- The `[evidence]` line for glance-test in the mission's `notes.md`. The criterion is not met, so there is no passing result to record. The file is the record so far.
- No page is changed and no gvy0 capture is stale.

Found on the way: the preview answers every Outfitting search with the recorded 5A FSD reply, so the Pulse Laser capture shows FSD stations. Filed as astromech-dyyh (low). Both backlog branches are merged to main and pushed (712d5741, 13a64815).
