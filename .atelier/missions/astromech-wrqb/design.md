# Design — astromech-wrqb

Visual and interaction specification settled with Sumeet on `spike/ui-overhaul` (`9e29594a`).

---

## 1. Visual Language (`DESIGN.md` Revision 6)

- **Surfaces:** Flat matte smoked charcoal (`--ground: #131418`, `--surface: #18191e`, `--surface-solid: #1b1c22` for opaque dropdowns/drawers, translucent smoked `--panel-bg` with subtle hairline `--panel-border` and opposing `1.5px` corner ticks on major panels). No brown-orange mud, no glossy bevels, no skeuomorphic borders.
- **Hierarchy & Colour Roles:**
  - Primary data and active labels: crisp white (`#f3f5f8`).
  - Secondary metadata and units: calm cool grey.
  - Elite Orange (`#ff7100`): primary CTA (with subtle `7px` top-right chamfer), active navigation indicator, live operational status, and **installed** ship engineering hexes.
  - Balanced Steel-Blue (`--plan-icon: #6eaad4` for icons/hexes, `--plan: #a6bbd1` italicized for labels, `--plan-soft` / `--plan-border` for card highlights): **planned** upgrades, swapped modules, earmarked stored hardware, and materials still short for active loadouts.
- **Typography & Scaling:** `100%` (`16px` root) default on every display; user steps `[90, 100, 110, 120, 130]` in `Settings`. Section headers feature a vertical accent notch and fading hairline rule. Expanded spacing scale adds `--sp-5: 1.45rem` so framed panels and telemetry blocks breathe cleanly away from corner brackets.
- **Iconography:** Unified SVG icon set (`Glyph.svelte`) across top domains, sidebar items, station services, faction/system states, and actions. `ShipIcon.svelte` normalizes ship type casing and renders clean top-down geometric SVG silhouettes for post-2024 hulls (`python_nx`, `mandalay`, `type8`, `cobramkv`, `corsair`, `panthermkii`, `lakonminer`, `explorer_nx`, `mediumtransport01`, `smallcombat01_nx`) with graceful fallback if a PNG fails to load.
- **Tooltips & Timestamps:** Hover tooltips (`tip.ts`) wait briefly before appearing and never jump into the user's way while scanning. Timestamps render in human-friendly local/relative form rather than raw UTC ISO strings.

---

## 2. App Frame & Navigation Architecture

- **Top Bar:** Single-row masthead with framed corner-ticked `ASTROMECH` wordmark, three domain clusters separated by slanted hairline dividers, right-aligned utility destinations (`Controls`, `Settings`), and a compact Route Chip that opens the slide-over Route Drawer:
  - Cluster 1 (Live): `Now`
  - Cluster 2 (Ships & Gear): `Fleet` · `Engineering`
  - Cluster 3 (Galaxy & Ops): `Trade` · `Exploration` · `Galaxy`
  - Utility: `Controls` · `Settings`
- **Contextual Left Sidebar (`NavSidebar.svelte`):** Flat smoked slabs (`8px` gap, diamond-pipped group headers, amber-tinted active item with `3px` edge and corner bracket):
  - `Now`: Overview, Docked Station, Session, Mining Run
  - `Fleet`: Fixed Ship Selector list (with ship icons + active ship cue) + Storage & Gear (`Stored Modules`, `Suits & Weapons`)
  - `Engineering`: Progress (`Materials`, `Engineers`) + Source Finders (`Material Traders`, `Raw Sites`, `Faction States`)
  - `Trade`: Market (`Sell Commodity`, `Buy Commodity`, `Sell My Cargo`, `Trade Routes`) + Operations (`Mining Hotspots`, `Colonisation`)
  - `Exploration`: Survey (`Current System`, `Biology`)
  - `Galaxy`: Station Finders (`Services`, `Outfitting`, `Shipyard`) + Commander (`Powerplay`, `Logbook`)
  - `Controls`: My Controller, All Keybinds, Presets, Key Tester
  - `Settings`: General, Data Sharing, Diagnostics, Voice Tester
- **Route Handling:** Persistent `Route finished` banner is removed. Active/followed routes appear as a clean chip in the top bar (and as a quest on `Now`) opening a slide-over Route Drawer (`Escape` or backdrop/close button dismisses).
- **Bottom Status Bar (`StatusBar.svelte`):** Live system, ship, game running state, and core health live here with slanted dividers and a diamond status pip.
- **Inspector Drawers (`Split.svelte`, `Board.svelte`, `ListDetail.svelte`):** Main grids and lists (`Materials`, `Unlocks`, `Stored Modules`, `Exploration`, `Suits`) keep full horizontal width; clicking an item opens a non-blocking right-docked Inspector Drawer (`×` + `Escape`) instead of squeezing the main view in half.

---

## 3. Controls, Settings & Station Polish

