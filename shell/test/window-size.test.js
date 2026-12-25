import assert from "node:assert/strict";
import test from "node:test";
import { fit, MINIMUM, sizesOn } from "../src/window-size.js";

// The cases of app/src-tauri/src/window_size.rs: the two hosts fit a window the same way.
test("a display with room keeps the design's minimum", () => {
  assert.deepEqual(fit([1920, 1009]), { min: [1100, 700], start: [1200, 800] });
});

test("a short display gets the window at its room", () => {
  // 1366 x 768 at 100 percent: a 40 px taskbar and a 31 px title bar leave 697 px of height.
  assert.deepEqual(fit([1350, 697]), { min: [1100, 697], start: [1200, 697] });
});

test("the minimum follows the display the window is on", () => {
  // The same window (a 16 x 39 frame) on each display it is moved to, by work area.
  /** @type {[number, number][]} */
  const frame = [
    [1366, 736],
    [1920, 1048],
    [2560, 1408],
    [1296, 696],
  ];
  const mins = frame.map(([width, height]) => sizesOn({ width, height }, [1216, 839], [1200, 800])?.min);
  assert.deepEqual(mins, [[1100, 697], MINIMUM, MINIMUM, [1100, 657]]);
});

test("Electron's minimum is of the outer size: the content's minimum plus the frame", () => {
  assert.deepEqual(sizesOn({ width: 1920, height: 1040 }, [1216, 839], [1200, 800]), {
    room: [1904, 1001],
    min: [1100, 700],
    start: [1200, 800],
    outerMin: [1116, 739],
  });
  assert.deepEqual(sizesOn({ width: 1366, height: 728 }, [1216, 839], [1200, 800]), {
    room: [1350, 689],
    min: [1100, 689],
    start: [1200, 689],
    outerMin: [1116, 728],
  });
});

test("a work area that is no display's leaves the window as it is", () => {
  // What a session without a display reports (a headless run).
  assert.equal(sizesOn({ width: 1, height: 1 }, [1200, 800], [1200, 800]), null);
  assert.equal(sizesOn({ width: 0, height: 0 }, [1216, 839], [1200, 800]), null);
});
