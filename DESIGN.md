---
name: astromech
description: The window beside Elite Dangerous, drawn in the game's own orange. Flat smoked charcoal, white data, orange where it matters, steel-blue for what is planned.
colors:
  orange: "#ff7100"
  orange-lit: "#ffa04a"
  orange-mid: "#d97a34"
  orange-dim: "#8a5834"
  on-orange: "#0c0d0f"
  plan: "#a6bbd1"
  plan-icon: "#6eaad4"
  plan-soft: "#6eaad421"
  plan-border: "#6eaad45c"
  cell: "#22242b"
  cell-hover: "#2a2d35"
  cell-empty: "#181a1f"
  hull: "#18191e"
  hull-raised: "#24262d"
  overlay: "#1b1c22"
  row-hover: "#1c1e24"
  seam: "#30333c"
  seam-lit: "#4a4e59"
  void: "#131418"
  white: "#f3f5f8"
  options-grey: "#dfe3ea"
  prose-grey: "#c2c7d0"
  label-grey: "#979eab"
  placeholder: "#8b92a0"
  grey-dim: "#6b7280"
  mark-off: "#4a4e59"
  red-low: "#e66b63"
  alarm-red: "#ff4b42"
typography:
  wordmark:
    fontFamily: "Saira Variable, Bahnschrift, Segoe UI, sans-serif"
    fontSize: "1.08rem"
    fontWeight: 600
    lineHeight: 1
    letterSpacing: "0.16em"
  title:
    fontFamily: "Saira Variable, Bahnschrift, Segoe UI, sans-serif"
    fontSize: "1.48rem"
    fontWeight: 500
    lineHeight: 1.2
    letterSpacing: "normal"
  value-xl:
    fontFamily: "Saira Variable, Bahnschrift, Segoe UI, sans-serif"
    fontSize: "1.82rem"
    fontWeight: 500
    lineHeight: 1
    letterSpacing: "normal"
    fontFeature: "\"tnum\" 1"
  value-l:
    fontFamily: "Saira Variable, Bahnschrift, Segoe UI, sans-serif"
    fontSize: "1.08rem"
    fontWeight: 600
    lineHeight: 1.2
    letterSpacing: "normal"
    fontFeature: "\"tnum\" 1"
  nav:
    fontFamily: "Saira Variable, Bahnschrift, Segoe UI, sans-serif"
    fontSize: "0.84rem"
    fontWeight: 500
    lineHeight: 1.2
    letterSpacing: "0.09em"
  section:
    fontFamily: "Saira Variable, Bahnschrift, Segoe UI, sans-serif"
    fontSize: "0.84rem"
    fontWeight: 600
    lineHeight: 1.2
    letterSpacing: "0.09em"
  name:
    fontFamily: "Saira Variable, Bahnschrift, Segoe UI, sans-serif"
    fontSize: "0.9rem"
    fontWeight: 500
    lineHeight: 1.3
    letterSpacing: "normal"
  body:
    fontFamily: "Saira Variable, Bahnschrift, Segoe UI, sans-serif"
    fontSize: "0.9rem"
    fontWeight: 400
    lineHeight: 1.5
    letterSpacing: "normal"
  figures:
    fontFamily: "Saira Variable, Bahnschrift, Segoe UI, sans-serif"
    fontSize: "0.9rem"
    fontWeight: 400
    lineHeight: 1.3
    letterSpacing: "normal"
    fontFeature: "\"tnum\" 1"
  cell:
    fontFamily: "Saira Variable, Bahnschrift, Segoe UI, sans-serif"
    fontSize: "0.9rem"
    fontWeight: 500
    lineHeight: 1.3
    letterSpacing: "normal"
  label:
    fontFamily: "Saira Variable, Bahnschrift, Segoe UI, sans-serif"
    fontSize: "0.84rem"
    fontWeight: 400
    lineHeight: 1.3
    letterSpacing: "normal"
  meta:
    fontFamily: "Saira Variable, Bahnschrift, Segoe UI, sans-serif"
    fontSize: "0.76rem"
    fontWeight: 400
    lineHeight: 1.2
    letterSpacing: "normal"
    fontFeature: "\"tnum\" 1"
  action:
    fontFamily: "Saira Variable, Bahnschrift, Segoe UI, sans-serif"
    fontSize: "0.84rem"
    fontWeight: 600
    lineHeight: 1
    letterSpacing: "0.09em"
rounded:
  none: "0px"
spacing:
  hair: "0.125rem"
  xs: "0.3rem"
  sm: "0.55rem"
  md: "0.85rem"
  lg: "1.15rem"
  pane: "1.45rem"
  xl: "1.8rem"
  gutter: "2.25rem"
  2xl: "2.5rem"
  3xl: "3.35rem"
components:
  button-primary:
    backgroundColor: "{colors.orange}"
    textColor: "{colors.on-orange}"
    typography: "{typography.action}"
    rounded: "{rounded.none}"
    padding: "0 1.15rem"
    height: "2.3rem"
  button-primary-disabled:
    backgroundColor: "{colors.cell-empty}"
    textColor: "{colors.orange-dim}"
    typography: "{typography.action}"
    rounded: "{rounded.none}"
    padding: "0 1.15rem"
    height: "2.3rem"
  button-secondary:
    textColor: "{colors.orange}"
    typography: "{typography.action}"
    padding: "0 0.55rem"
    height: "2.3rem"
  button-secondary-disabled:
    textColor: "{colors.orange-dim}"
    typography: "{typography.action}"
    padding: "0 0.55rem"
    height: "2.3rem"
  icon-button:
    textColor: "{colors.label-grey}"
    size: "1.75rem"
  icon-button-hover:
    textColor: "{colors.orange-lit}"
    size: "1.75rem"
  input:
    backgroundColor: "{colors.cell}"
    textColor: "{colors.options-grey}"
    typography: "{typography.cell}"
    rounded: "{rounded.none}"
    padding: "0 0.85rem"
    height: "2.3rem"
  input-hover:
    backgroundColor: "{colors.cell-hover}"
  dropdown:
    backgroundColor: "{colors.cell}"
    textColor: "{colors.options-grey}"
    typography: "{typography.cell}"
    rounded: "{rounded.none}"
    padding: "0 2.55rem 0 0.85rem"
    height: "2.3rem"
  choice:
    backgroundColor: "{colors.cell}"
    textColor: "{colors.prose-grey}"
    typography: "{typography.label}"
    padding: "0 0.85rem"
    height: "2.3rem"
  choice-on:
    backgroundColor: "{colors.cell}"
    textColor: "{colors.orange-lit}"
    typography: "{typography.label}"
    padding: "0 0.85rem"
    height: "2.3rem"
  binding-cell:
    backgroundColor: "{colors.cell}"
    textColor: "{colors.options-grey}"
    typography: "{typography.body}"
    padding: "0 0.85rem"
    height: "2.3rem"
  binding-cell-empty:
    backgroundColor: "{colors.cell-empty}"
    textColor: "{colors.orange-mid}"
    typography: "{typography.body}"
    padding: "0 0.85rem"
    height: "2.3rem"
  binding-cell-listening:
    backgroundColor: "{colors.orange}"
    textColor: "{colors.on-orange}"
    typography: "{typography.action}"
    padding: "0 0.85rem"
    height: "2.3rem"
  tab-top:
    textColor: "{colors.label-grey}"
    typography: "{typography.nav}"
    padding: "0 0.85rem"
    height: "3.7rem"
  tab-top-active:
    textColor: "{colors.white}"
    typography: "{typography.nav}"
    padding: "0 0.85rem"
    height: "3.7rem"
  sidebar:
    backgroundColor: "{colors.hull}"
    textColor: "{colors.prose-grey}"
    typography: "{typography.body}"
    padding: "1.8rem 1.15rem"
    width: "15.25rem"
  sidebar-entry:
    textColor: "{colors.prose-grey}"
    typography: "{typography.body}"
    padding: "0 0.85rem"
    height: "2.5rem"
  sidebar-entry-active:
    textColor: "{colors.white}"
    typography: "{typography.name}"
    padding: "0 0.85rem"
    height: "2.5rem"
  toggle:
    backgroundColor: "{colors.cell}"
    textColor: "{colors.label-grey}"
    typography: "{typography.meta}"
    width: "4rem"
    height: "1.75rem"
  toggle-on:
    backgroundColor: "{colors.orange}"
    textColor: "{colors.on-orange}"
    typography: "{typography.meta}"
    width: "4rem"
    height: "1.75rem"
  badge:
    textColor: "{colors.label-grey}"
    typography: "{typography.label}"
    rounded: "{rounded.none}"
    padding: "0 0.3rem"
    height: "1.25rem"
  tile:
    textColor: "{colors.prose-grey}"
    rounded: "{rounded.none}"
    padding: "0.55rem 0.85rem"
  tile-unavailable:
    backgroundColor: "{colors.void}"
    textColor: "{colors.grey-dim}"
    padding: "0.55rem 0.85rem"
  tile-selected:
    backgroundColor: "{colors.hull-raised}"
    textColor: "{colors.white}"
    padding: "0.55rem 0.85rem"
  result-row:
    textColor: "{colors.prose-grey}"
    typography: "{typography.figures}"
    padding: "0 0.85rem"
    height: "3.6rem"
  result-row-hover:
    backgroundColor: "{colors.row-hover}"
  result-row-selected:
    backgroundColor: "{colors.hull-raised}"
    textColor: "{colors.white}"
  route-chip:
    backgroundColor: "{colors.cell}"
    textColor: "{colors.orange-lit}"
    typography: "{typography.label}"
    padding: "0 0.55rem"
    height: "2.3rem"
  route-drawer:
    backgroundColor: "{colors.overlay}"
    textColor: "{colors.prose-grey}"
    typography: "{typography.name}"
    padding: "0 1.45rem"
    width: "24rem"
  status-bar:
    backgroundColor: "{colors.hull}"
    textColor: "{colors.prose-grey}"
    typography: "{typography.label}"
    height: "2.2rem"
  popover:
    backgroundColor: "{colors.overlay}"
    textColor: "{colors.options-grey}"
    rounded: "{rounded.none}"
    padding: "0"
  drawer:
    backgroundColor: "{colors.overlay}"
    textColor: "{colors.prose-grey}"
    rounded: "{rounded.none}"
    padding: "1.45rem"
    width: "26rem"
  toast:
    backgroundColor: "{colors.overlay}"
    textColor: "{colors.options-grey}"
    typography: "{typography.label}"
    padding: "0.55rem 0.85rem"
  tip:
    backgroundColor: "{colors.overlay}"
    textColor: "{colors.options-grey}"
    typography: "{typography.label}"
    padding: "0.55rem 0.85rem"
---

# Design System: astromech

<!-- Target system (astromech-c4i0), revision 3: revised 25 Oct 2026 after Sumeet's review,
then 4 Nov 2026 with the changes the independent panel asked for (decision astromech-5p9c).
Tokens: app/src/design/tokens.css, mapped in Token map below. The pages moved to the orange
ramp and the caps rule with astromech-yxtz, to cells-mean-editable with astromech-dfvp, and to
the one face with astromech-dzwy, and to two tab rows with astromech-sllo. Mockups:
docs/design/design-system-*.png.
Revision 4, 12 Nov 2026 (astromech-b2k3): the Glow-up amendments Sumeet approved on 10 Nov
(decision astromech-ci0o, mission astromech-xajc; mockups in app/src/mockups/glow/ and
docs/design/glow-up-*.png, brought to main by astromech-n41x): page layouts in place of the width
caps, lifted entity names, brief state feedback, the star, body and station icons, collapsed
filters and the NOW tab. The rest of that list lands with its own
item, which writes it here: the height scale and the new orange values (astromech-k6pl), Tip
(astromech-sixj) and the status bar (astromech-q79q).
Revision 5, 17 Nov 2026 (astromech-n41x): what Sumeet approved at the increment 1 stop
(mission astromech-xajc, notes of 17 Nov), each first seen as a mockup on `spike/nav-rework`
at dea5f0bb, with the captures in docs/design/nav-spike/: orange means act and data is white
and grey, with the list of colours that carry a meaning; selection as a raised row; result
rows in two-line groups; Elite's own symbols; the route sidebar in the frame; the new top
tabs; text size in rem in place of the height zoom; input values Orange at 500. The app
catches up item by item (text size landed with astromech-b2cz; colours, selection and tiles
off Hull with astromech-3kf5), and until each lands the app differs from this document there: the lint
for raw colours and sizes (astromech-4wi1), the route sidebar and PLACES (astromech-uc7i),
the tabs (astromech-5a01), the hexagon component (astromech-7did). The grouped result rows and
demand colours landed with astromech-3ca6.
Revision 6, 25 Dec 2026 (astromech-r7l5): the look Sumeet settled on `spike/ui-overhaul`
(mission astromech-wrqb, its design.md): flat smoked charcoal in place of the brown surfaces,
values in white and grey inside cells, orange for what acts and what is installed, steel-blue
for what is planned, more space, Text size at 100 percent everywhere with steps from 90 to 130,
tips that wait, the toggle, opaque dropdowns, toasts, and an inspector drawer over the page's
right edge in place of the side panel. The primitives, tokens and drawer landed with it. The frame
followed with astromech-brjl: one row of domains in clusters, a sidebar with the open domain's
pages, the route as a chip that opens a drawer, and the live state in the status bar, in place of
two tab rows, the route strip and the docked route sidebar. With astromech-a652 the setup wizard went:
Settings sets everything in its own rows. Steel-blue came to Fleet with astromech-ez6p, and to Materials
and Stored Modules with astromech-12xl. Captures up to
revision 5 are in the old colours. -->

## Overview

**Creative North Star: "The Station Board"**

