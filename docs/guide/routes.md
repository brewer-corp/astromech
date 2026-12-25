# Routes

Elite has no way for another program to set your destination, and you cannot type in the galaxy
map in VR. astromech fills the gap with a **route follower**: it keeps one route, puts its next
waypoint on your clipboard, and pastes it into the galaxy map's search box when you ask. You still
plot each leg in the galaxy map yourself. A route you plot in the galaxy map is followed too.

## The route sidebar

The route you are following is part of the window, beside every page but setup. In a wide
window it is a **sidebar** on the left, headed **ROUTE**. In a narrower one, or when you fold the
sidebar with the **<** at its top, it is the **route strip**, one line across the top of the page.
The window keeps the sidebar folded until you open it again.

The window is wide enough for the sidebar from about 1,760 px at 100 percent Text size (about
2,550 px at 145 percent). That is the narrowest window where a finder such as Sell keeps its
details panel beside its results with the sidebar open. A larger Text size needs a wider window.
Below that, the **>** at the left end of the strip opens the same sidebar over the page, with the
page dimmed behind it. Escape, the **<** or a click on the page closes it.

With no route, a wide window shows a narrow rail on the left with two buttons: one puts the
cursor in the header's **Find or plot**, the other opens **Import a route**
([Import a route](#import-a-route)). A narrower window shows **No route** in the strip, with the
same two buttons.

Anything that used to open the Route page now opens the sidebar and keeps the page you are on:
the destination in the strip, **Route** in [Find or plot](using-the-app.md#find-or-plot),
**Show the route** after a plot, and an old `#/route` link or bookmark, which opens the first
page with the sidebar open.

### The route strip

The strip shows the route on one line:

- **Next** and the next waypoint's system, with a **copy** button that puts it on your clipboard
  again;
- where it is in the route ("4 of 10");
- what is there, one box each: "neutron boost", "fuel", an engineer or a station;
- on the right, **To** and the route's last system, and how far is left. A route plotted in
  astromech or in the galaxy map says **jumps left**. A route that does not know its jumps (an
  import, an engineer trip, a search result's stop) says **stops left** instead, and so does a
  plotted route once you add a stop to it. Click it to open the sidebar.

When astromech could not write the next waypoint to the clipboard, a red **!** says why, with
**Try again**, which copies it again. An orange **!** and a few words say when to act, one at a
time:

- **Off route** when you are in neither the waypoint you last reached nor the next one, on a route
  where they are one jump apart (an exact route, or one plotted in the galaxy map). Between the
  stops of a neutron route or an engineer trip you are usually somewhere else, so it does not say
  it there.
- **Refuel before the next jump** while you are in a waypoint marked fuel. astromech does not read
  your tank, so it says this until you jump on, even after you have scooped.

A finished route says **Route finished**. When the route you were following has ended and
another one is paused, the strip shows it with **Resume**.

### In the sidebar

The sidebar's title is where you plot: **Sol to Maia**, from your current system to the route's
destination ([Plot a route](#plot-a-route)). Under it are the plotter and how it is worked out
(hover over each for its name), **?** and **⋯**, then where you are in the route and how far is
left, with **Replot from here**. A route that wasn't plotted in astromech also says **Following**
and its name above the title. Then the route as a timeline from top to bottom, which scrolls on
its own:

- Each stop is drawn as its star's type: a plain disc for a star you can scoop, and its own
  icons for a neutron star, a white dwarf, a brown dwarf, any other star you can't scoop, and a
  dashed circle for a star astromech knows nothing about. Hover over an icon for what it is and
  whether you can refuel there. A long name is cut short; hover over it for the whole name.
  Stops behind you are dimmed.
- The **next stop** is raised: a larger name, in full, **Next stop** and how many jumps away it is, where
  that is known. Its copy button puts it on your clipboard again, and turns to a check for a
  moment when it worked. If the clipboard could not be written, a red **!** says why, with
  **Try again**.
- Every other stop has a copy button too, and **Make next** when you hover over it or tab to it:
  it makes that stop, ahead or behind, the next one and puts it on your clipboard. A route
  plotted in the galaxy map has no Make next, since the game has the route plotted.
- A stop's notes ("fuel", "neutron boost", an engineer) sit on a second line. Stops in inhabited
  systems have a line with the allegiance, security and the controlling faction's state; hover
  over it for the government, population and the faction. astromech looks these up on Spansh
  once per stop while the sidebar is shown, so it needs internet; without it the line is left out.
- **The leg you are flying** (the jumps to the next stop) opens out one row a jump, each with
  its star's icon and type, once the game lists the jumps: when you plot the leg in the galaxy
  map, or on an exact route, which lists every jump. Your row is marked with a map pin and
  **You are here**. Until then the leg shows its jump count and says the stars appear once it is
  plotted in the galaxy map. A neutron plotter only gives a count for each leg.
- **A leg ahead** shows the stars it passes where the route lists its jumps, and its jump count
  where it doesn't. An orange **!** *No scoopable star for N jumps* warns of a leg where every
  jump is listed and none of the stars can be scooped. A leg with a star astromech doesn't know,
  or a jump it doesn't list, never says this, since there may be somewhere to scoop.
- **Paused** with **Resume** above it when another route took over from one you had not finished ([One route at a time](#one-route-at-a-time)).

Skipping a stop and going back one are voice commands ([Voice commands](#voice-commands)); in
the sidebar, Make next does both.

The **⋯** button at the end of the title has **Import a route…** ([Import a route](#import-a-route)),
**Open on Spansh** (the destination's page on Spansh's site) and **Clear route**. The **?** next
to it says how to use the route in the galaxy map ([Paste into the galaxy map](#paste-into-the-galaxy-map)).

A route comes from:

- **Find or plot** in the header: Plot, Add stop or Set destination on a system ([Plot a route](#plot-a-route));
- the galaxy map, when you plot a route there ([Routes plotted in the galaxy map](#routes-plotted-in-the-galaxy-map));
- **Follow** on the engineer trip ([Engineering](engineering.md));
- the two buttons at the end of every search result (Services, Outfitting, Shipyard, Trade,
  Exploration, Colonisation, Powerplay targets and the material sites): see
  [From a search result](#from-a-search-result);
- the sidebar's title, which plots, its **⋯** menu's **Import a route…**, and the no-route
  rail's import button.

### From a search result

Each result has two buttons for its system. Hover over one to see what it does.

- **Add stop** (a route with a plus) makes the result's system the **next stop** of the route
  you are following and puts it on your clipboard. The rest of the route stays: when you
  arrive, the route carries on to the stop that was next before. If the result is in the same
  system as the next stop, or the stop you have just reached, it joins that stop instead of
  adding another. With no route, a finished one, or a route plotted in the galaxy map, it starts
  a route with that one stop.
- **Set destination** (a flag) makes the result's system the whole route: one stop, on your
  clipboard. The route it replaces is paused, not lost: the line under the results says
  *Replaced* and its name, with **Resume**.

Either way, the stop is labelled with the station or what was found there. If you are already
in that system, the stop counts as reached: Add stop leaves the route's next stop as it was,
and a new one-stop route is finished straight away with nothing copied.

### One route at a time

astromech follows one route at a time. Setting a new one (**Set destination**, **Follow** on
the engineer trip, **Plot and follow**, **Plot route** and **Replot from here** in the route sidebar, **Follow this
route** for an import) **pauses** the
route it replaces, if that route is not finished. The line under the button says *Replaced*
and the route's name, with **Resume**, and the sidebar shows it as **Paused** with
**Resume**. Resume follows it again and puts its next waypoint on your clipboard; the route
you set instead is dropped. Only one route is paused at a time: pausing another replaces it.
A route plotted in the galaxy map is never paused (the game still has it), so setting a route
over one keeps the route already paused. **Clear route** clears a paused one too.

astromech keeps the routes while Elite or the window is closed, and after a restart. You can set
a route with Elite closed.

## Following a route

When you set a route, its first stop goes on the clipboard. If you are already in that system,
the route starts at the stop after it. Two stops in the same system in a row (two engineers in
one system, a road-to-riches list with a row per body) are one stop.

When you arrive in the next waypoint (a jump, a carrier jump, or logging in there), or in a
later one (skipping the ones in between), the route moves on, the next waypoint goes on the clipboard and astromech says *"Next waypoint. Deciat."*
If the clipboard could not be written it adds *"Not copied."* At the last stop it says
*"Final waypoint reached. Route complete."* The line also shows as a toast in the window. For a
route that was not plotted in the galaxy map, an
[in-flight corner popup](callouts.md#in-flight-corner-popups) also shows the next stop in the
top right of the game's screen (if turned on in [Settings](settings.md#callouts)). Jumping somewhere
that is not on the route changes nothing.

The clipboard is written only when the route changes like this, or when you ask, never on a
timer, so it does not fight you for the clipboard.

This is the `route_follow` [callout](callouts.md#route-follower). Like other callouts it is not
spoken in a fight or while docking (the clipboard, the toast and the corner card still happen), and
`[callouts.route_follow] enabled = false` turns following off: jumps then do not move the route
or write the clipboard.

**At startup**, astromech reads the journal to catch up on where you are. That catch-up only
updates where you are: it never moves the route, writes the clipboard or speaks. The same goes
for an old journal that a backup or sync tool rewrites.

## Paste into the galaxy map

Open the galaxy map, select its search box, then say **"paste"** or press your **paste button**.
astromech sends Ctrl+V, waits half a second, then Enter to run the search. Then plot the route as
usual.

- It works only while the galaxy map is open. Anywhere else it says *"Open the galaxy map and
  select its search box first."* and presses nothing, because V or Enter may be bound to
  something on your ship.
- It checks again before Enter. If the map closed after Ctrl+V, Enter is not sent: *"Galaxy map
  closed. Search not sent."*
- It goes through the same safety checks as other key presses (the kill switch, Elite being the
  active window, and a repeat within 3 seconds being refused). See
  [Voice](voice.md#what-it-checks-before-it-acts).
- When it worked: *"Pasted."*

The paste button is any button on any device, set in `astromech.toml`:

```toml
[controls]
paste = { device = "231D3201", key = "Joy_12" }
```

Pick a button Elite does not use: Elite still sees the press, so its own binding would fire too.
The [Key tester](controls.md#key-tester) shows a button's device and key names. There is no
row for it in Settings yet; restart astromech after editing the file.

## Voice commands

| You say | You hear |
|---|---|
| "next waypoint", "copy next waypoint", "copy waypoint", "what's the next waypoint", "where's the next waypoint" | Copies it again. *"Next waypoint. Deciat. For Felicity Farseer. 3 waypoints left."* |
| "skip waypoint", "skip this waypoint", "skip to the next waypoint" | Skips one and copies the one after. *"Next waypoint. Kuk."* |
| "previous waypoint", "back one waypoint", "go back a waypoint" | Goes back one and copies it. |
| "clear route", "clear the route", "end route", "stop following the route" | *"Route cleared."* |
| "paste", "paste it", "paste system", "paste waypoint", "paste system name" | See [Paste into the galaxy map](#paste-into-the-galaxy-map). |

With no route set: *"No route to follow. Plot one in the app."* (*"No route to clear."*
for "clear route"). Past the last stop: *"Route complete."*

"Plot route to ..." by voice is not built: astromech says *"Plotting is not available.
Plot in the app, then paste."*

## Routes plotted in the galaxy map

When you plot a route in the galaxy map, astromech reads it from the game (`NavRoute.json`):

- **A leg of the route you are following.** If it ends at the next waypoint, or one further on,
  nothing changes. This is how you fly a neutron route: paste the next neutron star, plot to it,
  and astromech keeps the neutron route.
- **Anything else** becomes the route astromech follows, named "Route to" its destination, with
  every jump as a waypoint. It moves on as you jump, but astromech says nothing and copies
  nothing: the game already has the route plotted and shows the next jump. The copy button and
  the voice commands still copy when you use them.
- **A detour.** If you were following a route of your own (a neutron route, say) and it isn't
  finished, it is **paused**, not lost. The sidebar shows it with **Resume**, which follows it
  again and puts its next waypoint on your clipboard. Plotting in the galaxy map to one of its
  waypoints ahead resumes it too, with nothing copied (you have just plotted it).
- **Clearing the route in the galaxy map** stops following a route that came from the galaxy
  map. A route of your own stays: clearing a leg, or arriving at the end of one, doesn't end it.

Only plots made while astromech is running count: the route already plotted when astromech
starts is not picked up. With `[callouts.route_follow] enabled = false`, galaxy-map routes are
not followed either. Setting a new route in astromech pauses the one it replaces, as above.

## Plot a route

Type a system into **Find or plot** in the header, on any page (**Ctrl+K** puts the cursor
there). Suggestions come from Spansh as you type, listed with any pages and finders that match;
pick one with the arrow keys and Enter, a click or its **Plot** button. A panel opens under the
box: check the **Plotter** and **Worked out** dropdowns and press **Plot and follow**, or press
Enter again. astromech plots a
route from your current system for the ship you are flying and follows it straight away: the
first jump is next and on your clipboard. **Show the route** opens the route sidebar. The panel
also has the system's **Spansh** and **Inara** pages. Escape or a click elsewhere closes it.

In the **route sidebar**, the title does the same: click the destination after "to", type a system
(Spansh suggests names) and press Enter or **Plot route**. When the box names the route's own
destination, the button is **Replot from here**: it plots the route again from where you are now,
with the dropdowns as they are, for example after a detour or a ship change. Escape puts the
route's destination back in the box. While a route is being plotted the button says
**Plotting…**; a failed plot shows why, with **Try again**.

The panel and the sidebar share one setup: change the plotter in one and the other shows it.
The sidebar shows what the route you follow was plotted with.

- **Plotter: Neutron** boosts from neutron stars on the way. The waypoints are the neutron stars and the
  destination: plot each leg in the galaxy map. With the [neutron star file](#the-neutron-star-file)
  downloaded, astromech works the route out on this PC in a second or two: **Worked out: On
  this PC**. Without it, or with **Worked out: By Spansh** picked, Spansh plots it, and
  **Efficiency** (under Worked out) (1 to 100, 60 by default) is how far Spansh may stray from the
  straight line to use neutron stars. Routes plotted on this PC have no such setting: they take
  the fewest jumps astromech can find.
- **Plotter: Exact** has every jump as a waypoint, always worked out by Spansh, for your frame shift drive, fuel
  tank and mass. Waypoints marked **fuel** are where to scoop. **Refuel at every scoopable star**
  (under Plotter, on by default) tops up whenever it can; turn it off to stop only where the tank needs it.

Routes always start from your current system, as the journal last reported it. Above the
button is the jump range used: your ship's range with a full tank and the cargo aboard now,
worked out from its last loadout in the journal, engineering and a Guardian FSD booster
included. It updates within a few seconds when you swap ships or your cargo changes. If some
modules are not known, it says the range may be off. In the sidebar, when your range now
differs from the range the route was plotted at, a line says both: *Your range is 48.21 ly now;
this route was plotted at 41.90.* Replot from here plots at the range you have now. Both plotters use your drive's own neutron
boost: six times the range with the size 8 Mk II supercharge-optimised drive, four times with any
other.

When it is done, the panel says how many jumps, how far, how many neutron boosts and refuel
stops, the jump range the route was plotted at, and where it was plotted: **on this PC** or **by
Spansh**. A long route plotted on this PC may say **near the fewest jumps**: see the limits
below. If the neutron star file is there but can't be read, Spansh plots the route instead and
the panel says why; press Download to replace the file. "Next waypoint" by voice adds what to do
there: *"Next waypoint. Hyades Sector DB-W b2-6. For fuel."*

It needs:

- internet, for Spansh: exact routes, and neutron routes until the neutron star file is
  downloaded. Spansh can take a minute. You can close the panel; the route is still followed when
  it is done. One route is plotted at a time.
- your current system, from the game's journal: log in to Elite at least once on this PC.
- for a neutron route on this PC, internet only to find a destination that isn't on
  astromech's star map ([Places](places.md#jumps-and-distance)) yet: it asks Spansh where the
  system is.
- a ship flown since the journal began, so its loadout is there.
- a fuel scoop. Exact routes plan their refuel stops by scooping, and astromech does not check
  that the ship has one.

Limits:

- No FSD injections, via systems or fuel reserve. Exact routes always use neutron boosts.
- Neutron routes do not plan fuel.
- Neutron routes plotted on this PC count the normal jumps between neutron stars from the
  distance. They don't check that there are stars to jump to in sparse space, between the arms
  and at the galaxy's edge, so a leg there may take more jumps than the page says, or need a
  detour.
- A short route plotted on this PC has the fewest jumps possible with the known neutron stars.
  On a long route the search stops at a good route instead of trying every one: it is near the
  fewest jumps (a few more on a route across the galaxy), and the panel says so.
- A misspelled system gives "Spansh does not know a system called ..." for a route plotted on
  this PC, and "Spansh turned the request down" with Spansh's reason, such as "Unable to find
  route" or "Could not find finishing system", for one Spansh plots.

### The neutron star file

Under **Worked out**, in the route sidebar and in the plot panel, is the **neutron star file**: a list of every known neutron
star (about 5 million), built from Spansh's neutron star data, for plotting neutron routes on
this PC instead of on Spansh. Until it is downloaded, Spansh plots neutron routes and **On this PC** can't be picked.

- **Download** fetches it once: about 71 MB, unpacked to about 184 MB as `neutron.bin` in
  astromech's data folder (the folder that holds `galaxy.db`; `data_dir` in `astromech.toml`
  moves it). The panel shows how much has come in. Nothing is downloaded until you press it.
- The download is checked against the published checksum before it is used. If it fails, is
  damaged or is interrupted, the file you had (or none) stays as it was. Press Download again.
- Once it is there, the panel shows how many neutron stars it lists and the date it was built.
  **Check for a newer file** asks whether a different file has been published since. If one
  has, **Download the newer file** replaces yours.
- It needs internet only for the download and the check. The file is rebuilt by hand now and
  then, not with every astromech update.
- astromech reads the file when it plots its first neutron route, or when a download finishes,
  and keeps it in memory (about 80 MB) while the window is open. A newer file you download is
  used from the next route.

## Import a route

**Import a route…** in the route sidebar's **⋯** menu, or the import button on the no-route rail or in the strip's **No route**, opens a dialog for a pasted list. Paste a Spansh CSV export (neutron, road to riches, fleet
carrier or any other: astromech reads its "System Name" column) or one system name per line,
give it a name if you like, and press **Follow this route**. If the list can't be read, the dialog says why and keeps what
you pasted; **Cancel** or Escape closes it. Where the export has a "Jumps"
column (neutron, road to riches and others), the route strip counts the jumps left instead of
the stops.

## Other routes in astromech

- The game's own route (`NavRoute.json`) is followed as described in
  [Routes plotted in the galaxy map](#routes-plotted-in-the-galaxy-map), and read for
  [callouts](callouts.md#fuel-and-route) when you plot one: the jump count and distance, white dwarfs and neutron stars on
  it, fuel gaps and the next scoopable star. "Jumps left" and "next system" are
  [voice commands](voice-commands.md#questions-about-your-ship).
- [Trade, Route](trade.md#route) finds a profitable trade route with Spansh. It does not plot a
  flight route.
- Every list of "nearest" places counts jumps along the known star map at your ship's range:
  [Places](places.md#jumps-and-distance).

## Limits

- You still select the search box and plot each leg in the galaxy map. astromech does not drive
  the galaxy map for you.
- Paste is refused on foot: the game does not report the galaxy map there.
- If the search box is not selected, V and Enter go to the galaxy map itself and may do what
  they are bound to there.
- The check before Enter sees the map close only once the game reports it, which can take about
  a second, longer than the half-second wait. A map closed in that moment can still get Enter.
- A synthetic Ctrl+V, and Enter leaving the search box, are not yet confirmed in the real game
  (flat screen or VR).
