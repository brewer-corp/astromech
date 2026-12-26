import { expect, it } from "vitest";
import type { TextSize } from "./api/types/TextSize";
import { settledStep } from "./scale.svelte";

// DESIGN.md The Text Size Rule: what the window draws, and saves, for each text size a config can hold.
it.each<[TextSize | null, number]>([
  [null, 100],
  // Over the largest step: revision 5's own pick for a 1440p or 4K display.
  [145, 100],
  [160, 100],
  [180, 100],
  // Any other percentage goes to the nearest step, a tie to the smaller.
  [115, 110],
  [105, 100],
  [50, 90],
  [90, 90],
  [100, 100],
  [130, 130],
  ["smaller", 90],
  ["normal", 100],
  ["larger", 110],
])("a saved text size of %s is drawn at %i", (saved, step) => {
  expect(settledStep(saved)).toBe(step);
});
