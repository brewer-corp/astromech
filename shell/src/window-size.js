/**
 * The window's sizes in logical px (Electron's own unit): DESIGN.md's 1100 x 700 minimum, which
 * every page is designed and checked at, and the size a new window opens at. A display whose
 * work area leaves less room than either gets the window at the room it has instead, and the
 * page scrolls: a minimum larger than the display would hold the window partly off screen
 * (astromech-7o1g). The same rule as the Tauri host's (app/src-tauri/src/window_size.rs), with
 * its cases in test/window-size.test.js.
 */

/** @typedef {[width: number, height: number]} Size */

/** DESIGN.md's minimum window (Frame).
 * @type {Size} */
export const MINIMUM = [1100, 700];
/** The size a new window opens at.
 * @type {Size} */
export const START = [1200, 800];

/**
 * The minimum and the opening size for a window with `room`: the content size the display's
 * work area leaves once the window's own frame (title bar, borders) is taken off.
 * @param {Size} room
 * @returns {{ min: Size, start: Size }}
 */
export function fit(room) {
  /** @type {(size: Size) => Size} */
  const cap = ([w, h]) => [Math.min(w, room[0]), Math.min(h, room[1])];
  return { min: cap(MINIMUM), start: cap(START) };
}

/**
 * A work area smaller than this either way isn't a display to fit a window to: a session with
 * none (a headless run, a remote session going away) reports one of a pixel or so, and fitting
 * to it would shrink the window to nothing.
 */
const NO_DISPLAY = 200;

/**
 * The window's sizes on the display it is on, from that display's work area and the window's
 * own outer and content sizes: the room for its content, its content's minimum and opening
 * size, and the minimum as Electron sets one, which is of the outer size. Null when the work
 * area is no display's, and the window is then left as it is.
 * @param {{ width: number, height: number }} workArea
 * @param {Size} outer
 * @param {Size} content
 * @returns {{ room: Size, min: Size, start: Size, outerMin: Size } | null}
 */
export function sizesOn(workArea, outer, content) {
  if (workArea.width < NO_DISPLAY || workArea.height < NO_DISPLAY) return null;
  /** @type {Size} */
  const frame = [Math.max(0, outer[0] - content[0]), Math.max(0, outer[1] - content[1])];
  /** @type {Size} */
  const room = [Math.max(0, workArea.width - frame[0]), Math.max(0, workArea.height - frame[1])];
  const { min, start } = fit(room);
  return { room, min, start, outerMin: [min[0] + frame[0], min[1] + frame[1]] };
}
