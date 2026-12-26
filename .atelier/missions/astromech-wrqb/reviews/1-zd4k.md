---
schema: atelier.review
schema_version: 3
round: 1
commit: b7541edd6c874b9b1a44733946395863bc7bbbb8
reviewers:
- thread:delegated-task:command%3Amcp%3A83ea969b-cc48-465c-aa73-6c09549e7144%3Adelegate-task%3Areview-wrqb-r1-fable
model: claude-fable-5-2
verdict: changes
created_at: 2026-12-26T03:28:18.378Z
---

## Summary

- **Complexity:** high. Seven items rebuild the frame, add new saved state (named loadouts in `ui-state.json`), and add a `Plan.swaps` contract that three core commands and two later items must keep.
- **Value:** high. Sumeet asked for each part after using the spike, and the Outcome needs all of it.
- **Risk of merging it:** medium. It reaches every install through the updater, but failures show on screen and an item reverts cleanly. The two quiet ones are the text size migration, which rewrites a saved setting, and the arrival briefing's shopping list (Finding 3).

The plan is worth running and the split into items is sound. Porting from the spike in items is the right call: since the fork at `5fccc869`, `main` and the spike both changed only four files under `app/src` (`App.svelte`, `lib/engineering.ts`, `modules/engineering/plan.svelte.ts`, `modules/suits/View.svelte`). No smaller change gets the Outcome. My verdict is `changes` because eight things in the packet would send an implementer the wrong way or leave a gap that the spike also has. Most are one-paragraph fixes to `design.md`, `architecture.md` or a checklist.

What I checked, on `main` at `edd2ab89` and the spike at `9e29594a`: every file of the packet and all seven items; `crates/astromech-core/src/{config,setup,ui_state,tray,hud,app,callouts}.rs`; `crates/astromech-app/src/tray.rs`; `crates/astromech-engineering/src/{plan,fleet}.rs`; `crates/astromech-journal/src/lib.rs` (`StoredModule`); `crates/astromech-ship/src/lib.rs`; `crates/astromech-api/src/commands.rs`; `app/src/App.svelte`, `lib/scale.svelte.ts`, `lib/engineering.ts`, `lib/onboarding/*`, `modules/engineering/*`, `modules/settings/*` on both branches; the spike's `lib/nav.ts`, `lib/quests.ts`, `NavSidebar.svelte` and `StatusBar.svelte`; `DESIGN.md`'s frame and text size sections; `.github/workflows/{ci,release}.yml`; `scripts/onboarding_smoke.py`; `app/journeys/harness.ts`.

These claims in `architecture.md` hold: the `ui-state.json` bounds; `data/catalog/ships.json` has 1,169 module symbols and `outfitting.json` 150 families; `Callouts.svelte` on `main` has `setCornerPopups`; `onboarded` gates only the wizard, and `setup_needed` comes from push-to-talk, the speech models and the config file; Settings on `main` already has the speech model download, so deleting the wizard's Health step loses no control; the spike keeps every route id (`engineering`, `materials`, `places/...`), so links from the core still land.

What I could not check: I did not build or run the spike or `main`, run any test, or look at a screenshot, so I have no view on the palette or on how the screens read. I did not open the other round-1 review before this verdict. It is not in my checkout.

## Finding 1: Important: the text size migration is not decided, and one reading leaves Sumeet's window at 130 percent
Recommendation: fix now

`decisions.md` Fork 4 says a saved `145`, `160` or `180` is clamped "to `100` (or nearest valid step)". Those are two different results: 100, or 130. The success criterion `rust-loadout-swaps-and-scale` only says the values "migrate cleanly", so a test can pass either way.

It matters because on `main` nobody chose these numbers. `app/src/lib/scale.svelte.ts` `settle(null)` picks a step from `screen.height` on the first run and saves it (`save: true`). So every install on a 1440p or 4K display has `145` or `180` in `astromech.toml`, and it cannot be told from a choice. Under "nearest valid step" those installs open at 130 percent, which is the over-scaling the mission exists to remove, on Sumeet's own display. The Outcome's "100% default scaling across displays" then holds only for new installs.

The spike already has a rule: a saved value above 130 becomes 100, anything else goes to the nearest step, and the result is saved (`settle` at `9e29594a`).

Two more things in the same seam:

- `architecture.md` §1.2 and `astromech-r7l5` put the clamp in `config.rs` "so existing `astromech.toml` files never fail to load". They do not fail today. `TextSize::Percent(u16)` takes any number, and only `set_window` (`setup.rs:263`) checks the steps. The migration on `main` lives in the window (`settle`, astromech-b2cz). Name one owner, or the Rust read and the window will each migrate.
- An old saved `130` (first-run pick on a display 1300 to 1399 CSS px tall) is also a new step, so it stays. Say that this is accepted.

State the rule in Fork 4 and in the criterion, with the numbers: for example "`145`, `160`, `180` become `100`; `115` becomes `110`; `130` and `100` stay; the window saves the result once".

## Finding 2: Important: a fresh install opens on Now with nothing saying voice is not set up
Recommendation: fix now

The case: a new commander installs astromech and opens it. Push-to-talk is not bound and the 800 MB speech models are not downloaded, so voice does nothing.

On `main` the wizard catches this, and after it the header shows **Finish setup** whenever `setup_needed` is not empty (`App.svelte:119-120` and `:220`; `docs/V1-DESIGN.md:213`). Fork 3 keeps `setup_needed` "live signals" and removes the wizard, but no file in the packet says where the window shows them. The spike shows `setup_needed` in one place, a row on the Diagnostics page (`modules/diagnostics/View.svelte:74`). Its `App.svelte`, `StatusBar.svelte` and `Now` do not read it. An implementer porting the spike ships a window that opens on `Now`, looks healthy, and never mentions that voice cannot work. The tray menu and popover still say "Finish setup", but the window is what a new commander is looking at.

This is a state the commander has to act on, not help text, so it does not conflict with leaving explanations out.

