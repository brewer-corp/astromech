# astromech v1 design

Status: **proposal for review, revision 2** (branch `design/v1`). Date: 10 Oct 2026. Inputs:
the gear-down CLI preview (PR #1, 93687e5), Sumeet's real-game rounds, his review of
revision 1, `ARCHITECTURE.md` v0.13 and `KEYBINDS.md` v0.7. This document decides what v1 *is*;
the architecture doc stays the reference for how the pieces work inside.

**Revision 5 (11 Oct 2026).** Spoken replies stay on Kokoro, coloured as a cockpit PA so they
sit in the same register as Elite's COVAS (Verity / Victor). Default colour **Cockpit**. Do not
clone Frontier samples or the actors. Details in §6.4; DSP chain in ARCHITECTURE.md §5.10.

**Revision 4 (10 Oct, 11:59 PM ET).**
- The VKB sheets are recoloured to the app's dark palette by a build script, so they no longer
  glare. The stick photo is cut out automatically and gets a thin outline (§3.2).
- Ship part diagrams are planned for after v1: a ship drawing with lines from its parts to their
  bindings, as another way to view each activity. Plan and a concept sketch in §3.4.

**Revision 3 (10 Oct, 11:30 PM ET).** Sumeet's notes on revision 2:
- Use VKB's reference sheets directly. They're made for players to use, and this is a
  non-commercial hobby project. We bundle them with credit.
- VKB sticks ship with a fixed factory profile, so the stock button numbers are known. We ship
  them as built-in maps. Asking the user to press buttons is only for sticks someone remapped.
- The full list is good when you know what you want, but not for finding actions you didn't
  know about. On the **My controller** page, an activity
  filter (exploration, trading, …) lights the actions that matter for it on your stick.

**Revision 2 (10 Oct, 10:30 PM ET).** Sumeet rejected the revision-1 mockups as decoration,
not design: random colours, cards, icons, boxes and dividers, four equal-weight panels, a
calibration wizard inside settings and a press log inside the button config. This revision
starts from the tasks (§2), derives a minimal visual system from the game's own Controls screen
(§4), and only then draws (§5). Decisions applied:
- **VR is out of the app entirely.** No overlay, no in-headset UI. Voice still has to work
  while he flies in VR (§6), but nothing on screen needs to. *Update 15 Oct:* not yet, rather than never
  (see §1.4).
- **Releases are unsigned.**
- **Signed in-app updates.** The core checks GitHub Releases (`latest.json` + ed25519). Apply
  quits astromech, overlays the zip, and relaunches; Elite may still be running. First install
  is still the unsigned NSIS setup.exe.
- **No colour or theme customisation**, no following the in-game HUD colour: Elite's stock
  orange only.
- **"Save push-to-talk clips" is a permanent Debug setting** (off by default), not a one-off.

**In one paragraph:** v1 is a Windows tray app that wakes up when Elite starts. It has two
headline features: a **keybinds manager** (activity pictures on your own sticks for finding
what you need, plus the game's Controls list made searchable and honest about problems), and an
**always-on push-to-talk voice assistant** for hands-on-stick ship toggles and read-only status
questions. Everything is local. It installs per-user without admin.

**Peers (11 Oct).** A cluster of copilots shipped in Aug–Oct 2026 chasing the same jobs. The
survey, and a ranked list of properties to copy into this v1 (BindForge-style binds edits,
PTT-as-gate, router-before-model), is [COMPETITORS.md](COMPETITORS.md). This document still
decides what v1 *is*.

---

## 1. v1 scope

### 1.1 Principles
- **Small and solid beats broad.** Two features done well: keybinds and voice. Everything else
  is either infrastructure that makes those two pleasant, or it waits.
- **Read-only by default.** The only things v1 *writes* are a copy of a `.binds` file (always
  backed up first) and keypresses that the user asked for by voice.
- **Hands on sticks.** Anything needed during flight works by voice or by a bound button. The
  window is for setup and for sorting out binds.

### 1.2 In scope (v1)

**Keybinds (the biggest value).** Configuring sticks in the game's menu is miserable: one
long list per context, tiny all-caps text, no search, no "what does this button do?", no
warnings. The main view keeps the game's structure (so it's instantly familiar) and fixes
those problems; see §3 for why this beats a pictorial main view.

| Feature | What it does | Seed / source |
|---|---|---|
| **All keybinds** (full reference) | The game's Controls list, cloned and improved: same categories and expandable groups, primary/secondary columns and an "about this setting" panel, plus search, "press a button to jump to it", larger type, and inline health/conflict markers. | new; data from `astromech-keybinds` |
| **Health check** | Runs on app start, device plug/unplug, Bindings folder changes, before launch and on import. Missing devices / PID drift (wrong-firmware warning with reflash steps), buttons above Joy_32, axes the device doesn't have, keyboard-only presets, actions voice needs that have no keyboard key. Shown **inline** in the list (marker on the row, explanation in the about panel) and as an "Issues" filter, not on a separate dashboard. | k0 + `astromech-core::health` |
| **My controller** (Controls opens on it) | The maker's reference sheet for one device, with every binding in the sheet's own boxes. An activity filter (exploration, trading, combat, …) lights just that activity's actions and adds a short "not bound yet" list with "Bind this" and the keyboard-only bindings (§3.3); "All" shows everything. For VKB: their sheets, bundled with credit, plus built-in stock button maps (§3.2). A device without a sheet gets the list filtered to that device. | new |
| **Presets** | Every preset in the Bindings folder and which one is active per context (`StartPreset*.start`), duplicate `PresetName`s and file-name mismatches, backups and restore. | `astromech-keybinds::active`, k0 |
| **Small edits, on a copy** | Exactly one class of edit in v1: **assign a keyboard key to an action's empty slot** (the fix voice needs), plus the manual "replace device ID in a copy" from KEYBINDS §7.3. Always: back up, write a copy, tell the user to reselect the preset. | KEYBINDS §7 |
| **Key tester** | Live press log (device, Elite name, bound actions, bounce detection), in Diagnostics. Read-only Raw Input, proven in S7 not to disturb the game. The same listener powers "press a button to jump to it". | s7-input-listener |

**Voice (the second value).**
- PTT voice commands with the §5.12 matcher, did-you-mean, policy, kill switch and silent
  Status.json verification exactly as in the preview, plus the VR accuracy work in §6.
- **Current set:** landing gear up/down/toggle, lights on/off, hardpoints deploy/retract,
  cargo scoop open/close, night vision on/off, yes/no. Known-but-unavailable intents answer "I
  can't do that yet".
- **Recommended additions (tier 0/1, all toggles with a Status.json flag to check against):**

| Command | Tier | Verification signal | Why it's safe |
|---|---|---|---|
| Flight assist on/off | T1 | Flags bit 5 | Toggle, reversible, state-checked |
| HUD combat / analysis mode | T1 | Flags bit 27 | Pure UI mode |
| Silent running on/off | T1 | Flags bit 10 | Reversible; spoken warning about heat when on |
| Galaxy map / system map open | T1 | GuiFocus 6 / 7 | UI only |
| Close map / panel ("back") | T1 | GuiFocus 0 | UI only |
| Left / right / comms / role panel | T1 | GuiFocus 1–4 | UI only |
| SRV handbrake, drive assist | T1 | Flags 12 / 15 | SRV only, toggles |
| Throttle to zero | T1 | (none reliable) | Stops the ship; refused in supercruise near a body |
| Boost, deploy heat sink, chaff, FSD jump/supercruise, docking request | **later** (T2) | — | Consumables, combat or navigation: need the confirm flow and more S5-style testing |

- **Read-only status questions (tier 0, no key ever pressed),** answered from Status.json, the
  journal, `Loadout`, `Cargo.json` and `NavRoute.json`:

| Question | Source |
|---|---|
| "Fuel?" / "How much fuel?" (main tank, reservoir, rough jumps left) | Status.json `Fuel`, Loadout `FuelCapacity` |
| "Cargo?" (used / capacity, top items) | Status.json `Cargo`, Cargo.json, Loadout `CargoCapacity` |
| "Jump range?" | Loadout `MaxJumpRange` (laden range: computed later) |
| "Where am I?" (system, body, station) | Location/FSDJump/Docked/ApproachBody |
| "Jumps left?" / "Next system?" | NavRoute.json |
| "Hull?" / "Shields?" | Loadout `HullHealth`, Status.json flag bit 3 |
| "Credits?" / "Rebuy?" | LoadGame, Loadout `Rebuy` |
| "What's my ship?" | Loadout `Ship`, `ShipName`, `ShipIdent` |
| "Legal state?" | Status.json `LegalState` |
| "Where can I sell painite?" / "Where can I buy tritium?" (best station, system, distance, price, demand or stock; age if over a day) | Ardent Insight, from the current system, with the Trade page's filters |
| "Where should I sell my cargo?" (best station for the whole load, total credits, how much of the load it takes; a commodity no market takes whole gets the best partial buyer) | `Cargo.json` and Ardent Insight, with the Trade page's My cargo filters |

**Shell.**
- A branded GPUI tray popover (`astromech-hud.exe`, with a native `tray-icon` fallback menu if
  GPU surfaces are unavailable: status, live ship/route context, open, pause voice, kill switch,
  check for updates, quit), one settings list that also does first-run setup, Diagnostics (key tester,
  health report, logs, bundle).
- Autostart at login, wakes when Elite runs, signed in-app updates from GitHub Releases (§7.3).

### 1.3 Later (with the reason)
| Item | Why not v1 |
|---|---|
| Ship, SRV and suit part diagrams (§3.4) | Wanted, and planned. Needs original line art and a label layout engine; Activities on the sticks covers discovery for v1. |
| Full binds editor (drag-to-rebind any action, conflict resolution, curves/deadzones) | The viewer + health check + "add keyboard key" covers the pain; a full editor needs much more testing against Elite's file quirks. |
| Tier-2 voice (FSD, docking request, heat sink, plotting) | Needs the confirm flow, more game-behaviour measurement, and has EULA questions for anything automated. |
| Second-screen web dashboard | The window covers it. |
| Route, trading, engineering, logbook modules | Separate products in the module roadmap (§18.7). |
| Per-ship auto-switching of presets | Elite has no API to switch presets; it would mean editing `StartPreset.start` under the game. |
| Printable reference card / PDF export of binds | Nice, cheap later (the controller view already renders it). |

### 1.4 Out of scope for v1 (and probably for good)
- **Any UI in VR** (decided 10 Oct): no SteamVR overlay, no in-headset panels. The app is used
  at the desk; in VR the only interface is voice and spoken replies. *Update 15 Oct:* this is
  "not yet", a prioritisation call rather than a permanent one; the overlay is tracked as the
  "VR overlay" epic, after the daily lookups.
- Colour themes or following the in-game HUD colour (decided): the stock orange palette only.
- Cloud LLM / always-listening wake word (privacy, latency, cost; PTT is the right UX in a cockpit).
- Macros, timers, auto-honk and any automation that acts without a spoken request (EULA grey zone, ARCHITECTURE §11).
- Combat assistance of any kind.
- macOS/Linux builds (Elite is Windows; Proton users can run the Windows build later).
- Languages other than English for voice.

### 1.5 Other things worth adding (ranked)
Value and effort are relative (S ≈ ≤ 3 days, M ≈ 1–2 weeks, L ≈ 3+ weeks).

| # | Item | Value | Effort | v1? | Note |
|---|---|---|---|---|---|
| 1 | **First-run setup** (a wizard until astromech-a652; now in Settings itself, §2.2): find Elite, detect devices, press-to-bind PTT and kill switch, mic pick + level check + 3-phrase calibration, binds health check with one-click fixes | High | M | **v1** | Removes every failure Sumeet hit in the CLI rounds (misnamed config, wrong PTT, quiet mic, missing keyboard keys). |
| 2 | **Diagnostics bundle export** (zip: logs, redacted config, health report, device list, clip stats, versions; saved clips only if the Debug setting is on and the box is ticked) | High | S | **v1** | Every remote debug round so far needed this. |
| 3 | **Binds backup/restore** | High | S | **v1** | Prerequisite for any edit; cheap. |
| 4 | **Personal phrase learning**: when the user confirms a did-you-mean, store the heard phrase as a per-user alias that executes next time (still capped by policy). Since astromech-1c66: a key-pressing command needs two confirmations, and phrases with a word from the mishearing table ("you're down", "I'll stop", "pays") always ask and are never stored | High | S | **v1** | The most direct fix for *his* recurring mishearings; stays local. |
| 5 | **Spoken game-event callouts** (read-only, journal): low fuel, fuel scoop full, interdiction, under attack, heat warning, hull damage, scan complete; each with a toggle; master toggle default **on with three events**: low fuel, interdiction, heat | Med–High | S–M | **v1 (small set)** | Reuses the journal pipeline and Kokoro. Never presses keys. *Superseded 15 Oct:* low fuel, interdiction and heat are prominent on the HUD, so they aren't spoken; the reaction epics in the tracker replace this list. |
| 6 | Binds diff between two presets / before-after an update | Med | S | later | Small but not core. |
| 7 | Print/PDF reference card | Med | S | later | |

---

## 2. Information architecture

### 2.1 Tasks and how often
| Task | Frequency | Where |
|---|---|---|
| Install, find the game, detect devices, bind PTT + kill switch, pick and calibrate the mic, first health check | **Once** (and after a new PC or mic) | Settings, from the status bar's setup cue |
| Re-calibrate after changing mic or headset | Rare | Settings → Microphone → Calibration: "Run again" |
| "What should I bind for exploring / trading / mining?" | Occasional; often when starting a new activity | Activities |
| "What does this button do?" / "Where is X bound?" | **Occasional**, between sessions; very frequent while setting up a new ship or device | All keybinds (search, press a control) |
| Fix a health issue (missing key for voice, Joy > 32, device drift) | Occasional, prompted by a marker | Keybinds row → about panel |
| See the whole stick at a glance, print it | Occasional | My controller |
| Switch / back up / restore a preset | Rare | Presets |
| Change PTT, mic, voice responses | Rare | Settings |
| Speak a command, hear a reply, hit the kill switch | **In session**, constantly | Voice + hardware buttons; **no screen** |
| Check "is it running and listening?" | In session, at a glance | Tray icon + branded tray popover header (or native menu fallback) |
| Debug something with me remotely | Rare | Diagnostics → Save diagnostics |

The in-session tasks need no window at all, so the window can be optimised for calm, careful
setup work at a desk: big readable text, one thing at a time.

### 2.2 Screens (each with one purpose)
| Screen | Single purpose | Deliberately NOT here |
|---|---|---|
| **All keybinds** | Find and understand any binding; fix what's broken | Device pictures, statistics, voice settings, a separate health dashboard, colour-coded categories |
| **My controller** (Controls opens on it) | See one device as its manufacturer drew it, with what each control does; filter to one activity to see what matters for it and what's missing | Every action in the game (that's All keybinds); editing beyond "Bind this"; actions for other devices |
| **Presets** | Which preset is active, switch, back up, restore | Bindings themselves |
| **Materials** | Engineering materials in the three trader grids (raw / manufactured / encoded), with grade, category, storage cap, and High Grade Emissions notes (faction + state); how many of each the active loadouts of all ships need, marked on the tiles, with the trades and sources in the drawer | Blueprints, a separate shopping list, nearest trader |
| **Ships: Ships** | A card per owned ship (modules from the newest `Loadout` for that ship in journal history); a ship's detail (`#/engineering/<id>`) shows it as fitted, and any number of named loadouts that set blueprint / grade / experimental and swap or strip modules, with the ship's stats now and with the loadout done (jump range, shields, distributor, weapons, hull; Coriolis's calculations) with the difference, and one line on what the engineering costs. Loadouts are kept per ship, one of them active: Now lists what the active ones have left as quests, and Materials, Material traders, Faction states, Outfitting, Stored modules, Engineers and the arrival callouts mark what they need, worked out for all ships together (astromech-12xl); rolls per grade are an editable estimate | Building a ship from scratch (outfitting designer), Odyssey suit/weapon engineering |
| **Engineer trip** (followed from Now, its jobs in the route drawer) | Which engineers to visit for the plan and in what order (fewest jumps), what to do at each stop, a note where grades could be rolled remotely (unlocked rank-5 engineer offers the blueprint, if pinned there), and which jobs need an engineer unlock. Every `EngineerCraft`, remote or in person, updates the ship at once, so the plan and trip shrink as you go | Tracking pinned blueprints (the game doesn't log them), unlock walkthroughs, neutron routing, per-base supercruise times |
| **On foot** (split by astromech-5a01: the inventory is **Engineering: Materials**' On foot kind, the gear and blueprints **Ships: Suits** at `#/suits`, the engineers **Engineering: Engineers** at `#/unlocks?kind=suit`; `#/odyssey` links land on those) | Odyssey micro-resources: the ShipLocker plus Backpack by in-game tab (goods, assets, data, consumables) with mission items apart, and each item's bartender barter value and sale price; the suits and weapons owned with their grade and fitted mods (from `BuySuit`, `BuyWeapon`, `UpgradeSuit`, `UpgradeWeapon`, `SellSuit`, `SellWeapon` and the loadout events `SuitLoadout`, `SwitchSuitLoadout`, `CreateSuitLoadout`; gear is matched by the journal's name symbols, and a mod name the catalogue lacks is reported once on stderr and skipped); each suit loadout from those loadout events (its name, its suit and the weapon in each slot, each as the owned item it is by the journal's `SuitID` or `SuitModuleID`, and which is worn: the latest `SuitLoadout` or `SwitchSuitLoadout`; the Flight Suit's is left out); a blueprint picker (suit or weapon grade upgrade from a grade the commander owns, or any grade for gear not owned, over a grade range, or a suit/weapon modification with the weapon maker's cost, left out once everything owned of that kind has it) showing what each pick is missing, which engineers fit a mod, and one shopping list over all picks (credits, barter value of the short assets) with a bartender trade plan (surplus assets, those held beyond what the picks need, to give for the short assets by barter value, most valuable first, the barter given and what is still short after; assets only, as the wiki gives barter values for assets only, and it assumes equal barter value both ways, unchecked in game). Picks are kept by the core in `ui-state.json`; a pick may name the owned item it is for (`item`), and is costed once whatever loadouts that item is in. The 13 on-foot engineers with their status from `EngineerProgress`, the next step (invite task, visit, or referral task) and who refers whom | Colonia-only routing |
| **Trade: Colonisation** | Construction projects from the journals: progress, what is left to buy against the hold, in loads at the current ship's capacity, and where to buy it (Ardent, on the search kit, filters remembered as `colonisation.buy`). By voice, about the project docked at, else the one last delivered to: "how is the build going", "what is left to deliver" (tonnes, what is aboard, loads, the commodity most needed), "where can I buy steel for the depot" (the same lookup from the current system: the nearest station stocking all of it, else the most) | Fleet carrier cargo (the journal does not list it) |
| **Trade: Commodities** | The most profitable trade from a station within one hop, or a loop that brings the best cargo back (Spansh's trade router), from the ship's cargo space and the commander's credits; links into the Places finders Sell, Buy and Sell my cargo for one commodity or the whole hold | Per-commodity market lists (Places), price history, black-market sales |
| **Galaxy: Places** | One home of finder tiles under section headings, each finder its own page at `#/places/<finder>[/<input>]` on the search kit with one result row (the ranked value first; Add stop and Set destination on every row); a tile shows its finder's last answer this session and opening the home asks nothing. **Sell** and **Buy**: where one commodity fetches the most or is cheapest, near you or a typed system, or anywhere in the galaxy (Ardent's best 100, distances from you), with demand or stock, pad, arrival distance and data age (Ardent Insight); construction sites and Ardent's placeholder rows (demand 999,999) are never offered. **Sell my cargo** (from `Cargo.json`): the stations paying the most for the whole load, each commodity capped by demand, and the best station for each commodity on its own; mission cargo, stolen goods and limpets are left out and listed. **Services**: the nearest stations with a service (Interstellar Factors, a material trader or technology broker by type, Universal Cartographics, Vista Genomics, Pioneer Supplies, bartender, Frontline Solutions, Apex, refuel, repair, rearm, black market, search and rescue). **Outfitting**: stations selling a module by name, class, rating and mount (only the sizes it comes in; `data/catalog/outfitting.json`), with price. **Shipyard**: shipyards selling a ship, leaving out pads too small for it. **Material traders** by kind, **Raw sites** (crystalline shards, brain trees, crashed ships, geological sites, known raw farms), **Faction states** (Famine for wake scanning, the HGE faction pools, with how old the report is) and **Mining hotspots** (the rings within the radius with the most hotspots of a mineral, by ring type and reserve). Each finder remembers its filters, and the voice questions use the same ones. Reached from its tile, from pages that link into it filled in (Trade, Materials, Exploration), from the header's Find or plot box ("raw trader", "outfitting fsd", "sell painite"), and by voice through its own grammar: "where's the nearest Interstellar Factors?", "where can I buy a 6A FSD?", "where can I buy a Krait?", "nearest famine system", "where is there a boom near me", "nearest painite hotspot" | Booking, build planning (Coriolis, EDSY), ship comparison, stored modules and ships, price history, plotting the route in game |
| **Galaxy: Route** | The route followed: the chip in the top bar on every page (next stop, n of N, refuel and off-route warnings), and the route drawer it opens over any page with every stop, Copy, Make next, Clear, Resume for a paused route, and Import. Routes come from Find or plot (Plot, Add stop, Set destination on a system), the galaxy map, the engineer trip and every result row; one is followed at a time and the one it replaces is paused, never dropped silently | Typing into the game, several routes followed at once |
| **Exploration: System** (`#/exploration`) | The system you are in, its bodies as you scan them, and those scanned and mapped on earlier visits when you return (from the history; the game does not scan a body twice) (FSS, `Scan`, `SAASignalsFound`, `SAAScanComplete`): class, distance, gravity, terraformable, landable, rings, biological and geological signals, first discovery, and each body's estimated value now and mapped efficiently (the community's formulae, `crates/astromech-exploration/src/value.rs`), with the planets worth mapping (500 k cr or more mapped) marked; how often the commander landed on each before (from the history: a flown `Touchdown` or a dropship `Disembark`), and "First footfall likely" on a landable body nobody had discovered (`WasDiscovered: false`) in an unpopulated system (true first footfall is not in the journal); "5 of 7 bodies scanned" from the honk; the system's value now and with the best mapped. Follows the journal every 3 s. **Unsold data**: what the cartographic data (every body scanned, mapped where mapped) and organic samples (species values, `data/catalog/exobiology.json`) aboard would fetch, since the last death and less what was sold (`SellExplorationData` / `MultiSellExplorationData` by system, `SellOrganicData` by species), with a reminder at 50 M cr or more that dying loses it, and **Where to sell**: the nearest Universal Cartographics or Vista Genomics on the search kit (the Services lookup and its filters). Replaces OD Explorer's system view. By voice (astromech-m3xd), from the same folds: "what is this system worth" (now, and with the best mapped), "is this system worth mapping" (the planets worth mapping, best first, up to three), "which organics haven't I scanned here" (genera left to sample by body: found by the DSS or a sample and not yet analysed; before the DSS, the signals left), "how much is my unsold data worth" (total, then cartographic and organic) | Bodies not yet scanned from EDSM or Spansh, the galaxy map, exobiology predictions (the System biology summary, astromech-a63r) |
| **Powerplay** | My Powerplay standing from the journal: power, rank, merits (lifetime, this weekly cycle, this session), time pledged, the next rank and its reward (rules in `data/catalog/powerplay.json`); the current system's Powerplay state from the last jump (controlling power, state, control progress, reinforcement vs undermining this cycle, other active powers, acquisition progress) and what it offers my power; **Where to work**: my power's nearest acquisition, reinforcement and undermining systems within 20/40/80 ly (Spansh, on the search kit) with state and progress. By voice, the same search within 40 ly of the current system with the same remembered filters: "where can I undermine near me", "nearest system to reinforce", "nearest acquisition target" (unpledged: "Not pledged to a power, so there are no targets.") | Weekly assignments (not in the journal), the galaxy map's Powerplay views |
| **Settings** | Every voice and control setting in **one list**, each changed in its own row, and everything a first run needs: from install to "gear down works" in under 5 minutes | A setup flow or steps, press logs, live transcripts, anything that isn't a setting |
| **Diagnostics** | Prove what the app sees: key tester (live press log), device list, health report, logs, "Save diagnostics" | Settings (except links to them) |
| **Voice tester** (next to Diagnostics) | Try a voice command safely: type a phrase, or use push-to-talk while the page is open, and see the transcript, the matched intent and its confidence, what astromech would say and the keys it would send. Tests are dry runs; **Run live** sends the command through the policy like a spoken one, once Elite is the active window (it waits 5 s for you to switch, with a countdown; needs Elite running; it skips the confirmation a spoken command would ask). While the page is open and visible, push-to-talk only tests; closing, hiding or minimising it hands push-to-talk back within 3 s | Editing the grammar or aliases, the eval harness |
| **Tray popover** (GPUI, dark; native menu fallback) | Status header, optional live ship/system/route context strip, attention rows (crash, Finish setup, Restart to update), `OPEN ASTROMECH`, pause voice, kill switch (while active), Check for updates, quit (§7.1) | Any Chromium/Electron window; settings, file browsers, full logs (all in the window) |

Navigation is one top bar of domains in clusters and a sidebar with the open domain's pages
(astromech-brjl): **Now** (Overview, Docked Station, Session, Mining Run; where the window opens) |
**Fleet** (the ships, Stored Modules, Suits & Weapons) and **Engineering** (Materials, Engineers and the
finders for materials) | **Trade** (the market finders, Trade Routes, Mining Hotspots, Colonisation),
**Exploration** (Current System, Biology) and **Galaxy** (All Finders, Services, Outfitting, Shipyard,
Powerplay, Logbook), with **Controls** (My Controller, All Keybinds, Presets, Key Tester) and
**Settings** (General, Data Sharing, Diagnostics, Voice Tester) at the right end. The page names in the
table above are the ones each page had before. `app/src/lib/nav.ts` is the list; DESIGN.md's Frame has
the order and why. The top bar's **Find or plot** box (Ctrl+K) plots to a system or opens a page or finder by
name or phrase, from any page. While
voice is missing something (no push-to-talk, no speech models) the status bar names the first of them
("Setup: push-to-talk not set"); one click opens Settings.

**First run (astromech-a652).** There is no setup wizard. The window opens on Now, and the setup cue in
the status bar opens Settings, where push-to-talk, the kill switch, the speech models, the microphone and
its calibration, Elite's folders, the keybindings check and the controllers each have their own row. The ones
the cue counts, because voice can't work without them, are marked with an orange "!"; the kill switch and
calibration say "(recommended)", and elsewhere a "!" marks only what is broken, such as a folder that isn't there. The target is the same: a fresh install to a verified
"gear down" in under 5 minutes, which `scripts/onboarding_smoke.py` measures through Settings. *Why:* the
wizard was a second copy of Settings, one step at a time, that every later change went back to.

**How the three binding views fit together.** They show the same bindings two ways:
- **My controller** answers "what does each control on this stick do?" ("All"), and "what do I
  need for this?" with an activity chosen. The activity lists are curated and short.
- **All keybinds** answers "where is everything?". It's complete and searchable.
Every action links to the others: "Show in all keybinds", "Show on my controller".

**Pressing a control.** In any of these views, pressing a button, hat or axis on a stick (or a
key) highlights every action bound to it. On a sheet, its box is outlined. In the list, the view
scrolls to the first match and marks all of them. Nothing is sent to the game; astromech only
listens.

### 2.3 Where each piece lives
- **Calibration** → a dialog from its row in Settings → Microphone ("Calibrate", "Run again").
- **Button press log / bounce display** → Diagnostics → Key tester. Settings only shows the
  bound button.
- **Health check results** → inline markers on Keybinds rows + an "Issues" filter; the full
  report (all checks, including passed ones) → Diagnostics.
- **All voice and control settings** → one Settings list, game style (label left, value right,
  description panel for the selected row), under five plain headings:
  - **Push-to-talk**: button.
  - **Kill switch**: button, hold-to-re-arm time.
  - **Microphone**: device, live input level, level correction, calibration ("Run again").
  - **Voice responses**: spoken confirmations, voice colour (Natural / Cockpit / Harsh; default
    Cockpit, §6.4), speaker, speed, volume, game event callouts.
  - **Debug**: save push-to-talk clips (off), log every input event (off), bounce and
    minimum-clip thresholds (tuning knobs most people never touch).
- **Data sharing** → Settings → Data sharing: EDDN (one switch; queue, last send, last error)
  and EDSM (switch, commander name, API key saved to Windows Credential Manager and never shown
  again, the same queue status, and the last week of the EDSM flight log on request). Both send
  live play only and are off until switched on.
- **Last commands / transcripts** → Diagnostics (log view), not the tray.
- **Check for updates** → Settings → Updates and the tray menu (and a daily check); downloads a signed zip.
  **Install and restart** (Settings, or the tray's "Restart to update" line) quits, overlays
  files, relaunches, and reopens the window if it was open (Elite may still be running).

---

## 3. The keybinds views

### 3.1 Three views, three questions
| View | Question it answers | Shape |
|---|---|---|
| **All keybinds** | "Where is X? What's on this key?" | The game's Controls list, improved |
| **My controller** (Controls opens on it) | "What does every control on this stick do?" With an activity: "What do I need for exploring, trading, …? What am I missing?" | One sheet, every binding; an activity filter lights its actions and adds a "not bound yet" list |

Why not one view? The list is the only view that covers everything (keyboard, every context,
both slots), and it's never wrong, because it's the file. But you can only find what you
already know exists. The game buries "Target next system in route" under Targeting, and you'd
never look there while learning to trade. Activities fixes discovery; the list stays the
complete reference.

Improvements in All keybinds over the game's list: a search box; pressing a control jumps to it;
15 px rows (the game is about 11 px at 1080p) and denser rows; plain text filters (Ship · SRV ·
On foot · General; All · Issues · Unbound); inline markers ("! No keyboard key", "! Joy 33:
ignored"); issue counts on groups; empty slots that look empty; `L ·` / `R ·` to say which stick.

### 3.2 Maker's sheets and stock button maps
**VKB's sheets.** VKB publishes reference sheets for its sticks on its Fillable Templates page
(<https://www.vkbgaming.com/fillable-templates/>). Sumeet's pair:
- Right: **"VKB Gladiator SCG (RH)" v1.0**.
- Left: **"VKB Gladiator SCG OTA (LH)" v1.0** (Omni Throttle).

Each is one page: a photo of the stick with leader lines to labelled tables. Each control has
two boxes: a small one for the button number and a wide one for what it does. We **bundle both
sheets** (`data/devices/vkb/`, credited to VKB Gaming and the sheet designer, UntoldForce) and
write into VKB's own boxes. The box positions come from the PDF itself (its form fields), so
labels land exactly where VKB put the boxes.

**Recoloured to match the app.** `scripts/recolour-sheets.py` runs at build time and writes the
PNGs the app shows (`app/public/devices/vkb/`). For each bundled PDF it:
1. Renders the page at a fixed **150 DPI**, so one PDF point is 150/72 px. The app places labels
   using page points, so the form-field boxes from the device maps stay valid at any size.
2. Cuts out the stick photo with **rembg** (the `isnet-general-use` model, CPU, about 3 s per
   sheet). It keeps the largest blob, which drops stray text and lines.
3. Recolours the rest by layer: white page → window black; grey table headers → the dark option
   cell; empty boxes → the dark unbound cell; black text and lines → light grey; red leader lines
   → muted orange; the blue Discord link → grey.
4. Lifts the photo's shadows so the black stick reads on black, and draws a 2 px grey outline
   round it.
The PDFs stay in the repo unchanged, with VKB's credit. Rerun the script whenever a sheet changes.

**Stock button numbers.** VKB sticks ship with a factory profile, so the numbers are known. We
ship them as built-in maps:
- `data/devices/vkb/gladiator-evo-r.231D0200.json`
- `data/devices/vkb/gladiator-evo-ot-l.231D3201.json`

Both sticks use the same numbering:

| Control | Joy | | Control | Joy |
|---|---|---|---|---|
| Main trigger, stage 1 / 2 | 1 / 2 | | A4 top hat up / right / down / left / push | 11 / 12 / 13 / 14 / 15 |
| A2 red button | 3 | | C1 thumb hat up / right / down / left / push | 16 / 17 / 18 / 19 / 20 |
| B1 side button | 4 | | Rapid-fire trigger push / pull | 21 / 22 |
| D1 pinky button | 5 | | En1 base wheel up / down | 23 / 24 |
| A3 centre hat up / right / down / left / push | 6 / 7 / 8 / 9 / 10 | | Sw1 base switch up / down | 25 / 26 (low confidence) |
| A1 ministick (hat mode) | POV1 up / right / down / left | | F1 / F2 / F3 base buttons | 27 / 28 / 29 |
| A1 ministick push | unknown | | Axes: X, Y, twist, wheel, ministick X / Y | X, Y, RZ, Z, RX, RY |

Where it comes from, and how sure we are:
- **Source:** EDRefCard's device data (MIT, `brammmers/edrefcard2`), which has entries for exactly
  these two IDs, `231D0200` and `231D3201`.
- **Checked against his sticks:** what his devices sent in the s7 runs, and his DualVKB preset,
  agree. Push-to-talk `Joy_10` is the A3 push on the left. `Joy_1` (the trigger) is bound to the
  frame shift drive, and `Joy_16` (C1 up) to throttle 100 %. Both ministicks send POV1. The right
  stick's `Joy_12` / `Joy_14` are A4 right / left.
- **Confidence per control** is in the JSON: **high** (stock map and seen on his sticks, 10 per
  stick), **medium** (stock map only, 24), **low** (6: ministick push, Sw1 up/down, which
  rapid-fire direction the sheet calls "up", and the base wheel axis).
- Not found: a published VKB list of default numbers, or the VKBDevCfg default profile file.
  I didn't find an "EliteCustomButtonNames" list either. EDRefCard is the best source we have.

**If a stick was remapped.** Pressing a control should light up the box the map expects. If a
press lands on a number the map doesn't have, or the user says "that's not where I pressed",
astromech asks about that one control ("Which control did you just press?") and the user
clicks it on the sheet. Only controls that disagree are ever asked about.

**Other devices.** The same approach works for any maker's sheet with boxes. EDRefCard's
pictures are the fallback, then a plain grid of buttons and axes.

### 3.3 Activities
Activities are a filter on My controller, not a separate view. The page shows one stick at a
time (a switcher picks which device); choosing an activity lights its actions in their boxes.
Each lit box shows the action and its other slot (often a key). Below the sheet:
- **Not bound yet:** the activity's important actions with no binding, each with "Bind this".
  Pressing a free control then binds it, in a copy of the preset.
- **Elsewhere:** the activity's actions bound only to the keyboard or mouse.

Actions can be in several activities. The catalogue below is a first draft, using Elite's
binding names. ★ marks the actions that go on the "not bound yet" list if missing.

**Flight basics**
★ `PitchAxisRaw`, ★ `RollAxisRaw`, ★ `YawAxisRaw`, ★ `ThrottleAxis`, `LateralThrustRaw`,
`VerticalThrustRaw`, ★ `UseBoostJuice`, ★ `ToggleFlightAssist`, `SetSpeedZero`, `SetSpeed50`,
`SetSpeed100`, `ToggleReverseThrottleInput`, ★ `LandingGearToggle`, `ShipSpotLightToggle`,
`NightVisionToggle`, `PlayerHUDModeToggle`, `HeadLookToggle`, `UIFocus`.

**Supercruise & jumps**
★ `HyperSuperCombination` (or `Supercruise` + `Hyperspace`), ★ `TargetNextRouteSystem`,
★ `GalaxyMapOpen`, `SystemMapOpen`, ★ `SetSpeed75` (approach), `SetSpeed100`, `SetSpeedZero`,
`SelectTarget`, `CycleNextTarget`, `FocusLeftPanel`, `OrbitLinesToggle`, `ToggleCargoScoop`
(silences the scoop), `DeployHeatSink` (fuel scooping), `LandingGearToggle`.

**Exploration (FSS / DSS)**
★ `ExplorationFSSEnter`, ★ `ExplorationFSSDiscoveryScan`, ★ `ExplorationFSSQuit`,
★ `ExplorationFSSZoomIn`, ★ `ExplorationFSSZoomOut`, `ExplorationFSSMiniZoomIn`,
`ExplorationFSSMiniZoomOut`, ★ `ExplorationFSSRadioTuningX_Raw` (or `_Increase` / `_Decrease`),
`ExplorationFSSTarget`, `ExplorationFSSCameraPitch`, `ExplorationFSSCameraYaw`,
★ `ExplorationSAAExitThirdPerson`, `ExplorationSAANextGenus`, `ExplorationSAAPreviousGenus`,
`ExplorationSAAChangeScannedAreaViewToggle`, ★ `PlayerHUDModeToggle`, ★ `TargetNextRouteSystem`,
★ `HyperSuperCombination`, `GalaxyMapOpen`, `SystemMapOpen`, `OpenCodexGoToDiscovery`.

**Trading**
★ `GalaxyMapOpen`, ★ `TargetNextRouteSystem`, ★ `HyperSuperCombination`, ★ `FocusLeftPanel`
(contacts and docking request), `FocusRightPanel`, `CycleNextPanel`, `CyclePreviousPanel`,
★ `LandingGearToggle`, `SetSpeedZero`, `SetSpeed75`, `UI_Select`, `UI_Back`, `UI_Up`,
`UI_Down`, `ToggleButtonUpInput` (silent running), `DeployHeatSink`, `ToggleCargoScoop`.

**Mining**
★ `DeployHardpointToggle`, ★ `PrimaryFire`, ★ `SecondaryFire`, ★ `CycleFireGroupNext`,
`CycleFireGroupPrevious`, ★ `ToggleCargoScoop`, ★ `PlayerHUDModeToggle`, `SelectTarget`,
`SetSpeedZero`, `UpThrustButton`, `DownThrustButton`, `ForwardThrustButton`, `EjectAllCargo`,
`IncreaseSystemsPower`, `IncreaseWeaponsPower`, `ResetPowerDistribution`.

**Combat**
★ `PrimaryFire`, ★ `SecondaryFire`, ★ `DeployHardpointToggle`, ★ `SelectTarget`,
★ `SelectHighestThreat`, `CycleNextHostileTarget`, `CycleNextTarget`, `CycleNextSubsystem`,
★ `IncreaseEnginesPower`, ★ `IncreaseSystemsPower`, ★ `IncreaseWeaponsPower`,
★ `ResetPowerDistribution`, `CycleFireGroupNext`, ★ `UseBoostJuice`, `ToggleFlightAssist`,
`DeployHeatSink`, `FireChaffLauncher`, `UseShieldCell`, `ChargeECM`, `OrderFocusTarget`.

**Docking & landing**
★ `LandingGearToggle`, ★ `FocusLeftPanel` (request docking), `UI_Select`, `UI_Back`,
★ `SetSpeedZero`, ★ `UpThrustButton`, ★ `DownThrustButton`, `LeftThrustButton`,
`RightThrustButton`, `ForwardThrustButton`, `BackwardThrustButton`, `VerticalThrust_Landing`,
`LateralThrust_Landing`, `PitchAxis_Landing`, `YawAxis_Landing`, `RollAxis_Landing`,
`ShipSpotLightToggle`, `NightVisionToggle`.

**SRV**
★ `SteeringAxis`, ★ `DriveSpeedAxis` (or `IncreaseSpeedButtonPartial` / `DecreaseSpeedButtonPartial`), ★ `AutoBreakBuggyButton`,
★ `VerticalThrustersButton`, `ToggleDriveAssist`, `HeadlightsBuggyButton`,
★ `ToggleBuggyTurretButton`, `BuggyPrimaryFireButton`, `BuggySecondaryFireButton`,
`ToggleCargoScoop_Buggy`, `RecallDismissShip`, `PlayerHUDModeToggle_Buggy`,
`GalaxyMapOpen_Buggy`, `SystemMapOpen_Buggy`, `FocusLeftPanel_Buggy`, `NightVisionToggle`.

**On foot**
★ `HumanoidForwardButton` / walk axes, ★ `HumanoidPrimaryInteractButton`,
`HumanoidSecondaryInteractButton`, ★ `HumanoidSprintButton`, `HumanoidJumpButton`,
`HumanoidCrouchButton`, ★ `HumanoidPrimaryFireButton`, `HumanoidZoomButton`,
`HumanoidReloadButton`, `HumanoidMeleeButton`, `HumanoidThrowGrenadeButton`,
★ `HumanoidItemWheelButton`, `HumanoidToggleFlashlightButton`,
`HumanoidToggleNightVisionButton`, `HumanoidSwitchToSuitTool`, `HumanoidToggleToolModeButton`,
`GalaxyMapOpen_Humanoid`, `SystemMapOpen_Humanoid`.

All names were checked against EDRefCard's control list (420 controls).

The mockup shows Exploration on his VKB pair. Its bindings are **example data in the shape
of his DualVKB preset**: we only have a few real lines from it (trigger → frame shift drive,
C1 up → throttle 100 %, A3 push → push-to-talk). Whether "Target next system in route" is
really unbound in his preset is unknown until we read the whole file.

---

### 3.4 Later: ship, SRV and suit diagrams
**What it is.** A drawing of the ship with thin lines from its parts to boxes showing their
bindings: lights, landing gear, hardpoints, cargo scoop, FSD, thrusters, shields, sensors,
cockpit panels. The same for the SRV and the suit. It's how people think ("how do I lower the
gear?"), it's the most game-like view, and pictures help people find controls faster than lists.

**How it fits.** Each activity gets a second view: **Sticks · Ship** (or SRV / Suit for those
activities). Same actions, same "not bound yet" list, same "Bind this". Sticks shows *where your
hands go*; Ship shows *what it does*. Not every action has a part (galaxy map, panels): those sit
in a plain "Cockpit" box near the canopy.

**Art.**
- Our own line art, not Frontier's models or screenshots. One **generic hull** first, then the
  SRV (Scarab) and a suit, all generic. Per-hull drawings (Cobra, Krait, …) come later, only if
  people want them.
- SVG, three-quarter view from above, so the belly, top and sides all show.
- Each drawing has an **anchor file**: part id → point on the drawing, plus which side its label
  should go. Example: `landing_gear: {at: [352, 352], side: "left"}`. Each action in the
  catalogue lists the part it belongs to (`LandingGearToggle → landing_gear`).

**Label layout.**
1. Put each label on its preferred side (left or right of the hull, or above/below).
2. Sort each side by the anchor's height and push labels apart to a minimum gap (one pass, like
   the game's own lists). Keep them as close to their anchor's height as possible.
3. Draw each leader as two straight segments: from the part dot to a bend 24 px from the box, then
   level into the box. No curves.
4. If two leaders cross, swap their labels and redo step 2. Repeat a few times. With 10–20 labels
   this is instant.
5. Labels never cover the hull. If a side is full, overflow goes above or below.

**Interaction.**
- Pressing a control highlights its part: the dot fills, the leader turns orange, the box gets an
  outline.
- Clicking a part (or its box) selects that action; "Bind this" then waits for a press.
- Unbound important actions: hollow dot, dashed orange leader, box says "Not bound · Bind this".

**Style.** Elite's stock orange only. Hull lines in orange at full strength for the outline and dim
orange for panel lines; a very faint orange fill, like the game's hologram ship panels. Leaders in
grey; part dots in orange. Boxes are the same filled cells as the list. No glow, no animation
beyond the highlight.

**Effort (after v1).**
| Work | Effort |
|---|---|
| Diagram component: SVG, anchor file, layout and crossing fix, highlight and bind | ~1 week |
| Generic ship line art + anchors for all ship activities | ~1 week |
| SRV and suit line art + anchors | ~1 week |
| Part ids in the catalogue, testing at different window sizes | ~3 days |
| **Total** | **~3.5 weeks** |
| Each extra per-hull drawing | ~2–3 days |

**Concept sketch:** `docs/design/mockup-ship.png` (`ShipDiagram.svelte`). Docking & landing on a
generic ship drawn in side view, marked as a concept, with example bindings. It shows lights,
landing gear (front and rear), top, belly, side and main thrusters, all stop, night vision and
the left panel (to request docking). The real version would use the three-quarter view.

---

## 4. Visual system

**The design system is [DESIGN.md](../DESIGN.md) at the repo root**, with its tokens in
`app/src/design/tokens.css`. It replaces the first version of this section (11 Oct 2026),
which copied the game's Options → Controls screen: neutral near-black, one orange accent,
filled value cells instead of boxes, an "about this setting" panel, two thin orange rules and
almost nothing else. DESIGN.md (revised 25 Oct, revision 3 on 4 Nov after decision astromech-5p9c) goes further into the game's own language:
the station screens' orange for what ranks, acts or is installed, over flat charcoal, white and
grey for data, steel-blue for what is planned, filled cells only for what can be changed,
red for hard errors and for facts that rule a result out, one face (variable Saira with tabular
figures), an icon set for repeated actions, at most two levels of pages, one style per control, the
states, lookup result rows and the route chip and drawer. It lists every deliberate deviation from the
game with its reason. Where this document and DESIGN.md disagree on how the window looks,
DESIGN.md wins.

Accessibility: every text level is at or above the game's contrast; state is always carried by
words, brightness or shape (outline, strike-through, "!") as well as orange, so it works for
colour-blind users; keyboard navigation follows the list (↑/↓, ←/→ to collapse/expand, Enter
to edit, Esc to cancel), and Ctrl+F focuses search.

---

## 5. Mockups

Static Svelte pages (open `#/mockup/<id>`), rendered with `scripts/mockup-shots.sh`:

| Mockup | File | Screenshot |
|---|---|---|
| All keybinds (full list) | `app/src/mockups/KeybindsList.svelte` | `docs/design/mockup-keybinds.png` |
| Concept: Docking & landing ship diagram (after v1) | `ShipDiagram.svelte` | `docs/design/mockup-ship.png` |
| Activities: Exploration, on his VKB pair | `ActivityView.svelte`, `Sheet.svelte` | `docs/design/mockup-activities.png` |
| My controller (VKB sheet) | `MyController.svelte`, `Sheet.svelte` | `docs/design/mockup-controller.png` |
| Settings (one list) | `Settings.svelte` | `docs/design/mockup-settings.png` |
| Tray menu (native) | `TrayMenu.svelte` | `docs/design/mockup-tray.png` |
| DESIGN.md: Materials (raw grid), before and after | `ds/Materials.svelte` (`#/mockup/ds-materials`) | `docs/design/design-system-materials-{before,after}.png` |
| DESIGN.md: Places finders on one layout, Sell (before and after) and Mining hotspots | `ds/Finder.svelte` (`ds-sell`, `ds-mining`) | `docs/design/design-system-places-sell-{before,after}.png`, `design-system-places-mining-after.png` |
| DESIGN.md: Places home | `ds/PlacesHome.svelte` (`ds-places`) | `docs/design/design-system-places-home-after.png` |
| DESIGN.md: Settings, before and after | `ds/Settings.svelte` (`ds-settings`) | `docs/design/design-system-settings-{before,after}.png` |

### 5.1 Side-by-side critique against the game
Better than the game:
- Text is bigger and the list is denser: a whole group plus its neighbours fits on screen,
  where the game shows about a dozen rows in a third of the screen.
- Search and press-to-jump exist; the game has neither.
- Problems are visible where they are (inline markers, issue counts on groups) instead of
  silently not working.
- Empty slots look empty; struck-through ignored bindings; "L · / R ·" says which stick.
- No blurred cockpit background behind the list: flat `--bg` is calmer and more legible.
- No game-pad glyph legend eating a quarter of the about panel.

Still noisier than the game (and what I changed):
- Revision 2a had two vertical lines between the list and the about panel (a dim list
  scrollbar and the panel's orange edge). **Fixed:** one orange separator, as in the game.
- Settings 2a put bounce and minimum-clip thresholds under Push-to-talk, making a three-row
  group out of one real setting. **Fixed:** they live in Debug.
- Settings 2a had a "Log folder" link row in the list. **Fixed:** removed; it's in Diagnostics.
- The tray menu 2a showed "Pause voice" ticked under "voice ready". **Fixed.**
- Two rows of filter toggles (contexts and All/Issues/Unbound) above the column heads are one
  more line than the game has; kept, because they replace the game's separate context menus.
- Rev 4, sheets recoloured: the white flashbang is gone. Headers, boxes and text now use the
  list's own cells and greys, so the sheet reads as part of the window. The orange "in this
  activity" boxes stand out more than before, because nothing else on the sheet is bright.
- Rev 4a mapped empty boxes to the bound-cell brown. Every box was brown, the sheet looked
  busy, and bound and empty looked alike. **Fixed:** empty boxes use the darker unbound cell,
  like the game's empty slots.
- Rev 4a turned VKB's bold title letters into hollow outlines. **Fixed:** thick strokes now
  find their background from a wider area.
- Still busier than the game: VKB's photo and leader lines. Red leader lines *on top of* the
  photo stay red, because the script can't tell them from the red A2 button. Small; left as is.
- Ship concept: the drawing is flat and side-on, so it leaves empty space above and below, and
  some leaders cross. The planned layout pass (§3.4) and a three-quarter view fix both.
- Binding text on the sheets is light grey on the dark boxes; grey only for "not in this
  activity".
- Rev 3a printed hat directions ("Up") in the number box for the ministick. **Fixed:** `P1`
  (POV 1); axes have no number box.
- Upper-case row labels are copied from the game for familiarity, though they read slower than
  mixed case. Decided: mixed case (§9); DESIGN.md keeps caps for navigation and action words.

---

## 6. Voice accuracy in VR

### 6.1 What we measured
- **Preview round 2:** in VR the clips come in at **−46 to −49 dBFS RMS, loudest 30 ms frame
  −38/−39 dBFS**. That's very quiet: speech at a normal desk mic usually peaks around −20 to
  −10 dBFS. "You're down." for "gear down" is typical of an under-driven input.
- PTT, bounce filtering and execution are fine (bounces of 29–53 ms now ignored; gear confirmed
  in 9 ms). The weak link is the audio reaching Parakeet.

### 6.2 Plan (in order)
1. **Make sure we record the right microphone.** SteamVR's audio setting can switch the
   Windows default recording device to the headset while SteamVR runs ("Audio → Set
   microphone to …"). The preview follows the *default* device, so in VR it may record the
   headset mic, not the BlackShark. Fix: astromech records a **chosen device by ID**, logs the
   device name on every clip, and warns when the default changes. Settings lists them by
   name, for the one he uses in VR.
2. **Gain normalisation before STT.** Per clip, after the existing gate: measure the speech
   level (loudest 30 ms frames above the noise floor), apply gain so speech peaks reach about
   **−6 dBFS** (max **+30 dB**), with a soft limiter, and no gain on frames under the noise
   floor + 6 dB (so we don't amplify hiss into words). At his −39 dBFS loudest frame that's
   about +30 dB. This is a pure Rust step, deterministic and testable offline.
3. **Per-user calibration.** Three phrases ("gear down", "deploy hardpoints",
   "request docking"): measure noise floor and speech level, set the gain and the
   `min_level_dbfs` gate, check the transcripts, store per device. Re-run from settings.
4. **Domain-vocabulary matcher (already in).** v0.13 vocabulary normalisation, the mishearing
   cap and known-but-unavailable intents stay; add **personal phrase learning** (§1.5 #4).
5. **Second pass with a bigger model (option).** When the match lands in the ask band
   (0.60–0.85), re-decode the same clip with a larger model and take the better match. Candidates
   to measure: Parakeet TDT 0.6B **v3**, and a Whisper-small/medium int8 via sherpa-onnx. Only
   worth it if it adds < 400 ms on his CPU; it stays off by default until measured.
6. **Hotwords: blocked.** Supported for Parakeet TDT only with `modified_beam_search` and a
   `bpe.vocab` we'd have to generate, and that decoder currently hallucinates "Yeah." or returns
   empty text ~20% of the time (sherpa-onnx issue #3267; fix PR #3657 open). Re-test when it's
   merged.
7. **n-best / confidence.** The pinned sherpa-onnx Rust API (1.13.8) returns only text, tokens,
   timestamps and durations: **no n-best and no per-token probabilities.** So: (a) use the
   matcher score as the confidence (as now); (b) cheap proxy signals from durations (very short
   or very long token durations flag a bad decode); (c) if the C API's JSON result exposes
   `ys_log_probs` for offline transducers in a newer release, wire it through the worker and
   blend it with the matcher score. Beam search would give n-best, but it's blocked by #3267.

### 6.3 What to measure next
- **A labelled VR clip set**: 50+ PTT clips of his real commands in VR and 50 at the desk,
  recorded with the permanent Debug setting **"Save push-to-talk clips"** (off by default; WAV
  + device name, raw RMS/peak, transcript and the confirmed command, kept in
  `%LOCALAPPDATA%\astromech\clips` until deleted). This becomes the offline eval set (a
  `cargo run` harness) and stays useful for any future accuracy bug report.
- Command accuracy (exact intent) and execute/ask/miss rates for: raw vs normalised gain;
  default device vs chosen mic; Parakeet v2 vs v3; + second pass. **Target: ≥ 95% correct
  execute-or-ask, ≤ 1% wrong executes.**
- Second-pass latency on his Ryzen 9 7900X.
- Whether SteamVR actually switched his default mic (one look at the log line from step 1).

### 6.4 Voice colour (COVAS register)

Kokoro is surprisingly realistic. That is a problem next to Elite's built-in COVAS: Verity and
Victor are voice actors (Verity Croft, Simon Paisley Day) treated as a ship computer — British,
clipped, a bit hollow — and the product name already leans droid. A warm neural voice in the
same headset is a person talking over the PA.

**Decision:** keep Kokoro (local, already in the worker, 446 ms first audio in S9). Colour the
PCM so replies sit in the same family as COVAS. Recreate the *register*; never clone Frontier
audio or the actors.

**What that register is.** Impersonal present-tense callouts, helmet/PA bandwidth, little
warmth, a short pip then the line. A ship system sitting beside COVAS, not a crewmate and not
a protocol droid.

**Colour presets** (Settings → Voice responses; also `[voice] colour` in the config). Applied
to live TTS and to the pre-rendered confirmation cache, so they match.

| Preset | What it does | When |
|---|---|---|
| **Natural** | Unprocessed Kokoro, `speed = 1.0` | Debug, or anyone who wants the raw model |
| **Cockpit** (default) | The chain below, `speed ≈ 0.92–0.95` | v1 default |
| **Harsh** | Narrower band (~3.5 kHz), more grit | If Cockpit still feels too human |

**Cockpit chain** (in order; numbers are a starting point, tuned by A/B in the headset with
COVAS in the other ear):

1. High-pass ~250 Hz, low-pass ~4 kHz.
2. Gentle presence bump ~1.5–2 kHz.
3. Compressor (even level, less human envelope).
4. Soft saturation. Optional 16 kHz downsample then upsample.
5. 1–2 ms comb / tiny metallic delay (hollow helmet).
6. A short two-tone pip before speech (own CC0/self-made earcon, never a game sample).

A small formant shift is a later knob if Cockpit is still too human. Vocoder, ring-mod, and
R2-style chirps stay out: they push the name into Star Wars.

**Speaker.** Kokoro v1.0 (`kokoro-multi-lang-v1_0`) has 54 voices, 8 of them British. The
voice is a setting by name (`[voice] speaker`, default `bf_emma`), picked in Settings. British
voices are phonemised as British English. Old configs with a v0.19 `speaker_id` move to the
same voice by name, or to the default.

**Copy.** Official, short, no contractions, no jokes, little "I" in callouts. Prefer
"Landing gear deployed." / "already deployed." Refusals stay one clause:
"Landing gear not available: supercruise." The full guide is §6.5.

**Rejected for v1 default**

| Option | Why it waits |
|---|---|
| eSpeak-ng as the voice | Already in the worker for G2P. Classic formant GPS, more 1998 computer than Verity. Optional later as "Classic computer". |
| Piper, SAM, DECtalk, SAPI | Extra models or novelty synths. SAM is the droid trap. |
| A second neural TTS | Timbre is a treatment problem. |
| Voice-clone of Verity / Victor | Frontier and actor IP. |

### 6.5 Callout copy guide

Everything astromech says sits beside COVAS, so it uses COVAS's register: a ship system
reporting, not a crewmate chatting.

- **Official.** Report the fact: "Cargo scan. Stolen goods aboard." Not "Heads up, someone's
  scanning you!"
- **Short.** Say the thing, then stop. Word budgets, counted as spoken (after the reading rules,
  so "34%" is two words):
  - unprompted callouts (the reaction engine): **8 words**;
  - replies to a command (confirmations, failures, "already", refusals, the confirm prompt):
    **10 words**;
  - answers to a status question: **16 words**.

  Each sentence keeps to its budget; more is said as several short sentences. A sentence that
  is only a name, as the game writes it, is not counted: the name is the whole message and
  cannot be shortened, and a procedural name alone can outrun a callout ("NGC 7822 Sector AB-C
  d14-123" reads as 12 words). A name inside a longer sentence counts as spoken, so a line that
  may carry a long name says it as a sentence of its own and anything about it in the next:
  "Next waypoint. NGC 7822 Sector AB-C d14-123. For neutron boost and fuel."
- **Present tense, full sentences.** Each line ends with a full stop or a question mark.
- **No contractions.** "did not respond", "is not". Radio words are fine: "Say again."
- **No jokes, little "I".** The ship reports; it doesn't have opinions. "Nothing pressed.", not
  "I didn't press anything."
- **Only what the HUD doesn't show prominently** (AGENTS.md). Names the game prints large stay
  unspoken.
- **Names are written as the game writes them;** the reading rules (`astromech_voice::speakable`)
  fix how they sound. Skip what repeats: a body in the current system is "Body A 1", not the full
  system name again; after "Motherlode. Void Opals." the same ore isn't read again.
- **Help lines** (setup problems: a missing binding, Windows blocking key presses, a service that
  cannot be reached) may run longer and say what to do; they are rare and the commander needs the
  instruction. They keep every other rule: no contractions, no "I", a full stop.

`crates/astromech-core/tests/copy.rs` checks the budgets, contractions, "I" and the full stop
over every callout rule's lines (including the longest combinations), every fixed phrase, and
every reply and status answer the commands produce across a set of game states, the lookup,
policy and service failure lines, and the missing-key help lines. A backstop test also reads the
core's sources and checks every string literal passed to `say(...)`, so a new fixed line cannot
skip the guide. A new rule's lines go in that test.

**Where it ships.** DSP, mixer barge-in and the copy pass are in the first M3 increment
(`astromech_voice::colour` / `mixer`; `[voice] colour`). The Settings row is **M4**.

---

## 7. Infrastructure

### 7.1 Process and tray model
**GPU-free daemon + on-demand Electron window + isolated GPUI HUD helper** (mission
`astromech-p6lu`, superseding decision `astromech-6i8s`; ARCHITECTURE §18.1).
- `astromech-core.exe` (`crates/astromech-app`) is the always-on, **100% GPU-free** Rust daemon:
  the Windows tray icon (`tray-icon` 0.29, keeping a native Win32 menu as fallback), the game
  watcher, journal pipeline, Raw Input listener, voice supervision, callouts, updater,
  `<data_dir>/ui-state.json` persistence, TCP control API, and an embedded `axum` localhost HTTP
  + SSE server (`127.0.0.1:0`) serving `astromech-api` and the built Svelte bundle. Models load
  only while Elite runs (§7.6).
- **The desk window (`shell\astromech-window.exe`)** is a thin, pinned Electron shell spawned on
  demand when you open the window (left-click tray icon, **Open astromech**, Start Menu shortcut,
  a second start, or the `astromech-shell.exe` forwarder) and supervised over stdin/stdout JSON
  lines. It loads the 25-screen Svelte 5 app from the daemon's localhost HTTP server with a
  sandboxed preload injecting the per-run bearer token. Closing the window exits Electron
  completely (**0 Chromium processes and 0 browser GPU memory** while flying); astromech stays in
  the tray. Start with Windows (`--background`) launches no Electron process.
- **The native desktop HUD helper (`astromech-hud.exe`)** is a lightweight supervised GPUI 0.3
  process (`crates/astromech-hud`, isolated from `astromech-core.exe` so a D3D11 init failure or
  driver reset never aborts push-to-talk or the kill switch). It draws two compact `DESIGN.md`
  surfaces: the **branded tray popover** (right-click tray icon: status header, live ship/route
  context, attention rows, `OPEN ASTROMECH`, Pause/Resume voice, Kill switch/Re-arm, Check for
  updates, Quit) and the **non-activating, click-through in-flight corner callout cards** (§7.15).
  When neither surface is visible it drops to headless mode; if `astromech-hud.exe` is missing or
  unavailable, the tray automatically falls back to its native `tray-icon` menu.
- **The speech worker (`astromech-voice-worker.exe`)** stays a separate supervised process
  (GPL-3.0 static sherpa-onnx, §7.9).

### 7.2 Packaging
- **Per-user NSIS installer (`installer/astromech.nsi`, built by `scripts/build-installer.py`)**
  → installs to `%LOCALAPPDATA%\astromech`, no admin, no UAC prompt (user data lives in its
  `data\` subfolder). One installer carries:
  - `astromech-core.exe` (the GPU-free daemon with the built Svelte page embedded via
    `embed-assets`),
  - `astromech-hud.exe` (the GPUI 0.3 helper with its bundled OFL-1.1 Saira Semi Condensed fonts),
  - `astromech-voice-worker.exe` (the local speech worker),
  - `astromech-shell.exe` (kept as a tiny forwarder from the pre-alpha.5 two-process releases: it
    starts `astromech-core.exe` beside it with its arguments and exits, so old Start-menu
    shortcuts and taskbar pins still open the window; decision `astromech-nade`),
  - `shell\` (the pinned Electron runtime staged as `shell\astromech-window.exe`, plus
    `shell\version`, `shell\LICENSE`, `shell\LICENSES.chromium.html`, and `shell\resources\app\`),
  - `starmap.db`, `uninstall.exe`, and the licence/notice files (`NOTICE.md`, `THIRD_PARTY.md`,
    `LICENSE.txt`, `COPYING-GPL-3.0.txt`).
- Speech models download on first run (about 800 MB, SHA-256 checked) so the installer stays
  small.
- Before the installer replaces or removes files it stops the running app cleanly: first
  `astromech-core.exe --quit` (it returns once the app has released held keys, stopped its
  supervised helpers and removed `core.json`), then `astromech-window.exe`, `astromech-hud.exe`,
  `astromech-shell.exe` and any remaining process if needed. `uninstall.exe` ships inside the
  install tree and update zips, so an install that updates itself gets the matching uninstaller.
- The window needs no WebView2: Electron brings its own pinned Chromium runtime.
- Uninstall removes the program; user data (`%LOCALAPPDATA%\astromech\data`) stays unless the
  "remove my data" box is ticked.

### 7.3 Updates
- The **core** owns check, download and apply, in its own code (`crates/astromech-core/src/update.rs`):
  the apply helper below is the installed release's own, so every release has to fit the one
  before it.
- **Channel:** GitHub Releases `v*` tags. Each release ships `latest.json` and `latest.json.sig`
  (ed25519 over the exact JSON bytes). The verifying key is baked into the core
  (`PUBLIC_KEY_HEX`); CI holds the private seed as `ASTROMECH_UPDATE_KEY`.
- **Backwards-compatible split payload (`scripts/pack-update.py`, mission `astromech-p6lu` Fork 5):**
  - Top-level `{ version, notes, zip, sha256, url }` points to the **full install tree zip**
    (`astromech-core.exe`, `astromech-hud.exe`, `astromech-voice-worker.exe`,
    `astromech-shell.exe`, `starmap.db`, `uninstall.exe`, notices, and `shell\`). Frozen installs
    from the last Tauri release (`v1.0.0-alpha.6`+) read only these top-level fields and upgrade
    cleanly into the Electron + GPUI layout.
  - Optional `{ core_zip, core_sha256, core_url, shell_version }` (covered by the same ed25519
    signature) carries everything except Electron's runtime (`shell\resources\app\` still
    updates). New daemons compare `<install_dir>\shell\version` (requiring
    `shell\astromech-window.exe`) against `shell_version` and download only the small `core_zip`
    when Electron is unchanged, falling back to the full `zip` otherwise.
  - Not NSIS: overlaying files avoids SmartScreen on every `setup.exe`. `data\` (config, logs,
    models, DB, `ui-state.json`) is never overwritten. The copy overlays and never deletes.
- **When:** check and download any time, including while Elite is running. Apply drops keys and
  the session, quits, copies from a helper in `%TEMP%` (`astromech-apply-<pid>.exe`, a copy of
  the installed `astromech-core.exe`, which is locked while it runs), then relaunches
  `astromech-core.exe`, tray only, or with `--route settings` if the window was open. The helper
  ends the payload's executables by name before copying (`LOCKED_EXES`: `astromech-window.exe`,
  `astromech-hud.exe`, `astromech-shell.exe`, `astromech-voice-worker.exe`, `astromech-core.exe`).
  The new process attaches to the running game the same way a mid-session start already does.
- **Policy** (`[update]` in `astromech.toml`): `check = true` (default) polls about daily;
  `apply = "ask"` (default) waits for **Install and restart** (Settings or tray); `on_quit` applies when
  astromech itself quits (no relaunch); `never` does not apply.
- First install, or a machine that never ran a self-updating build, still uses the NSIS
  `setup.exe`. NSIS still asks the core to exit cleanly before replacing files.

### 7.4 Code signing
- **Releases are unsigned.** Windows SmartScreen shows "Windows protected your PC" on first run
  (More info → Run anyway) and some browsers warn on download; the README says so, with the
  SHA-256 of each installer in the release notes.

### 7.5 Autostart
- **HKCU `Run` key** (`HKCU\Software\Microsoft\Windows\CurrentVersion\Run`, value
  `astromech` → `"…\astromech-core.exe" --background`), set by the app the first time it runs
  from an install (on by default) and toggled in settings. The app keeps the path current if
  the program moves. The in-app updater and a silent `setup.exe /S` leave the value as it was;
  an interactive `setup.exe` upgrade runs the old uninstaller without `/UPDATE`, which deletes it,
  and nothing sets it again (astromech-y2m1). The uninstaller deletes it. No admin is required; Task Scheduler would only add
  a start delay and restart-on-failure, at the cost of complexity (and some options need admin).
- `--background`: tray only, no window, low priority until the game starts.

### 7.6 Game detection and "becomes active"
- **Poll the process list every 3 s** (`CreateToolhelp32Snapshot`; under 1 ms per check) for
  `EliteDangerous64.exe`; also note `EDLaunch.exe` (launcher open → pre-warm). WMI process-start
  events would avoid polling but add COM/WMI dependencies and, for user processes, still poll
  internally; not worth it. **Journal folder activity** (a new `Journal.*.log`) is the second
  signal and confirms the session.
- **Idle** (game not running): tray, update checks, the window if opened (keybinds work fully,
  including the key tester). No mic, no PTT listener, no models in memory. Update checks also
  run while active.
- **Active** (game running): load STT/TTS (≈ 4–6 s in the background), open the mic, start the
  PTT/kill-switch listener and the journal/Status pipeline, run the binds health check. Speak
  "Astromech online" (optional). When the game exits: unload models (free ≈ 1–2 GB), close the
  mic, go idle. Setting: "Keep voice loaded" for fast restarts.

### 7.7 Single instance, crashes, logs
- **Single instance:** a named mutex `Local\astromech-core`, the only guard (decision
  astromech-nade), the same name in every release, so an old tray core and a new app never run
  together. A second start tells the first to open the window, then exits; that includes the
  `astromech-shell.exe` forwarder an old shortcut or pin starts.
- **Crashes:** astromech doesn't restart itself after a crash (decision astromech-lkwj). A crash
  is a bug to fix, not to paper over, and crashes should be rare. The app installs a panic hook that writes the panic + backtrace to the log and a crash marker. On the
  next start the tray offers "astromech crashed last time · Save diagnostics". The voice worker,
  the GPUI HUD helper (`astromech-hud.exe`), and the on-demand Electron window
  (`shell\astromech-window.exe`) are supervised child processes: if `astromech-hud.exe` aborts on
  a GPU driver reset the tray falls back to its native Win32 menu without interrupting voice or
  the kill switch; if Electron crashes or is killed, the daemon stays alive and the next Open
  spawns a fresh window.
- **Logs:** rolling files in `%LOCALAPPDATA%\astromech\data\logs` (7 days, 10 MB each), the same lines
  as the preview console; usernames redacted. The daemon writes `astromech-core.log`, while its
  supervised helpers write stderr to `astromech-hud.log` and `astromech-window.log` (the release
  build has no console). The pre-alpha.5 window log, `astromech-shell.log`, is no longer written;
  it and its rolled files are deleted 7 days after they were last written, like any rolled file.
  **Diagnostics bundle** (§1.5 #2), with the logs, from the tray or settings.

### 7.8 Release CI
On a `v*` tag (`.github/workflows/release.yml`):
1. Windows runner: stamp the tag's version (`scripts/set-version.py`; the repository says `0.0.0-dev`),
   build the Svelte page (`cd app && pnpm build` + `scripts/check-dist.py`), then build each
   executable separately with `--locked` so Cargo never unifies GPUI or GPL sherpa features into
   `astromech-core.exe`: the daemon (`astromech-app --features window,embed-assets`), the GPUI
   HUD helper (`astromech-hud --features gpui`), the forwarder (`astromech-shell`), and the voice
   worker (`astromech-voice --features sherpa`). Stage the install tree (`scripts/stage-install.py`,
   including `shell/` via `shell/scripts/stage.js`), build the NSIS installer
   (`scripts/build-installer.py`), and pack the signed split update zips (`scripts/pack-update.py`
   + `sign-update`).
2. Smoke-test silent install, `--background` (verifying 0 Electron processes), status, single
   instance, autostart, `--quit` (verifying daemon and HUD helper exit), and uninstall.
3. Run `scripts/onboarding_smoke.py` (fresh install → set up in Settings → live "gear down"
   against `mockgame.exe`) and `scripts/app_cost.py --checks-only` against the installed app.
4. Upgrade test (the `upgrade` job, `scripts/upgrade_smoke.py`): pins `v1.0.0-alpha.6`, the last
   release built with Tauri, installed and running as a player has it, upgraded to this build by
   its own update helper (full zip) and by `setup.exe /S`, followed by applying the slim
   `core_zip`, reinstalling over the running Electron window, and uninstalling cleanly.
5. Publish the GitHub Release (body from `docs/releases/<tag>.md`) with the installer, full and
   core update zips, signed `latest.json` + `.sig`, SHA-256 checksums, and licence/NOTICE files.

### 7.9 GPL caveat
`astromech-voice-worker.exe` links sherpa-onnx with espeak-ng (GPL-3.0), so that binary is
GPL-3.0 as a whole; everything else is MIT. The NSIS licence page shows the MIT licence and a
clear notice: "The speech worker (astromech-voice-worker.exe) is licensed under GPL-3.0. Its
complete source is at <repo URL and tag>." `COPYING-GPL-3.0.txt` and `NOTICE.md` are installed
next to the exe and linked from Settings → About. Because the worker is a separate process that
talks over a pipe, the rest of the app stays MIT.

---

## 8. Phased plan

Rough effort for one developer working with an agent; Sumeet tests at each milestone.

| Milestone | Contents | Effort | Exit test (Sumeet) |
|---|---|---|---|
| **M0 Foundation** | Core as tray app (native menu, single instance, autostart, game watcher, idle/active), core↔shell API, shell frame with the visual system, logs, NSIS per-user installer, release CI | ~1.5 weeks | Install without admin; tray at login; voice wakes when Elite starts |
| **M1 Keybinds list** | All keybinds (groups, search, pressing a control, inline health), about panel, Presets, backups, "assign a key in a copy" | ~3 weeks | He finds any binding in under 10 s and every health issue says how to fix it |
| **M2 Sheets and activities** | Bundled VKB sheets (recoloured) and stock maps, My controller, Activities with the catalogue, "Bind this", the remapped-control question | ~2 weeks | Both sticks show the right actions in the right boxes with no setup; he finds "Target next system in route" from Exploration |
| **M3 Voice v1** | Chosen mic, level correction, calibration step, personal phrase learning, extra T1 commands, status questions, eval harness on clips saved via the Debug setting, **voice colour** (Cockpit PA DSP + copy pass, §6.4) | ~2–3 weeks | At least 95% correct execute-or-ask on his VR clip set; Cockpit replies sit in the same register as in-game COVAS |
| **M4 Onboarding, Settings, Diagnostics** | Onboarding flow, the settings list, key tester, diagnostics bundle, callouts | ~1.5 weeks | Fresh install to working gear-down by voice in under 5 minutes |
| **M5 Release** | Polish from testing, README | ~1 week | v1.0 on GitHub Releases |

Total about **11 weeks**.

---

### 7.10 As built in M0 (11 Oct 2026)
- `astromech-core.exe` with no options is the app with its window; `--background` (Run key) skips the window;
  `--console` is the old console preview (the e2e uses it); `--quit` asks a running core to exit
  (the installer uses it). One-shot options (`--listen`, `--health`, …) still work.
- The window ↔ core link in M0 was a small local control API (JSON lines on 127.0.0.1, port and a
  per-run token in `data\core.json`). *(Historical: in `astromech-6i8s` the Tauri window called
  the registry in process; mission `astromech-p6lu` superseded that with an on-demand Electron
  window calling `astromech-core`'s embedded localhost HTTP + SSE server, while `core.json` stays
  for local clients and advertises `http_port`.)*
- Active = launcher or game running (the launcher pre-warms); idle after the game has been gone
  for two polls (6 s). The Raw Input listener starts at the first activation and stays.
- Start with Windows, Open config file and Download speech models moved from the tray to
  Settings (14 Oct); the tray links there with "Finish setup" while something is missing.
- Crash restart: in M0 the window's watchdog restarted the core while the window was open. The
  one app has no second process to watch it and doesn't restart itself (decision astromech-lkwj).

### 7.11 As built in M1 (11 Oct 2026)
- **Where the keybinds code runs.** The app window reads and edits presets itself, through
  `astromech-keybinds` (`api`, `profile`, `edit`, `catalog`), and listens to sticks and keys with
  the same read-only listener as the core (`astromech-input`, Raw Input with INPUTSINK + XInput).
  The core keeps its own health watch on the Bindings folder. Nothing goes over the control API.
- **The only writer is `edit.rs`.** Before any write it copies the file to
  `Bindings\astromech-backups\<file>.<time>.bak` (a subfolder, so the game ignores it), writes a
  temp file and renames it over. A slot edit replaces only that slot element's text; every other
  byte stays as it was (tested). Built-in presets are never written: the first edit makes a named
  copy and makes it active wherever the original was. UTF-16 files and files outside the Bindings
  folder are refused. Presets → Restore puts a backup back (backing up the current file first).
- **Catalogue.** `data/catalog/controls.json` (420 actions; EDRefCard's list, MIT, labels in
  sentence case with clearer names for the common ones) and `data/catalog/activities.json`
  (generated from §3.3). The list groups are ours (Flight, Ship systems, Weapons and combat,
  Scanners, SRV driving, …), not the game's, because EDRefCard doesn't record the game's groups.
- **Health in the list.** No keyboard key (for the actions voice presses), `Joy_33`+ ignored,
  device not connected, and "same control as" (info only, and only inside one mode: FSS, galaxy
  map and menus reuse flight buttons on purpose). Per preset: duplicate names, XML errors, missing
  devices, and the VKB PID-mismatch warning (reflash or set the PID back in VKBDevCfg; astromech
  doesn't rewrite device IDs).
- **Remapped sticks.** A press the factory map doesn't know asks "Which control did you just
  press?"; the answer goes in `data\device-overrides.json` and replaces that one control's number.
- **Key tester** is on the Diagnostics page (with the connected controllers).
- **Modifiers.** Press-to-bind writes a single control. Existing modifier combos are shown and kept;
  making a new combo is left to the game's own menu for now.
- **Browser preview.** Outside the Electron window (`pnpm dev` with no world, tests, or preview
  builds), the page serves `app/src/preview/fixtures/sample.json` (the
  real core's replies in the world `worlds/preview/binds`, over `data/samples/Example DualVKB.4.2.binds`,
  generated example data; CONTRIBUTING.md's Tests say how to refresh it) and keeps edits in memory. `scripts/app-shots.sh` screenshots every screen.

### 7.12 As built in M3 output-path slice (11 Oct 2026)
- `[voice] colour = "natural" | "cockpit" | "harsh"` (default **cockpit**). DSP is `astromech_voice::colour`; the confirmation cache is coloured. Cockpit prepends a two-tone pip.
- Playback is `astromech_voice::mixer`: a new line replaces the queue; PTT down and the kill switch `cut` it (Kokoro cannot leak into the next PTT clip). cpal on Windows; async PlaySoundW if there is no device.
- Spoken gear lines: "Landing gear deployed." / "already deployed."

### 7.13 As built in M3 voice v1 (11 Oct 2026)
- **Chosen mic:** `[voice] mic` is a name substring; empty uses the Windows default. The device is logged on every PTT clip. `--list-mics` prints devices.
- **Level correction:** after the gate, `astromech_voice::gain` boosts speech frames toward −6 dBFS (max +30 dB) and leaves frames under the noise floor + 6 dB alone.
- **Calibration:** `--calibrate-files silent.wav speech1.wav …` stores per-device `min_level_dbfs` in SQLite. Settings UI: §7.14.
- **Personal aliases:** a did-you-mean "yes" stores transcript → command (cap 200). Policy still gates the command.
- **Extra T1:** flight assist (flag bit 5 = FA *off*), HUD analysis/combat, panels and maps (`GuiFocus`), throttle to zero (unverified; refused near a body in supercruise), SRV handbrake / drive assist. Silent running on asks "Silent running produces heat. Confirm?" then presses.
- **Status questions (T0):** fuel, cargo, jump range, location, jumps left, hull, shields, credits/rebuy, ship, legal state — from Status.json, journal `Loadout`/`LoadGame`, Cargo.json, NavRoute.json.
- **Eval:** `[voice] save_clips = true` writes WAV + JSON under `data/clips`. `astromech-core --eval DIR` scores execute-or-ask against `label` / `command` / `labels.json`. It reports a score per command family (a sidecar's `family`, else the command id's prefix) and per `condition` when the sidecars have one.
- **Synthetic eval:** `scripts/voice-eval.sh` renders the 200-phrase set (`crates/astromech-core/tests/voice-eval-phrases.tsv`, every grammar command) with four Kokoro voices, clean, through the Cockpit chain, with pink noise at 10 dB SNR and both, transcribes it with Parakeet and runs it through the same scoring. Audio and the report go to `results/voice-eval/` (git-ignored). It catches recognition regressions on the desk; it does not replace the VR clip set.

### 7.14 As built in M4 onboarding and calibration (16 Oct 2026)
- **Calibration is one path.** `astromech_core::calibration` measures and stores the gate for the CLI
  (`--calibrate-files`) and the window (Settings → Microphone → Calibration). The
  key is the device name the session's recorder opens for `[voice] mic` (before, the CLI keyed it by
  the setting as typed, so a substring like "BlackShark" never matched the session's lookup).
- **Onboarding** *(removed in astromech-a652: every control below is now a row in Settings, `#/setup` and
  `#/setup/<step>` open Settings, and the window no longer reads or sets `onboarding.done`)* was a
  full-window flow shown until finished or skipped (`onboarding.done` in SQLite):
  find Elite (Bindings and journal folders, install optional; a folder can be pasted), controllers
  (the window's device scan and a live last press), press-to-bind push-to-talk and kill switch, mic
  by name with a level check, calibration, and a health check whose rows each have a fix (go to the
  step, download models, or the press-to-bind dialog for a voice action with no keyboard key).
  `#/setup` re-ran it and `#/setup/<step>` opened one step.
- **Setup edits go through the core.** The control API takes `args`; `set_ptt`, `set_kill_switch`,
  `set_mic` and `set_folders` edit `astromech.toml` with `toml_edit` (comments kept, never written
  if the result doesn't parse) and swap the core's config. A running voice session picks them up
  the next time Elite starts. Recording (`mic_check`, `calibrate_*`) happens in the core, on Windows.
- **Voice responses** (Settings): speaker (English Kokoro v1.0 voices, British first), colour and
  speed, written with `set_voice` through the same locked config edit. The running session's
  speaker switches at once (`Speaker::set_voice`), so the next reply uses the new voice; the TTS
  cache key already includes model, voice, speed and colour. Preview says "Landing gear deployed."
  through the session's speaker, or a Kokoro the core starts for the preview while Elite isn't
  running (released when a session starts or after a minute unused; refused while a session
  loads, and when speech output is off). After a voice change the fixed phrases re-render in the
  background, but replies always render first and warm-ups for voices no longer chosen are skipped.
- **Browser preview.** `?core=empty|new|ready` answers the core's commands from a recorded state
  (`app/src/preview/fakecore.ts`); `empty` also hides the example preset and controllers.
  `empty` also makes the journal-backed pages (ships, materials, on foot, engineers, logbook, session,
  mining, station, trade, colonisation, exploration, powerplay, data sharing) answer as a commander with no
  history. `?fail=<call>,<call>` (or `?fail=all`) rejects those calls and `?slow=<ms>` or `?slow=never`
  (optionally `?slow=never:<call>`) delays or hangs them, so loading and error states can be screenshotted;
  a call is named as the window sends it (`logbook`, `engineering_fleet`, `eddn_log`, `status`, ...).
### 7.15 As built: reaction engine (16 Oct 2026)
- `astromech-announce`: rules see each journal line and each changed Status.json and may return a callout (text, priority, speech / app toast / notification, which the core writes to the log). Rules that ship:
  - **Prospector** (`prospector`): on `ProspectedAsteroid`, a rock with a high-value ore at or above its threshold gets "Platinum 34%." (at most two ores, most valuable first; one after a motherlode, and not the motherlode's own ore); a motherlode always gets "Motherlode. Void Opals."; a depleted rock (`Remaining` 0) gets only its motherlode line; anything else is silent. Default thresholds: platinum 20%, painite, Low Temperature Diamonds and osmium 25%, palladium, bromellite and tritium 30%. Thresholds are edited per ore in Settings → Prospector callouts and stored in the database (`callouts.prospector.thresholds`), since the window can't write the config file yet. No cooldown by default (each limpet reports a different rock). The refined count and tons per hour of the current mining run (`astromech_gamestate::mining`, kept by the core's state hub and sent in the status reply as `mining`) show on the window's Now → Mining page: tons refined by ore and tons per hour, measured to the latest journal line, ending at the next dock.
  - **Being scanned** (`scan`): on `Scanned`, "Cargo scan.", "Crime scan.", "Cabin scan.", "Data scan." (other types: "Scan."). A cargo scan with stolen goods aboard (`Stolen` in `Cargo.json`) adds "Stolen goods aboard." and is urgent, so it speaks during docking and combat; other scans are shown, not spoken, then. 30 s cooldown, which a higher-priority line still gets through (a shown-only crime scan on approach doesn't swallow the stolen-goods line). The scanning ship isn't named, and goods prohibited in the system aren't checked (no local data source).
  - **Arrival briefing** (`arrival`): on `FSDJump` / `CarrierJump`, only what matters for the commander's goals. A faction state that gives a material on the shopping list: "Boom here. Proto Heat Radiators." (Boom, War, Civil War, Civil Unrest and Outbreak for their High Grade Emissions pools, Famine for wake scans; the most influential faction's state first, one state, the first material on the list it gives). Then, for a pledged commander, "Undermining target." or "Acquisition target." (reinforcing one's own system is the normal case and stays quiet). The arrival star's automatic scan with `WasDiscovered` false gives "Undiscovered system." From the history: "Visited 2 times. Last here 3 days ago." and "Landed on A 2 twice before." / "Landed on 3 bodies here before." (a flown touchdown or a dropship to the surface, not the station pads; a body name of more than three words is read as "a body here"). Star class, security, allegiance and the system name are never spoken. The shopping list is what each ship's active loadout still has to collect (its farm list, each material with the count to hold when done): the window sends it to the core from whatever page is open, whenever the active loadouts are worked out (`shopping_set`, `app/src/lib/activeQuests.svelte.ts`; an empty or deactivated loadout, or a ship that left the fleet, sends an empty list), and the core keeps it per ship in the database (`callouts.arrival.shopping`). The rules compare it with the materials held, so a material collected in game drops out without the app open. No cooldown (one jump, one system). Known biology follows it from its own callout (`biology`, below), then the bodies known to EDSM (`known_bodies`): "2 of 9 bodies known." against EDSM's body count, "12 bodies known." without one, "No bodies known.", and nothing when EDSM has every body. The core looks the system up through the shared data client on a background thread (`astromech_core::background`); the pipeline thread never waits, a late answer is said on the clock tick within a minute of the arrival, a failed or slow lookup says nothing and is logged, and a replayed jump looks nothing up.
  - **Powerplay arrival** (`powerplay_arrival`, off by default: `[callouts.powerplay_arrival] enabled = true`): on `FSDJump` / `CarrierJump` into a system with Powerplay activity, its state from `astromech_powerplay::arrival_line`, a sentence at a time: "Zachary Hudson fortified, 40 percent." "Reinforcement 10, undermining 20." and, for a pledged commander, "Undermining target." / "Acquisition target." / "Your power: reinforce here." The game shows this only in the system and galaxy maps. While it is on, `arrival` leaves out its own Undermining / Acquisition line so the target isn't said twice. A login `Location` is not an arrival. A rule is off by default through `Rule::default_enabled`.
  - **Docking** (`docking`): on `DockingGranted` at a Coriolis, Orbis or Ocellus starport, where the pad is in the bay: "Pad at seven, middle." (clock position seen from the slot with the green lights on the right; front, middle or back of the bay; the number is on the HUD, so it isn't repeated). Outposts, carriers and surface ports get nothing. On `DockingDenied`, the reason: "Docking denied. No free pad." (also: ship too large, station hostile, offences here, too far away, fighter still out, no reason given, access restricted, docking offline, carrier about to jump; an unknown reason is just "Docking denied."). No cooldown. ⚠ The layout table follows the LandingPad EDMC plugin; it is checked in the game check (astromech-505u).
  - **Fuel along the route** (`scoopable`, `fuel_range`): following a plotted route (`NavRoute.json`), the first arrival at a star that can't be scooped after one that can gives "Next scoopable star in 3 jumps." or "No scoopable stars left on the route." (KGBFOAM, giants included). Once per stretch and not for one-jump stretches, so a neutron route doesn't hear it every other jump; nothing at a scoopable star or off the route. When the main tank won't reach the next scoopable star (or the end of the route), `fuel_range` says "Fuel too low to reach a scoopable star." or, at a scoopable star, "Scoop here. Next scoopable star out of reach." (high priority). This rule also says the route briefing's fuel line. Its 10 min cooldown is per line: the same warning isn't repeated within it (a plot-time "Fuel too low" isn't said again on the next arrival), but a different fuel warning always gets through (a rule can ask for this with `Rule::cooldown_per_line`). Fuel per hop is estimated from the last ordinary jump's `FuelUsed` and distance with the FSD's power law (from the loadout's drive size; 2.45 if unknown); boosted jumps (`BoostUsed`: neutron, white dwarf, FSD injection) are skipped, and a loadout for another ship clears the estimate. Mass changes are ignored. The system names aren't spoken: a procedural name alone uses up the word budget, and the count is what the commander acts on. The HUD's low-fuel warning and scoop progress aren't repeated.
  - **Route briefing** (`route`): when a route is plotted (a `NavRoute.json` with new contents; the same file read again, the one read at startup and a cleared route are not events), one line each: the fuel risk first (high priority, said by `fuel_range`): "Fuel too low to reach a scoopable star." when the tank's fuel won't reach the first scoopable star from a start that can't be scooped, or "Fuel gap: 18 jumps between scoopable stars." / "Fuel gap: 6 jumps to the destination." for the first stretch a full tank won't cross (same fuel estimate as above; no fuel line before the first jump of the session); then "Route: 19 jumps, 380 ly."; then "White dwarf at jump 4." / "3 white dwarfs, first at jump 4." and the same for neutron stars. The engine takes a rule's several lines as one firing (one cooldown).
  - **High Grade Emissions** (`hge`): on `FSSSignalDiscovered` for a High Grade Emissions signal, "High Grade Emissions. Federation composites." The pool is that of the faction that spawned it (`SpawningFaction`, found among the factions of the jump), else of the most influential faction with a pool (`astromech_materials::hge`); a material on the shopping list from the pool is named instead ("High Grade Emissions. Proto Light Alloys."); with no pool, just "High Grade Emissions." Other signals stay quiet. 30 s cooldown (one honk reveals several). On arrival, a system of over a billion people whose Federation or Empire faction gives a wanted material gets "Good for Imperial Shielding." from the arrival briefing.
  - **Mission reminders** (`missions`): "Mission expires within an hour." and "Mission expires within 10 minutes." once per mission per threshold (grouped: "2 missions expire within an hour."), driven by a once-a-second clock tick; a mission already inside a threshold when the app goes live gets one line for the tightest threshold only. On `FSDJump` into an active mission's destination system, "Mission target in this system."; for a mission with no destination whose target faction is in the system, "Mission target faction here." Limit: destination and target faction are known only for missions accepted in the journal being followed (the login `Missions` event has neither), so target-here misses missions from an earlier session; expiry warnings are unaffected. A warning dropped by the quiet modes is not repeated.
  - **FSS signals** (`signals`): on `FSSSignalDiscovered`, one line per kind of signal the HUD does not announce: conflict zones with their intensity ("Conflict zone, high intensity."), Thargoid conflict zones and signals, a Thargoid Titan, Powerplay conflict zones and signals, and megaships ("Megaship in system."). Said once per system (it starts again on each jump); stations and carriers stay quiet; High Grade Emissions are the `hge` rule.
  - **High-value discovery** (`discovery`): on a `Scan` of an Earth-like, water or ammonia world, any terraformable planet, or any other planet worth at least 500 k cr mapped efficiently, its class and that value (first-discovery bonus included when nobody had discovered it): "Earth-like world. 4.4 million mapped." "Terraformable high metal content world. 2.1 million mapped." The FSS shows the class but never the value. Once per body per system visit (the automatic scan and a later detailed scan give one line); stars, nav beacon data and `FSSAllBodiesFound` (which the FSS shows) stay quiet. Values: `astromech_exploration::value`, the same as the Exploration → System page.
  - **Project commodities** (`project_market`): "Sells 5 project commodities." once per dock, when the first live `Market.json` for the market docked at arrives (the game writes it when the commander opens the commodity market, usually after `Docked`; a file older than its `Market` event, or for another station, is never used, and opening the market again says nothing). The count is of commodities the colonisation projects still being built need delivered (`ColonisationConstructionDepot`, this journal only) that the market has in stock. No project, or a count of zero, says nothing. Voice only; the Colonisation page does not show it yet.
  - **System biology** (`biology`): what the system's biology is worth, ranked by value (the middle of each body's value range). On arrival (`FSDJump`, `CarrierJump`, or a login: `Location`, once per system), before any scan, what other players reported (Spansh's bodies search for the system with `signals: Biological`: genus lists from their DSS, species from their samples): "Known biology on 3 bodies." then the most valuable thing known: "B 3: Fungoida Bullarum, 3.7 M." The lookup runs off the pipeline thread; an answer that arrives later is said on the clock tick, unless the system's own FSS or DSS results came first or a minute has passed. A login into a system whose own FSS or DSS results are already in (astromech started after the jump, then a relog) says nothing. A failed lookup (offline, Spansh down) is not taken as "nothing known": the page shows the reports as unknown and the lookup is tried again 15 s later. Leaving the FSS scanner (Status.json `GuiFocus` leaves 9), when the system's biology changed since it was last said: "Biology on 2 bodies." and the best body's dearest genus: "A 2: Stratum, up to 19 M." (before the DSS, the top of what its conditions allow). After the DSS (`SAASignalsFound` with genera), that body's line from its real genus list ("A 2: Bacterium Aurasus, 1 M." when one species fits). Per-body signal counts are never spoken (the FSS and system map show them). Values are Vista Genomics base values in millions (a first logged species pays five times). To keep to eight words, a long body name drops "up to", then names the genus instead of the species. Species prediction: `astromech_exobiology::predict` checks the conditions each species was seen growing in against the body's detailed scan: per atmosphere type and body class seen at least twice, the observed temperature, gravity and pressure ranges (soft, with a margin of 15 % of the range's width, or of the bound for a single value), and from ten or more sightings the nearest star classes and kinds of volcanism seen (hard). `scripts/gen-exobiology.py` measures them from Spansh's bodies search (EDDN data: bodies players scanned with the species they sampled; 24,756 bodies fetched 17 Oct 2026) with each body's nearest star read from its name and its system's stars (so moons have one, as the journal's `Parents` gives the game; where the name gives none, as with stars under other catalogue names, its immediate parent star), and holds a quarter of the bodies out: on those 6,189 held-out bodies it predicts 98.7 % of the sampled species with about 10.2 candidates per body, and the nearest star is known for 91 % of them (the 400-body test fixture: 98.7 %, 10.0). Before the DSS a body with n signals is valued between its n cheapest and n dearest predicted genera. The Exploration → Biology page (`#/exobiology`, next to the System page, the core's `exobiology` command, live while Elite runs) shows the same: bodies ranked by value with each genus (DSS or predicted), its likely species and value range, what other players reported, and the sampling in progress against the colony range. The bodies come from the game state's own `SystemFold` (`astromech_exploration::system`, kept as `system_bodies` and fed live by the pipeline); the System page uses the same type but folds the newest journals afresh when asked. `astromech_exploration::biology` is the biology view over the game state's fold.
  - **Exobiology sampling** (`sampling`): after a sample with the genetic sampler (`ScanOrganic` `Log`, then `Sample`), "Far enough for sample 2." (then 3) once Status.json's position (`Latitude`, `Longitude`, `PlanetRadius`) is at least the genus's colony range (data/catalog/exobiology.json: Bacterium and Stratum 500 m, Osseus and Tubus 800 m, Electricae 1000 m, ...) from every earlier sample of the species, measured along the surface (great circle). Once per sample: walking back inside the range and out again says nothing more, and a cue already due when the app restarts is not said again; the same species logged afresh on the same body is cued afresh. Logging another species starts over (the sampler holds one), as does a jump; `Analyse` ends it. A sample is placed at the last position Status.json gave, so a sample taken before any position was read gets no cue. The sampler's own HUD shows the samples taken, so they aren't spoken. No cooldown.
  - **Session summary** (`session_summary`, astromech-oo8y): when the session ends (`Shutdown`, or `Music` back to the `MainMenu`) and on request ("How much did I make this session?", "session summary"), the totals from `History::session`, one line each and a zero left out: "Earned 4.2 million credits, 1.9 million an hour." (the rate once the session has lasted a minute), "38 jumps, 1204 light years.", "6 bounties awarded." The game shows the balance, not what the session added. The history follower imports a moment after the journal line, so the end of a session only notes that it ended: the next clock tick asks the history, and asks again until it holds that line (30 s at most, then it gives up). It arms after a `LoadGame` seen live in this run, or when the startup catch-up ends inside a logged-in session (astromech started mid-session; the game state tracks the login, cleared by `Shutdown`, the logout `MainMenu` and a new journal file that is not a rollover, so a crashed session is not summarised later), but not at a fresh launch (the game may write `MainMenu` at launch, before the login, with the previous session still in the state). It speaks once per session (a `Shutdown` after the menu adds nothing, even after a journal re-read that ends logged in; the next `LoadGame` seen live starts over), says nothing for a session with nothing to report, and is silent in the startup catch-up. The voice query answers the latest session of the commander in the game state ("Nothing earned yet this session." / "No session history yet." when there is none; "Session history is unreadable right now." when the history is busy or unreadable).
- **Silent replay:** the startup catch-up (the current journal from the top, then the first Status.json and NavRoute.json read) fires nothing and starts no cooldowns. Every line read after it is live, including a journal file the game starts later.
- **Toggle and cooldown** per rule in `astromech.toml`: `[callouts.<id>] enabled = false`, `cooldown_s = 30`. Unknown ids and unusable cooldowns (negative, too large) are logged and the default kept. Editable in **Settings → Callouts** (which also holds the **In-flight corner popups** `[popups] corner` toggle).
- **Quiet:** during docking (after `DockingGranted` until docked, cancelled, denied, timed out or gone) and combat (Status.json in danger or being interdicted, or `UnderAttack` in the last 30 s) only `Urgent` callouts speak; toasts and corner cards still go.
- **Speech queue:** one callout at a time, after the current line finishes; highest priority first; lines older than 10 s are dropped. "Finishes" also covers the no-output-device fallback (PlaySoundW, timed from the line's length); if the text-to-speech thread dies, that is logged once and lines are printed. Callouts also wait while push-to-talk is held and until the reply (or the voice tester's result) is out, up to 60 s. A voice reply still cuts in.
- Toasts reach the window through the core's `status` reply (`toasts`) and show for 8 s. The callouts on the corner card's allowlist (`crates/astromech-core/src/popups.rs`: arrival briefing, known biology, discoveries, prospector, docking, High Grade Emissions, materials at the cap) and each arrival on a route not plotted in the galaxy map also show as the in-flight corner card, drawn over the game by `astromech-hud.exe` for 6 s (`[popups] corner = false` turns it off). There are no Windows toast notifications: the corner card replaced the PowerShell WinRT toast (astromech-4kli), and a reaction on the notification channel that no card showed is written to the log. The VR overlay has no toasts yet.

## 9. Decided (11 Oct 2026)
Settled with Sumeet before implementation started:
1. **Default screen:** the window opens on **My controller** (the Activities page was merged into it as a filter on 16 Oct 2026). Changed by mission astromech-xajc (astromech-coq6, 17 Nov 2026): it opens on **Now**, what the commander is doing at the moment (DESIGN.md Frame).
2. **Row labels:** **mixed case**, not the game's all-caps labels.
3. **v1 voice adds safe toggles:** flight assist, silent running (asks for a **spoken
   confirmation** first), HUD mode, panels, and throttle to zero.
4. **Game callouts:** **only a low-fuel warning**, on by default at **25%**, threshold
   configurable in Settings. No interdiction or heat callouts: the game already alerts those
   clearly. *Update 15 Oct:* the low-fuel warning is prominent on the HUD too, so
   it isn't spoken either; the fuel callout says the next scoopable star on the route, and
   warns only when there isn't enough fuel to reach one (tracker: "Fuel: next scoopable star").
5. **Autostart:** **start with Windows on by default** (tray only, idle until Elite runs), with
   an opt-out in setup and in Settings.
6. **Six uncertain VKB buttons** (ministick push, both base-switch directions, rapid-fire
   direction, base wheel axis): resolved later with the key tester (M4), one press each.
7. **Signed in-app updates** from GitHub Releases (§7.3), **unsigned binaries** (Authenticode;
   payload is ed25519), and **Elite's stock colours** (no custom theming).
8. **Voice colour:** Kokoro stays; replies are coloured as a **cockpit PA** (default **Cockpit**,
   §6.4). Natural and Harsh are the other presets. No Frontier-sample clone, no vocoder default.

Still open, not blocking: activity list and catalogue review (§3.3), VR mic choice, second-pass
model latency budget, product name, which Kokoro voice is the flattest announcer.
