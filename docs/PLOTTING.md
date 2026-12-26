# Plotting and routes

Elite has no API for setting a destination. Every tool that "auto-plots" either puts the system
name on the clipboard or drives the galaxy map with simulated keys. The galaxy-map search is
the one text field a player has to fill in mid-flight, and **you can't type in VR**. That is the
problem this solves. astromech does it in two layers:

1. **Clipboard (built).** astromech follows a route. The next waypoint is always on the
   clipboard, and "paste" (spoken, or a HOTAS button) puts it into the search box. You still
   select the search box and plot the route yourself. The route can be plotted in the app's top bar for
   the current ship: neutron routes on this PC from the neutron star file (Spansh's neutron
   plotter until it is downloaded), exact routes by Spansh. A route plotted in the galaxy map is
   followed too.
2. **Plotting macro (designed, not built; off by default when it is).** astromech opens the map,
   searches, plots, and checks `NavRoute.json` to see whether it worked.

Research sources (read 15 Oct 2026): COVAS:NEXT `Plotter.py`, Directive 47 (d47)
`NavigationCapability.cs` + `RoutePlotWatch.cs` + `docs/capabilities/navigation.md`, EliteIntel
`RoutePlotter.java`, EDAPGui `EDGalaxyMap.py`, EDMC SpanshRouter, Auto_Neutron, CATS.
[REPORT.md §6](REPORT.md) has the 8 Oct survey.

## Layer 1: follow a route, paste the next waypoint

