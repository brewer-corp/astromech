import { describe, expect, it } from "vitest";
import sample from "../preview/fixtures/engineering.json";
import ships from "../preview/fixtures/ships.json";
import cases from "../../../crates/astromech-engineering/tests/planned-modules.json";
import { fittedLine, plannedEngineering, samePlan, savedPlan, saveShipBuilds, shipBuilds, shoppingChange, slotGroup, type Applied, type Fleet, type ModuleSwap, type Plan, type PlanResult, type Ship } from "./engineering";
import { setWindowState } from "./windowState.svelte";

describe("slotGroup", () => {
  // Every slot name in the preview's recorded fleets, and the military slot they lack.
  it.each([
    ["LargeHardpoint1", "Hardpoints"],
    ["MediumHardpoint2", "Hardpoints"],
    ["TinyHardpoint1", "Utility"],
    ["TinyHardpoint4", "Utility"],
    ["Armour", "Core"],
    ["PowerPlant", "Core"],
    ["MainEngines", "Core"],
    ["FrameShiftDrive", "Core"],
    ["LifeSupport", "Core"],
    ["PowerDistributor", "Core"],
    ["Radar", "Core"],
    ["FuelTank", "Core"],
    ["Slot01_Size6", "Optional"],
    ["Slot09_Size1", "Optional"],
    ["Military01", "Optional"],
    ["PlanetaryApproachSuite", null],
    ["ShipCockpit", null],
    ["CargoHatch", null],
    ["PaintJob", null],
    ["Decal1", null],
  ])("%s is %s", (slot, group) => {
    expect(slotGroup(slot)).toBe(group);
  });

  it("lists every recorded slot but the planetary approach suite", () => {
    const slots = new Set([...(ships.fleet.ships as Ship[]), ...(sample.fleet.ships as Ship[])].flatMap((s) => s.modules.map((m) => m.slot)));
    const listed = [...slots].filter((s) => slotGroup(s) === null);
    expect(listed).toEqual(["PlanetaryApproachSuite"]);
  });
});

describe("fittedLine", () => {
  it("names the applied blueprint, or stock, or nothing when the slot cannot be engineered", () => {
    const fsd = (sample.fleet.ships as Ship[]).find((s) => s.name === "Long Way Round")!.modules.find((m) => m.slot === "FrameShiftDrive")!;
    expect(fittedLine(fsd)).toBe("G3 25% Increased range");
    expect(fittedLine({ ...fsd, engineering: undefined })).toBe("Not engineered");
    expect(fittedLine({ ...fsd, group: null, engineering: undefined })).toBe("");
  });
});

describe("shoppingChange", () => {
  it("sends the ship and what its plan still has to collect, in the plan's order", () => {
    const plan = sample.plan as unknown as PlanResult;
    const c = shoppingChange(plan);
    expect(c.ship_id).toBe(plan.ship_id);
    expect(c.materials.map((m) => m.id)).toEqual(plan.farm.map((f) => f.id));
    expect(c.materials.map((m) => m.id).slice(0, 2)).toEqual(["dataminedwake", "pharmaceuticalisolators"]);
  });
  it("asks for each material until what was held plus what is left to collect", () => {
    const plan = sample.plan as unknown as PlanResult;
    const f = plan.farm[0]!;
    expect(shoppingChange(plan).materials[0]).toEqual({ id: f.id, until: f.have + f.collect });
  });
  it("sends an empty list for a plan with nothing left to collect", () => {
    const plan = { ...(sample.plan as unknown as PlanResult), farm: [] };
    expect(shoppingChange(plan).materials).toEqual([]);
  });
});

describe("samePlan", () => {
  const plan = (...swaps: ModuleSwap[]): Plan => ({ ...(sample.plan_input as unknown as Plan), swaps });
  const item = "int_hyperdrive_size5_class5";
  const bought = { slot: "FrameShiftDrive", item };
  const stored = { ...bought, stored: { item, system: "Sol", blueprint: "FSD_LongRange", grade: 3 } };
  it("tells a stored module from a bought one, and stored copies apart by any of their fields", () => {
    expect(samePlan(plan(stored), plan(bought))).toBe(false);
    for (const other of [{ system: "Deciat" }, { blueprint: "FSD_FastBoot" }, { grade: 4 }, { storage_slot: 2 }, { key: "k" }])
      expect(samePlan(plan(stored), plan({ ...stored, stored: { ...stored.stored, ...other } }))).toBe(false);
  });
  it("takes the same swaps in any order, and none as an empty list", () => {
    const strip = { slot: "Slot01_Size6", item: null };
    expect(samePlan(plan(stored, strip), plan(strip, { ...stored }))).toBe(true);
    expect(samePlan(plan(), sample.plan_input as unknown as Plan)).toBe(true);
  });
});

