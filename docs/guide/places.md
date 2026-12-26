# Finders

**Finders** answer *where is X?* Each one is in the sidebar of the area it serves. **Galaxy, All
Finders** has them all, a tile for each, grouped under headings:

- **Trade:** [Sell and Buy](#sell-and-buy) and [Sell my cargo](#sell-my-cargo).
- **Ship:** [Services](#services), [Outfitting](#outfitting) and [Shipyard](#shipyard).
- **Engineering:** [Material traders](#material-traders), [Raw sites](#raw-sites) and
  [Faction states](#faction-states).
- **Mining:** [Mining hotspots](#mining-hotspots).

Click a tile to open that finder. Each finder is its own page, with its
title and its main input at the top: the commodity, service, module, ship, kind of trader or
site, faction state or mineral. Below that is
the same search every "nearest" list in astromech uses, described [below](#how-searches-work).
Back and reload keep what you picked. The top bar's [Find or plot](using-the-app.md#find-or-plot)
box opens any finder by name, or filled in from a phrase ("raw trader", "sell painite").

Once a finder has answered, its tile shows the first result until you close the window ("Black
market · 3 jumps"), and opens that search again. Opening All Finders asks nothing: a tile
you haven't used this session shows only its name and what it finds.

**What they need:** a network connection (Ardent Insight for prices, Spansh for everything else,
EDSM to fill in the star map) and a position. The position is your current system from the journal, or a system you type. By
voice, the same searches are [lookups](lookups.md#stations-services-modules-ships).

Other pages link here instead of listing places themselves: Materials links each kind of raw site and a material's faction state;
Exploration links the nearest Universal Cartographics and Vista Genomics.

## Sell and Buy

**Sell** lists the stations buying a commodity, highest price first. **Buy** lists the stations
selling it, cheapest first. Prices come from **Ardent Insight** (api.ardent-insight.com), which
is fed by what players share with EDDN.

1. Type a **commodity** in the **Commodity** box (part of its name, or a short name such as
   "LTDs") and pick it. It opens on Painite.
2. The page opens on the results. The line above them says how far it searched: "Within 100 ly
   of Sol". To change that, click **Change** and pick the **Range**:
   - **Near** searches around you or a system you type, within a distance (100 light years by
     default) and data age (30 days by default).
   - **Anywhere** takes Ardent's best 100 prices in the whole galaxy that pass the filters, with
     distances from you. Use it when nothing close pays well. The line then reads "Best prices
     anywhere · distances from Sol".

Each row is the price over the **demand** (Sell) or **stock** (Buy) in tonnes, the station over
its system, and the trip ([How searches work](#how-searches-work)). The demand comes with the
market's three bars, measured against your hold, which the page names beside the commodity:

- **Sell** measures against the tonnes of that commodity aboard that are yours to sell ("200 t
  of Painite aboard"); mission cargo and stolen goods don't count. **Buy** measures against your
  free cargo space ("136 t free"), an empty hold included.
- **Short**, one red bar: less than that. The rest won't sell there (or the hold won't fill),
  and the price moves as you trade; point at it for a reminder.
- **Tight**, two orange bars: less than five times that.
- **Plenty**, three grey bars: more.
- With none of the commodity aboard ("No Painite aboard"), a full hold, or Elite not running
  ("Cargo not known"), the bars are grey with no warning.

The report's age is in the drawer.
Filters: minimum demand or stock, pad, data age, arrival distance, fleet carriers, Odyssey
settlements, and (Near) the search distance. Sell and Buy, Near and Anywhere each remember their
own filters, and voice questions use the same ones ([Voice lookups](lookups.md#trade)). When a
Near search has more markets than Ardent returns, the list says to narrow the radius.

## Sell my cargo

Where to sell **everything in your hold**. It asks nothing: the hold comes from the journal. The
line above the results lists what is in the hold, and what was left out (mission cargo, stolen
goods, limpets). It then lists the stations that pay the most for the whole load, each commodity
capped by what the station will take: each row starts with the total and says how many tonnes the
station **takes**. Under it, **Best for each on its own** shows the best station for each
commodity separately. When no market takes all of one commodity, it shows the market that takes
the most. Voice: "where should I sell my cargo" ([Voice lookups](lookups.md#trade)), with the
same filters.

## Services

Pick a **service** in the dropdown. The nearest stations with it are listed:

Interstellar Factors, Raw / Manufactured / Encoded material trader, Material trader (any type),
Human / Guardian technology broker, Technology broker (any type), Universal Cartographics,
Vista Genomics, Pioneer Supplies, Bartender, Frontline Solutions, Apex Interstellar, Refuel,
Repair, Rearm, Black market, Search and rescue.

Filters: pad size, carriers, Odyssey settlements, data age, arrival distance. The list is ranked
by jumps. Each row shows the station (with its type mark), pad and arrival distance over its
system; the allegiance, controlling faction and state and how old the report is are in the
drawer.
It opens on Interstellar Factors.

## Outfitting

Type a **module** in the **Module** box and pick it from the suggestions, then pick its
**class**, **rating** and, for weapons, **mount** (fixed, gimballed or turreted). Only the sizes
and ratings the module comes in are offered. The nearest stations selling it are listed with
the module that matched over its price. When every station matched the same module, the line
above the list names it once instead.

- It opens on a Frame Shift Drive class 5, rating A.
- **To buy for loadouts** has a button for each module your [active loadouts](ships.md#loadouts) still have
  to buy. Point at one for which ship it is for.
- **Find or plot** finds a module by name ("outfitting fsd") and opens it here. So do the
  modules fitted on your ships, at their size.
- The Station page's [Where did I see ...](now.md#station) searches the outfitting you have
  opened yourself, offline.

## Shipyard

Type a **ship** in the **Ship** box and pick it. The nearest shipyards selling it are listed with
the price. Stations whose landing pads are too small for that ship are left out, whatever pad you
pick. It opens on a Krait Mk II.

## Material traders

Pick **Raw**, **Manufactured**, **Encoded** or **Any**. The nearest material traders of that
kind are listed, as on [Services](#services), with the same remembered filters. It opens on Raw.

**Swaps for active loadouts**, above the list, has the trades that kind of trader would make for materials
your [active loadouts](ships.md#loadouts) are short of. The number on each kind is how many are ready.

- **Ready now**: trades with what you hold. They only spend what no active loadout needs.
- **After collecting**: what to collect first, then what to trade it into. An orange **!** *in batches*
  means that is more than you can store at once.

Trader rates are 6 for 1 up a grade, 1 for 3 down a grade, and 6 times worse across categories.

## Raw sites

Pick a kind of **site** and the nearest bodies with it are listed:

| Site | What it gives |
|---|---|
| Crystalline shards | Grade 4 raw (polonium, ruthenium, tellurium, technetium, yttrium, antimony and more). Shoot the shards from the SRV and collect the fragments. |
| Brain trees | Grade 4 raw. Shoot them (turrets or flak), then collect with the SRV. |
| Crashed ships | Encoded data points and salvage. Scan the data points from the SRV. |
| Geological sites | Grade 1 to 3 raw from the outcrops around geysers, fumaroles and vents. |
| Known raw farms | The well-known grade 4 farms: one body for each element. |

Each row is a body, nearest in jumps first: the jumps over the distance, the body and how far
it is from the arrival star over its system, and what is there. How old the data is is in the
drawer. Filters: data age and arrival distance, remembered for
each kind. It opens on crystalline shards. By voice: "nearest crystalline shards" and the like
([lookups](lookups.md#raw-material-sites)).

Sources: Spansh's bodies search; the known farms are a hand-checked list from player reports
(forums, Steam, the wiki). The named bodies are starting points, not guarantees.

## Faction states

Pick a **state** and the nearest systems where a faction is in it are listed. Most are the
[High Grade Emissions](materials.md#high-grade-emissions) pools: **Federation faction**, **Empire
faction**, **Boom**, **War or Civil War**, **Civil Unrest** and **Outbreak** (Boom, Civil Unrest
and Outbreak for Independent or Alliance factions). **Famine** finds distribution centres for wake
scanning. A line under the filters says what the pick is for.

**Needed by loadouts** has a button for each state that gives a material your
[active loadouts](ships.md#loadouts) still have to collect. Point at one for the state and all it gives.

The High Grade Emissions searches are ranked by a **score** of population then distance (the first
figure), over the population; Famine is ranked by jumps. Each row shows the system over the
faction and its states; how old Spansh's report is is in the drawer. A system you visited recently uses the states from your own visit
("seen on your visit"). The only filter is data age, remembered for each pick. It opens on Boom. By
voice: "nearest boom system" and the like ([lookups](lookups.md#faction-states-famine-boom-war-and-more)).

## Mining hotspots

Type a **mineral** in the **Mineral** box and pick it: Void Opal, Low Temperature Diamonds,
Painite, Platinum, Musgravite, Grandidierite, Alexandrite, Benitoite, Monazite, Rhodplumsite,
Serendibite, Osmium, Palladium, Bromellite or Tritium. The rings with a hotspot of it are listed,
**most hotspots first**, then nearest.

- Filters, under **Change** ([How searches work](#how-searches-work)):
  - **Ring:** Metallic, Metal Rich, Rocky, Icy or **Any**.
  - **Reserve:** **Pristine**, **Major** (major or pristine) or **Any**.
  - **Around:** where to search from. Empty means here. Click the box to pick the route's **next
    stop** (it then says "Next stop: Deciat"), or **Here** to go back; or type a system.
  - **Within:** the search radius, 100 light years unless you pick another.

Each row shows the ring's hotspots of the mineral, the ring and its distance from the star over
its system, the ring type over the reserve level, and the trip. When every ring has the same
type, the line above the list names it once instead ("metal rich rings"). The ring's hotspots of
other minerals ("Platinum 1") are in the drawer. Hotspots never change, so there is no report
age. **Add
stop** and **Set destination** put the ring's system on the route. It opens on Painite, any ring,
any reserve; **Find or plot** opens a mineral's hotspots by name ("painite hotspots").

The list is the ten rings with the most hotspots in the whole radius, and the line above it says
how many bodies they were ranked from ("Within 100 ly of Sol · top 10 of 1,101 bodies with
Painite"). Spansh lists bodies nearest first, so the search asks for the highest hotspot counts
first, in up to four requests. Spansh can't pick a ring type, so when the one you chose is rare
there the requests can run out first. The line then says what was ranked: every ring with at
least so many hotspots ("5 or more hotspots only"), or the rings within a smaller distance
("Within 32 ly of Sol"). Pick **Any** ring type to see the whole radius.

Limits: Spansh files the reserve level on the body, so every ring of a body has the same one. Hotspots nobody has scanned and
reported are not known. By voice: "nearest painite hotspot" ([Mining](mining.md#finding-hotspots)).

## How searches work

Every list that says "Nearest" works the same way. It appears on these finders and on
Colonisation, Powerplay and a ship's build plan (Engineering).

- **Filters.** They rest as one line above the results that sums them up ("Within 100 ly of Sol
  · large pad · reports up to 30 days old"), with **Change** after it, so a finder opens on its
  results. The line names where the search runs from and any filter you have changed from its
  default. **Change** opens the controls under the line. Each edit searches again at once and
  the controls stay open, so you can change several; **Done**, **Esc** or **Change** again
  closes them. What you search for (commodity, module, service) stays above the line. Only the
  filters that make sense for the list are shown, and they are **remembered** for each kind of
  search. Voice lookups use the same remembered filters, so set them here once.
  - **From:** where to search from. Empty means your current system. Type to search from another
    system: names are suggested as you type (Spansh), and Enter or a click picks one. The **x**
    goes back to your current system. Mining hotspots calls it **Around** and also offers the
    route's next stop.
  - **Pad:** **S**, **M** or **L** (S is any pad). Your ship's size is marked with a ship glyph
    and is selected until you pick another.
  - **Include:** **Carriers** and **Odyssey** are bright, with an orange line under them, when those
    stations are included. Click one to hide them, and again to bring them back.
  - **Data age:** hide reports older than this (up to 1, 3, 7, 30, 90 or 365 days).
  - **Arrival:** hide stations or bodies further than 1,000, 5,000 or 25,000 light seconds from the star.
  - **Within** and **volume:** the search radius (20 to 500 ly) and minimum demand or stock, on trade lists.
- **Results.** Up to eight (sites, trade, faction states) or ten (stations, colonisation, Powerplay).
  The filters' line above the list sums up the search. Each result is a row of two lines in
  groups, read left to right:
  - **What the list is ranked by**, in the largest figures, over what says whether it holds for
    you: the price over the demand (trade), the High Grade Emissions score over the population,
    or the jumps over the distance in light years (everything else, nearest first; "~" marks a
    straight-line estimate).
  - **The place:** the station's type mark, its name, its **pad** and its distance from the
    arrival star, over its system with a copy mark. A pad too small for your ship is red and
    struck through. A system shows its own fact underneath instead (its factions, its bodies,
    its Powerplay state).
  - **The list's own facts**, where it has some: the module over its price, a ring's type over
    its reserve.
  - **The trip**, where the list is ranked by something else: jumps over light years.
  - A fact that is the same on every row is left out and named once in the line above the list.

  Two buttons end the row: **Add stop** makes that system the next stop of the route
  (the [route chip](routes.md#the-route-chip) in the top bar), and **Set destination** makes it the whole route, pausing the old one
  ([Routes](routes.md#from-a-search-result)). The line under the list
  says which jump range was used, who the source is and how old the answer is.
- **Details.** Click a result, or its name, to select it. The drawer shows it: the
  station or system, what the list is ranked by, every fact under its name, among them the ones
  the row leaves out (how old the report is, the faction), and **Set destination** and **Add
  stop**.
- **Lists without a drawer** (Powerplay, Colonisation, a build plan's material sources) keep
  those facts on the row instead, with the report's age after the light years ("10.3 ly · 12 d
  old"). Where such a list is narrow (Powerplay's "Where to work"), each row keeps its first two
  groups and the two buttons.
- **Old reports.** Reports older than the data age filter are left out. A report older than
  30 days that the filter lets through is shown dimmer, with its age in words in place of the
  light years ("34 d old"), brighter than the rest of the row.
- **Nothing found.** The list says what is empty and offers one way to widen it, such as
  **Widen to 200 ly** or **Allow 90 days**. It never relaxes the pad, since a ship can't land on
  a smaller one.
- **Waiting and errors.** While a search runs, a line names who is asked ("Asking Spansh…") and
  the old results stay, dimmed. If a search, a filter change or a route button fails, a red "!"
  says why, with **Try again**.
- Searches are cached for a while, so asking twice is quick. Change a filter or the "From" to search again.

### Jumps and distance

"Jumps" uses your **ship's range** from its last loadout (20 light years if it does not know). astromech
keeps its own **star map**: a copy of the known stars within 500 light years of Sol (bundled with tagged releases),
filled in from EDSM as you travel. Inside the covered space a jump count is worked out by walking
real stars at your range, so it is exact for that range. Outside it, or if the search gives up, it is a
straight-line estimate, rounded up, shown with a "~" ("~3 jumps").

It does not count neutron boosts, fuel or the galaxy map's plotter. It is for deciding where to look, not a
route to follow.

### Where the data comes from

- **Stations, bodies, factions, Powerplay:** Spansh, which collects what players report to
  EDDN. A report can be days or weeks old.
- **Commodity prices and markets:** Ardent Insight ([Sell and Buy](#sell-and-buy)).
- **The star map:** a Spansh dump for the bundled part, and EDSM for the rest.
- **Fleet carriers** and **Odyssey settlements** are included unless you filter them.

## Limits

- Only what Spansh knows. A system or station nobody has reported is not found.
- Jump counts are for your ship at its last loadout, not for a different build.
- The finders do not plot a route. **Add stop** and **Set destination** on a result put its system on the route followed: see [Routes](routes.md#from-a-search-result).
