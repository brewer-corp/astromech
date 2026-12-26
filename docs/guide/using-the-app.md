# Using the app

The window is for setup and for looking things up between jumps. While you fly, voice does the work
and the window can stay closed; closing it frees the window's memory completely while astromech
stays in the tray.

## The window

The bar at the top has the areas, and the **sidebar** on the left the pages of the area you are in.
Click an area to open its first page.

| Area | Pages |
|---|---|
| **Now** | Overview, Docked Station, Session, Mining Run: [Now](now.md), [Mining](mining.md) |
| **Fleet** | your ships, Stored Modules, Suits & Weapons: [Ships](ships.md) |
| **Engineering** | Materials, Engineers, and the finders for Material Traders, Raw Sites and Faction States: [Materials](materials.md), [Engineers](engineering.md), [Finders](places.md) |
| **Trade** | Sell Commodity, Buy Commodity, Sell My Cargo, Trade Routes, Mining Hotspots, Colonisation: [Finders](places.md), [Trade](trade.md), [Colonisation](colonisation.md) |
| **Exploration** | Current System, Biology: [Exploration](exploration.md) |
| **Galaxy** | All Finders, Services, Outfitting, Shipyard, Powerplay, Logbook: [Finders](places.md), [Powerplay](powerplay.md), [Logbook](logbook.md) |
| **Controls** | My Controller, All Keybinds, Presets, Key Tester: [Controls](controls.md) |
| **Settings** | General, Data Sharing, Diagnostics, Voice Tester: [Settings](settings.md), [Data sharing](data-sharing.md), [Voice tester](voice-tester.md) |

In **Fleet** the sidebar lists your ships first, the one you are flying at the top, with where each
is. Click one to open it.

The bar also holds the [**Find or plot**](#find-or-plot) box and the
[route chip](routes.md#the-route-chip), which shows the next stop of your route on every page and opens
the route.

In a smaller window, or at a larger Text size, the bar stays one line: words become icons (rest the
pointer on one for its name) and **Find or plot** becomes a search icon. Below about 1,056 pixels wide at
100 percent Text size the sidebar becomes a line of buttons across the top of the page, with your
ships in a dropdown.

It opens on [Now](now.md): what you are doing at the moment.

A status bar runs along the foot of every page. On the left it says what astromech is doing
("Waiting for Elite", "Elite running · Voice ready", "Voice paused", "Kill switch on") and where you
are: the station you are docked at and its system, or the system you are in. On the right is the
ship you're flying: its name, type and unladen jump range ("Heavy Lifter Anaconda Jump 18.0 ly"),
then, while Elite is running, its fuel and cargo against what the tank and hold take ("Fuel 24.6 |
32 t", "Cargo 120 | 256 t"). They follow the game every few seconds, and the jump range updates after
you refit or swap ships. With Elite closed, or if astromech can't read them, the fuel and cargo
figures are left out and the ship stays. A narrow window leaves out the system, the ship's type and
the jump range. While voice is missing something, the right end of the bar names it ("Setup:
push-to-talk not set", and "+1" when there is another); click it to open [Settings](settings.md).

Times and dates are in your PC's own time zone and format ("Today", "Yesterday", then the date).

The **?** at the right end of the bar opens the page you are on in this guide, in your browser.

Click a row or a tile that has details and they open in a **drawer** beside the list, over the
page. The page stays in use: click another row and the drawer shows that one. Close it with
the **×** or **Esc**.

Rest the pointer on an icon, a value or a button that has more to say and its explanation appears
beside it after half a second: what a button does, the conditions behind a figure ("Full tank and full cargo"), the
detail of a warning. It goes when you move away, click, scroll
or press **Esc**. Moving to one with **Tab** shows it too, and screen readers read the same words.
Pages keep their explanations there rather than in notes under the content: a column heading says
what its figures mean, a tag such as **Ethos** says what it marks. Where the data comes from and
how old it is stays on the page, in one small line.

Pages that follow the game (ships, materials, suits, station, session, exploration, biology,
mining, colonisation, Powerplay, the logbook, the route, data sharing and diagnostics) read your journal again
every few seconds, and so do Settings and your [active quests](now.md#active-quests). If a later read fails, the page keeps what it last showed and adds a line,
"Could not refresh:" and the reason. The line goes away on the next read that works. If the first
read fails, the page says "Could not read" and the reason instead. Settings says that
astromech didn't answer.

## Find or plot

The **Find or plot** box in the top bar finds things by name and plots routes, from any page.
Press **Ctrl+K** anywhere in the window to put the cursor in it. Type part of a name:

- a **system**, for a route to it. Its row has **Plot**, which opens the
  [plot panel](routes.md#plot-a-route), and the two route buttons every search result has:
  **Add stop** and **Set destination** ([From a search result](routes.md#from-a-search-result)).
  What they did shows under the box. System names come from Spansh as you type;
- a **finder**, or what you want it to find, which opens that [Places](places.md) finder
  filled in: "interstellar factors", "raw trader", "outfitting fsd", "shipyard python", "sell
  painite", "crystalline shards", "painite hotspots". The finder's name can come first or last,
  and the start of each word is enough ("sel painite");
- a **page** ("trade", "powerplay");
- a **material** ("heat radiators"), which opens it on the Materials page;
- a **ship** of yours, a **blueprint** or an **experimental**, which opens that ship in [Fleet](ships.md);
- a **module** you have fitted, which opens the nearest stations selling it at that size.

Pages, finders and systems are listed together, best match first: a system you typed in full
comes first, and one you have only started comes after the pages and finders whose names start
the same way. Letters of each word work ("fsd" finds Frame Shift Drive). Arrow keys move, Enter
opens the highlighted row (for a system, the plot panel), Esc closes the list, then the panel,
then leaves the box. With nothing listed, Enter plots to what you typed. Ctrl+K does nothing
while a dialog such as a bind capture has the keyboard.

## System names

Anywhere a system is named it has a **Copy** button that puts the name on the clipboard, for
pasting into the galaxy map's search in Elite. Many have **Spansh** and **Inara** buttons that
open that system or station in your browser. astromech does not type into the game for you.

## Searches near you

The "nearest" pages share one kit: a line naming where it searched and the filters, with
**Change** to set them, and a list with jumps and distance. It is described once in [Places](places.md#how-searches-work).

## What needs the network

Nothing you do in the window or by voice needs a network, except these. Each is only asked when
you use it.

| Service | Used for |
|---|---|
| **Spansh** (spansh.co.uk) | Nearest stations, modules and ships; raw material sites; faction states; Powerplay targets; colonisation candidates; trade routes; system name suggestions; biology other players found |
| **Ardent Insight** (api.ardent-insight.com) | Commodity prices and markets, the cargo and colonisation buy lists |
| **EDSM** (edsm.net) | Filling in the star map around you as you travel; the bodies other players scanned, on arrival; your flight log, if you turn on EDSM sharing |
| **EDDN** | Only if you turn on [Data sharing](data-sharing.md) |
| **GitHub** | Update checks and downloads; the speech models (sherpa-onnx releases) |

If a service is unreachable, the page says so. The pages that read the journal, the keybinds
pages and your history work offline.
