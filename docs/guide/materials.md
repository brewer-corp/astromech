# Materials

**Engineering, Materials** shows your engineering materials the way the in-game material trader
does, without flying to one, and what you carry on foot. The game's own inventory is a flat list with no grades; here each
row is a category and each column a grade.

**What it needs:** the journal, for what you hold. The finders it links to need a network
(Spansh and EDSM). It is updated as the game writes your materials.

If the journal folder cannot be read (it is not where astromech looks, or it cannot be opened),
the page says "Could not read the materials" and gives the reason. It never shows made-up counts.

## The grids

Choose a kind at the top: **Raw**, **Manufactured**, **Encoded**, **Other** or
[**On foot**](#on-foot). The chosen one is
bright, with an orange line under it.

- Each tile is a material: how many you hold, large, with its name below. A grade's cap is the
  same for every material in it, so the column head says it once ("Grade 1 · max 300"). The line
  along a tile's bottom fills towards the cap; a material you have none of is dim, in an outline.
  The one you click is raised, its count and name in white. Caps are 300, 250, 200, 150 and 100 for grades 1 to 5. On
  **Other**, where caps differ, each tile's top right corner gives its own.
- The line beside the kinds says which trader trades this kind, and the total held out of the
  total capacity.
- **Other** lists materials not on a trader: Guardian, Thargoid and anything else the journal
  named.
- Click a material to open its details in the drawer: its grade, rarity and group, how many you
  hold, **where it comes from** (with a hint), and whether a material trader takes it. When
  its source is a faction state, **Find the nearest systems** opens the
  [Faction states](places.md#faction-states) finder on that state.
- **Ctrl+K** finds a material by name from any page in **Find or plot** (see [Using the app](using-the-app.md#find-or-plot)).

## What your loadouts need

The materials the [active loadouts](ships.md#loadouts) of all your ships need are marked on the grids:

- A tile you are still short of is steel-blue, with how many to hold after how many you have ("4 / 12").
  It stays steel-blue at none held. Once you hold enough, the second number turns grey.
- The number on **Raw**, **Manufactured** and **Encoded** is how many materials of that kind are short.
- **+5 trade** in a tile's corner is what a trader would give you for materials the loadouts don't need.
- An orange **! over cap** means they need more than you can store at once: engineer or trade in batches.
- **Needed by loadouts** hides everything else. The **Materials** link on a loadout opens the first kind it
  needs something of.

A needed material's details say how many to hold, the trades for it (now, or once you collect something
else), and which ship and module it is for. Some materials are only collected to be traded; those say so.

## On foot

**On foot** is your Odyssey inventory: the ship locker and backpack. It was the Inventory view of
the On foot page, which is no longer a page of its own: its blueprints are
[Fleet, Suits & Weapons](ships.md#suits) and its engineers are on [Engineers](engineering.md#engineers).
It needs the game's `ShipLocker` file, which the game writes when you are on foot; until then the
line at the top says "not written yet (log in on foot once)".

- The tiles are in the game's own categories: **Goods**, **Assets**, **Data** and **Consumables**.
  Each shows how many you hold, in the locker and the backpack together. Items tied to a mission
  say so in the corner: they go back when the mission ends and do not count for blueprints.
- **Held only** hides what you do not have; **All items** shows the rest of the catalogue.
- The line at the top says how much you hold and what a bartender would pay for it.
- Click an item for its details: how many are in the **Ship locker**, the **Backpack** and tied to a
  **Mission**, what it is worth at the **Barter** (assets only) and what **a bartender pays** for one.

## High Grade Emissions

With **Manufactured** chosen, a line under the kinds says what the system you are in offers: its
name, allegiance and population ("uninhabited" for none, "population unknown" where the journal didn't say), whether a High Grade Emissions signal is on your scanner now, and which materials
they could drop. Below the grid, a list of up to eight grade 4 and 5 manufactured materials you are not full on,
least full first, each with the High Grade Emissions source that drops it.

High Grade Emissions come from a **faction** in the system, by its state and allegiance:

| Faction | Drops |
|---|---|
| Federation (most reliably in a system of over a billion people) | Federation composites: Proprietary Composites, Core Dynamics Composites |
| Empire (most reliably over a billion people) | Imperial Shielding |
| Independent or Alliance, in Boom | Proto Heat Radiators, Proto Radiolic Alloys, Proto Light Alloys |
| Any, in War or Civil War | Military Grade Alloys, Military Supercapacitors |
| Independent or Alliance, in Civil Unrest | Improvised Components |
| Independent or Alliance, in Outbreak (1 million or more people) | Pharmaceutical Isolators |

War outranks the Federation and Empire pools. The system view is a likely pool, not a promise:
the signal is spawned by one faction, and astromech's [High Grade Emissions
callout](callouts.md#high-grade-emissions) names the pool from the faction that spawned the signal when the game says
which. Biotech Conductors and Exquisite Focus Crystals are not at High Grade Emissions at all
(missions or a manufactured trader).

To find systems in one of these states, select a material it drops and click **Find the nearest
systems**: the [Faction states](places.md#faction-states) finder ranks them by a score of
population then distance. By voice, see
[Voice lookups](lookups.md#faction-states-famine-boom-war-and-more).

## Raw material sites

With **Raw** chosen, the line under the grid links each kind of site (crystalline shards, brain
trees, crashed ships, geological sites, known raw farms) to the [Raw sites](places.md#raw-sites)
finder, which lists the nearest bodies with it. By voice: "nearest crystalline shards" and the
like ([lookups](lookups.md#raw-material-sites)).

## Farming notes

Encoded materials: the Jameson Crash Site data points (scan, relog, scan) give Modified Consumer
Firmware, Cracked Industrial Firmware and Adaptive Encryptors Capture, which trades into any other
encoded category. Wake scanning gives the Wake Scans column; famine systems help.
Raw: shards and trees drop grade 4 only. Lower grades are cheapest as a trade down from grade 4.
These are community reports, not Frontier's.

## Limits

- Counts are as of the journal. Materials gained since the game last wrote are not shown.
- Where-to-find notes are community knowledge and can go stale when the game changes.
