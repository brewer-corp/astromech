// The page layouts' shared numbers (DESIGN.md Page layouts). They are px at 100 percent Text size, as
// the CSS's rem is; a layout compares them with a measured width through `at100`.

/** Between a Workbench's inputs and its result, as --sp-12 in tokens.css. */
export const GUTTER = 53.6;

/** A measured width in CSS px, as px at 100 percent Text size (`step` in percent). */
export function at100(width: number, step: number): number {
  return (width * 100) / step;
}

/**
 * The dock width (DESIGN.md Route sidebar): the narrowest window, in px at 100 percent Text size,
 * at which the widest finder row (Mining hotspots: its own group is text and it has a trip) keeps
 * its whole row clear of its open drawer beside the docked sidebar. In rem, so it holds at every
 * Text size step; measured by App.browser.test.ts at every step. A 1920 x 1080 display docks at
 * 100 percent, and a 2560 x 1440 one at every step. The test fails when any finder's row
 * grows past it, or when it is more than about 6 px wider than Mining hotspots needs.
 */
export const DOCK = 1880;