| Piece | Where |
|---|---|
| Route model, Spansh CSV / plain-list import, the one active route saved to `<data>/route.json` | `crates/astromech-core/src/route.rs` |
| Clipboard write (CF_UNICODETEXT) | `crates/astromech-core/src/clipboard.rs` |
| Follower: the callout rule `route_follow`, on live `FSDJump`, `CarrierJump` and `Location` only, so a replayed journal (the startup catch-up, an old journal a backup tool touched) never moves the route or writes the clipboard; it only updates where the commander is. Its line is spoken through the callout queue (after push-to-talk, quiet in combat and docking) and shown as a toast; `[callouts.route_follow] enabled = false` turns following off (the route then doesn't move, but where the commander is still updates, through the engine's `while_off`) | `astromech_announce::route_follow`; the core's `Desk` is its `Follower` |
| Paste: Ctrl+V, 500 ms, Enter. **Only while `GuiFocus == 6`** (galaxy map), checked before Ctrl+V and again before Enter (if the map closed, Enter is not sent), through the policy layer | `Runner::paste` |
| Paste button: `controls.paste = { device, key }`, read with the same Raw Input listener as push-to-talk | `controls.rs`, `config.rs` |
| Voice: "next waypoint", "skip waypoint", "previous waypoint", "clear route", "paste" | `astromech-intent` MVP grammar, `Assistant::route_command` |
| Galaxy-map routes: a live new `NavRoute.json` (the engine's `Input::Route`) and a live `NavRouteClear` go to the same rule, which hands them to the follower (`Follower::plotted`, `cleared`) | `astromech_announce::route_follow`, `Desk::plotted`, `Desk::cleared_in_game` |
| Control API: `route`, `route_set`, `route_add` (`{system, label, source}`), `route_skip`, `route_back`, `route_go` (`{index, system}`: the Route page's Make next; refused if that stop is no longer there), `route_clear`, `route_copy`, `route_resume`, `route_details` (looks up the stops on Spansh once, then the view) | `Core::route_cmd`, `Core::route_go`, `Core::route_details`; `window` commands in the registry, so the window may send them |
| UI: the top bar's **Find or plot** box (every page: Plot, Add stop and Set destination on a system); the route chip in the top bar on every page, and the route drawer it opens, with Resume for a paused route; **Follow trip** on a loadout's quest on Now; **Add stop** and **Set destination** on every search-kit result; "Replaced *name*" with Resume under each of them and the plot panel | `app/src/modules/route` (`PlotBar.svelte`, `Plot.svelte`, `Chip.svelte`, `Drawer.svelte`, `Title.svelte`, `Timeline.svelte`), `lib/route.ts`, `lib/ui/SearchKit.svelte`, `lib/ui/FollowNote.svelte` |

Behaviour:

- The core owns the route, not a session. It can be set from the window while Elite is closed
  and survives restarts.
- Setting a route copies its first stop straight away. If you are already in that system, the
  route starts at the stop after it. Being in a *later* stop at that moment doesn't skip
  anything.
- A route is never replaced silently (decision astromech-bi94). `route_set` (Set destination,
  the engineer trip, an import, the plotter) **parks** the route it replaces when that is an
  unfinished route of our own, in place of an older parked one; `route_resume` brings it back.
  A finished route or a galaxy-map route is not parked, and then a route already parked stays.
- `route_add` (Add stop) makes the stop the **next** waypoint of the route followed and copies
  it. In the same system as the next waypoint, or as the one just passed, it merges with that
  one (labels joined, as `Route::new` merges neighbours) and that one is next. In the system the
  commander is in, it counts as reached, as a new route's first stop does. With no route of
  our own to add to (none, a finished one, or a galaxy-map route) it follows the stop as a
  one-stop route named after its system, as `route_set` would. Leg-aware insertion (the least
  detour) comes with Find along route (astromech-wla4).
- Arriving in the next waypoint, or a later one (stops skipped), moves the route on, copies the
  next system and says *"Next waypoint. Deciat."* (*"Not copied."* after it if the clipboard
  write failed). The last one says *"Final waypoint reached. Route complete."* Catching up on
  the journal replayed at start is silent. "Next waypoint" by voice copies it again and adds what
  is there and how many are left: *"Next waypoint. Deciat. For Felicity Farseer. 3 waypoints
  left."* The lines follow the callout copy guide (V1-DESIGN §6.5); the system name is a sentence
  of its own, which the word budget does not count, because a procedural name alone can outrun
  a callout's budget; the label follows in a sentence of its own.
- A route plotted in the galaxy map (live only, so the route file read at startup is never
  taken up) is a **leg** when it ends at a waypoint ahead on the route followed: nothing changes.
  That is how a Spansh neutron route is flown, leg by leg to each neutron star. Any other plot
  becomes the route (source `galaxy map`, its jumps after the current system as waypoints), which
  moves on silently and never writes the clipboard: the game has it plotted and its HUD shows the
  next jump. An unfinished route of our own that it replaces is **parked** (saved in
  `route.json` with the route): `route_resume` brings it back and copies its next waypoint, and a
  galaxy-map plot to a waypoint ahead on it resumes it without a copy. A second detour replaces
  the galaxy-map route and keeps the parked one. `NavRouteClear` drops only a galaxy-map route
  (clearing a leg, or arriving at its end, leaves our route alone). The game rewrites
  `NavRoute.json` empty on a clear, and that empty file (after one with hops) is the clear the
  follower goes by, so plots and clears keep the file's order whichever of it and the journal is
  read first; a `NavRouteClear` line read while the file still has hops is ignored. `route_clear`
  drops a parked route. With `route_follow` off, galaxy-map routes are not followed.
  The game's route repeated (the engine skips a `NavRoute.json` equal to the last one) is not news.
- Consecutive stops in the same system are merged, which covers two engineers in one system and
  road-to-riches rows (one per body).
- A waypoint may carry `jumps`, the jumps from the waypoint before: the plotters record each
  stop's (`astromech_galaxy::plot::Stop`: 1 a stop on an exact route, the leg's on a neutron
  route) and a galaxy-map route has 1 for each. The view's `jumps_left` adds up the waypoints
  still to reach, and is `null` when one of them has none (an import, an engineer trip, a
  lookup's stop), so the route chip and drawer say "N stops left" instead. Add stop clears the jumps of
  the stop after the one it inserts, whose leg now starts at the new stop. `route.json` from
  before the field loads as it did, with no jump counts.
- A waypoint may also carry the leg's light years, its star's class, the plotter's scoopable and
  neutron flags, and the leg's jumps as the plotter listed them; the view's `stops` is the Route
  page's timeline built from them and from the galaxy map's route for the leg being flown.
  What each source gives is in docs/ARCHITECTURE.md (Route data for the timeline) and on
  `StopView`.
- The clipboard is written only on these events, never on a timer, so it doesn't fight you for
  the clipboard.

### Plotters

**Find or plot → Plot** (the header box, on a system) plots a neutron or exact route from the commander's system (there
is no other start: `Ask` has no `from`, and no known system is an error) for the current ship and
hands it to the follower (`route_set`), so it is followed the same way as any other route.
`astromech_galaxy::plot::plot_route` picks the plotter: a neutron route is plotted on this PC
when the neutron star file is in the data folder and loads, else by Spansh's `/api/route`; a
file that won't load falls back to Spansh and the result's `fallback` says why. Exact routes
always come from Spansh. `Ask::engine` `spansh` asks Spansh even with the file there, and
`Ask::range` plots a neutron route for that range instead of the ship's (`route_replot` sends
both from the route's plot settings).

| Piece | Where |
|---|---|
| The ship: the FSD (optimal mass and max fuel per jump with engineering, base fuel multiplier and power), base mass (hull and modules plus the reservoir, no main-tank fuel), tank, reservoir, Guardian booster and neutron boost (×6 for the size 8 Mk II drive, ×4 for any other, as on Spansh's site) from the latest `Loadout`; range with a full tank and the cargo aboard | `astromech_ship::Fsd` (`ShipStats::fsd`), `astromech_galaxy::plot::Ship::current` |
| Requests and results: neutron `/api/route` (range, efficiency, `supercharge_multiplier`), exact `/api/generic/route` (the FSD numbers as a form, see below); both are jobs polled at `/api/results/{job}` | `astromech_data::spansh` (`NeutronRoute`, `ExactRoute`, `spansh_*_wait`) |
| Plotting: one call that submits, polls until done and returns the stops with labels (`neutron boost`, `fuel`) and totals | `astromech_galaxy::plot::plot` |
| Local neutron routes: the search over the neutron star file (A*, then a guided A* for long routes), the stops' names from disk; `local`, `fewest` on the result | `astromech_galaxy::neutron_plot` (`route`, `plot`) |
| The neutron star file: reader, download from the `neutron` pre-release, and `Kept`, which the shell holds: loaded on the first local plot or after a download (0.1–0.2 s, about 80 MB), kept, and loaded again when the file on disk is no longer the one loaded | `astromech_galaxy::neutron` |
| Start and destination for a local route: the start is always the commander's journal position; the destination comes from `Galaxy::locate` (the local star map, then Spansh's system-name autocomplete, the only network a local route needs) | `astromech_galaxy::plot::plot_route` |
| The window: `route_plot_ship` (range and ship for the page), `route_plot` (plots on a blocking worker in the shell, one at a time, then `route_set` on the core, with the plot settings), `route_replot` (plots the route followed again from the commander's system with its settings), `neutron_file`, `neutron_download`, `neutron_check` | `crates/astromech-app/src/main.rs`; the window's one plot setup (plotter, engine, efficiency, refuel, the ship and the file's status) in `app/src/lib/plot.svelte.ts`, shown by `app/src/modules/route/PlotSetup.svelte` in the top bar's panel (`PlotBar.svelte`, `Plot.svelte`) and the route drawer's title (`Title.svelte`), with `NeutronFile.svelte` under Worked out |

The core's pipeline thread is not involved: the shell plots and only the finished route reaches
the core, through the control API. A route plotted while the window is left still gets followed.

**The local neutron plotter** (astromech-1842) models a route as neutron stars plus the
destination; a jump from a neutron star reaches k·R (k 4, or 6 for the Mk II drive; R the
full-tank range with the cargo aboard), then normal jumps of R cover the rest of the leg. It
minimises jumps, then stops, so it has no efficiency setting; the page shows Efficiency only
when Spansh will plot. The result line says "Plotted on this PC" or "Plotted by Spansh". Its
limits:

- No fuel planning, and the normal jumps between neutron stars are counted from the distance:
  sparse gaps aren't checked against real stars (estimated, not verified).
- No via systems, white-dwarf boosts or FSD injections.
- Short routes are proven fewest in the model; long ones come from the guided search and are
  near the fewest (measured 2–4 jumps over on Sol to Colonia), and the page says "near the fewest
  jumps" (`Plotted::fewest` false). Timings and the comparison with Spansh are in the
  `neutron_plot` module docs.
- Spansh counts the normal jumps after a boost more cautiously, so its own totals for the same
  route are higher.

**The exact plotter's input** (read from spansh.co.uk's exact-plotter page and checked against
the live API on 17 Oct 2026): Spansh's site doesn't send the ship build for the plotter to read.
It works out the numbers in the browser from a journal `Loadout` (its "SLEF" import) or a
Coriolis build and posts them as a form: `fuel_power`, `fuel_multiplier`, `optimal_mass`,
`max_fuel_per_jump`, `base_mass`, `tank_size`, `internal_tank_size`, `range_boost`, `cargo`,
`source`, `destination` (names work as well as id64s) and option flags. `ship_build` is
optional. `base_mass` is `UnladenMass` plus the reservoir: Spansh adds the main-tank fuel jump by
jump. The recorded job (`crates/astromech-data/tests/fixtures/spansh-exact-*.json`) confirms
the fuel maths: 38.29 ly from Sol used 4.52 t, as the formula gives for that mass. astromech
leaves FSD injections, already-supercharged drives, skipping secondary stars and a fuel reserve
at the site's defaults (off).

Ctrl+V in the search box works: it's how players enter long procedural names on a flat screen
(confirmed by the maintainer, 15 Oct 2026). VR uses the same search box, so we assume it works
there too.

### Still to verify in the real game ⚠

- A synthetic Ctrl+V (SendInput scancodes) behaves like a real one, and it works in VR.
- Whether Enter after the paste runs the search and leaves the box. `PASTE_SETTLE` is 500 ms.
  d47 waits 1.5 s and then steps into the results.
- What V or Enter do if the search box is *not* selected while the galaxy map is open (any
  galaxy-map binding on those keys fires). The health check warns about galaxy-map binds on
  `Key_V` or `Key_Enter` ("Clashes with route paste"); it does not look at the Interface (`UI_*`)
  actions, and whether the map reacts to those with the box unfocused is not known.
- The second `GuiFocus` check before Enter sees the map close only once Status.json says so;
  the game writes it up to about a second after a change (S5), longer than `PASTE_SETTLE`.
- On foot, Status.json has no `GuiFocus` (EliteIntel), so paste is refused on foot. The journal's
  `Music: GalaxyMap` could be used instead.

## Layer 2: the plotting macro (next)

Off by default, behind its own setting, as d47 and EliteIntel do it. Every source has converged
on this sequence; each step is there because of a failure someone saw:

| # | Step | Why |
|---|---|---|
| 0 | Clipboard first, always (layer 1) | A failed macro still leaves something to paste |
| 1 | Say the system name before the map opens | Catches a misheard name 5 s earlier; tells a VR player why the map is moving |
| 2 | If the map is open, close it with **the map key** and wait for `GuiFocus != 6` | An open map's cursor focus is unknown. `UI_Back` doesn't close the galaxy map. The key is a toggle, so pressing it on a stale reading closes the map you wanted (EliteIntel) |
| 3 | `GalaxyMapOpen`, **wait for `GuiFocus == 6`** (≤ 15 s), settle ≈ 1 s | Maps take 2 s or more on slow PCs. If it never opens, send nothing: the remaining keys would fly the ship |
| 4 | `UI_Up`, `UI_Select` | Reaches the search box |
| 5 | Ctrl+V, wait ≈ 1.5 s, **raw Return** (not a UI binding) | The box keeps keyboard focus, so a UI key typed into it is a letter (d47 typed an "S") |
| 6 | `UI_Down` + `UI_Select` (first result), or `UI_Right` to `>|` + `UI_Select` | Selects the system |
| 7 | Move focus back to the map: camera nudge right then left, 30 ms each (d47), or `CamZoomIn` (EDAP, COVAS) | Otherwise Select does nothing on the selector |
| 8 | **Hold** `UI_Select` 0.75–1.2 s | A tap opens the system; a hold plots |
| 9 | Verify: `NavRoute.json` written *after* step 2 and its last `StarSystem` equals the target. Timeout 6 s, or 3 s + 1 s per 1,000 ly | Three outcomes: plotted, assume it failed, can't tell. One retry (d47). EDAP steps to the next search result when the route ends at the wrong system |
| 10 | Close with the map key, and say so if it is still open | |

Preconditions to check before offering it (the binds health check already has most of this):
all keys bound on the keyboard (Elite's default keyboard preset leaves the galaxy map
**unbound**); no `UI_Up`/`UI_Right` clash with `CamTranslateForward`/`CamTranslateRight` (the WASD
plotter-breaker); no HOTAS axis bound to UI navigation (phantom `UI_Left`, EliteIntel 2026-09).
Limits: systems only (the search can't find stations or bodies), and routes of 20,000 ly at most.

Building blocks already here: `GuiFocus` waits in `StateHub`, `NavRoute.json` parsing, the
policy ticket (kill switch cancels mid-macro), the paste action. Missing: a multi-step sequence
runner with waits on state (EliteIntel's `WAIT_UNTIL`), a NavRoute "written after" watch, and an
input trace saved per attempt (d47's input trace) to tune timings on real machines.

**Not doing:** auto-plotting the next hop on arrival with no request from the player. That's a
grey area under the EULA (REPORT §5). A spoken "next" or a button press per hop keeps a human in
the loop.