Everyone who opens this window plays Elite Dangerous, so they already read its design
language fluently. astromech borrows it on purpose: the orange of the station screens, the
filled cells of its Options screen, the white screen titles, the game's own symbols (the
engineer hexagon, the market's demand bars), the dim marks of things you cannot have. A
commander should feel they opened another panel of their ship, not a web app. Where we
depart from the game, we do it for a stated reason; those departures are listed in
[Deviations from the game](#deviations-from-the-game).

The reference is the Encoded Material Trader. Each tile has one big value (the count); the
name is smaller and the trade ratio is a corner mark. State is shown by brightness: a dim
tile is unavailable. Layout carries meaning: rows are categories, columns are grades, so
nothing needs a label. White appears only in the screen title and the heading of the section
you are in.

We follow that screen's thinking, not its density or its colour. It is too sparse for a
lookup window, so we keep its rules and fit more by removing levels, never by shrinking
text. It is also all orange, which in a window full of data means nothing ranks: "if
everything draws the eye, then nothing can" (Sumeet, 16 Nov 2026). So data is white and grey,
and orange is spent on what matters. The ground is a flat, matte, smoked charcoal, with no brown
in it: the brown surfaces of revisions 1 to 5 read as mud beside white data and took the
strength out of the orange. The test for any screen: can a commander find the main
value, the thing they can change, and the one thing that needs them, without reading?

**Key Characteristics:**

- Read-only data is white or grey, in three steps. Orange is for the value a list is ranked
  by, the one main value, what the commander can press, and what is live or installed.
- Steel-blue is for what is planned and not yet done, and for nothing else.
- Colour beyond that only where it carries a stated meaning, from
  [the list](#colours-that-carry-a-meaning).
- One main value per element, in the largest size.
- A selected row or tile is raised (Hull Raised) with lit text. The filled orange button is
  the one fill on a page; the frame has none.
- Hull is the frame's surface (the top bar, the sidebar, the status bar). Cells are what
  you can change; page tiles are outlines, major blocks framed panels.
- Details open in a drawer beside what they describe, over the page; the page keeps its full width.
- Red for hard errors; a duller red for a fact that rules a result out ("won't fit", "won't
  sell").
- Elite's own symbols where players know one: the engineer hexagon, star and station icons,
  the market's demand bars.
- One face (variable Saira), tabular figures, square corners, no shadow, no glow, and no
  motion beyond a brief confirmation that something worked.
- Text size is the commander's choice, 100 percent until they change it; a bigger window shows more, never bigger text.

### Principles

1. **Speak the game's language.** Use the game's own visual conventions unless there is a
   reason not to, and write the reason down. *Why:* every user already knows them; a familiar
   signal costs nothing to learn, a new one costs attention between jumps.
2. **One main value.** Name each element's one value (count, price, hotspots, next system)
   and give it the largest size. Everything else steps down at least one level in size or
   brightness. Its colour follows [Orange Means Act](#named-rules): Orange where it ranks a
   list or is the one main value of the page or panel, white or grey otherwise. *Why:* the
   trader screen is readable at a glance because the number is the only big thing on the tile.
3. **Brightness is state.** Within the greys and within the oranges, a brighter step ranks
   higher and a dim step is unavailable; a raised surface with lit text carries selection.
   *Why:* this is how the game does it, and it reads faster than words.
4. **Cells are controls.** A cell invites a click; read-only things sit on the
   window, in an outline, in a framed panel or on Hull Raised. *Why:* the 24 Oct audit found cells on
   read-only tiles, which made real controls look no different from facts.
5. **Layout carries meaning.** Grids encode two axes; lists line up in columns. *Why:* the
   eye runs down a column faster than it reads wrapped facts.
6. **Hierarchy, not density.** Fit more by removing levels (a row of tabs, a caps label, a box),
   never by going below the Meta size. *Why:* density without rank is what made the old result rows
   unreadable.
7. **Honest and plain.** Status and errors are plain words; an orange "!" when the commander
   should act, red when something failed. *Why:* the copy rules (docs/V1-DESIGN.md §6.5)
   already ask for plain words; colour only says how urgent they are.

### Fixed rules (from PRODUCT.md, binding)

- **The game's orange, cool greys, steel-blue for plans, and red.** No other hue: no green or
  theme, no colour customisation and no following the in-game HUD colour. Steel-blue means
  planned and nothing else. Red has two steps, alarm red for failures and a duller red for a
  fact that rules a result out; every other colour use is on
  [the list](#colours-that-carry-a-meaning). *Why:* PRODUCT.md; the window should look like the
  stock game every commander knows, greys are what the game's own Options screen uses for what
  is not orange, and a plan drawn in the orange of what is fitted looked done
  (astromech-59n6; settled as steel-blue in astromech-wrqb).
- **No Frontier assets.** No Frontier art, icons, fonts, audio, screenshots or game files.
  The face is OFL Saira; icons are drawn for astromech; ship hulls are CMDR Qohen Leth's
  cartoons and engineer marks CMDR Robert Phillips', from EDAssets, credited in NOTICE.md.
  Game screenshots used to study the UI are never committed. Using a symbol players know
  ([The Game's Symbols Rule](#named-rules)) means its shape, drawn for astromech or from a
  credited EDAssets file, never Frontier's own.
- **English only**, in the copy style of docs/V1-DESIGN.md §6.5.
- **No VR or in-flight UI** in v1; the window is for between jumps.

### Reference captures

Revision 6's look on the built page, in `docs/design/revision-6/`: Materials with its drawer at
1920 x 1080 ([before](docs/design/revision-6/materials-drawer-1920x1080-before.png),
[after](docs/design/revision-6/materials-drawer-1920x1080-after.png)), at 3840 x 2160
([after](docs/design/revision-6/materials-drawer-3840x2160-after.png)) and on the Fold's inner
display ([after](docs/design/revision-6/materials-drawer-875x971-after.png)). Those four show
the drawer under revision 5's header. The frame, on the same page, with the drawer open:
[1920 x 1080](docs/design/revision-6/frame-1920x1080-after.png),
[3840 x 2160](docs/design/revision-6/frame-3840x2160-after.png),
[1100 x 700](docs/design/revision-6/frame-1100x700-after.png) and
[875 x 971](docs/design/revision-6/frame-875x971-after.png); the ship selector,
[frame-fleet-1920x1080-after.png](docs/design/revision-6/frame-fleet-1920x1080-after.png); a ship as
fitted, [1920 x 1080](docs/design/revision-6/ship-fitted-1920x1080-after.png), and in a loadout with a
workshop open, [1920 x 1080](docs/design/revision-6/ship-loadout-1920x1080-after.png); and the
route drawer, [route-drawer-1920x1080-after.png](docs/design/revision-6/route-drawer-1920x1080-after.png).
Two ships' active loadouts as quests on Now, [1920 x 1080](docs/design/revision-6/quests-now-1920x1080-after.png),
[875 x 971](docs/design/revision-6/quests-now-875x971-after.png), and marked on
[Materials](docs/design/revision-6/quests-materials-1920x1080-after.png),
[Material traders](docs/design/revision-6/quests-traders-1920x1080-after.png) and
[Engineers](docs/design/revision-6/quests-engineers-1920x1080-after.png).
Settings, set in its rows: [1920 x 1080](docs/design/revision-6/settings-1920x1080-after.png),
[875 x 971](docs/design/revision-6/settings-875x971-after.png), with the
[callouts' columns](docs/design/revision-6/callouts-1920x1080-after.png), a
[button being bound](docs/design/revision-6/settings-press-to-bind-1920x1080-after.png) and
[Data sharing](docs/design/revision-6/datasharing-1920x1080-after.png).

The finished window is in `docs/design/revision-6/final/`: eleven views of the main pages, each named
`<view>-<window>-<Text size>.png`, at 1100 x 700, 1920 x 1080, 3840 x 2160 and 875 x 971 and at 100 and
130 percent Text size. Where an earlier capture of this revision differs, those are the later ones.

The approved mockups of earlier revisions, at 2560 x 1440 unless named. They show the direction; where a capture
and a rule here differ, the rule wins, and the differences are said where the capture is cited.

- Revision 5, from `spike/nav-rework` (17 Nov 2026), in `docs/design/nav-spike/`: the frame (which
  revision 6 replaced),
  [hier-B-sell-2560.png](docs/design/nav-spike/hier-B-sell-2560.png),
  [hier-B-collapsed-2560.png](docs/design/nav-spike/hier-B-collapsed-2560.png),
  [hier-B-engineers-2560.png](docs/design/nav-spike/hier-B-engineers-2560.png), the route over
  the page at 1100 x 700 [hier-A-over-page-1100.png](docs/design/nav-spike/hier-A-over-page-1100.png),
  no route [4-no-route-2560.png](docs/design/nav-spike/4-no-route-2560.png), the stacked header
  [header-stacked-1590.png](docs/design/nav-spike/header-stacked-1590.png); colours and result
  rows, [tone5-sell-2560.png](docs/design/nav-spike/tone5-sell-2560.png),
  [tone5-sell-1100.png](docs/design/nav-spike/tone5-sell-1100.png),
  [tone5-compare-sell.png](docs/design/nav-spike/tone5-compare-sell.png); Engineers and its
  search, [tone5-engineers-rest-2560.png](docs/design/nav-spike/tone5-engineers-rest-2560.png),
  [tone5-engineers-laser-2560.png](docs/design/nav-spike/tone5-engineers-laser-2560.png); Suits,
  [tone5-suits-2560.png](docs/design/nav-spike/tone5-suits-2560.png); the tabs,
  [5-ships-2560.png](docs/design/nav-spike/5-ships-2560.png),
  [7-materials-on-foot-2560.png](docs/design/nav-spike/7-materials-on-foot-2560.png). The `hier-*`,
  `4-*`, `5-*`, `7-*` and `header-*` captures predate the calmer colours: read them for layout,
  the `tone5-*` ones for colour. The engineer search's main answer in
  `tone5-engineers-laser-2560.png` names an engineer the commander's rank cannot yet use at that
  grade; astromech-7did states the rule.
- Revision 4's screen mockups (10 Nov 2026), in `docs/design/`: Now
  [glow-up-now.png](docs/design/glow-up-now.png) and at 1100 x 700
  [glow-up-now-1100.png](docs/design/glow-up-now-1100.png), the system tree
  [glow-up-system.png](docs/design/glow-up-system.png), the ship loadout
  [glow-up-ship.png](docs/design/glow-up-ship.png), the engineer tree
  [glow-up-engineers.png](docs/design/glow-up-engineers.png), Powerplay
  [glow-up-powerplay.png](docs/design/glow-up-powerplay.png), Materials
  [glow-up-materials.png](docs/design/glow-up-materials.png), the Sell finder
  [glow-up-sell.png](docs/design/glow-up-sell.png) and the icons
  [glow-up-icons.png](docs/design/glow-up-icons.png). They predate revision 5: their layouts
  stand, their colours, fills and one-line rows give way to it.

## Colors

White and cool greys for data, the game's orange in four brightnesses for what to act on,
steel-blue for what is planned, and red in two steps, over a flat smoked charcoal. Orange values were sampled from game screenshots (the
material trader, the commodity market, the Options → Controls screen and the right-hand modules
panel) and lifted slightly where anti-aliased samples read darker than the game draws them.
Revision 4 (astromech-k6pl, 12 Nov 2026) made Orange and Orange Mid stronger: the sampled
`#fa6e00` and `#c26c32` looked washed out next to the game, which draws its orange as light.
Revision 5 (17 Nov 2026) moved read-only data from orange to grey, from Sumeet's choice of the
`tone5` mockups ([hier-B-sell-2560.png](docs/design/nav-spike/hier-B-sell-2560.png) before,
[tone5-sell-2560.png](docs/design/nav-spike/tone5-sell-2560.png) after;
[tone5-compare-sell.png](docs/design/nav-spike/tone5-compare-sell.png) sets the chosen version
beside concept 4).
Revision 6 (25 Dec 2026) replaced the brown surfaces with charcoal, moved the values inside
cells from orange to grey, and gave plans their own colour.

Contrast is WCAG's, given on Void (the page), Hull (the frame) and Hull Raised (a selected
row), in that order; Cell and Overlay fall between Hull and Hull Raised. Text the commander reads is 4.5:1 or better on every surface it sits on;
the two dim steps and Mark Off are state, not text to read, and say so.

### Greys: read-only data

Data is grey in three readable steps, with White above them for titles.

- **White** (`white`, 16.9 / 16.1 / 13.8): page, panel and drawer titles, the main value of a tile
  or stat, the heading of the current
  section, the selected row's name, the selected item's key name in a drawer, the
  wordmark, and the few names lifted under [The Lifted Name Rule](#named-rules). The **current
  section** is the one holding the item a drawer describes (the selected row, tile or
  binding); a page with no such selection has none. Focus and scroll position do not make a
  section current. *Why:* the game uses white exactly there (screen titles, the trader's
  current section, the market's "91 CR").
- **Options Grey** (`options-grey`, 14.3 / 13.6 / 11.7), step 1: names (station, system,
  material, module, engineer, ship), figures, the value in a cell, the options of an open list,
  the facts that lead a row or block, and the row labels and binding text
  of Controls and Settings. *Why:* the game's Options
  screen draws its labels and bound keys in this grey-white.
- **Prose Grey** (`prose-grey`, 10.9 / 10.3 / 8.9), step 2: paragraphs, ordinary facts in words,
  a choice that is not chosen, and a section heading at rest. *Why:* the game's "About this
  setting" text is grey; long passages in orange on black tire the eye.
- **Label Grey** (`label-grey`, 6.8 / 6.5 / 5.6), step 3: labels, units, column heads,
  secondary facts (the system under a station's name, the light years under the jumps),
  domains that are not open, icon buttons at rest, and the status bar's names for its stats. Use labels
  sparingly: a value that says what it is (a system name, "7 jumps", "27.4 / 32 t") needs no
  label in front of it. *Why:* one step down for what
  supports the data, far enough above 4.5:1 to read from the seat beside the game.
- **Placeholder** (`placeholder`, 5.0:1 on a cell): the hint text in an empty input, and nothing
  else. It disappears as soon as there is a value, and the input always has a label of its own
  (visible, or an accessible name for the top bar's Find or plot).
- **Grey Dim** (`grey-dim`, 3.8 / 3.6 / 3.1): read-only things that are absent or over: a
  past route stop, an engineer not yet introduced, a tile with none. It is state, not
  content, and knowingly below WCAG AA, like Orange Dim; it never carries text the commander
  needs in order to act.
- **Mark Off** (`mark-off`, 2.2 / 2.1 / 1.8): the unlit part of a mark, such as an unreached
  hexagon, an unlit demand bar or a past stop's star. Never text. The lit part beside it
  carries the count, so the mark reads by how many are lit.

### Orange: what to act on, and what is live

[Orange Means Act](#named-rules) says where orange goes; these are its steps.

- **Orange Lit** (`orange-lit`, 9.1 / 8.7 / 7.5): the one main value of the page or panel
  (the drawer's price, the distance to the engineer to go to), the ranked value on the
  selected row, the next stop in the route, the chosen option, and an orange control under the
  pointer. *Why:* the game draws its most important figures in a lighter, yellower orange.
- **Orange** (`orange`, 6.7 / 6.4 / 5.5): the value a list is ranked by (one column), action
  words, links, the primary button's fill, a toggle that is on, the mark of the open domain and page,
  installed engineering (the reached hexagons), a section heading's notch, the edge of a
  drawer, a warning's "!", a stale report's age. *Why:* it is the colour the game draws what you
  can select and use in.
- **Orange Mid** (`orange-mid`, 6.0 / 5.7 / 4.9): the ranked value of a stale row, an icon
  button on a hovered or selected row, a link's underline, the scrollbar under the pointer, an
  empty binding slot's word, and the list's middle meanings (tight demand, a scoopable star, low
  security, an engineer you can work toward).
- **Orange Dim** (`orange-dim`, 3.1 / 3.0 / 2.5): a control that is disabled or a choice
  that is unavailable. It is state, not content, and knowingly below WCAG AA: it says "not
  this one", and it never carries text the commander needs in order to act. Absent read-only
  data is Grey Dim. *Why:* the trader's empty tiles: still legible, plainly absent.
- **On Orange** (`on-orange`, 7.0:1 on Orange, 9.6:1 on Orange Lit): text and icons on an orange
  fill (the primary button, a toggle that is on, a binding cell while it
  listens), and the focus outline on one.

### Steel-blue: planned, not done yet

- **Plan** (`plan`, 9.3 / 8.9 / 7.7): the words of anything planned and not yet done, in italics
  (the `.planned` class): a grade to roll, a module to swap in, a stored module set aside for a
  ship, a material a loadout is still short of.
- **Plan Icon** (`plan-icon`, 7.3 / 7.0 / 6.0): the same thing's hexagons, icons and corner tick.
- **Plan Soft** and **Plan Border** (`plan-soft`, `plan-border`: Plan Icon at 13 % and 36 %): the
  wash and outline of a card or tile that holds planned work.

Once the thing is done it turns to its ordinary colour: a rolled grade's hexagon becomes Orange.
The italics or the words beside a hexagon are the second cue. *Why:* the commander's question is
"what do I have, and what is left"; two hues answer it across the page, where two oranges, or
white against orange, had to be learned. Steel-blue is a calm, greyed blue so that a page full of
plans doesn't outshout the one thing to press.

### Red: it failed, or it rules this out

- **Alarm Red** (`alarm-red`, 5.6 / 5.3 / 4.6): only the "!" and the words of a hard error
  (something failed: a lookup, a file read, a write). *Why:* the game uses red for danger and
  malfunction (a failing module turns red), so red already means "this is not right".
- **Red Low** (`red-low`, 5.8 / 5.6 / 4.8): a fact that rules a result out for
  this commander: demand short of what they carry ("won't sell"), a pad too small for their
  ship ("won't fit"), an engineer who has barred them, an anarchy stop. Always with a second
  cue that is not colour: one demand bar, a struck-through pad letter, the reason in words.
  *Why:* the game colours the same facts (its market's red demand, a refused docking), and
  the commander should see a row they cannot use before they fly to it.

[The Narrow Red Rule](#named-rules) says how the two differ.

### Surfaces: frame, cells and the page

All flat and matte: no gradient over a surface, no bevel, no texture. Each step up is a little
lighter, so what is nearer the commander is lighter.

- **Void** (`void`, the mission's "ground"): the window background and the page. *Why:* the game's
  screens sit on a blurred cockpit that reads as neutral near-black; a neutral ground makes the
  orange look like light.
- **Hull** (`hull`): the frame's surface, and only the frame's: the top bar, the sidebar and the
  status bar. *Why:* a Hull tile on the page would read as part of the frame.
- **Overlay** (`overlay`): everything that opens over the page: the inspector drawer, the route drawer, popovers,
  menus, an open dropdown, the Tip and toasts. Always opaque, edged in Seam Lit (a drawer's
  open edge is Orange). *Why:* a list the page showed through could not be read.
- **Hull Raised** (`hull-raised`): a selected row or tile, and the page's one leading block (the
  engineer search's main answer).
- **Row Hover** (`row-hover`): hover on a read-only row or tile.
- **Cell** (`cell`) and **Cell Hover** (`cell-hover`): every value the commander can change
  (input, dropdown, choice, binding slot, Settings value), with a 1 px Seam outline on a typed
  or dropped-down one. *Why:* the game's binding and option cells are filled slots; a cell
  lighter than the page keeps "can change" visible at a glance.
- **Cell Empty** (`cell-empty`): an unbound binding slot, and a disabled cell. *Why:* the game
  draws empty slots like filled ones; we make them visibly empty (see Deviations).
- **The framed panel** (`.framed`): a page's major block, such as a station's summary or a ship's
  figures. A pane of White at 2.6 % over Void, a 1 px hairline of White at 6.8 %, and 1.5 px ticks
  at its top left and bottom right corners, White at 14 %. Its padding is `pane`, so its words
  clear the ticks. For a few major blocks, never for a row, a tile or a block inside another
  framed panel. *Why:* a page of bare blocks ran together, and a full box round each is one line
  too many; the ticks mark a block's corners with almost none.
- **Seam** (`seam`): the only line colour at rest besides orange: section rules, column-head
  hairlines, tile, cell and badge outlines, and the edge of the page where it meets the frame.
  **Seam Lit** (`seam-lit`) is the edge of an Overlay, and a cell's outline under the pointer.
  The scrollbar thumb is Grey Dim at rest and Orange Mid under the pointer or while dragged: Seam
  is too faint to find on Void.

### Colours that carry a meaning

Beyond the greys, the orange steps, steel-blue for plans and the two reds as above, colour is used only for these.
A colour not on this list needs adding to it, with its meaning and its second cue, before a
page uses it. *Why:* colour that means something is how the game's market and engineer screens
are read; colour that means nothing is what made every page loud.

| Thing | Colour | Meaning | Also shown by |
|---|---|---|---|
| Demand on Sell, against the tonnes of that commodity aboard that are the commander's to sell | Red Low, short: below that figure. Orange Mid, tight: below five times it. Prose Grey, plenty | will it take your cargo | the market's bars: one, two or three lit; a Tip on a short row |
| Supply on Buy, against the free cargo space | as demand | will it fill your hold | as demand |
| Demand on Sell with none of the commodity aboard, or the sellable tonnes unknown (Elite not running) | Prose Grey bars, no warning colour | the figure, with nothing to measure it against | the page says what it measures against ("200 t of Painite aboard"), and tells a known zero ("none aboard") from an unknown |
| Supply on Buy when free space is unknown (cargo or capacity not known) | Prose Grey bars, no warning colour | as above | as above; an empty hold with a known capacity is not this case: it is measured against its free space like any other ("256 t free") |
| Supply on Buy with no free space (a full hold) | Prose Grey bars, no warning colour | nothing more fits, so no seller is short | the page says the hold is full |
| A pad too small for the current ship | Red Low letter and outline | won't fit | struck through; its accessible name says why |
| A stale report (older than 30 days when the source answered) | its age in Orange; the ranked value steps to Orange Mid | do not trust this | the age in words ("34 d old") |
| A star in the route | scoopable Orange Mid; neutron star White; any other Label Grey; past stops Mark Off | what you do there: refuel, boost, nothing | the star type icon and its Tip |
| The next stop in the route | Orange Lit name; its note (Fuel) in Orange | where to go now, and what to do there | raised, and "Next stop" above it |
| Security of an inhabited stop | low Orange Mid; anarchy Red Low; others Prose Grey | how risky the stop is | the word ("Low security", "Anarchy") |
| An engineer's state | unlocked: name Options Grey, rank hexagons Orange. Known: name Orange Mid, the step to unlock in Prose Grey. Barred: name and reason Red Low. Not introduced: Grey Dim | can you use them, work toward them, or not | the hexagons, or the step or reason in words |
| Engineer rank and blueprint grade | reached (a rank held, a grade fitted, the grade a held rank gets today) the full mark Orange; what a plan adds the full mark Plan Icon; a grade an engineer offers that is neither, the ring alone without its centre, Label Grey; unreached the full mark Mark Off. *Why:* Orange beside Orange Mid read as one lit row at 16 px, so a plan looked done (astromech-59n6); installed and planned now differ by hue, and offered and unreached by shape as well as colour | how far you are, how far the plan takes you, and what an engineer could give you | the count of lit hexagons, and the accessible name ("Grade 3 of 5, grade 5 planned") |
| Planned work: a grade to roll, a module to swap in or buy, a stored module set aside for a ship, a material a loadout is still short of | Plan, its icons and hexagons Plan Icon; the card or tile may take the Plan Soft wash and Plan Border | not done yet | italics, and the words ("grade 5 planned", "4 / 12") |
| A short amount outside a plan (need more than have) | "!" and the have figure in Orange | collect this | the "!" |
| A colonisation delivery: aboard and not yet delivered | Orange Mid, as a part of the commodity's meter after the delivered part | on its way to the site, not yet counted | the "aboard" figure in words ("90 t aboard") |
| A material at its storage cap | the tile's track Orange Lit | trade or use some before you collect more | the full track |
| A binding conflict | "!" and "Also: <action>" in Orange; an ignored binding struck through, Orange Dim | a warning, not a failure | the words |
| The commander's position in the route | White pin and name, raised | you are here | the pin icon |

### Named Rules

**The Orange Means Act Rule.** Read-only data is white or grey. Orange is for four things:
what the commander can press (actions, links, the primary button, a warning's "!"), what is live
or installed (a toggle that is on, the page that is open, a fitted grade's hexagons), the value a list is
ranked by (one column), and the one main value of the page or panel (in Orange Lit). The value in
a cell is Options Grey: the cell already says it can be changed. What is planned is steel-blue.
Anything else coloured is on [the list](#colours-that-carry-a-meaning).
The test: cover the orange, and what is left is reading; look only at the orange, and it says
what ranks, what to read first and what to press. *Why:* Sumeet, 16 Nov 2026, on increment 1:
almost every word was saturated orange at weight 500, so nothing ranked. It replaces revision
4's Intensity Rule (rank by orange brightness alone), which decision astromech-bi94's "orange
only where it means something" now applies to directly.

**The One Fill Per Page Rule.** A page has at most one solid orange fill: its primary button.
The frame has none: the open domain and the open page are marked with an orange edge and a faint
wash. A [toggle](#toggle) that is on is filled, because it says what is live; and a binding cell is
filled while it listens.
Nothing else is filled: a selected row or tile is Hull Raised with lit text, a chosen option
is a cell with Orange Lit text and a 2 px orange underline, a highlighted popover row is
a Cell Hover. A list or grid shows a selection only when something shows what is selected: a
drawer about it, or keyboard focus in the list. There is no default selected row. *Why:*
the game fills the selected row, but its rows are orange; with grey rows, an orange slab is
the loudest thing on the page and outshouts the main value (compare the filled row in
[hier-B-sell-2560.png](docs/design/nav-spike/hier-B-sell-2560.png) with the raised one in
[tone5-sell-2560.png](docs/design/nav-spike/tone5-sell-2560.png)). A fill means "press
this", so it stays on the one thing to press.

**The Lifted Name Rule.** Entity names (a station, body, module, system, engineer or ship) are
white or grey, never orange; the value a row is ranked by is orange, so a name never competes
with it. Options Grey is the default. Lift a name to White where it leads: the selected row's
name, a drawer's title, the station a Now answer names, the engineer to go to. Leave the
rest Options Grey, and step a secondary name (the system under a station) to Label Grey. A
lifted name keeps its role's size and never outranks the element's main value. The exceptions
are on [the list](#colours-that-carry-a-meaning): an engineer you can work toward is Orange
Mid, one who barred you Red Low. *Why:* names are what the commander reads to recognise a row;
the game draws its few key names (screen titles, the selected item) in white, so a lift reads
as "this is the thing" without a new hue.

**The Narrow Red Rule.** Alarm Red is for a hard error only: the "!" and the words of
something that failed. Never for stale data, warnings, health issues, decoration, numbers
going down, or emphasis. Red Low is for a fact that rules a result out for this commander,
from [the list](#colours-that-carry-a-meaning), always with a second cue; it never carries the
"!" and never says something failed. The two differ by use and by look, not by brightness
(their contrast is nearly the same): Alarm Red is saturated and appears with a "!" and a
recovery action; Red Low is duller and marks a fact inside a result. *Why:* red earns its
meaning by being rare; once it decorates, the next real failure is missed.

## Typography

**Face:** Saira (OFL), variable, at its normal width (`font-stretch: 100%`), a touch wider for
the wordmark, titles, section headings, domains and action words (`--face-wide`, 106 %), from
`@fontsource-variable/saira`, with Bahnschrift and Segoe UI as fallbacks. One face
for everything, including paths and logs. *Why:* square-shouldered like the
game's lettering without copying it; revisions 3 to 5 set it at 87.5 %, which was cramped to read
at 100 percent Text size; the variable file has tabular figures (the static
Semi Condensed files do not) and replaced three files (two Saira cuts and Share Tech Mono).
`tokens.css` sets the face, its width and tabular figures once on the page, so every element
has them; the `font` shorthand resets the width, so set `font-stretch` after it.

**Weight.** Each role below states its weight. Grey data reads well at 400, so Body, Figures,
Label and Meta are 400, and what leads (names, the value in a cell) is 500. Orange at Body size
and over is never below 500: orange at 400 looked thin and washed out at the game's distance
(revision 4). Orange in Label size (a stale report's age) keeps Label's 400.

The sizes below are in rem, a share of a 16 px root at 100 percent Text size, as `tokens.css` holds
them, so the commander's Text size scales them all ([The Text Size
Rule](#named-rules-1)).

### Hierarchy

| Role | Size / weight / line | Case | Colour | Use |
|---|---|---|---|---|
| Wordmark | 1.08 / 600 / 1, tracking 0.16em, wide | caps | white | "ASTROMECH" only |
| Title | 1.48 / 500 / 1.2, wide | mixed | white | page, finder and drawer titles |
| Value XL | 1.82 / 500 / 1, tabular | figures | orange lit for the one main value of the page or panel; otherwise white | the one value of a tile or panel; a page's main value that sits in a list row (Station's first cargo gain), so no ranked Value L further down is as large (astromech-vru4) |
| Value L | 1.08 / 600 / 1.2, tabular | figures | orange for the value a list is ranked by (orange lit on the selected row); otherwise white | the one value of a row; each of a row of equal stats |
| Nav | 0.84 / 500, tracking 0.09em, wide | caps | label grey; the open one white | the top bar's domains |
| Section | 0.84 / 600, tracking 0.09em, wide | caps | prose grey; current section white | section headings, after a 3 px orange notch and before a hairline that fades out to the right |
| Name | 0.9 / 500 / 1.3 | mixed | options grey; white under The Lifted Name Rule | station, material, ship, engineer names |
| Body | 0.9 / 400 / 1.5, max 68ch | sentence | prose grey | paragraphs |
| Figures | 0.9 / 400 / 1.3, tabular | figures | options grey | numbers in columns and fact lists |
| Cell | 0.9 / 500 / 1.3 | as entered | options grey | the value in an input, dropdown or Settings cell |
| Label | 0.84 / 400 / 1.3 | sentence | label grey | column heads, field labels, units, secondary facts, badges |
| Meta | 0.76 / 400 / 1.2, tabular | figures | label grey | corner marks in tiles, a toggle's word, a ship's second line in the sidebar; the sidebar's headings, in caps at 600; nothing is smaller |
| Action | 0.84 / 600 / 1, tracking 0.09em, wide | caps | orange; on orange on a fill | buttons and text actions |

The Colour column gives each role's default. A component may override it where its own
spec says so (anything on a fill is On Orange; a stale row's ranked value steps down to Orange
Mid; a colour from [the list](#colours-that-carry-a-meaning)).

A row of equal stats (a ship's jump range, shields, top speed and power used) is Value L,
White: facts side by side, none of them the page's main value. Value XL is kept for the
one value of a tile or panel, so the row never matches it in size. *Why:* the glance test
(astromech-crxa, astromech-ng71) read Ships' Value XL jump range as the page's main value over
the panel's planned grade.

Units follow their number in Label size and Label Grey: **390,780** cr, **7** jumps.
Thousands use commas. *Why:* the unit supports the number; it should not compete with it.

### Named Rules

**The Caps Are Wayfinding Rule.** Uppercase with 0.09em tracking only for the wordmark, the top
bar's domains, the sidebar's and the route drawer's headings, section headings and action words. Names, column heads,
labels, badges, status, errors and prose are mixed or sentence case. *Why:* when everything is
caps (the audit counted about 140 caps rules), caps signal nothing; mixed case also reads
faster, and procedural system names carry meaning in their case ("Synuefe GW-Z a54-3",
"HR-W d1-42").

**The Text Size Rule.** Text size is the commander's choice, set the standard way: one root
font size, and every size that should grow with the text in rem. A bigger window shows more;
it never changes the size of the text.

- **Text size** in Settings → General has five steps: 90, 100, 110, 120 and 130 percent of
  a 16 px root. It sets the `html` font size and nothing else does. The core's config stores
  it as a percentage (`[window] text_size`).
- **100 percent is the size on every display** until the commander changes it, and a resize
  changes nothing. *Why:* revision 5 picked a step from the display's height, up to 180 percent
  on a 2160p one, so a big screen showed little more than a small one; the roomier type and
  spacing of revision 6 read well at 100.
- **A size saved before revision 6** is settled once, when the window starts, by
  `app/src/lib/scale.svelte.ts` alone, and saved back if it changed: above 130 (the old 145, 160
  and 180) becomes 100, since the first run picked those for the display; any other number takes the nearest step (115 becomes 110); the words of before
  revision 5 map Smaller to 90, Normal to 100 and Larger to 110. The core reads any of them.
- **In rem:** font sizes, spacing, row and control heights, the drawers, the
  sidebar, the Form layout's widths and every narrow-window breakpoint. **In px:** 1 px rules,
  borders and outlines, and icon strokes.
- **Narrow-window rules** are container queries in rem: a page's rules on the page column
  (`@container win (max-width: …rem)`), the top bar's and the sidebar's on the window, measured and
  brought to 100 percent by `at100` (`app/src/lib/ui/layout/layout.ts`). A breakpoint in rem moves
  with Text size, so at a larger step the layout switches to its narrow form at a wider window,
  as it should: the content needs the same room in rem. A media query would not, in px or rem:
its rem is the browser's default size, not the `html` font size.

| Window | The window in rem at 100 | At 130 |
|---|---|---|
| 1100 × 700, the smallest | 68.75 × 43.75 | 52.9 × 33.7 |
| 875 × 971, the Galaxy Z Fold 7's inner display | 54.7 × 60.7 | 42.1 × 46.7 |
| 1920 × 1080, filling a 1080p display | 120 × 67.5 | 92.3 × 51.9 |
| 3840 × 2160, filling a 2160p display | 240 × 135 | 184.6 × 103.8 |

*Why:* Sumeet, 16 Nov 2026, on revision 4's zoom from the window's height: "as a web dev,
this sort of solution feels very wrong". A window grown to see more should show more, and the
size of text is a reading choice like any web page's. It replaces revision 4's Height Scale Rule, its root `zoom`,
`--zoom`, `--win-h` and `--win-w`, which astromech-b2cz removed.

**The Tabular Rule.** Every number uses tabular figures, and a column of quantities is
right-aligned. A tile's value sits where its tile spec puts it (the material tile's count top
left); the values in a fact list and dates in a column read as text and stay left-aligned.
*Why:* the ones digit sits under the ones digit, so a column can be compared by eye, as the
game's market columns can; a fact list or a date has no column of quantities to compare.

## Layout

The window is a fixed frame: the top bar across the full width; under it, the sidebar on the left
with the open domain's pages, and the page; and the status bar at the foot. The page scrolls, the
frame does not.

### Spacing scale

In rem, a share of the root's 16 px: `hair` 0.125 · `xs` 0.3 · `sm` 0.55 · `md` 0.85 · `lg` 1.15 ·
`pane` 1.45 · `xl` 1.8 · `gutter` 2.25 · `2xl` 2.5 · `3xl` 3.35. `pane` is the padding inside a
framed panel and the drawer, so their words stand clear of the edge and the corner ticks. Cells
side by side are `hair` apart (the game's cell gap), sections `2xl` apart, a heading `xl` below the
last section and `md` above its content. *Why:* tight groups and wide separations let grouping be
seen without boxes; revision 6 widened every step, by a tenth to a quarter, because blocks crowded
their edges.

### Frame

| Part | Size | Notes |
|---|---|---|
| Top bar | 59 px high, one row | the emblem and wordmark, the domains in clusters, Find or plot, the route chip, Controls, Settings and Help, on Hull. See [Top bar](#top-bar) |
| Sidebar | 244 px wide | the open domain's pages in groups; Fleet's ships above them. See [Sidebar](#sidebar) |
| Page | rest | Void; scrolls |
| Status bar | 35 px | on every page, Hull: what Elite is doing, where the commander is, the ship. See [Status bar](#status-bar) |

The page's side margins are 30 to 52 px (3.4 % of the window's width); minimum window 1100 × 700 at 100
percent Text size. The window enforces it: it cannot be made smaller
(`shell/src/window-size.js`). Only a display whose work area leaves less room than
1100 x 700 gets a smaller window, at the room it has, and there the page scrolls. Every size here is CSS px at 100 percent and in rem in `tokens.css` ([The
Text Size Rule](#named-rules-1)), so the widths at which the frame changes come sooner at a larger step.

**Height budget.** The fixed parts take 94 px, 59 for the top bar and 35 for the status bar, so at
the smallest window, 1100 x 700 at 100 percent, the page keeps 606 px (measured 25 Dec 2026; revision
5's frame left it 431). A page gets at least 480 px there; a new part of the frame that would take it
below that has to replace one. *Why:* the header, tabs, strip and status bar together took two
fifths of a small window before the page began.

**Where every page is.** `app/src/lib/nav.ts` holds the one list: the domains in their clusters, and
each domain's pages in groups. The top bar and the sidebar both draw it, and a page missing from it
fails `nav.test.ts`.

| Cluster | Domain | Pages |
|---|---|---|
| Live | NOW | Overview, Docked Station, Session, Mining Run |
| Ships and gear | FLEET | the ships, each as fitted and in its named loadouts; Stored Modules, Suits & Weapons |
| | ENGINEERING | Materials, Engineers; Material Traders, Raw Sites, Faction States |
| Galaxy and operations | TRADE | Sell Commodity, Buy Commodity, Sell My Cargo, Trade Routes; Mining Hotspots, Colonisation |
| | EXPLORATION | Current System, Biology |
| | GALAXY | All Finders, Services, Outfitting, Shipyard; Powerplay, Logbook |
| At the right end | CONTROLS | My Controller, All Keybinds, Presets, Key Tester |
| | SETTINGS | General, Data Sharing, Diagnostics, Voice Tester |

A finder sits with the job it serves: material traders with engineering, selling with trade. All
Finders is the board with every one of them, for the commander who thinks "find" first. On foot is
not a page: its loadouts are in Suits & Weapons, its inventory is a kind in Materials and its
engineers are beside the ship engineers. There is no Route page: the route is frame. *Why:* revision
5 had ten tabs in a row of equals, each with a second row of tabs under it; eight domains in three
clusters and a sidebar put a page two clicks away with its neighbours in view, and take one row
of the window's height instead of three.

The window opens on Overview: what the commander is doing at the moment (docked, in a
system, or Elite not running). *Why:* the window used to open on My controller, so it had no home
page (audit, 10 Nov 2026).

**Narrow window.** The top bar is one row at any width and any Text size, and nothing in it is
ever cut off. As the window narrows it gives things up in this order, each at the width where the bar
would no longer hold its longest route chip (`TOP_BAR` in `app/src/lib/ui/layout/layout.ts`, px at
100 percent Text size):

| Below | What gives way |
|---|---|
| 1800 | Controls and Settings become icons |
| 1600 | the domains drop their icons and keep their words |
| 1450 | the wordmark goes; the emblem stays |
| 1245 | Find or plot becomes an icon that opens the box over the bar |
| 1095 | the domains become icons, but the open one keeps its word; the chip cuts the system's name shorter |
| 1056 | the sidebar becomes a band across the top of the page column: the same entries in a line, on a second line where they don't fit, and Fleet's ships a dropdown in it |
| 845 | the open domain is an icon too, and the chip shows its place in the route without the name |

An icon that stands for a word has it as its Tip and its accessible name. Measured on the
Materials page in the test Chromium, with a route followed (astromech-brjl, 25 Dec 2026):

| Text size | 1100 x 700: page | 875 x 971: page |
|---|---|---|
| 90 | 870 x 615 px, beside the sidebar | 865 x 843 px |
| 100 | 846 x 606 px, beside the sidebar | 865 x 829 px |
| 110 | 1090 x 544 px | 865 x 815 px |
| 120 | 1090 x 530 px | 865 x 801 px |
| 130 | 1090 x 516 px | 865 x 787 px |

No page scrolls sideways at any of these. A grid of tiles or a row that is wider than the page gives
way itself: Materials puts each category over its tiles, and a Suits row wraps its words. Below the
minimum, which only a display too small for it gets, at 800 x 500 the Materials page keeps 358 px at
100 percent and 316 at 130. *Why:* a bar that wraps costs the page a row of height just where there
is least, and a More menu hides some of the domains behind a second click.

### Top bar

One row of Hull (`App.svelte`), with a Seam rule under it and a 1 px orange line along the window's
top edge that fades out toward the right. From the left:

- **The emblem and the wordmark.** The engineer hexagon in Orange, in a 32 px square with a Seam Lit edge.
- **The domains,** in Nav, each with its icon, in three clusters with a short slanted Seam Lit
  stroke between them. The open one is White, its icon Orange, on a 2 px orange underline that glows up into the bar
  (Orange at 12 %). A press opens the domain's first page.
- **At the right end:** [Find or plot](#find-or-plot), the [route chip](#route-chip), and after
  another stroke Controls, Settings and Help (this page's guide, in the browser).

*Why the underline:* revision 5 filled the active tab with solid orange, the loudest thing in the
window, for something that rarely changes; the fill is worth more on the button to press.

### Sidebar

The open domain's pages (`NavSidebar.svelte`): a 244 px column of Hull from the top bar to the
status bar, with a Seam rule on its right. Groups under Meta headings in caps, Label Grey. An entry
is a 40 px slab with its icon and its name in Body, Prose Grey, on the framed panel's pane and
hairline; the open one is White at 500 on Orange at 11 %, with a 3 px orange edge at its left. Its
Tip says what the page is for. It scrolls when its entries are taller than the window.

**Fleet's ship selector** is the first group: a row for every ship, the one being flown first, with
its drawing, its name, and its type and where it is ("Flying" in Orange, the system it is stored in,
"To Sol" while it is on its way). It has the sidebar's place on every Fleet page and scrolls on its own, so
the pages under it stay in reach however many ships there are. Choosing a ship opens it as fitted. *Why:* the ships used to be a wrapping row of tiles over the loadout, which moved the
page down with every ship bought and was gone from Stored modules and Suits.

### Route drawer

The route followed, over the right edge of whatever page is open (`route/Drawer.svelte`). *Why:*
Sumeet, 16 Nov 2026: the route does not deserve a full page. Docked beside the page as revision 5 had
it, it took 352 px of every page for something read once a jump; the chip keeps the next stop
in view, and the rest is one press away.

- **It opens** from the [route chip](#route-chip), from a link to `#/route` and from "Route" in Find
  or plot. Never by itself.
- **It lies over the page,** 24 rem (384 px) wide or the window's width where that is less, from the
  top bar to the status bar: Overlay, with a 1 px orange line on its open edge, everything between the
  two bars dimmed behind it ([The Dimmed Page Rule](#named-rules-2)).
- **It closes** on ×, on Escape (the layer `frame`, [below](#inspector-drawer)), on the chip and on a
  press outside it. Keyboard focus moves into it and goes back to what opened it.
- **Its contents:** ROUTE in caps, Label Grey, and ×. Then the plotter title (from and the
  destination, editable in place; Plotter and Worked out as cells; Replot from here as an action; ? and
  the menu with Import, Open on Spansh and Clear route), and the timeline with the next stop raised and
  the commander's row marked, which scrolls on its own. A stop of an engineer trip lists under the
  engineer what to craft there, planned work in Plan; a job the journal has steps to Grey Dim with a check. Star types are carried by their icons, coloured by what you
  do there ([the list](#colours-that-carry-a-meaning)). What the commander should act on is one line at its top.
- **With no route** it holds the plotter alone, where the commander sets a destination or imports a
  route. A finished route says so there, in a line; nothing on the page announces it.

### Page layouts

Every page outside Controls is built on one of four layouts. The layout owns the page's
widths, gutters and drawer; a page picks one and sets no width of its own. A layout
places content, it never adds any: a sparse page stays sparse.

| Layout | What it holds | Use it when | For example |
|---|---|---|---|
| Board | blocks or tiles laid out across the width, each with its own main value; a Board with one page-level main value (Now) draws only that block's value in Value XL, Orange Lit, and steps every other block's value down to Value L, Options Grey, so size and colour agree on which one leads, and sets its blocks in the order the main value is picked, so the block that holds it comes first; where a tile can be selected, the [inspector drawer](#inspector-drawer) describes it | the page is answers or tiles read at a glance, laid out by their own shape (a grid of categories and grades, a row of answers) | Now, Powerplay, Places home; Materials, with its drawer |
| List with detail | a list (rows or a tree), and the [inspector drawer](#inspector-drawer), which describes the selected item | the commander picks one item from many and then wants its details | Places finders, System, Ships, Stored modules, Suits, Engineers |
| Workbench | the inputs on the left, the result on the right | the commander sets up a question and reads one answer that changes as the inputs do | Trade > Commodities |
| Form | Settings rows in one column: a 200 px label and a cell up to 700 px, 900 px in all | the page is values to set | Settings |

Pick by the commander's job on the page, not by how much there is to show. A Board or List with
detail always lays its content out in the page's full width, and opening the drawer never
reflows it: the drawer lies over the page. In a window with spare width it covers
nothing; in a narrow one it lies at the page's right edge and covers the rightmost tiles or columns
until it is closed, all but the selected one ([Inspector drawer](#inspector-drawer)). It never
shrinks text to make room. The drawer opens beside the content it describes, one `2xl` from its right
edge, not at the window's far side (see [Inspector drawer](#inspector-drawer)).

Inside a layout: prose 68ch; tile grids of 200 to 248 px columns, `sm` apart, and a card that holds lines of its own (Biology's body cards) two columns and the gap wide, 408 to 488 px (`Tiles wide`); a Board's answer
blocks (`Blocks`, Now's) four across where four fit, else two, else one, never three over one,
`2xl` apart; control row 37 px;
result row 58 px, two lines in groups ([Lookup result row](#lookup-result-row)); material tile
80 px. Rows visible, measured on the built row (Sell in the preview with a route off, 25 Dec 2026):
at 1100 x 700 at 100 percent, 7 whole rows show when the page opens under the finder's title, main
input and summary line, and the 606 px page has room for 10 once the list is scrolled to its top; at
3840 x 2160 the page is 2,066 px, room for 35. *Why:* fewer rows that each read as an answer beat more rows that read as a spreadsheet;
the commander picks from the top few, and the list scrolls.

### Named Rules

**The Two Levels Rule.** The top bar's domains and the sidebar's pages, never a third. What would be
a third level becomes a choice on the page (Raw, Manufactured, Encoded), a section or a finder of its
own. The sidebar as a band in a narrow window is still the second level. *Why:* the audit found up to
four stacked tab rows; the game never stacks more than two either.

**The Aligned Columns Rule.** Repeated facts line up down a list, in fixed-width groups under a
header row that names each group's facts ("Price · demand", "Station · pad · arrival",
"Trip"). A group is two lines: the fact the commander reads first, over what qualifies it.
Each line of a group aligns down the list: figures right-aligned, text left. A fact sits in
the group it is read with (demand with price, a station's pad and arrival with the station);
a fact the commander does not choose a row by goes to the drawer. If a fact would wrap,
the group is wrong or the fact should go. *Why:* Sumeet, 17 Nov 2026, on a row with a column
per field: "table carcinisation again". Grouped, a row reads as a result; aligned, the list can
still be compared by eye.

**The Next To It Rule.** An action sits next to what it acts on. A row is as wide as its
columns, not as the window, and its actions come right after its last fact column; a
drawer's actions act on the item the drawer describes; a form's action word ends its cell. The
test: at any window size, no action is more than one column from the thing it acts on.
Spare width stays empty or lies under the drawer; it never stretches a row. *Why:* a 1600 px
row put the old GO button 1400 px from the name it acted on, and the fixed width caps that
followed (60rem on eight pages) left half of a big window empty, with the page pinned left.

**The Full-Width Bar Rule.** The top bar and the status bar run the full width of the window; the
sidebar and both drawers stand between them. *Why:* a bar across the whole window reads as frame;
one that stops at a column reads as part of that column.

**The Dimmed Page Rule.** Anything opened over the page that takes over from it dims the page
behind it, so the page reads at about Dim brightness. The route drawer uses a near-black scrim at
65 % opacity, a 1 px orange line on its edge toward the page, and closes on Escape
and on a click on the dimmed page. A dialog keeps its own scrim and closing rules
(`app/src/lib/ui/Dialog.svelte`, near-black at 72 %), which already dim the page. The inspector
drawer does not dim it, because the page stays in use beside it: the commander clicks the next
tile with the drawer open. *Why:* an overlay at
full brightness over a full-brightness page reads as part of it; dimming says what has focus,
the way the game dims its cockpit behind a panel.

## Elevation & Depth

Flat and tonal: Void for the page, Hull for the frame, Hull Raised for a selected row or tile and
the page's one leading block, and Overlay, opaque with a lit edge, for what opens over the page.
The translucent layers are the framed panel's faint pane and the scrim behind what takes over from
the page ([The Dimmed Page Rule](#named-rules-2)). No shadows, blur or
glow; state changes are instant. *Why:* the game's panels are flat planes; its glow comes from the
cockpit and the HUD, which a desktop window does not need, and motion would draw the eye
away from the game on the other screen.

**The Brief Feedback Rule.** The timed changes allowed confirm what was just done, where nothing
else on screen shows it. On a control: the copy icon becomes a check (the `copied`
glyph) for 1.5 s, then turns back. The swap is instant both
ways, on the control the commander used, and says only that the action worked. Nothing
fades, slides, pulses, blinks or spins; the drawer and a [toast](#toasts) appear and go at once;
pages change without a transition; loading is a line
of words (see [States](#states)). Decorative motion stays banned. *Why:* a copy leaves no
trace on screen, so without the check the commander copies twice to be sure; a swap that
lasts a moment and stops answers that without pulling the eye.

## Shapes

Square corners everywhere (the scrollbar thumb excepted), with one cut: the primary button loses
7 px of its top right corner, so the one thing to press has a shape of its own. Lines are hairlines: Seam for cells, badges,
column heads, tiles, section rules and the page's edge against the frame; Seam Lit for popovers,
the Tip and toasts; 1 px orange for focus, the line along the top bar, a drawer's edge and the open edge of
the route over the page. Corner ticks belong to the framed panel. No coloured side borders on
cards. *Why:* the game is square-cornered and nearly line-free.

### Icons

One set of line icons drawn for astromech: a 16 px grid, a 1.35 stroke with round ends and
joins, `currentColor`, sized in rem so they grow with the text. They live in `app/src/lib/ui/Glyph.svelte`: copy and
copied, **check** (done, in a toast), **add stop** (a route with a plus), **set destination** (a flag; replaces the route),
**open external** (a box with an arrow out), **you are here** (a map pin, the commander's row in the route), **chevron** (dropdowns), **clear** (an ×, the end
action that empties an input), **more** (three dots, a menu of one-off actions), **help** (a
question mark, an explanation in its Tip), ship, the superpowers and other factions, the top areas and
their pages, station services, and faction and system states. `serviceGlyph`, `stateGlyph` and
`factionGlyph` pick one from the journal's own name, with a plain mark for a name they don't know. *Why:* own-drawn keeps Frontier's icons
out and needs no licence; one stroke matches the game's line icons, and 1 px was too faint on charcoal.

Three type sets say what a star, body or station is, so a row or a tree shows it without a
word:

- **Stars:** scoopable (a plain disc), other non-scoopable (a disc with eight rays), brown
  dwarf (a small banded disc, no rays), white dwarf (a small disc with four short rays),
  neutron star (a pulsar: a small core, its two beams and a faint ring), black hole (a disc
  inside a flat ring) and unknown (a dashed circle).
- **Bodies:** a disc for every planet, told apart by what is inside it: rocky, high metal
  content (a metal core), metal-rich, icy, rocky ice, water world, Earth-like, ammonia world,
  gas giant, water giant and ringed (a disc in a tilted ring).
- **Stations:** Coriolis (a many-faced hull with its letterbox), Orbis (a wheel on a spindle),
  Ocellus (a ball with its docking eye), outpost, planetary port (a port on the horizon),
  settlement, asteroid base, fleet carrier and megaship. These replace the old station kinds
  (one starport icon for all three starports).

A type icon is a fact, not a control: it sits before the name it describes, in Label Grey (a
star in the route takes its colour from [the list](#colours-that-carry-a-meaning)), at 16 px
in a row and 24 px beside a title, and its accessible name is the type
("Orbis starport", "Neutron star"). A type the set does not draw, such as a rare star class,
uses the nearest shape and keeps its own name.

**Ships.** `ShipIcon.svelte` draws a ship by its journal type, in whatever case the journal wrote
it: CMDR Qohen Leth's cartoon where the credited EDAssets set has one, and for the hulls newer than
that set a plain top-down outline drawn for astromech (ten of them, by journal type, in
`app/src/lib/shipIcon.ts`). A type with neither, or a picture that fails to load, gets the
ship icon.

**The Game's Symbols Rule.** Where Elite has a symbol players know, use it, not a generic
shape: the engineer hexagon for an engineer's rank and a blueprint's grade (one hexagon per
step, the reached ones lit), the star and station type icons, and the market's three demand
bars. Each is drawn for astromech or comes from a credited EDAssets file (the hexagon is
`app/public/engineers/access.svg`, CMDR Robert Phillips' mark), never from Frontier's files
(Fixed rules). A rank shown as "Rank 3" alone, or as pips or dots, is wrong where the hexagon
fits; the words stay as the accessible name. *Why:* Sumeet, 16 Nov 2026, asked for the hexagon
back on Engineers and Suits; a commander reads a row of lit hexagons as a rank without reading
([tone5-engineers-rest-2560.png](docs/design/nav-spike/tone5-engineers-rest-2560.png),
[tone5-suits-2560.png](docs/design/nav-spike/tone5-suits-2560.png)).

**The Icon Or Word Rule.**

- *Icons* for frequent, repeated, recognisable actions and facts: copy, add stop, set
  destination, open external, star, body and station type. Every icon button has a Tip and
  an accessible label naming the action ("Add Diaguandri as a stop"). *Why:* a column of
  repeated words ("ADD STOP REPLACE ROUTE" on every row) is noise; an icon repeated down a
  column is learned once.
- *Words* for the primary action, one-off actions and anything destructive (NEXT, SAVE
  PRESET, RUN AGAIN, CHANGE). *Why:* those are read once and must not be guessed.
- *Icon plus word* where the icon alone is not obvious (the first time a new action
  appears, toolbar actions such as "Copy route").
- Pad size is a letter (S, M, L) in a small Seam outline after the station's name, not an
  icon. *Why:* the letter is what the game shows and is already shorter than any icon.

Row action icons are visible at rest in Label Grey, turn Orange Mid on the hovered or
selected row, and Orange Lit under the pointer. *Why:* hiding them until hover makes them
undiscoverable and moves the row under the pointer; quiet at rest, they leave the ranked value
the loudest thing on the row, which was the real problem with the old GO cell. Copy stays visible beside every system name.

## Components

### Surfaces and cells

**A cell means editable.** Cells hold every changeable value; read-only things sit on
the page, in a Seam outline, in a framed panel or on Hull Raised. Material tiles, specs, engineer
cards, results, chips and summaries are never cells. Hull is the frame's, never a page's.
*Why:* in the game a lighter filled slot is something you set; the audit showed what happens
when facts wear the same fill.

A read-only card or tile that holds controls (a ship module card with its [workshop](#ship-loadouts))
is a Seam outline; only the controls inside it are cells. A read-only state on a card is shown
by brightness or by [the list](#colours-that-carry-a-meaning) (an unlocked engineer's name in
Options Grey, one you can work toward in Orange Mid, one not yet introduced in Grey Dim),
never by a cell, a fill or a coloured side border. A card with planned work may take the Plan Soft
wash and Plan Border.

A page's few major blocks sit in the [framed panel](#surfaces-frame-cells-and-the-page).

### Facts, stats and meters

- **Fact list:** read-only label and value pairs (ship specs, Diagnostics, a test's result, the
  drawer's facts). The label in Label, Label Grey (Options Grey on Controls and
  Settings-style pages), the value in Figures or Name, Options Grey; on the
  window, or grouped in a Seam outline. On a Settings-style page a fact lines up with the cell
  text beside it but has no cell.
- **Multi-value stat:** one label naming the values in order ("Jump min / current / max"), then
  the values in Figures, separated by a Label Grey "|", with one unit after the last.
- **Meter:** a Mark Off track, 2 to 6 px high, filled from the left in Prose Grey; the material
  tile's track turns Orange Lit at its cap. A colonisation commodity's meter adds what is aboard as an Orange Mid part after the
  delivered part (see [the list](#colours-that-carry-a-meaning)); a complete commodity keeps a
  full Prose Grey meter and its row steps to Grey Dim. No label inside the track; the figure beside it says how much. *Why:* the trader
  tile's bar, kept thin so the number stays the main value.
- **Hexagons:** a rank or grade is a row of engineer hexagons, one per step: the reached ones
  Orange, the planned ones Plan Icon ([the list](#colours-that-carry-a-meaning)); 12 to 14 px in a
  row, its words ("Rank 3 of 5") as its accessible name. An offered grade is the mark's ring alone
  (`app/public/engineers/access-ring.svg`). One shared component, `Hexes.svelte`, draws every
  state (astromech-7did); a page passes the counts (`n`, `plan` or `offers`), never colours. Where a
  grade is chosen, the same row takes `onpick` and each hexagon is a button.
- **Demand bars:** three bars rising left to right, 14 × 12 px, the lit ones in the demand's
  colour and the rest Mark Off, before the figure they qualify.

### Settings row (kept)

Label at 200 px in Options Grey · a cell with the current value in the Cell role
(Options Grey at 500) · one action word at the cell's right end in Orange (CHANGE, RUN AGAIN,
PREVIEW). A choice row (the voice filter, Natural / Cockpit / Harsh) uses choice cells, the current
option marked as [Choice](#choice-segmented-and-filter-options) says; a setting that is on or off
is a [Toggle](#toggle). Words about a row go under it, from the cell's left edge, in Label, Prose Grey. Section headings in the Section role with a Seam rule.
*Why:* this is the game's Options screen: grey labels, filled cells. Its orange values would leave
nothing to say which word is the one to press.

A status the commander changes with its one action is a changeable value, so it sits in a
cell with that action: "Calibration: Ignores clips quieter than -45 dBFS · RUN AGAIN",
"Controllers: 2 · CHECK AGAIN". A status with no action is a fact and sits outside a cell ("Speech models:
Installed"). *Why:* the cell still means "you can change this here"; the action word says
how.

A page of them is `Rows.svelte` in a Form: a `<dt>` for each label and a `<dd>` whose class says
what the value is. Everything is set in its own row; no row opens another page to change its value.
A row that takes a button press becomes a binding cell while it listens, then shows the press with
SAVE, PRESS AGAIN and CANCEL; Escape cancels. A change that took says so in a [toast](#toasts); one
that was refused leaves the control at the saved value, with the reason under that row
(`rowErrors.svelte.ts`) until the next try. Where rows share the same two controls (each callout's
switch and cooldown), the controls make columns with a Label Grey name over each, on the same
200 px label. *Why:* a line at the end of a long page said "Saved" where nobody was looking.

### Input

A cell, 37 px, with a 1 px Seam outline (Seam Lit under the pointer), the value in the Cell role
(Options Grey at 500), the hint in Placeholder, a 1 px orange outline on focus. A page's own
search box also keeps the orange outline while it holds the search the page is answering, as in
[tone5-engineers-laser-2560.png](docs/design/nav-spike/tone5-engineers-laser-2560.png): it
says what the answer is for, which is not at rest. An error puts a red "!" and plain words directly
under it. *Why:* the outline keeps an empty field findable on charcoal; orange appears only when
the field is the thing being used.

### Dropdown

A cell like the input, the value in the Cell role, cut with an ellipsis where the cell is too narrow
for it, a Label Grey chevron at the right. The open
list is Overlay, opaque, with a Seam Lit edge, at most 24 rem high: rows as high as the cell in
Options Grey, the current option in Orange Lit, the highlighted row (pointer or keyboard) a Cell
Hover. It is a native `<select>`, so the keyboard and screen readers work as everywhere. Every
other popover (suggestions, menus, the picker, the plot panel) has the same surface and edge.
*Why:* the game's dropdown cells have a chevron, and the old ones didn't look openable; the list
has to hide the page under it to be read.

### Choice (segmented and filter options)

A row of cells, 2 px apart, Label size at 500: unselected Prose Grey, White under the pointer;
chosen Orange Lit at 600 with a 2 px orange underline along the cell's foot. Single and multiple
choice look the same; a multiple choice may have several chosen. The chosen option is always the
marked one; never draw it inverted. *Why:* the game marks the chosen option, and one orange word
among grey ones reads at once; solid fills stay for the one thing to press ([The One Fill Per Page
Rule](#named-rules)). Two answers that are on and off are a Toggle, and a list too long for a row is
a Dropdown.

### Toggle

A setting that is on or off, as one switch, 64 x 28 px, that takes effect at once
(`Toggle.svelte`). Off: a Cell with a Seam outline, a Grey Dim pip at its left and "Off" in Label
Grey. On: filled Orange, the pip at its right and "On" in On Orange. Its size is fixed and the word
sits in the half the pip leaves, so nothing moves when it flips. The words beside it say what it
turns on. Disabled: Cell Empty, Grey Dim. *Why:* a row of On / Off choices took two cells to say one
thing; the fill, the side and the word each say which it is.

### Buttons

- **Primary:** solid orange, On Orange text, Action type, 37 px, `lg` padding, its top right corner
  cut by 7 px; Orange Lit under the pointer. At most one
  per page (the frame's Find or plot results and an open dialog count as their own page), for
  the step forward (Next, Save preset, Plot route, Set destination). It is the page's one
  fill. Disabled: Cell Empty with Orange Dim text. *Why:* the game fills the item under the
  cursor, and its cursor starts on the main action; a mouse-driven window has no such cursor,
  so the primary is filled instead (see Deviations). The cut corner is painted, not clipped, so
  the focus outline keeps its corner.
- **Secondary (text action):** an orange caps verb, no fill, 37 px hit area. Hover: a Row
  Hover background. Disabled: Orange Dim.
- **Icon button:** a 28 px square holding one icon, Label Grey at rest, Orange Lit on hover,
  a Tip and a label always. On a hovered or selected row, Orange Mid.
- **Links** to somewhere else (Help, a guide page, the crumb back to a finder's home): Orange
  text with a 1 px Orange Mid underline.

### Tabs

The window has no tab rows: the domains are the [top bar's](#top-bar), the pages the
[sidebar's](#sidebar), and a page with more than one view offers them as a [Choice](#choice-segmented-and-filter-options)
(a ship's Fitted and its loadouts, the Materials kinds). At most two levels lead to a page
([The Two Levels Rule](#named-rules-2)).

### Tip

The window's one tooltip, in place of the native title, which takes about a second to appear,
is small and is ignored. One shared Tip (`app/src/lib/ui/tip.ts`, styled in `tokens.css`):

- **When:** once the pointer has rested on a target, or keyboard focus has stayed on it, for
  550 ms (`DELAY_MS`), so sweeping across a page flashes nothing; each target waits afresh. Gone
  when the pointer leaves, on a press, on scroll or on Escape. Words that change because of a press
  ("Copied") show at once. No fade (Elevation & Depth: state changes are instant).
- **Look:** Overlay with a 1 px Seam Lit edge and a pointer at the target. Above the
  target, below it near the top edge, always inside the window. It never takes the pointer, so it
  can't cover what the commander is going for.
- **Plain:** one line in Label size, Options Grey. **Rich:** a title in white, a fact line in Prose
  Grey and a note in Label, Label Grey.
- **Where:** every icon button (its label is its Tip unless it says more), and anything whose
  explanation is not on screen: a value's conditions ("Full tank and full cargo"), a warning's
  detail, a short demand ("96 t demand, less than the 120 t you carry"), a station or star type
  icon. Not on text that only repeats itself, except a name while it is cut short (`cutTip`, on material tiles).
- **Not for consent:** text that states what the commander agrees to by turning something on
  (what is sent, to whom, that the commander's name goes with it, as on Data sharing) stays
  printed beside the switch, readable before it is used, without hovering (astromech-gvy0).
- **Access:** screen readers get the same words through `aria-describedby` (not when they only
  repeat the target's label). A target the keyboard can't reach gets a tab stop, except a mark
  repeated down a column whose words are already its accessible name.

A `title=` on an interactive element fails `app/src/lib/ui/tip.test.ts`. *Why:* revision 5
showed a tip the moment the pointer arrived, and tips jumped up in the way of every scan down a
list; half a second is a rest on the target, and still sooner than the native title.

### Toasts

What just happened, where the page has no place of its own to say it (`Toasts.svelte`; a page calls
`notify(text, kind)`). A stack at the bottom right, above the status bar: Overlay, a Seam Lit edge,
Label size, Options Grey, the newest last. Done has a White check and goes after 3.5 s; news and a
failure stay 8 s, a failure with the red "!" and its words in Alarm Red. They never take the
pointer, and a screen reader hears them. A failure the commander must act on also stays where it
happened, with its recovery action ([States](#states)); a toast is never the only place for it.
*Why:* a line of status text far from the button that caused it went unseen.

### Badge

Label type, mixed case, Label Grey, 1 px Seam outline, 20 px high, no fill. For a fact with
no place of its own in a row ("Scoopable", "Permit", "Odyssey only"); a pad letter is a badge.
*Why:* a fill would make it look like a control or a selection.

### Material tile (picker grid)

An 80 px tile in a 1 px Seam outline on Void. The count in Value XL, White, top left;
the name below in Label, Prose Grey, on up to two lines. *Why:* on one line most names were cut at 875 px;
on two only "Exceptional Scrambled Emission Data" is, and its Tip and the drawer have it whole. The storage cap is the same for a whole grade, so it is
stated once in the column head ("Grade 1 · max 300"). A 2 px Mark Off track along the bottom
edge fills Prose Grey with count / cap, Orange Lit at the cap. The top right corner holds at
most one Meta mark.

- **Have some:** as above.
- **Have none:** all text Grey Dim, the track empty.
- **Selected:** Hull Raised, the count and name White. One per grid. The drawer explains
  it.
- **Wanted by a loadout:** how many to hold, after the count ("4 / 12") in Value L, Plan, italic, with
  the Plan Border outline and the Plan Soft wash until enough is held, at none held too. Then the
  number stays in Label Grey and the rest goes. The corner mark is "! over cap" in Orange when more is needed
  than fits, else what a trade would give ("+6 trade") in Plan. With only the needed tiles shown, a kind
  with none is one line in Label, with no column heads.

*Why:* this is the trader screen's tile, with its corner ratio replaced by what the
commander's plan needs, since the window does not trade. The counts are white because a grid
of them is read, not ranked; steel-blue picks out what is left to collect.

### Lookup result row

One grammar for every lookup and every Places finder: a result reads as a result, not a
record. A row is two lines in three groups, then its actions; finders differ only in what
their groups hold. See [tone5-sell-2560.png](docs/design/nav-spike/tone5-sell-2560.png) and,
at the smallest window, [tone5-sell-1100.png](docs/design/nav-spike/tone5-sell-1100.png).

1. **The value and what qualifies it** (first, about 136 px, right-aligned): the value the list
   is ranked by in Value L, Orange, its unit in Label, Label Grey; under it, in Label, the fact
   that says whether it holds for this commander. On Sell, price over demand with the demand
   bars, coloured by [the list](#colours-that-carry-a-meaning). Where jumps rank the list, this
   group is the trip (jumps over light years) and there is no trip group after the place.
2. **The place and what you need to dock** (flexible, about 280 to 400 px): the station's type
   icon, its name in Name, Options Grey, its pad as a badge (always shown for stations; struck
   through in Red Low when too small for the ship) and its arrival distance in Label, Prose
   Grey; under it, indented to the name, the system in Label, Label Grey, with the copy icon.
   Each line truncates before it wraps.
3. **The trip** (about 96 px, right-aligned): jumps in Figures, Prose Grey, over light years in
   Label, Label Grey. A report older than the age limit puts its age here in Orange in place of
   the light years ("34 d old"). Where the list has no drawer, the age stays here at any
   age, in Label Grey when fresh.
4. **Actions:** icon buttons for add stop and set destination, at the row's end.

Between the place and the trip, a finder may add its own group: the facts the commander picks a
row by, the first over the rest. A system has no pad or arrival, so its first such fact is the
place's second line instead ("Ross 154" over "Ross 154 Boys (Independent, Famine)"). Facts the
commander does not choose a row by (when the report was made, the faction, the market's other
figures) go to the drawer, and stay on the row, in the finder's own group, only where the
list has none. A text fact that is the same on every row is left out and said once in the
summary line. Each finder's groups:

| Finder | Ranked value over | Place | Own group | Drawer |
|---|---|---|---|---|
| Sell, Buy | price over demand or stock, with the bars | station · pad · arrival | none | report age |
| Sell my cargo | total over the tonnes it takes | station · pad · arrival | none | report age |
| Outfitting, Shipyard | trip | station · pad · arrival | module over price | faction, report age |
| Services, Material traders | trip | station · pad · arrival | none | faction, report age |
| Mining hotspots | hotspots | ring · arrival | ring type over reserve | other hotspots |
| Raw sites | trip | body · arrival | the site | report age |
| Faction states | trip, or score over population for a High Grade Emissions pool | system over its factions in the state | none | report age |
| Powerplay's targets, Colonisation candidates (no drawer) | trip, with the report's age | system over its Powerplay state or bodies | none | none |
| Colonisation's where to buy (no drawer) | how many of the list it sells | station · pad · arrival | the stock of each | none; the age is in the trip |

Rows are 58 px, no zebra, no separators. Group heads ("Price · demand", "Station · pad ·
arrival", "Trip") sit above a Seam hairline in Label, Label Grey. Hover: Row Hover. Selected:
Hull Raised, the ranked value Orange Lit, the name White, the row's icon buttons Orange Mid;
one per list, and only while something shows the selection (a drawer about the row, or
keyboard focus in the list). A stale row steps its ranked value down to Orange Mid and shows
its age in Orange, so the age is the brightest fact on it. *Why:* the market screen's grammar
(the ranked figure, then the place, one selection), grouped the way a commander reads a result:
price with demand, a station with its distance from the star (Sumeet, 17 Nov 2026).

**Collapsed filters.** Above the group heads a finder shows its filters as one summary line in
Label, Label Grey ("Within 100 ly of Sol · large pad · reports up to 30 days old") with CHANGE
after it, and no filter controls. Where the search runs from (From, or Around on Mining
hotspots) and the range (Sell and Buy's Near or Anywhere) are filters too: the line names them
("Best prices anywhere · distances from Sol"), and their controls come first when CHANGE opens.
So at rest a finder is its title with its main input, the summary line, and the results. The
thing searched for (the commodity, module or service) is not a filter: it stays an input on the
title row, with what the demand colours measure against beside it ("120 t of Painite aboard"),
and what qualifies it (Outfitting's class, rating and mount; Sell my cargo's hold) stays above
the summary. CHANGE opens the controls in place; each edit applies at
once and searches again, and the controls stay open across edits, so several filters change in
one visit. They close on DONE, on Escape or on CHANGE again, never because a search started,
finished or failed. A filter set away from its default is always named in the summary. *Why:*
up to five rows of filter controls stood above the first result, though the commander changes
them rarely and reads the results every time, and the summary line above the results already
named them. The range and origin rows alone took about 110 px, two result rows at 1100 x 700.

Where a group's line has no room, it truncates with an ellipsis rather than wrap. Where even
that leaves no room, as in a drawer, the row is **compact**: the first two groups' first
lines and the actions, one line, no heads. A list with no drawer keeps those two groups'
second lines when compact, since nothing else would show them (Powerplay's Where to work
column). The room is the width the list is given, never the rows' own width, so the groups
come back when the window widens; opening the drawer doesn't change it, since the drawer lies over
the page. *Why:* the Aligned Columns Rule drops the fact before it wraps the row; a drawer cannot
hold the groups, and its lookups become links into their finder later (decision astromech-g8d5,
item 5).

### Route chip

The route followed, in the top bar on every page (`route/Chip.svelte`): a cell with the route mark in Orange ·
the next system in Label at 500, Orange Lit, cut at 9 rem · its place in the route ("4/10") in Label
Grey · the copy icon. A press opens the [route drawer](#route-drawer), another closes it; while it is open
the chip is Hull Raised with an orange outline. Its Tip has the system whole, what to do there and
"4 of 10 · 7 jumps left".

- **When the commander should act,** an orange "!" and one or two words take the system's place:
  "Refuel", "Off route", "Not copied", "Not read", "Not updating". The Tip has the whole sentence, and
  the drawer says it at its top.
- **With no route, or a finished one,** it is the mark alone, in Label Grey with no cell. A route set
  aside for another says "Paused".

*Why:* users of every competing tool ask for next stop, n of N and refuel on one line they can keep
their eyes on. As a strip across the page it cost 38 px of every page, and it went on announcing "Route
finished" long after there was anything to do.

### Status bar

A 35 px Hull band at the foot of the window with a Seam rule over it, Label size, one line
(`StatusBar.svelte`). On the left, what is live: a small diamond and the core's state ("Elite running ·
Voice ready"), Options Grey while Elite runs, Label Grey while it starts, Orange when Elite or the core
isn't running; then where the commander is, the station with its type's icon and its system, or the
system alone with the place mark. On the right the current ship's name in Options Grey and its type in
Label Grey, then "Jump" with its unladen maximum (the game's own figure, which Fleet's Fitted shows too), "Fuel" (main tank | capacity) and "Cargo" (tonnes
aboard | capacity), their names in Label Grey and figures in Prose Grey, and at the right end, while
voice is missing something, an orange "!" and the first thing missing ("Setup: push-to-talk not set"),
with "+1" for the rest, which its Tip names. Pressing it opens Settings, where it doesn't show. Fuel and cargo show only while Elite runs; a failed read drops
them silently, since the next read on the 2 s tick is the recovery. In a narrow window the facts another
page shows go first: the system's and the ship type's words below 76 rem, the jump range below 58,
the place below 44; then the ship's name and the setup line are cut with an ellipsis. *Why:* the place, the ship and the app's health belong to no one page, and here
they are in one spot whatever page is open.

### Find or plot

The top bar's one search box: an input, 320 px, placeholder "Find or plot", "Ctrl+K" at its
right end in Label size, Label Grey. Where the bar has no room for it, it is a search icon; a press or
Ctrl+K opens the box over the whole bar, and Escape or leaving it closes it. The box, its list and
its plot panel are one Escape layer: the list closes first, then the panel, then the box over the bar,
wherever the keyboard is. They lie over the route drawer. A system plots or adds
a stop; a phrase opens a finder. Results in a popover: one 37 px row each, the name in Options
Grey and what it is in Label, Label Grey ("System", "Material traders", "Page · Trade"),
systems and entries ranked together. The highlighted row is a Cell Hover. A system row ends with
PLOT (a word: it opens the plot panel) and the add stop and set destination icon buttons. With
text in the box the clear icon replaces "Ctrl+K".

### Places home

GALAXY's first page, All Finders. Finder tiles under section headings (Trade, Ship, Engineering, Mining, Route), on the Board in
its tile grid. Each tile is a link in a Seam outline: finder name in Name, Orange (it is what you press); one line
in Label, Label Grey; where a live answer is known, its figure in Value L, Options Grey, with
its context in Label, Label Grey. Hover: Row Hover. *Why:* a visible grid of what can be
found, like the station services board, so search and voice are shortcuts, not the only way
in.

### Inspector drawer

What the selected row or tile is, over the page (`Split.svelte`, which Board and List
with detail place). 26 rem (416 px) wide, or the page's width where that is less, from the
top bar (or the band under it) down to the status bar: Overlay, opaque, with a 1 px orange line on its open
edge. A bar at its top holds "Details" in Label and a close button (×); its contents scroll on
their own, with `pane` padding.

- **It never covers the item it describes.** Where it would, the content slides left, only until the item
  is clear of it, and back when it closes (`Split.svelte`; a page marks the item with `.sel`). Selecting
  another item that is already clear moves nothing, so the next click lands where it was aimed; a new
  window width or text size works it out afresh. An item wider than what is left keeps its start in view. *Why:* at 875 px a tile in the last columns opened a
  drawer on top of itself.
- **It stands beside the content it describes.** Its open edge is one `2xl` to the right of the grid or
  list, so on a wide window the details are next to the tile that was pressed and the empty width is past
  them. Where the content reaches further than the drawer has room for, it stops at the page's right
  edge and lies over the last columns. It never narrows the content. A page marks its content
  with the `.beside` class, as wide as what is in it, and `Split.svelte` places the drawer from there;
  with no mark, it stands at the page's right edge. *Why:* at 3840 x 2160 it opened about 2,000 px from
  the tile it described.
- **It is open while something is selected**, and only then. A page opens with nothing selected
  unless its link names an item.
- **It doesn't block the page.** Nothing is dimmed. Clicking another
  row or tile swaps its contents and starts them at the top.
- **It closes** on the ×, and on Escape when it is the topmost thing open (below). Closing clears
  the selection, and focus goes back to the row or tile that opened it.
- **Its contents:** the title in White, its place in Label Grey, the key value in Value XL, Orange
  Lit (the drawer's one main value), facts in Options Grey with Label Grey heads, prose in Prose
  Grey, actions as the primary button and text actions.

*Why:* the side panel it replaces took 320 px of the page at rest, narrowed the grid or the list to
make room, and dropped below it in a small window. Over the page, the list keeps its width and
the details are where the game puts them, to its right (the white item name, its facts, the key
price brightest). Controls keeps its "About this setting" column, which has something to say with
nothing selected.

**Escape closes one layer.** One press closes the topmost open layer and nothing else. From the
bottom up, layers are `page` (a finder's open filters, the inspector drawer, a ship module's workshop), `frame` (the route
drawer), `popover` (menus, pickers, Find or plot's list, panel and box over a narrow bar) and `dialog`; of two at
the same height, the one opened later goes first. A new layer joins with
`$effect(() => { if (open) return layer("page", close); })` from `app/src/lib/ui/layers.ts`, giving
its height and its own way of closing. It never listens for Escape on the window, and never asks
what else is open. A control that uses Escape itself while it has the keyboard (suggestions under
an input, a search it clears) handles it on its own element and prevents the default, and no layer
closes. *Why:* each layer used to listen for itself, and the one that happened to listen first
closed, so Escape in the filters closed the drawer (astromech-r7l5).

A row that opens a drawer (Stored modules, Suits, System, and Places
finders inside List with detail) carries a quiet 12 px right-pointing chevron at its trailing end:
Label Grey at rest, Orange Mid on hover, Orange Lit when selected. Read-only rows carry none.

### Active quests

What the commander set out to do and has not finished, on Now (`now/QuestLog.svelte`): the route followed,
and every ship's active loadout, the ship flown first.

- **One framed panel a quest:** the ship's drawing, its name and the loadout's in Plan as one link to the loadout, how many lines it
  lists ("5 to do"), and a 2 px meter of the changes made, whose figures are in the count's Tip. Then one line an
  objective: what and how many in Body, which ones in Label, wrapped and never cut, and one action.
  *Why:* the head used to say "0 of 4" of the changes over five lines, which read as a wrong count.
- **The actions line up** in a column right after the longest line: a link to the page that does it, or
  FOLLOW TRIP. None is filled.
- **A line goes when the journal says it is done.** No line is ticked by hand.
- **No tables, no amounts and no prose.** The Collect line names the materials only, because an amount covers
  every ship that needs the material and would be read as this ship's. Amounts, trades and sources are on the pages the lines lead to: the Materials
  tiles, a framed panel over the Material traders finder, a Choice of what is needed over Faction states and
  Outfitting, a "For <ship>" badge in Plan (`.plan-badge`) on a stored module and on an engineer to visit, a framed panel over
  the engineer tree for the jobs that need an unlock.
  *Why:* a loadout's costs used to be a page of their own, a second Materials that the commander had to
  keep beside the first.
- **One owner:** every page reads the same answer, for all the active loadouts together
  (`app/src/lib/activeQuests.svelte.ts`). *Why:* worked out a ship at a time, two ships were both promised
  the same materials.

### Ship loadouts

A ship is shown as **Fitted**, what the journal says it has, or as one of its named loadouts, chosen in
one Choice over the page (`engineering/View.svelte`). The active loadout has a check in the Choice.

- **Fitted can't be changed.** Its module cards have no button, no chevron and no hover. *Why:* the plan
  used to be drawn over the fitted ship, so the commander could not tell what the ship had now.
- **A module card** is two lines in a Seam outline: class and rating, name and mount; then the grade as
  hexagons, the blueprint and experimental, and the roll's quality at the end. The outline is dashed where
  the slot is empty. In a loadout the card has a down-pointing chevron, and one the loadout changes takes
  Plan Soft and Plan Border, with only the changed words in Plan italics and "Buy", "Stored" or "Strip"
  at the end of a swap.
- **The workshop** opens inside its card, one at a time: a Choice of Engineering and Swap module, then
  FIND TO BUY and RESET SLOT when there is something to buy or reset. It is one Escape layer at `page`.
  What the loadout has chosen in it is steel-blue, and stays so under the pointer; an orange check marks
  what is fitted. It never uses a dropdown. A size the ship calculations have no figures for is shown
  disabled, with the reason in its Tip.
- **The card shows what the core works with.** A swap the core refuses leaves the fitted module on the
  card, a stored copy that is gone shows as a plain one to buy, and the reason is under the card's lines
  after an orange "!". *Why:* the figures and the cost on the page are the core's, so a card that showed
  something else contradicted them.
- **What it costs** is one line under the figures, in Plan: Now's own lines for what to collect, trade for,
  visit and unlock, from the same answer (`left` in `app/src/lib/quests.ts`). A loadout that isn't
  active counts alone. An active one links to Materials. *Why:* counted apart, the two pages gave one loadout
  two different sums.
- **Set as active** is a Seam Lit outline, never a filled button; its check and word are Orange Lit while
  on. *Why:* it says which loadout the other pages and the arrival callouts follow, which is a state and not the page's
  next step.
- **The figures** are one framed panel: jump range, shields, top speed and power, then the full
  comparison three blocks across when opened. A figure the loadout changes is in Plan with its change
  beside it; the rest stay White. What the figures leave out is named in the panel, never only in a Tip.

### States

| State | Treatment | Why |
|---|---|---|
| Selected row or tile | Hull Raised; the ranked value Orange Lit, the name White, other text one step brighter; only while a drawer or keyboard focus shows the selection | a selection that does not outshout the page's one fill and its main value ([tone5-sell-2560.png](docs/design/nav-spike/tone5-sell-2560.png)) |
| Chosen option | cell, Orange Lit at 600, a 2 px orange underline | marked, not filled: the fill is kept for the one thing to press |
| Toggle that is on | solid orange, On Orange word, the pip at the right | live status, the one fill a setting may have |
| Planned, not done | Plan in italics, Plan Icon marks, the Plan Soft wash on a card | what is left to do, apart from what is fitted |
| Open domain (top bar) | White, its icon Orange, a 2 px orange underline over a faint wash | where you are, without outshouting the page |
| Open page (sidebar) | White at 500, its icon Orange, on Orange at 11 % with a 3 px orange left edge; as a band, the edge is under it | the same mark, one level down |
| Current section | heading white, its rule orange; only the section holding the item a drawer describes | the trader screen, where the section the cursor is in is white |
| Hover | Row Hover on read-only things; Cell Hover on cells; icons Orange Lit | a response without a new colour |
| Focus | 1 px orange outline, 2 px offset. On a filled element (the primary button, a listening cell) a 1 px On Orange outline, inset 2 px | keyboard users need to see where they are; an orange outline vanishes against an orange fill |
| Disabled, unavailable choice | Orange Dim; no surface lift | the trader's empty tiles |
| None, zero, over (read-only) | Grey Dim; marks Mark Off | absent, still legible |
| Stale report | the ranked value steps down to Orange Mid; the age in Orange in the trip group ("212 d old") | a step down says "do not trust this" and the age, now the brightest fact, says why; red stays for failures |
| Rules this result out | Red Low with its second cue (one demand bar, a struck-through pad, the reason in words) | the commander sees a row they cannot use before flying to it ([The Narrow Red Rule](#named-rules)) |
| Warning (act on it) | orange "!" + plain words, at the place it applies. On Settings, only what voice can't work without, which is what the setup cue counts, and what is broken; advice says "(recommended)" with no "!" | the game's orange warnings; urgent but not failed |
| Hard error (it failed) | Alarm Red "!" + plain words + a recovery action ("! Could not read the route. TRY AGAIN"); a whole-page error is a white title, a prose line and the action. A page that re-reads on its own every few seconds offers no action: the next read is the recovery. Never a filled block | red is the game's malfunction colour |
| Empty | one prose line saying what is empty and what to relax, plus one action ("No buyers within 100 ly. WIDEN TO 250 LY") | an empty list with no way forward is a dead end |
| Loading | one Label Grey line naming what is fetched ("Asking Spansh…"); a refresh keeps old rows Grey Dim until replaced. No spinners or skeletons | motion pulls the eye; dim old rows keep the layout still |
| Done (a copy, say) | the control's own icon swaps for 1.5 s (copy to the `copied` check), then back; instant both ways | The Brief Feedback Rule: a copy leaves no other trace. Where no control can show it, a [toast](#toasts) |
| Listening (press to bind) | binding cell filled orange, On Orange caps, while it listens | the game's listening cell; it is the one thing to press at that moment |
| Conflict, ignored binding | orange "!" + "Also: <action>"; ignored text struck through, Orange Dim | a warning, not a failure |
| Route drawer or dialog open over the page | the page behind under a near-black scrim ([The Dimmed Page Rule](#named-rules-2)); the inspector drawer dims nothing | says what has focus |

A report is stale when it is older than 30 days. Reports older than the finder's age filter
(30 days by default) are hidden and the summary line names the limit ("reports up to 30 days
old"); a stale report the filter lets through ("Any age", or up to 90 days) is shown stepped
down with its age in Orange. Sources
apply the age filter in the query, so the window cannot count what they left out; it counts
only rows that came back past the limit. Staleness is judged as of the answer's fetch time
(when the source applied the filter); the age shown is measured from now.

## Token map

Each name in this document and the `app/src/design/tokens.css` variable that holds it. Use
the variable; never repeat the value. Some variables keep names from before this document
(`--accent`, `--bg`, `--cell`) because the pages already use them. `--list-w`
(76 rem) is the result-list cap that revision 4 drops: it is not a DESIGN.md name, and since
astromech-gvy0 no page uses it; it stays in tokens.css only for the old mockups in `src/mockups/ds/`.

Sizes are in rem, as `tokens.css` holds them, except 1 px rules and borders.

| DESIGN.md | tokens.css | Value |
|---|---|---|
| void | `--bg` | #131418 |
| hull | `--surface` | #18191e |
| overlay | `--surface-solid` | #1b1c22 |
| hull-raised | `--surface-hi` | #24262d |
| row-hover | `--row-hover` | #1c1e24 |
| cell, cell-hover, cell-empty | `--cell`, `--cell-hover`, `--cell-empty` | #22242b, #2a2d35, #181a1f |
| seam, seam-lit | `--line`, `--line-hi` | #30333c, #4a4e59 |
| framed panel: pane, under the pointer | `--panel-bg`, `--panel-bg-hi` | White at 2.6 %, 5.2 % |
| framed panel: hairline, corner ticks | `--panel-border`, `--panel-border-hi` | White at 6.8 %, 14 % |
| orange | `--accent` | #ff7100 |
| orange-lit, orange-mid, orange-dim | `--orange-lit`, `--orange-mid`, `--orange-dim` | #ffa04a, #d97a34, #8a5834 |
| on-orange | `--on-accent` | #0c0d0f |
| plan, plan-icon | `--plan`, `--plan-icon` | #a6bbd1, #6eaad4 |
| plan-soft, plan-border | `--plan-soft`, `--plan-border` | Plan Icon at 13 %, 36 % |
| scrim | `--scrim` | near-black at 72 %, behind a dialog only |
| scrim, route | `--scrim-route` | near-black at 65 %, the page behind the route drawer ([The Dimmed Page Rule](#named-rules-2)) |
| white | `--text-hi` | #f3f5f8 |
| options-grey, prose-grey, label-grey | `--options-grey`, `--prose`, `--label-grey` | #dfe3ea, #c2c7d0, #979eab |
| placeholder | `--placeholder` | #8b92a0 |
| grey-dim, mark-off | `--grey-dim`, `--mark-off` | #6b7280, #4a4e59 |
| red-low, alarm-red | `--red-low`, `--alarm` | #e66b63, #ff4b42 |
| hair | `--gap` | 0.125 |
| xs, sm, md, lg | `--sp-1`, `--sp-2`, `--sp-3`, `--sp-4` | 0.3, 0.55, 0.85, 1.15 |
| pane | `--sp-5` | 1.45 |
| xl, 2xl, 3xl | `--sp-6`, `--sp-8`, `--sp-12` | 1.8, 2.5, 3.35 |
| gutter | `--gutter` | 2.25 |
| Prose width | `--measure` | 68ch |
| Form layout width | `--form-w` | 56 |
| Inspector drawer, route drawer | `--drawer`, `--route` | 26, 24 |
| What a drawer stands beside | `.beside` | the anchor `Split.svelte` places the drawer from |
| Controls' "About this setting" column | `--panel` | 20 |
| A page's own search box (Engineers; the Voice tester's phrase box), an engineer tree's node (astromech-m6gw) | `.field.page-search`, `--node` | 27.5, 12.25 |
| Control row, result row | `--row`, `--row-result` | 2.3, 3.6 |
| Top bar, sidebar | `--top-bar`, `--sidebar` | 3.7, 15.25 |
| Status bar, material tile | `--status-bar`, `--tile` | 2.2, 5 |
| Meta, Label/Section/Action/Nav, Body/Name/Figures/Cell | `--fs-xs`, `--fs-s`, `--fs` | 0.76, 0.84, 0.9 |
| Value L and wordmark, Title, Value XL | `--fs-l`, `--fs-xl`, `--fs-xxl` | 1.08, 1.48, 1.82 |
| Caps tracking | `--caps` | 0.09em |
| Framed panel, planned words | `.framed`, `.planned` | the pane, hairline, ticks and `pane` padding; Plan in italics |
| Each Hierarchy role (Typography) | `.type-wordmark`, `.type-title`, `.type-value-xl`, `.type-value-l`, `.type-nav`, `.type-name`, `.type-body`, `.type-figures`, `.type-cell`, `.type-label`, `.type-meta`, `.type-action`; Section is `.section` | a class setting the role's size, weight, line height, case and colour; a page names the role and sets no font size or colour. A unit after its number is `.type-unit`. The one main value of a page or panel adds `.main` to Value XL or Value L (Orange Lit) |
| Text size (The Text Size Rule) | the `html` font size | 90 to 130 % of 16 px, set by `lib/scale.svelte.ts` from the commander's choice. Revision 4's `--zoom`, `--win-h` and `--win-w` went with astromech-b2cz |
| The frame's side margins | `--side` | 1.9 to 3.25: 3.4 % of the window's width |
| The face | `--face`, `--face-stretch`, `--face-wide` | Saira Variable at 100 %, and 106 % for titles, headings, domains and action words |

## Deviations from the game

Each place we depart from Elite's UI, what we do instead, and why.

| The game | astromech | Why |
|---|---|---|
| All text in caps | Caps only for the wordmark, the top bar's domains, the sidebar's and route drawer's headings, section headings and action words; mixed case elsewhere | Caps everywhere signals nothing and reads slower; system names carry meaning in their case. Decided for row labels on 11 Oct (V1-DESIGN §9) |
| Every word on a station screen in orange | Read-only data in white and grey; orange for the ranked value, the main value and what can be acted on (The Orange Means Act Rule) | In a window full of data, all-orange ranks nothing (Sumeet, 16 Nov 2026); the game's own Options screen already uses grey for what is not orange |
| The selected row filled solid orange | Selection is Hull Raised with lit text; the one fill on a page is its primary button (The One Fill Per Page Rule) | With grey rows, an orange slab outshouts the main value |
| Red, green and blue for status (green supply bars, green/red price arrows, blue mission goods) | No green, and blue only as the greyed steel-blue of a plan. The market's three bars stay, coloured by what they mean for this commander: Red Low short, Orange Mid tight, grey plenty | The bars are a symbol players know; a second hue system would be one more to learn, so the colours come from the palette already here. A plan is the one thing the game has no colour for |
| Brown cells and panels | Smoked charcoal, a little lighter for a cell, and values in grey | Brown beside white data reads as mud and dulls the orange (settled in astromech-wrqb); the cell's fill and outline still say it can be changed |
| Item details in a fixed column at the right | The inspector drawer over the page, beside the content, open only while something is selected | The list or grid keeps its width |
| The active panel tab filled solid orange | The open domain White on an orange underline | The fill is kept for the button to press |
| Red for warnings and damage alike | Warnings and stale data stay orange; Alarm Red only when something failed; Red Low for a fact that rules a result out, with a second cue | Keeps alarm red rare enough to notice; an orange "!" already reads as "look here" in the game |
| The item under the gamepad cursor is filled, so the default action starts filled | The primary button is always filled; other buttons are text actions | A mouse window has no cursor highlight; the primary needs the fill to be found |
| Empty binding slots look like filled ones | Empty slots are the dimmer Cell Empty with the word "Set" in Orange Mid | Finding unbound actions is a main job of the Controls pages; the word is what the commander clicks, so it stays readable |
| Blurred cockpit behind every panel | Flat matte charcoal; a near-black scrim behind a dialog or the route over the page | Calmer and more legible; no Frontier art behind the window |
| Glow, scan lines and animated panel transitions | Flat, no glow, no motion; the one exception is a brief confirmation (copy to a check for 1.5 s, a toast) | A desktop window beside the game should not pull the eye; a copy leaves no other trace on screen |
| The UI scales with the screen | Text size is the commander's choice, 100 percent until they change it; the window never zooms with its size (The Text Size Rule) | A desktop window is resized to see more, not bigger text |
| Prose in orange on station screens | Paragraphs in Prose Grey | Long orange passages tire the eye; the game's own Options screen uses grey for its explanations |
| Long single-screen lists with no search | Search, Find or plot, and grouped two-line result rows | The window is a lookup tool; the game's lists are a known pain (PRODUCT.md) |
| Every value cell has a corner ratio or icon | Corner marks only for what the commander's plan needs | The window does not trade; the plan is the useful corner fact |
| Game fonts and icons | OFL Saira and astromech's own icons; the engineer hexagon from a credited EDAssets file | No Frontier assets (PRODUCT.md) |
| One face per role in places (the Options screen mixes cuts) | One face, Saira variable, for everything including paths | Fewer files, one rhythm, tabular figures everywhere |
| No route panel outside the galaxy map | The route chip in the top bar on every page, and the route drawer behind it | The most requested missing piece in companion tools (research, 24 Oct); the route belongs beside whatever page the commander is on |

## Do's and Don'ts

### Do:

- **Do** start from what the game does and write down why when you depart from it.
- **Do** keep read-only data white and grey, and spend orange on the ranked value, the main
  value, what the commander can press and what is live or installed.
- **Do** draw planned work in steel-blue, its words in italics, and turn it orange or grey once done.
- **Do** give each element one main value in the largest size.
- **Do** add a colour to [the list](#colours-that-carry-a-meaning), with its meaning and a
  second cue, before a page uses it.
- **Do** show a selected row or tile as Hull Raised with lit text.
- **Do** keep changeable values in cells (Options Grey at 500) and read-only things on Void,
  in a Seam outline, in a framed panel or on Hull Raised.
- **Do** show an item's details in the inspector drawer, opened by selecting it, beside the content it
  describes, and closed with × or Escape.
- **Do** make every popover opaque.
- **Do** use white only for titles, the current section, the selected row's name and names
  lifted under The Lifted Name Rule.
- **Do** use Elite's own symbols where players know one: the engineer hexagon, star and station
  icons, the market's demand bars.
- **Do** build every page outside Controls on Board, List with detail, Workbench or Form, and
  keep each action next to what it acts on.
- **Do** group a result row's facts the way they are read: the value and what qualifies it;
  the place and what you need to dock; the trip.
- **Do** show a finder's filters as their summary line with CHANGE, and open the controls only
  on demand.
- **Do** name star, body and station types with their icons, the type as the accessible name.
- **Do** use icons for repeated row actions, with a Tip and a label, and words for
  primary and one-off actions.
- **Do** set numbers in tabular figures, right-aligned, units in Label Grey.
- **Do** give sizes in rem, so the commander's Text size scales them.
- **Do** put a new page in `app/src/lib/nav.ts`, in the domain whose job it serves.
- **Do** keep the route chip in the top bar on every page and a copy icon beside every system name.
- **Do** dim the page behind anything that takes over from it.
- **Do** keep the patterns that work: the Settings row, the Controls "About this setting" column, ship
  cartoons, plain-word status and errors.

### Don't:

- **Don't** colour read-only data orange, use steel-blue for anything but a plan, or use a colour
  that is not on the list.
- **Don't** set a page's own width or stretch a row across the window; the layout places it.
- **Don't** colour a name orange, or lift every name on a page.
- **Don't** put read-only tiles, specs, chips or cards in cells, or a page tile on Hull.
- **Don't** fill anything on a page but its primary button and a toggle that is on, or show more
  than one primary button.
- **Don't** use red for stale data, warnings, health issues, decoration or emphasis; Red Low
  only for a fact on the list, with its second cue.
- **Don't** put text the commander needs in order to act in Orange Dim or Grey Dim.
- **Don't** select a row or tile by default; a selection shows only with its drawer or
  keyboard focus.
- **Don't** add a third level of pages, a second row to the top bar or a band over the page.
- **Don't** give a result row a column per field.
- **Don't** put repeated words like ADD STOP on every row, or hide row actions until hover.
- **Don't** make the ranked value the smallest text in a row.
- **Don't** draw a warning or error as a solid colour block.
- **Don't** scale text with the window, or write a size in px that should follow Text size.
- **Don't** use a second typeface, a radius, a shadow, a gradient on a surface, a glow, an
  animation or a page transition. A brief confirmation is the one timed change allowed.
- **Don't** use Frontier art, fonts, icons or screenshots, or any language but English.
