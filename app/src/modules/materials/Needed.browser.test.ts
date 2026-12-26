// What the active loadouts need, marked on the Materials grids, on two ships' recorded loadouts
// (test/quests.ts) over the materials world's inventory, which holds none of most of it.
import { afterEach, beforeEach, expect, it } from "vitest";
import { cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/svelte";
import { answer, idle } from "../../test/transport";
import { answerFor, flyQuests } from "../../test/quests";
import type { Plan } from "../../lib/engineering";
import View from "./View.svelte";

const tile = (name: string) => screen.getByRole("button", { name: new RegExp(`^${name}, \\d+ of `) });
const drawer = async () => within(await screen.findByRole("complementary", { name: "Details" }));

beforeEach(() => flyQuests());
afterEach(() => {
  cleanup();
  location.hash = "";
});

it("counts what is short on each kind and marks its tiles, for all the ships together", async () => {
  location.hash = "#/materials?kind=encoded";
  render(View);
  await idle();
  expect(screen.getByRole("button", { name: /^Encoded, \d+ short$/, pressed: true })).toBeTruthy();
  // 5 for each ship.
  expect(tile("Datamined Wake Exceptions").getAttribute("aria-label")).toBe("Datamined Wake Exceptions, 0 of 100, 10 needed");
  expect(tile("Datamined Wake Exceptions").classList.contains("short")).toBe(true);
});

it("shows only the needed materials when asked, in the address so a quest can link to it", async () => {
  location.hash = "#/materials?needed=1";
  render(View);
  await idle();
  expect(tile("Polonium")).toBeTruthy();
  expect(screen.queryByRole("button", { name: /^Carbon, / })).toBeNull();
  await fireEvent.click(screen.getByRole("button", { name: "All materials" }));
  await waitFor(() => expect(screen.getByRole("button", { name: /^Carbon, / })).toBeTruthy());
  expect(location.hash).toBe("#/materials");
});

it("opens on the first kind with something needed, and says so on one with nothing", async () => {
  // Nothing raw: the recorded loadouts need some of every kind.
  answer("engineering_plans", ({ plans }: { plans: Plan[] }) => {
    const r = answerFor(plans);
    return { ...r, materials: r.materials.filter((m) => m.kind !== "raw"), farm: r.farm.filter((f) => f.kind !== "raw") };
  });
  location.hash = "#/materials?needed=1";
  render(View);
  await idle();
  expect(screen.queryByRole("button", { name: /^Raw/, pressed: true })).toBeNull();
  expect(screen.getAllByRole("button", { name: /, \d+ of \d+, \d+ needed/ }).length).toBeGreaterThan(0);

  await fireEvent.click(screen.getByRole("button", { name: /^Raw/ }));
  await waitFor(() => expect(screen.getByRole("button", { name: /^Raw/, pressed: true })).toBeTruthy());
  expect(screen.getByText("The active loadouts need no raw materials.")).toBeTruthy();
  expect(screen.queryByText(/^Grade 1/)).toBeNull();
});

it("the drawer has the trades ready now, the one after collecting, and the ships' jobs", async () => {
  location.hash = "#/materials/arsenic";
  render(View);
  await idle();
  const d = await drawer();
  expect(d.getByText(/^Trade 108 Sulphur for 3/)).toBeTruthy();
  expect(d.getByRole("link", { name: "Polonium" }).getAttribute("href")).toBe("#/materials/polonium");
  expect(d.getByRole("link", { name: "Long Way Round" })).toBeTruthy();
  expect(d.getByRole("link", { name: "Heavy Lifter" })).toBeTruthy();

  await fireEvent.click(d.getByRole("link", { name: "Polonium" }));
  await waitFor(async () => expect((await drawer()).getByText("1 → 9 Arsenic")).toBeTruthy());
});

it("warns on the tile and in the drawer when more is needed than fits", async () => {
  // Over the cap: the recorded loadouts need less than one material's cap.
  answer("engineering_plans", ({ plans }: { plans: Plan[] }) => {
    const r = structuredClone(answerFor(plans));
    Object.assign(r.materials.find((m) => m.id === "dataminedwake")!, { need: 140, over_cap: true });
    return r;
  });
  location.hash = "#/materials/dataminedwake";
  render(View);
  await idle();
  expect(tile("Datamined Wake Exceptions").getAttribute("aria-label")).toMatch(/140 needed, more than fits at once$/);
  expect((await drawer()).getByText(/more than you can store at once: engineer in batches/)).toBeTruthy();
});
