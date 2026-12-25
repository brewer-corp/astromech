# Design — astromech-p6lu (GPUI Native Surfaces)

The 25 full-window screens in Electron/Svelte follow `DESIGN.md` unchanged. This file specifies
the two compact native GPUI surfaces owned by `astromech-core.exe`.

Both surfaces obey `DESIGN.md`'s fixed rules: Void (`#0c0d0f`), Hull (`#1a1310`), Hull Raised
(`#241811`), Seam (`#3a2716`), Orange (`#ff7100` / Lit `#ffa04a` / Mid `#d97a34`), neutral
greys (`#ffffff`, `#e0e0e0`, `#c4c4c4`, `#8c8c8c`), Alarm Red (`#f0412e`) for hard errors only,
Saira Semi Condensed with tabular figures (`tnum`), `0 px` square corners, no drop shadows or
blur glow, and plain English copy (`docs/V1-DESIGN.md §6.5`).

---

## 1. Tray Popover (replaces the Win32 `HMENU`)

A Steam-inspired, Elite-styled borderless popup (`WindowKind::PopUp`, `300 px` wide at 100%
DPI, auto-height, `1 px` Seam border on Void, anchored cleanly inside the display's work area
above/beside the tray icon). Dismisses on outside click, `Esc`, or after clicking an action.
Left-clicking the tray icon opens/focuses the full Electron window (preserving current muscle
memory); right-clicking opens the popover (or left-click opens popover if configured later —
default keeps left-click = open window, right-click = popover so existing users and smoke
behaviour stay unsurprising).

### Layout (top to bottom)

1. **Header strip** (Hull background, `1 px` Orange bottom hairline):
   - Left: `ASTROMECH` wordmark (White, caps, tracked).
   - Right: compact state indicator dot/text — `Waiting for Elite` (Label Grey), `Active · Voice
     ready` (Options Grey / Orange Lit dot), `Paused` (Orange Mid), or `Kill switch on` (Orange
     with `!`).
2. **Live context strip** (shown only when Elite is running or a route is active, Hull):
   - Current system & ship (Options Grey), and if following a route: `Next: <system>` (Orange
     Lit) with `<n> of <N>` (Label Grey, tabular).
3. **Attention block** (shown only when needed, one row per active condition, `1 px` Seam
   divider):
   - Crash last run → `Save diagnostics…` (Alarm Red `!`, Options Grey label).
   - Unfinished setup → `Finish setup: <first missing>…` (Orange `!`, Options Grey label).
   - Update ready → `Restart to update to <ver>` (Orange text, raised hover).
4. **Primary action**:
   - Full-width `OPEN ASTROMECH` button (filled Orange, On Orange text — the popover's one solid
     fill, obeying `DESIGN.md`'s One Fill Per Page rule).
5. **Controls section** (`1 px` Seam divider):
   - `Pause voice` / `Resume voice` toggle row (check/state indicator on right, Row Hover).
   - `Kill switch` / `Re-arm` row (shown while session is active; Orange text when killed).
   - `In-flight popups` quick toggle (only if enabled/useful; or keep in Settings so the popover
     stays sparse — default: keep in Settings so the popover stays uncluttered).
6. **Footer section** (`1 px` Seam divider):
   - `Check for updates` (or `Checking…` / `Downloading…`, disabled while busy).
   - `Quit astromech`.

---

## 2. In-Flight Corner Callout Popup

A compact, non-activating, click-through (`WS_EX_NOACTIVATE | WS_EX_TOPMOST | WS_EX_TRANSPARENT`)
borderless card anchored to the **top-right** corner of the primary (or Elite's) monitor work
area (`24 px` inset, `340 px` wide, `1 px` Seam border, `2 px` Orange left accent bar, Void
background at ~92% opacity so it reads clearly over space without hiding the cockpit).

**Rules:**
- **Never steals focus** and never accepts mouse or keyboard input.
- **Only shows what Elite's HUD doesn't already show prominently** (`AGENTS.md`):
  - **Route arrival card** (fired on `FSDJump` while following a route):
    - Top line: `ROUTE · STOP <n> OF <N>` (Label Grey, caps) + remaining jumps.
    - Main line: **Next stop system name** (Title/Name White or Orange Lit if final stop) +
      scoopable (`KGBFOAM`, Orange Mid) or neutron (White) mark + `Refuel` / `Off route` tag
      in Orange when applicable.
    - Secondary line: `Copied to clipboard` (Prose Grey) when auto-copied, plus leg distance
      in `ly` (tabular).
  - **General callout card** (optional bridge for `astromech-announce` non-HUD reactions such as
    high-value biology/mapping bodies, prospector hits, arrival shopping-list notes):
    - Top line: callout category (`EXPLORATION`, `MINING`, `ARRIVAL`, `DOCKING` — Label Grey).
    - Body: concise 1–2 line summary (Options Grey, max 2 lines, never a paragraph).
- **Lifecycle:** Appears cleanly with no spinning animation loop; stays visible for `6 s`
  (configurable later), then closes/hides cleanly (`0%` CPU/GPU between popups). A newer
  callout replaces the current card in place rather than stacking a pile of windows.
- **Setting:** `Settings → General` (or `Callouts`) gains an **In-flight corner popups** toggle
  (on by default), persisted in `astromech.toml` under `[window]` or `[callouts]`, so VR-only
  or audio-only commanders can turn desktop popups off.
