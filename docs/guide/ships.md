# Ships

**Fleet** is your fleet at a glance, with as many planned loadouts for each ship as you want. It reads
your journal, so it knows every ship you own and the modules last saved for each.

**What it needs:** the journal, with the ship flown at least once since your oldest journal
file (a ship that has never been flown has no modules to show). No network for the page itself.
The nearby searches use Spansh and EDSM (see
[Using the app](using-the-app.md#what-needs-the-network)).

**Data sources:** your journal (ships, modules, materials, engineer progress); ship, blueprint and
module data from EDCD's coriolis-data and FDevIDs (credited in NOTICE.md); Spansh and EDSM for the
nearby searches.

If the journal folder cannot be read (it is not where astromech looks, or it cannot be opened),
the page says "Could not read the fleet" and gives the reason. It never shows made-up ships.

## The fleet

The page opens on the ship you are flying (or the first ship in the journal). Its head gives the
ship's name, then its type, ID, how many of its engineerable modules are engineered, where it is
(**flying now**, stored, or in transit), its **value** and its **rebuy**. A line under it names the station and
system a stored ship is at, each with its Spansh and Inara links. The journal gives a stored ship's
station only as a number, so it is named if you docked there in a journal you still have.
Four figures follow: **Jump range** (one jump's fuel, no cargo: the game's own figure, the one in the status
bar, until you engineer a module, then astromech's until you re-dock or relog), **Shields**, **Top speed** and
**Power used** of what the power plant gives. Hover a figure for what it counts, or for why it
shows "–". "Incomplete" names items that are not in astromech's ship data and
were left out. **Full ship specs** opens [the rest of the figures](#ship-stats).

Above the figures, choose **Fitted** or one of the ship's [loadouts](#loadouts).

The sidebar lists every ship you own, the one you are flying first, with a cartoon of the
hull, its type and where it is ("Flying" for the ship you are flying). Click one to switch. In a narrow window the ships are a dropdown at the top of the page. Ship
drawings are CMDR Qohen Leth's cartoon vectors, credited in NOTICE.md.

## Stored modules

**Fleet, Stored Modules** lists every module in storage, grouped by the system it is stored in,
each heading with how many are there; modules on their way to a station are under **In transit**.
Each row is the module's name, its blueprint with its grade as engineer hexagons if engineered,
and its value. A steel-blue **For** and a ship's name marks the module that ship's active loadout will use:
that one copy, not others like it. Click a row to see it in the drawer: its full value, where it is (with a copy
button for the system's name) and its blueprint and grade.

## Suits

**Fleet, Suits & Weapons** shows a suit loadout the way a ship's loadout reads: what is in each slot, how far
each item is upgraded and modified, what you plan for it and what you are still short of. The
inventory is the [On foot](materials.md#on-foot) kind on Materials and the suit engineers are on
[Engineers](engineering.md#engineers).

**What it needs:** the journal and the game's `ShipLocker` file, which the game writes when you
are on foot. Until the journal names a loadout the page says so, and the shopping list and
**Plan other gear** still work. No network.

The page opens on the loadout you wear. Its title is the loadout's name, and the line under it
says which loadout it is, its suit, and how many of its items are engineered or planned. Point at
that line for where the grades and mods come from.

- **Loadout**: one row per slot (Suit, Primary, Primary, Secondary): the item, its grade as
  engineer hexagons (orange as fitted, then steel-blue up to a planned grade), its fitted modifications,
  and your plan for it in steel-blue ("Grade 3 · Night Vision"). A plan belongs to one item: of two grade-1 Maverick suits,
  only the one you planned for shows it. An item worn in several loadouts shows its plan in each.
- **Shopping list**: everything your plans need, with what you have. A short line's have is
  marked "!". Its credits and how many lines are short are beside the heading. Plans saved before
  plans belonged to one item are listed under it as **Not tied to an item**: choose the item from
  the dropdown to tie one, or remove it. Under it, **Bartender trade** suggests swaps from your
  surplus assets for the short ones; point at the heading for what it assumes.
- **Loadouts**: your other loadouts. Click one to show it; the link keeps your choice. Suits and
  weapons in no loadout are listed under them ("Also owned"); click one to plan for it.

Click a slot to open the item in the drawer: its plan, the cost of its planned upgrade, and,
for each thing planned, what it needs against what you have, where it is done (upgrades at
Pioneer Supplies, modifications by the engineers listed, with copy and set destination for their
system) and **Remove**. **Add to plan** adds the next grade (or a higher one, which raises the
item's upgrade) or a modification the item can still take. Adding a plan you saved before plans
belonged to one item ties that one to the item instead of adding a second.

**Plan other gear**, beside the title, opens the blueprint picker in the drawer: plan for an
owned item in no loadout, or for any suit or weapon (a grade upgrade or a modification, with the
weapon maker for weapon mods), which is tied to no item. Gear and mods you already have are not
offered again.

## A ship's page

Modules are as of the last time the game saved a loadout for it (hover "modules engineered" for
the date). A ship never flown since your oldest journal file has no modules to show, and the page
says its modules are unknown. The head can open the loadout in **Coriolis** or **EDSY** in your
browser. If you engineered a module since the game last saved the loadout, the link would show the
old build, so astromech says to re-dock or relog to refresh it.

### Fitted

**Fitted** is what the journal says the ship has, and nothing on it can be changed. Modules are under
**Hardpoints**, **Utility**, **Core** and **Optional**, as in the game's outfitting (military slots are
with Optional). Fixed and cosmetic slots, such as the planetary approach suite, are left out. Each card
gives the module's class and rating ("5A"), its name and mount, its grade as orange engineer hexagons,
its blueprint and experimental, and how far the last grade is rolled ("80%"). A slot you emptied shows
as **Empty**, as long as the journal has once shown something in it.

### Loadouts

A loadout is a named set of changes to a ship: engineering to do and modules to swap. Trying things
in one never changes Fitted or your other loadouts. **+ New loadout** makes an empty one. The **...**
menu renames, duplicates or deletes the one on screen; after a delete, **Undo** brings it back.

**Set as active** picks the loadout you are working on, which
[Now and the other pages follow](#what-a-loadout-costs). A ship has one active loadout or none;
deleting the active one leaves none active. The active one has a check mark. A plan you made before
loadouts had names is now the active loadout **Upgrade Plan**.

Loadouts are saved on this PC and come back next time. What a loadout changes is steel-blue.

Click a module's card to open its workshop, and click it again or press Escape to close it.

**Engineering** lists every blueprint for the module, with its grades as hexagons:

- Click a blueprint to plan its top grade, or a hexagon to plan that grade. Click it again to take it
  out. A check marks what is fitted, with its roll. A different blueprint starts again at grade 1.
- Click an **experimental** to plan it.
- Under them are the rolls still to do at each grade, each material as what you have / what the module
  needs (steel-blue when the loadout is short of it), and the engineers who apply the top grade. Click their
  names for [Engineers](engineering.md#engineers) searched for that kind of module.

**Swap module** lists what can go in the slot:

- **In storage** comes first: your stored modules that fit, with their engineering and where they are.
- Then every module sold for the slot, by class and rating. Type in **Filter modules** to find one. A
  check marks the fitted one. A grey size is one astromech has no figures for, so it can't be planned.
- **Strip slot** plans to leave the slot empty. Core slots can't be left empty.

**Find to buy** opens [Outfitting](places.md#outfitting) for a module you have to buy, and **Reset slot** puts the
slot back to what is fitted. The game doesn't say how big a hull's power plant, thruster, frame shift
drive, power distributor and military slots are, so astromech offers every class there. When it knows a swap can't be
done, the slot keeps what is fitted and the card says why. When a stored module you planned to use is gone, the
card says so and counts a new one, to buy and engineer from grade 1.

### What a loadout costs

**Rolls**, beside the loadout's name, is how many rolls you expect each grade to take. Each roll costs
one full grade recipe, and how many a grade takes depends on engineer rank and luck. The estimate is
1, 2, 3, 4 and 5 rolls for grades 1 to 5. Change them if your experience differs; **Reset to 1–5**
returns to the default. Each loadout has its own.

The steel-blue line under the figures sums up what is left to do: the modules to buy, fit from storage or
take out, how many materials to collect, how many to trade for, which engineers to visit, and the jobs no
engineer you have unlocked can do. A material can be in both
counts: part of it collected, part traded for. For an active loadout they are the lines [Now](now.md#active-quests) lists,
worked out together with your other active loadouts. One that isn't active counts alone, as if no other ship needed
anything.

**Set as active** to work on it. Every page then marks what the active loadouts of all your ships need, and
counts what you hold once, so two ships never plan to spend the same materials:

- [Now](now.md#active-quests) lists what is left to do.
- [Materials](materials.md#what-your-loadouts-need) shows how many of each material to hold, and where to
  get it.
- [Material traders](places.md#material-traders) lists the trades to make.
- [Faction states](places.md#faction-states) and [Outfitting](places.md#outfitting) have a button for each
  state and module to look for.
- [Stored Modules](#stored-modules) marks the module kept for a ship.
- [Engineers](engineering.md) marks the engineers to visit, and lists the
  [jobs that need an unlock](engineering.md#jobs-that-need-an-unlock).
- The [arrival briefing](callouts.md#arrival-briefing) says when a system's faction state gives a material
  you are short of.

### The engineer trip

**Follow trip**, on [Now](now.md#active-quests), makes the visits to the engineers your [route](routes.md).
The [route drawer](routes.md#the-route-drawer) says at each stop what to craft there, and checks each job off
once the journal has it.

The trip has the fewest jumps (with a small cost for each stop) over every engineer who offers a job, from
your current system, at your ship's range. It is exact for up to 16 candidate sets, and a quicker greedy
route for larger plans. Point at **Follow trip** for the jumps, the range and where it starts; a "~" means
the jump count is a straight-line estimate. Experimentals are always in person. Grades can also be rolled
remotely with a blueprint pinned at a rank 5 engineer, but the game does not log pins, so these only get a
note.

## Ship stats

**Full ship specs** lists the ship's figures. In a loadout that changes something it is **Compare with fitted**,
and a figure that changes shows both values and the difference: "24.87 → 18.71 ly (-6.16)". Swapped and
stripped modules count, as well as engineering.

| Group | Rows |
|---|---|
| Jump range | Max (one jump's fuel, no cargo), full tank, laden (full tank and cargo), total (jumping until empty) |
| Shields | Strength, then explosive, kinetic and thermal resistance in percent |
| Weapons and hull | DPS (burst, while firing; sustained DPS is not shown), armour, then the hull's explosive, kinetic and thermal resistance in percent |
| Distributor | WEP capacity and recharge, weapon draw, time to drain, SYS and ENG recharge |
| Speed and mass | Speed, boost, mass unladen and laden, hull mass, cargo and fuel capacity |
| Power and handling | Power use with hardpoints retracted and deployed, power plant output; pitch, roll and yaw, a stand-in by hull at four pips to engines until the calculations include handling, the same now and with the loadout |

The numbers are a port of **Coriolis**'s calculations with the same base stats. They are
tested against Coriolis's own code on reference builds, and the figures shown match to the last digit Coriolis shows (Coriolis
as of 24 April 2026), except where listed below. Read this when you compare the two:

- **Your fitted modules match.** For a module you have engineered, astromech reads the real values
  the game saved in your loadout, roll by roll, as Coriolis does when you import a loadout.
- **A planned module is a best case.** Coriolis lets you set the roll. astromech assumes each
  planned grade is fully rolled, and a module already above the planned grade on the same
  blueprint keeps its own grade and roll. Real rolls vary, so the planned figure is the most you
  can expect.
- **Incomplete builds.** A module, blueprint or experimental that is not in astromech's data is left
  out of the numbers and flagged "Incomplete" with the list. A hull it does not know has no stats
  at all. Coriolis may know it; astromech's data is a snapshot.
- **Sustained DPS.** astromech keeps an internal sustained figure that counts rail-gun charge time, which departs from Coriolis (astromech-bnnh); it is not shown.
- **Time to drain with rail guns.** For a build with rail guns, time to drain counts their charge time over the same firing cycle as sustained DPS, so it is shorter than Coriolis shows (for example 0:15 where Coriolis shows 0:21). Builds without charged weapons match Coriolis.
- **Fewer figures.** The page shows the groups above, not all of Coriolis's tables, and none of its
  build costs.
- **Missing drive.** With no frame shift drive, or one that is unpowered, jump range is blank
  where Coriolis shows 0.
- **Guardian FSD boosters** are included in jump range, as in Coriolis.

## Limits

- Suit and weapon game data (items, values, who fits what) is from the Elite Dangerous wiki and
  EDCD/FDevIDs, as of the date at the bottom of Suits. Point at that line for how many values are
  unsure or blank on the wiki. Your picks are remembered by the app window on this PC.

- A ship needs its modules in the journal before you can make a loadout for it.
- A stored module's roll and experimental are not in the journal, so its figures assume a full roll and no
  experimental.
- Rolls per grade are an estimate; your luck and engineer rank change them.
- Material sources are community reports and starting points, not guarantees.
- The stats are for the ship as fitted, with no cargo or fuel changes except where noted.
