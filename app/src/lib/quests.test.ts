// What the quests read from the core's combined answer, on the one recorded for two ships' loadouts
// (preview/fixtures/quests.json): a swap in each state, a material both ships want, a trade for each kind
// of trader and one after collecting. The next tests are the pages'.
import { describe, expect, it } from "vitest";
import recorded from "../preview/fixtures/quests.json";
import type { CombinedPlanResult, Trip } from "./engineering";
import { earmarks, jobLeft, neededLookups, questOf, stopJobs, swapsAt, usedBy, wantedMaterials, type Quest } from "./quests";

const c = recorded.combined as unknown as CombinedPlanResult;
const trip = recorded.trip as unknown as Trip;
const [krait, anaconda] = [c.ships[0]!, c.ships[1]!];
const steps = (q: Quest) => q.steps.map((s) => s.id);
const step = (q: Quest, id: string) => q.steps.find((s) => s.id === id);

describe("questOf", () => {
  it("has one line for each kind of thing left, and none for the swap the journal says is made", () => {
    const q = questOf(c, krait, trip, "b");
    expect(steps(q)).toEqual(["buy", "stored", "strip", "collect", "trade", "craft", "unlock"]);
    // Five swaps and three targets; the thrusters are fitted already.
    expect([q.done, q.total]).toEqual([1, 8]);
    expect(step(q, "buy")).toMatchObject({ text: "Buy 2 modules", detail: "6A Power Plant, 2D Beam Laser (gimballed)", go: { href: expect.stringContaining("#/places/outfitting/Power%20Plant") as string } });
  });

  it("counts for a ship what that ship waits for, not what the other one does", () => {
    expect(step(questOf(c, krait, null, "b"), "collect")?.text).toBe("Collect 12 materials");
    expect(step(questOf(c, anaconda, null, "b"), "collect")?.text).toBe("Collect 4 materials");
    // The core's amounts cover both ships, so under one ship's name there are none.
    expect(step(questOf(c, anaconda, null, "b"), "collect")?.detail).toBe("Datamined Wake Exceptions, Chemical Manipulators, Eccentric Hyperspace Trajectories, Polonium");
  });

  it("names the module an engineer is missing for", () => {
    expect(step(questOf(c, krait, trip, "b"), "unlock")?.text).toBe(`Unlock an engineer for ${trip.blocked[0]!.job.slot_name}: ${trip.blocked[0]!.job.what}`);
  });

  it("says a swap the core refuses can't be made, and why", () => {
    const q = questOf(c, anaconda, null, "b");
    expect(step(q, "refused")?.detail).toMatch(/doesn't go in Power plant/);
    expect(q.done).toBe(0);
  });

  it("is finished once every change is made", () => {
    const done = recorded.finished as unknown as CombinedPlanResult;
    const q = questOf(done, done.ships[0]!, null, "b");
    expect(steps(q)).toEqual(["finished"]);
    expect([q.done, q.total]).toEqual([2, 2]);
  });

  it("isn't finished while the core turns a target down", () => {
    // Refused as engineering: a fault the recorded loadouts lack.
    const done = structuredClone(recorded.finished) as unknown as CombinedPlanResult;
    Object.assign(done.ships[0]!.targets[0]!, { from: null, note: "No such blueprint for this module." });
    expect(steps(questOf(done, done.ships[0]!, null, "b"))).toEqual(["refused"]);
  });
});

it("a material is wanted up to the core's count for all ships, and up to what a trade takes of it", () => {
  const w = wantedMaterials(c);
  expect(w.get("dataminedwake")?.until).toBe(10);
  // Only collected to be traded for arsenic, which has two trades ready besides.
  expect(w.get("polonium")).toMatchObject({ until: 1, line: null });
  expect(w.get("arsenic")?.ready.map((t) => t.give_name)).toEqual(["Sulphur", "Iron"]);
  expect(w.get("arsenic")?.later.map((t) => t.give_name)).toEqual(["Polonium"]);
  expect(usedBy(c, "dataminedwake").map((u) => u.ship)).toEqual([7, 3]);
  expect(usedBy(c, "cadmium").map((u) => u.ship)).toEqual([7]);
});

it("a trader has its own kind's swaps, and Any has them all", () => {
  expect(swapsAt(c, "raw").ready.every((t) => t.trader === "Raw material trader")).toBe(true);
  expect(swapsAt(c, "raw").later.map((l) => l.step.id)).toEqual(["polonium"]);
  expect(swapsAt(c, "encoded").later).toEqual([]);
  expect(swapsAt(c, "any").ready).toEqual(c.trades);
});

it("a faction state is needed for each material it drops that is still to collect", () => {
  expect(neededLookups(c).map((l) => [l.query, l.finds.map((f) => f.id)])).toEqual([
    ["famine", ["dataminedwake", "hyperspacetrajectories"]],
    ["pharma", ["pharmaceuticalisolators"]],
  ]);
});

it("keeps only the stored copy the core picked", () => {
  expect([...earmarks(c)]).toEqual([["slot:1|int_hyperdrive_size5_class5|FSD_LongRange|3", { ship: 7, slot: "Frame shift drive" }]]);
});

it("a followed trip's stop has its engineer's jobs, each until the core has nothing left of it", () => {
  const followed = { ship_id: 7, stops: trip.stops };
  const [stop] = stopJobs(followed, "DECIAT", "Felicity Farseer");
  expect(stop?.jobs.map((j) => j.kind)).toEqual(["grades", "experimental"]);
  expect(stopJobs(followed, "Deciat", "Professor Palin")).toEqual([]);
  // The grades crafted, the experimental not yet.
  const crafted = structuredClone(krait);
  crafted.targets.find((t) => t.slot === "FrameShiftDrive")!.steps = [];
  expect(stop?.jobs.map((j) => jobLeft(j, crafted))).toEqual([false, true]);
});