Add to `design.md` §3 where the frame shows unfinished setup and that it opens Settings (the status bar's health pip or a top bar item would both do). Add a line to `astromech-a652`: from a fresh core the window names what is missing and one click reaches the control that fixes it, with a browser test from a fake core whose `setup_needed` is not empty. Reword the criterion `no-wizard-direct-settings` to include it.

## Finding 3: Important: the arrival briefing's shopping list is not in the plan, and the spike leaves it stale
Recommendation: fix now

On `main` the window tells the core what the ship's plan still needs (`shopping_set`, `lib/engineering.ts:98-121`), and the core speaks when the commander arrives in a system whose state gives one of those materials (`crates/astromech-core/src/callouts.rs`, `SHOPPING_KEY`). `plan.svelte.ts:84` sends it after every evaluation, and an empty plan sends an empty list, which drops the ship. The core keeps the list in its database.

The packet never mentions `shopping_set`. With named loadouts the rule has to change (only the active loadout should feed it), and the spike's version is wrong in cases that will happen:

- It sends the list only while the commander is looking at the active loadout in Fleet (`if (isTracked) shareShoppingList(r)`, spike `plan.svelte.ts:122`).
- It skips evaluation when the loadout has no targets, so clearing the last target sends nothing.
- `setActive(null)`, deleting the active loadout, and making another loadout active send nothing.

In each case the core keeps the old list and the voice goes on calling out materials for a loadout that is no longer tracked, until the app happens to send a new one. This is one of the product's voice callouts, so it needs an owner.

Name the contract in `architecture.md` §1.6: the core's list for a ship is what that ship's active loadout still needs, and is empty when it has none. Give it to the shared `ActiveQuestContext` in `astromech-12xl`, which already evaluates every active loadout and is mounted on every page. Until that lands, `astromech-ez6p` must keep `main`'s behaviour. Add a browser test: deactivate, delete, switch and empty the active loadout, and assert the `shopping_set` calls.

## Finding 4: Important: `ModuleSwap` cannot carry a stored module's engineering, and the packet names two different fields
Recommendation: fix now

`decisions.md` Fork 2 says a swap carries "optional `from_stored: bool` metadata". `architecture.md` §1.3 and `astromech-045f` say `stored_engineering: Option<Applied>`. One of them is stale.

The `Applied` version cannot be filled from what the window has. `Applied` (`fleet.rs:98`) needs a blueprint id, quality and experimental. The window's `Stored` (`fleet.rs:66`) has only `blueprint_name` (the display name) and `grade`. The core's own `StoredModule` (`crates/astromech-journal/src/lib.rs:302`) has the blueprint symbol and level, but no quality, and the journal's `StoredModules` event never gives the experimental. `fleet.rs` and `astromech-journal` are outside `astromech-045f`'s Scope. So the test the item asks for, "a stored engineered module continues from its existing grade", has no honest input, and the window would have to invent a blueprint id from a display name.

Neither field says which stored module is meant. `astromech-12xl` has to tag one stored module `For <Ship>`, and a commander can hold two of the same item, one engineered and one not. The spike matches on item, system, blueprint name and grade (`storedFrom` in its `lib/engineering.ts`), which tags both of two identical modules.

Settle it in `architecture.md` before `astromech-045f` starts, since that item can start now:

- Let the core resolve the engineering. The swap names the stored module, and Rust reads blueprint and level from its own fleet state. The window should not assert them.
- Say how a stored module is identified. `storage_slot` exists but is `None` for a module stored since the last `StoredModules` list.
- State the limit as an assumption: a stored module's experimental and roll quality are unknown, and say what stats and costs do then (for example full quality, no experimental, and a target that names an experimental is costed).
- Add `fleet.rs`, and the journal crate if quality is to be parsed, to `astromech-045f`'s Scope.
- Say what Rust does with a swap it cannot apply: a slot the loadout lacks, two swaps on one slot, a module too large for the slot.

## Finding 5: Important: changing `Id::Setup` to "settings" breaks the popover's Finish setup row, and the tray already opens Settings
Recommendation: fix now

`architecture.md` §1.4 says "Changing `Id::Setup` to `"settings"` ... keeps `astromech-hud` working without touching GPUI code", and `astromech-a652` has it as a Done when line and lists `crates/astromech-core/src/tray.rs` in Scope.

`Id::Setup => "setup"` (`crates/astromech-core/src/tray.rs:64`) is the action's id, not a route. The popover sends `"setup"` (`crates/astromech-hud/src/win.rs:644`) and the core looks it up with `Id::parse` (`crates/astromech-core/src/hud.rs:438`). Rename the string and the popover's click no longer parses: the core logs "ignoring unknown tray action id" and nothing opens.

The route is set elsewhere and is already right: `crates/astromech-app/src/tray.rs:139-141` runs `core.open_window(Some("settings"))`. So the criterion "tray `setup` actions open `Settings`" holds on `main` today.

Delete the instruction from `architecture.md` and from `astromech-a652`'s checklist and Scope. What is left for the item is the window's side: `#/setup` and `#/setup/<step>` resolve to `settings` (the spike's `MOVED` entry).

## Finding 6: Important: the rewritten onboarding smoke runs nowhere until the next release tag
Recommendation: fix now

The criterion `not-proven-at-close` says the live run of `scripts/onboarding_smoke.py` is "verified in Windows CI when pushed/released". Pushing does not run it. `release.yml` is the only workflow that runs the smoke, and it triggers on a `v*` tag, on a pull request that touches listed paths, or by hand. This repository merges with `atelier merge` and `git push origin main`, with no pull requests. `ci.yml` runs on a push to `main` but does not run the smoke.

So `astromech-a652` rewrites the script's whole middle (today it clicks through `.setup-step`, `Next` and `Finish`, and waits for `onboarded`) and the first real run is the `v1.0.0-alpha.8` tag, which is out of scope and is the worst place to find it broken.

It can be proven during the mission. `release.yml` has `workflow_dispatch`:

- Add to `astromech-a652`: push the item's branch, run `gh workflow run release.yml --ref <branch>`, and put the smoke's result in the Report.
- Add `.github/workflows/release.yml` to its Scope. The path list still names `app/src/lib/onboarding/**`, which the item deletes, and not `app/src/modules/settings/**`, which the smoke will drive. `CONTRIBUTING.md:250` describes the wizard run too.
- Move the smoke out of `not-proven-at-close`. Real microphone checks and the look beside the game stay there.
- Add to `astromech-iqnh`: read `gh run list --branch main` for the CI run of the last push. Merges here run no checks, and the Windows job (shell end-to-end, `app_cost.py --checks-only`) cannot run locally.

## Finding 7: Important: the new frame has no narrow-window design, and `DESIGN.md`'s frame sections have no owner
Recommendation: fix now

The criterion `docs-and-visual-verification` wants zero clipping at `1100x700` and `875x971`. Only `astromech-iqnh`, the last item, looks.

`DESIGN.md` on `main` specifies the narrow frame in detail: the tabs stack and wrap, the route sidebar becomes a strip below the dock width, a height budget at the minimum window, and widths measured at every Text size step (lines 741 to 783 and 816 to 840). The spike drops all of it. Its top bar is one fixed-height row with no wrap that holds the wordmark, eight destinations, the Find or plot box and the route chip. Its left sidebar is a fixed `--nav-rail: 15.25rem`. `App.svelte` and `NavSidebar.svelte` at `9e29594a` have no `@media` or `@container` rule. At 875 px that leaves the page about 630 px beside the sidebar, and at the 130 percent step a 1100 px window is 53 rem wide. `design.md` §2 says nothing about what the frame does there, and `astromech-brjl`'s checklist has no line for it. If the last item finds the frame clips on the Fold, the fix is in the frame, under five items already built on it.

The second half: `DESIGN.md` is binding for any UI change (`AGENTS.md`), and the packet gives it to `astromech-r7l5` alone, whose line covers tokens, primitives and the drawer. The header table, the route sidebar, strip and rail, and the height budget describe a frame that `astromech-brjl` deletes, and `DESIGN.md` is not in that item's Scope. The first criterion only checks that `DESIGN.md` matches `tokens.css`. After the mission, the binding document would still specify stacked tabs and a docked route sidebar, and the next agent to touch the frame would be told to follow it.

- In `design.md` §2, say what the top bar and the sidebar do when they do not fit (for example labels drop to icons, or the sidebar folds), down to 875 px wide and at the 130 percent step.
- Give `astromech-brjl` a line and the Scope: `DESIGN.md`'s frame sections describe the new frame with its measured widths, and captures at `1100x700` and `875x971` at 100 and 130 percent show no clipped top bar item and no sideways scroll.
- Say in the hotspot table that each UI item updates the `DESIGN.md` sections for what it changes. `astromech-a652` has the onboarding mention at line 1445, and `astromech-ez6p` the hexagon colour row at line 564 if `astromech-r7l5` has not done it.

## Finding 8: Important: nothing shows what to craft at each engineer once Build Plans is deleted
Recommendation: fix now

The case: the commander follows the engineer trip and docks at the second engineer of four.

On `main`, Build lists each stop with its jobs (`Build.svelte:252`) and the jobs no unlocked engineer can do (`:259-262`). `astromech-12xl` deletes Build Plans, and `design.md` §5 replaces the trip with one line, `Visit engineers` then `Follow trip`. In the spike `Build.svelte` is no longer imported by any file, and the trip's `jobs` are read nowhere else. `quests.ts:180-196` shows only counts ("2 locked"). The Route Drawer's stops carry the engineer's name alone. So the commander has to open Fleet and work out from the planned hexes which modules this engineer does.

Authority reserves "dropping any user-visible capability without an explicit in-place replacement" for Sumeet. He may have settled this on the spike, but the packet does not say so, and a slim `Now` does not require losing it.

Either place it in `design.md` (the Route Drawer's stop can list its jobs, the data is already in `Trip.stops[].jobs`, and Engineers can show the blocked jobs), or record in `design.md` that the per-stop job list is dropped on purpose and that Sumeet saw it gone.

## Finding 9: Useful: prove swap stats against a loadout that has the module fitted
Recommendation: defer

`astromech-045f` test (2) says a swap "changes Coriolis jump range/armour/mass as expected". Expected by whom is open, and a number worked out by the code under test proves nothing. A reference needs no outside data: `compare` on ship A with slot S swapped to module Y must give the same planned stats as `stats` on a journal loadout with Y fitted in S. `crates/astromech-ship/tests/coriolis.rs` already has fixtures to build both from. The same works for a strip against a loadout without the module.

## Finding 10: Useful: `V1-DESIGN.md` still makes the wizard a v1 feature
Recommendation: defer

`docs/V1-DESIGN.md` lists the first-run wizard as feature 1 (line 154), sets "install to gear down in under 5 minutes" as its exit test (lines 187 and 889) and describes the flow as built (§7.14). `astromech-iqnh` updates only `docs/guide/`. `AGENTS.md` points agents to `V1-DESIGN.md` for product scope, so add the lines that change to `astromech-a652` or `astromech-iqnh`. Keep the five minute target and say that direct Settings now has to meet it.
