// What Escape closes (DESIGN.md Escape): one press closes the topmost open layer and nothing else.
// A layer is anything that opens and closes with Escape: the inspector drawer, a finder's
// filters, the route over the page, a popover, a dialog. Each joins with its own way of closing
// for as long as it is open, and knows nothing of the others:
//
//   $effect(() => {
//     if (open) return layer("page", close);
//   });
//
// Keep what the effect reads down to whether it is open: run again, it would join as the newest.
//
// This is the window's one Escape listener; a component adding its own would race it. A control
// that uses Escape itself while it has the keyboard (suggestions under an input, a search it
// clears) handles it on its own element and calls preventDefault, and no layer closes.

/**
 * How high a layer sits, lowest first: in or over the page, the frame's over the page, a popover
 * (anything pressed or focused outside closes it, so nothing opens over it but a dialog), a dialog.
 * Of two at the same height the later one is on top. A drawer can open under the frame's layer
 * (a page loading beneath it), so the order they opened in is not enough.
 */
const HEIGHTS = ["page", "frame", "popover", "dialog"] as const;
export type LayerHeight = (typeof HEIGHTS)[number];

/** The open layers, the topmost last. */
let layers: { height: number; close: () => void }[] = [];

function key(e: KeyboardEvent) {
  if (e.key !== "Escape" || e.defaultPrevented) return;
  // An open native list takes Escape itself.
  if (e.target instanceof Element && e.target.closest("select")?.matches(":open")) return;
  e.preventDefault();
  layers.at(-1)?.close();
}

/** Join the open layers; the return leaves them, however it was closed. */
export function layer(height: LayerHeight, close: () => void): () => void {
  const mine = { height: HEIGHTS.indexOf(height), close };
  if (!layers.length) window.addEventListener("keydown", key);
  layers = [...layers.filter((l) => l.height <= mine.height), mine, ...layers.filter((l) => l.height > mine.height)];
  return () => {
    layers = layers.filter((l) => l !== mine);
    if (!layers.length) window.removeEventListener("keydown", key);
  };
}
