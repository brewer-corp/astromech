import assert from "node:assert/strict";
import test from "node:test";
import { Crashes } from "../src/crashes.js";

test("a page that dies is reloaded, and one that keeps dying ends the shell", () => {
  const crashes = new Crashes(3, 60_000);
  assert.deepEqual([0, 1_000, 2_000, 3_000].map((at) => crashes.died(at)), ["reload", "reload", "reload", "exit"]);
});

test("deaths far apart are each reloaded", () => {
  const crashes = new Crashes(3, 60_000);
  const at = [0, 30_000, 59_000, 61_000, 100_000, 200_000];
  assert.deepEqual(at.map((t) => crashes.died(t)), ["reload", "reload", "reload", "reload", "reload", "reload"]);
});
