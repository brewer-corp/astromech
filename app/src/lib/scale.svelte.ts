/**
 * Text size (DESIGN.md Typography, The Text Size Rule): the commander's choice of one root font
 * size, as on any web page. It sets the `html` font size and nothing else does; every size that
 * should grow with the text is in rem, so a bigger window shows more and a resize changes nothing.
 *
 * The core's config (`[window] text_size`) holds the step. It starts at 100 percent on every
 * display. This file alone moves a value an older release saved to one of today's steps
 * (`settledStep`) and saves it once; the core reads any percentage as it is.
 */
import type { LegacyTextSize } from "./api/types/LegacyTextSize";
import type { TextSize } from "./api/types/TextSize";
import { coreCall } from "./core";

/** The steps, in percent of a 16 px root (the core's `TEXT_SIZE_STEPS`). */
export const STEPS = [90, 100, 110, 120, 130] as const;

const LARGEST = STEPS[STEPS.length - 1]!;

/** The step nearest `percent`; a tie goes to the smaller. */
function nearestStep(percent: number): number {
  return STEPS.reduce((best, s) => (Math.abs(s - percent) < Math.abs(best - percent) ? s : best), STEPS[0]);
}

/** The words saved before DESIGN.md revision 5. */
const LEGACY: Record<LegacyTextSize, number> = { smaller: 90, normal: 100, larger: 110 };

/**
 * The step to draw a saved text size at. A percentage over the largest step (145, 160 or 180) was
 * picked from the display's height by revision 5's first run, not by the commander, so it goes
 * back to 100, not to 130.
 */
export function settledStep(saved: TextSize | null): number {
  if (saved === null) return 100;
  if (typeof saved === "string") return LEGACY[saved];
  return saved > LARGEST ? 100 : nearestStep(saved);
}

const state = $state({ step: 100 });

/** The step the window is drawn at now. */
export const scale = {
  get step() {
    return state.step;
  },
};

function apply(step: number) {
  state.step = step;
  document.documentElement.style.fontSize = `${step}%`;
}

let started: Promise<boolean> | null = null;

/** Draw the window at the saved text size, saving the settled step first when it differs. Once the
 * size is read and, if it had to be, saved, this does nothing; until then (the core not up yet,
 * or the config not writable) each call tries again, drawing at the settled step meanwhile. */
export function startScale(): Promise<boolean> {
  started ??= (async () => {
    const r = await coreCall("window_settings");
    if (r.ok) {
      const step = settledStep(r.text_size);
      apply(step);
      if (step === r.text_size || (await coreCall("set_window", { text_size: step })).ok) return true;
    }
    started = null;
    return false;
  })();
  return started;
}

/** Forget the start, for a test that starts the window again from a fresh fake core. */
export function resetScale(): void {
  started = null;
  apply(100);
}

/** Save a step and draw the window at it at once; the error is the core's. */
export async function setTextSize(step: number): Promise<string | null> {
  const r = await coreCall("set_window", { text_size: step });
  if (!r.ok) return String(r.error);
  apply(step);
  return null;
}