// The core's test reads the same cases (crates/astromech-engineering/tests/swaps.rs).
it.each(cases.targets.map((c) => [c.case, c] as const))("a planned module's engineering is what the core makes it: %s", (_, c) => {
  const fleet = sample.fleet as unknown as Fleet;
  type Row = [string, number, number, string | null] | null;
  const applied = (r: Row): Applied | undefined => r ? { blueprint: r[0], blueprint_name: r[0], grade: r[1], quality: r[2], experimental: r[3], experimental_name: r[3], engineer: null } : undefined;
  const [blueprint, grade, experimental] = c.target as [string, number, string | null];
  const then = plannedEngineering(fleet.groups[fleet.module_groups[c.item]!], applied(c.now as Row), { slot: "MainEngines", blueprint, grade, experimental });
  expect(then ? [then.blueprint, then.grade, then.quality, then.experimental] : null).toEqual(c.then);
});

describe("shipBuilds", () => {
  const entry = "astromech.engineering.plan.40";
  const target = { slot: "MainEngines", blueprint: "Engine_Dirty", grade: 5, experimental: null };
  const swaps: ModuleSwap[] = [
    { slot: "TinyHardpoint1", item: null },
    { slot: "FrameShiftDrive", item: "int_hyperdrive_size5_class5", stored: { item: "int_hyperdrive_size5_class5", storage_slot: 1, key: "k", system: "Sol", blueprint: "FSD_LongRange", grade: 3 } },
  ];

  it("reads the one plan an older version saved as the active loadout", () => {
    setWindowState(entry, JSON.stringify({ ship_id: 40, targets: [target], rolls: [1, 1, 2, 2, 3] }));
    const { activeId, builds } = shipBuilds(40);
    expect(builds).toEqual([{ id: activeId, name: "Upgrade Plan", targets: [target], swaps: [], rolls: [1, 1, 2, 2, 3] }]);
    expect(savedPlan(40)).toEqual({ ship_id: 40, targets: [target], swaps: [], rolls: [1, 1, 2, 2, 3] });
  });

  it("reads an old plan with nothing in it as no loadout", () => {
    setWindowState(entry, JSON.stringify({ ship_id: 40, targets: [], rolls: [1, 2, 3, 4, 5] }));
    expect(shipBuilds(40)).toEqual({ activeId: null, builds: [] });
  });

  it("gives the active loadout's plan with its swaps, and a plan that changes nothing with none active", () => {
    const b = { id: "a", name: "Miner", targets: [target], swaps, rolls: [1, 2, 3, 4, 6] as [number, number, number, number, number] };
    saveShipBuilds(40, { activeId: "a", builds: [b] });
    expect(savedPlan(40)).toEqual({ ship_id: 40, targets: [target], swaps, rolls: b.rolls });
    saveShipBuilds(40, { activeId: null, builds: [b] });
    expect(savedPlan(40).targets).toEqual([]);
  });

  it.each([
    ["not JSON", "{", []],
    ["a loadout without a name", JSON.stringify({ activeId: "x", builds: [{ id: "x" }, { id: "y", name: "Y" }] }), ["y"]],
    ["parts of the wrong kind", JSON.stringify({ activeId: 3, builds: [{ id: "y", name: "Y", targets: 1, swaps: null, rolls: [1] }] }), ["y"]],
  ])("keeps what it can of a damaged entry: %s", (_, raw, ids) => {
    setWindowState(entry, raw);
    const { activeId, builds } = shipBuilds(40);
    expect(activeId).toBeNull();
    expect(builds.map((b) => b.id)).toEqual(ids);
    for (const b of builds) expect(b).toMatchObject({ targets: [], swaps: [], rolls: [1, 2, 3, 4, 5] });
  });
});
