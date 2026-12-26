// The page layouts' shared numbers (DESIGN.md Page layouts). They are px at 100 percent Text size, as
// the CSS's rem is; a layout compares them with a measured width through `at100`.

/** Between a Workbench's inputs and its result, as --sp-12 in tokens.css. */
export const GUTTER = 53.6;

/** A measured width in CSS px, as px at 100 percent Text size (`step` in percent). */
export function at100(width: number, step: number): number {
  return (width * 100) / step;
}

/**
 * What the top bar shows, by the narrowest window (px at 100 percent Text size) each part needs
 * (DESIGN.md Top bar): the widths at which the bar fits its longest route chip, measured at every
 * Text size step by App.browser.test.ts, which fails when a label or an icon outgrows its step.
 */
export const TOP_BAR = {
  /** Controls and Settings keep their words, else an icon each. */
  utilities: 1800,
  /** The domains keep their icons beside their words. */
  icons: 1600,
  /** ASTROMECH stands beside the emblem. */
  wordmark: 1450,
  /** Find or plot is a box, else an icon that opens it over the bar. */
  find: 1245,
  /** Every domain keeps its word, else an icon each but the open one. */
  labels: 1095,
  /** The open domain keeps its word, and the route chip the next system's name, cut shorter. */
  active: 845,
};

/** The narrowest window with the sidebar beside the page; below it, a band across the page. */
export const SIDEBAR = 1056;
