// The page layouts' shared numbers (DESIGN.md Page layouts). A page never uses them for a width of
// its own; it hands its layout a count (tile columns) and the layout works out the width. They are
// px at 100 percent Text size, as the CSS's rem is; a layout compares them with a measured width
// through `at100`.

/** The side panel's content width (DESIGN.md Side panel), as --panel in tokens.css. */
export const PANEL = 320;
/** The side panel's whole track: its content, its 24 px padding and its 1 px orange line. */
export const PANEL_TRACK = PANEL + 24 + 1;
/** Between the content and the side panel, or the inputs and the result. */
export const GUTTER = 48;
/** A tile column's width when a side panel sits beside the tiles (DESIGN.md: 200–240 px). */
export const TILE = 200;
/** A tile grid's row-head column, budgeted ("Category 1", "Mechanical components"). */
export const HEAD = 128;
/** Between tiles. */
export const TILE_GAP = 8;

/** The narrowest a tile grid of `cols` columns keeps its tiles at TILE, so a panel fits beside it. */
export function tilesMin(cols: number, heads = false): number {
  return cols * TILE + (cols - 1) * TILE_GAP + (heads ? HEAD + TILE_GAP : 0);
}

/** A measured width in CSS px, as px at 100 percent Text size (`step` in percent). */
export function at100(width: number, step: number): number {
  return (width * 100) / step;
}

/** The content's width beside a side panel in a layout `width` wide. */
export function besidePanel(width: number): number {
  return width - GUTTER - PANEL_TRACK;
}

/** Whether a side panel goes below the content: a `width` too narrow for `min` beside the panel. */
export function stacks(width: number, min: number): boolean {
  return width > 0 && besidePanel(width) < min;
}

/**
 * The dock width (DESIGN.md Route sidebar): the narrowest window, in px at 100 percent Text size,
 * at which the widest finder row with a result selected (Mining hotspots: its own group is text
 * and it has a trip) keeps its full rows clear of its side panel beside the docked sidebar. In rem,
 * so it holds at every Text size step; measured by App.browser.test.ts at every step: 1,667 px at
 * 100 percent (up 8 px from 1,659 for the trailing detail chevron on selectable rows). A 1920 x 1080
 * display docks at 100 and 115 percent, and a 2560 x 1440 one at its 145 percent (1,765 px). The
 * test fails when any finder's row grows past it, or when it is more than about 6 px wider than
 * Mining hotspots needs.
 */
export const DOCK = 1667;
