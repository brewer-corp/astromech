import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { cleanup, render } from "@testing-library/svelte";
import { tick } from "svelte";
import Toasts, { notify } from "./Toasts.svelte";

const said = () => [...document.querySelectorAll(".toasts p")].map((p) => p.textContent?.trim());

beforeEach(() => void vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout"] }));
afterEach(() => {
  cleanup();
  vi.useRealTimers();
});

it("stacks what it is told, the same words once, and each goes after its time", async () => {
  render(Toasts, { status: null });
  notify("Saved");
  await tick();
  vi.advanceTimersByTime(2000);
  notify("Could not save the bindings", "error");
  notify("Saved"); // again: restarts, so it is the newest
  await tick();
  expect(said()).toEqual(["! Could not save the bindings", "Saved"]);

  vi.advanceTimersByTime(3000); // 5 s after the first "Saved", 3 s after the second
  await tick();
  expect(said()).toEqual(["! Could not save the bindings", "Saved"]);
  vi.advanceTimersByTime(1000);
  await tick();
  expect(said()).toEqual(["! Could not save the bindings"]);
  vi.advanceTimersByTime(4000);
  await tick();
  expect(said()).toEqual([]);
});
