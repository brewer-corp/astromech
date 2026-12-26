# Notes — astromech-wrqb

Lead rulings and the reasons items changed, newest last.

## 2026-12-26: astromech-045f, slot size limit (review 1-4ei0.1)

Ruled for the reviewer. `data/catalog/ships.json` has no hull bay sizes, so the core cannot know
the real class of a core or military slot. Capping at the largest module the journal had shown
refused valid upsizes (a downsized power plant could not be planned back up). The core now
limits only life support and sensors, which cannot be downsized in game, plus sized optional and
hardpoint slots. Cost: an oversized module in a power plant, thrusters, FSD, distributor or
military slot gives optimistic stats instead of a refusal. The deferred hull bay catalogue item
(mission Out of Scope) would close that.

## 2026-12-26: astromech-r7l5, Escape (review 1-cvqc.1)

The reviewer proposed that `Split` ignore Escape under a scrim. Ruled to fix the cause instead:
`app/src/lib/ui/layers.ts` is the window's one Escape listener and a press closes only the
topmost open layer. The route drawer (`astromech-brjl`) joins at `frame`, the workshop drawer
(`astromech-ez6p`) at `page`. Behaviour that came with it: the calibration dialog closes on
Escape, and Escape that clears a search no longer also closes the drawer. The lead read the fix
commit (`c339d440`) before merging; no second review round ran on it.

## 2026-12-26: astromech-brjl checklist refined

- Route Drawer must join `layers.ts`, so the Escape bug cannot return with it.
- Added the wide-window drawer line: at 3840x2160 the inspector drawer opened about 1,500 px
  from the grid it describes. 3840x2160 is one of Sumeet's two screens, and the frame item owns
  where the page area sits.
- Added the 1100x700 page-height line: `astromech-r7l5`'s wider capitals wrapped the top tabs
  and cost a page 49 px of height; the single-row header is where that is fixed.
- Added that every page and hash route on `main` stays reachable, since the item regroups all
  navigation.

## 2026-12-26: astromech-ez6p checklist, from astromech-045f's report

Added the three things the backend item left for the Fleet item: `savedPlan` drops `swaps`,
emptied slots have no row (`Ship.slots` is not sent to the window), and the core has no size
limit for most core and military slots. Scope gained `fleet.rs` for exposing known slots only.

## 2026-12-26: astromech-7bo7, merged without a review round

astromech-r7l5 broke the toast journey on `main` (its check list typechecked the journeys but
did not run them, and this repository runs no checks at merge). The fix is one line restoring
`role="status"` on the toast stack, which `main` had before; the lead merged it with a recorded
`ATELIER_SKIP` as trivial. Every later implementer brief asks for the whole journey suite.

## 2026-12-26: conditional fixes that grew past the review

On astromech-r7l5, astromech-brjl and astromech-ez6p the lead asked for the cause of a finding
to be fixed, not the cited case, and each fix found more faults of the same kind (the Escape
layers; three more search-box faults; six more places where a card disagreed with the core).
No second review round ran on those commits (`c339d440`, `4daabba1`, `3fbf023a`). The lead read
the first two before merging; the third is pinned by tests that read one fixture from both the
Rust and the window side. The final verification item reads the assembled result fresh.

## 2026-12-26: astromech-ipz0 filed outside the mission

astromech-ez6p's implementer found that `data/catalog/engineering.json` names 22 standard
modules after their pre-engineered variant and that the core's module names lack a weapon's
mount. Both predate the mission, so they are a standalone item, not mission scope. Swapped
cards keep reading names from the window's catalogue until it lands.

## 2026-12-26: astromech-12xl checklist refined

Added what astromech-ez6p left: where the rest of `Build.svelte` now lives, that `shopping_set`
syncing has one owner after this item, that quest views read the core's replies about a swap,
and the capture sizes.

## 2026-12-26: astromech-12xl, draft loadouts show a one-line cost

The implementer asked: `Materials and trip` showed full detail for any loadout, drafts
included, and the quest-aware pages cover active loadouts only. Ruled that a draft shows a
one-line cost from the core's own evaluation, and full detail once set active. Drafts are new
in this mission: before it a ship had one plan, which becomes the active loadout and keeps all
its detail, so no capability a commander had before the mission is lost. Named to Sumeet at the
close as the one narrowing.

## 2026-12-26: astromech-12xl, weapon mounts (review 1-3clw.1)

The reviewer said the core's names already carried a mount and the Outfitting chip doubled it.
The lead checked: `ModuleInfo::display()` matched "F"/"G"/"T" while the catalogue stores
"Fixed"/"Gimballed"/"Turreted", so no name ever carried one. Ruled to fix that cause in the
core and remove the window's own mount suffixes; the finding was answered as rebutted and a
fresh round 2 approved it. astromech-ipz0 is narrowed to the 22 wrong module names.

## 2026-12-26: astromech-iqnh checklist refined

Added what the lead carried from earlier items (Fleet card width at 875 px, a raw UTC stamp on
Materials, the once-a-second quest refresh to be measured, drawer overlap in narrow windows),
the Windows smoke run on assembled `main`, and who starts the fresh walkthrough agent. Settled
the six deferred findings that were in fact fixed before their items merged.

## 2026-12-26: astromech-iqnh, the inspector drawer over the page (two walkthroughs)

Both goal-only walkthroughs called it blocking that an open inspector drawer covers the columns
beside it (Engineers at 1920x1080, Materials at 875x971 and the fifth grade at 1920x1080), and
that a tile under it cannot be clicked until the drawer is closed. Ruled twice that it stays:
`design.md` chose a drawer over the page "instead of squeezing the main view in half", and
DESIGN.md's Inspector drawer section says it lies over the last columns where there is no room.
What was fixed is that the selected item itself never sits under the drawer. The cost that
remains, one × or Escape before picking a covered tile, is named to Sumeet in the Result as his
to judge on his own screens.

## 2026-12-26: astromech-iqnh, review 1-rnoy and the second walkthrough

Review round 1 was conditional on a crash (two same-named ships at one engineer); the lead
checked both findings and had the deferred one fixed too. The second walkthrough confirmed five
of the first one's eight findings fixed and left Fleet's shorter quest line and three jump-range
figures; those went back to the implementer with a second review round, since they are new
judgment. "This station has no market" where the journal named no services went to
astromech-4y4n.

## 2026-12-26: astromech-iqnh, the third walkthrough and the merge

The third walkthrough managed every goal and confirmed the jump ranges and the quest lines
agree. It was misled by one thing: a ship's quest card printed the fleet-wide count of a shared
material under that ship's name (10 Datamined Wake Exceptions on both cards, 5 each in fact).
Ruled that the Collect line names materials without amounts, as the Trade line does; the amounts
are on Materials, counted once. That fix, the module name on the Unlock line, the loadout name
in the quest's link and Docked Station's width went in as `f036cba5` after the round 2 approval
with no third round, because the lead spelled each one out. astromech-ipz0 is narrowed to the
test that keeps the 22 module names right; astromech-fui4 holds the sample Asp's range.