- **No Setup Wizard:** App opens directly onto `Now`. Legacy `#/setup` routes and tray `setup` clicks land on `Settings`.
- **Direct Settings (`Settings`, `Callouts`, `Data Sharing`):**
  - Elite folders (`Bindings`, `Journals`) detected and editable directly in `Settings`.
  - Push-to-talk and Kill switch use inline press-to-bind capture with clash check.
  - Microphone uses an opaque `<Dropdown>` plus inline level check and Calibration dialog.
  - All boolean switches (`Start with Windows`, `In-flight corner popups`, every individual callout, `Share with EDDN`, `Share with EDSM`) use a fixed-width two-state `<Toggle>` switch with zero layout shift.
  - Fix awkward copy (`s quiet after it speaks` -> clear cooldown label, e.g., `Cooldown` with `s` suffix).
  - Replace disconnected far-away status text with localized inline errors and transient toast notifications (`Toasts.svelte`).
- **Station View:** Remove redundant `"up to large"` beside `"1 large · 2 medium · 4 small"`, remove bare `"links"` heading, add faction/state/service icons, and apply subtle smoked panel framing.

---

## 4. Fleet Hangar: Pure Read-Only `Fitted` vs Named Loadouts

- **Mental Model:**
  - **`Fitted`** is pure read-only journal ground truth: static 2-row cards (Row 1: `[6A] Shield Generator`, Row 2: orange installed `[Hexes] Blueprint · Experimental` + quality `%`), zero click handlers or edit chevrons.
  - **Named Loadouts** (`+ New loadout`, `Rename`, `Duplicate`, `Delete` in overflow menu) start as drafts until the commander clicks the calm smoked outline button **`Set as active`**, which activates tracking across `Now` and dedicated views.
- **Unified Outfitting Telemetry Card:** Headline gauges (`Jump`, `Shields`, `Speed`, `Power` with 10%-notched bars) plus an integrated footer toggle (`Full ship specs` / `Compare vs Fitted`) expanding a responsive 3x2 multi-column stat grid (`Stats.svelte`) with proper `%` units on resistances and inline `now -> plan (+delta)` readouts.
- **2-Row Module Cards (Loadout mode):**
  - Row 1: Class/rating badge + Module name (omit redundant `"Optional 1 (size 6)"` / `"Utility 1"` labels; show bay size only when undersized or Military). Empty/stripped slots show bay class + dashed border + italicized *`Empty`* and open straight into `Swap module`.
  - Row 2: Unified `[Hexes] Blueprint · Experimental` (installed orange hexes; planned steel-blue hexes + italicized steel-blue text).
- **Inline Workshop Drawer:** Generous top padding and a single unified header bar (`Engineering | Swap module` + contextual `Find to buy` / `Reset slot`; no `Engineers` button):
  - **Engineering tab:** Direct-manipulation clickable blueprint rows with interactive `G1-G5` hexes (live hover preview, fitted orange hexes + quality `%` inline) and clickable experimental chip rack (zero `<select>` dropdowns; selected highlight stays visible on hover).
  - **Swap module tab (`ModulePicker.svelte`):** Lists compatible hardware from `Stored Modules` at the top, followed by direct tabs + Class x Rating pills for Core/Armour or a searchable family list + `Strip slot` for Hardpoints/Utility/Optional.

---

## 5. Slim `Now > Active Quests` & Quest-Aware Dedicated Views

- **`Now > Active Quests` (`QuestLog.svelte`):** Strictly a lightweight progress tracker unifying followed routes and active ship loadouts. Each quest shows its header/progress bar and a 1-line-per-objective checklist with a single action button jumping straight into the real tool:
  - `Acquire modules` -> `Galaxy > Outfitting`
  - `Collect missing materials` -> `Engineering > Materials`
  - `Exchange swaps at Material Traders` -> `Engineering > Material Traders`
  - `Visit engineers` -> `Follow trip` (loads into Route Drawer)
  - Never duplicates material tables, swap tables, or farming paragraphs inside `Now`.
- **Dedicated Views (Quest-Aware):**
  - **`Engineering > Materials`:** Standalone `Shopping list` tab removed. Pure `Raw | Manufactured | Encoded | On foot` trader grids with shortage counts on tabs, desired amounts (`4 / 12`) in distinct colour directly on each tile, steel-blue highlight frame + corner tick on tiles still needing collection (including `0` held), and a `Needed by loadouts` filter toggle.
  - **`Engineering > Material Traders`:** Swap counts on `Raw / Manufactured / Encoded` buttons + `"Swaps for active loadouts"` panel directly above the nearest-trader finder.
  - **`Engineering > Faction States`:** 1-click `"Needed by active loadouts"` chips launching the HGE/wake faction search immediately.
  - **`Galaxy > Outfitting`:** 1-click `"To buy for active loadouts"` chips launching station outfitting search for swapped modules immediately.
  - **`Fleet > Stored Modules`:** Highlights stored hardware earmarked by an active loadout with a steel-blue `For <Ship>` tag.
