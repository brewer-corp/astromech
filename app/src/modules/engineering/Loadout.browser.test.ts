// A ship's named loadouts: made, engineered and swapped in place, their stats, and the shopping list
// the core's arrival callouts listen for. The stats come from the fixture the real core dumps in the
// world worlds/preview/krait (preview/fixtures/ships.json): the synthetic Krait MkII combat build and
// its stats for each plan. The expected numbers are what Coriolis shows for those builds, the same
// values crates/astromech-ship/tests/coriolis.rs checks (krait_mkii_combat and plan_*); a change is
// the planned value minus the current one, both as shown.
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/svelte";
import ships from "../../preview/fixtures/ships.json";
import sample from "../../preview/fixtures/engineering.json";
import { DEFAULT_ROLLS, samePlan, shipBuilds, saveShipBuilds, type Build, type Compared, type Fleet, type Plan, type PlanResult, type SwapStatus } from "../../lib/engineering";
import { swapFromStored } from "../../lib/moduleCatalog";
import { answer, idle, previewAnswer, watch } from "../../test/transport";
import View from "./View.svelte";

const krait = ships.fleet.ships[0]!.id;
const blank = { targets: [], swaps: [], rolls: DEFAULT_ROLLS };
const dirty = (grade: number) => ({ slot: "MainEngines", blueprint: "Engine_Dirty", grade, experimental: "special_engine_overloaded" });

/** What the core says about a plan's swaps. */
let said: SwapStatus[] = [];
let fleet: Fleet;

answer("engineering_fleet", () => fleet);
answer("engineering_stats", ({ plan }: { plan: Plan }) => {
  const c = ships.cases.find((c) => samePlan(c.plan as unknown as Plan, plan));
  return c ? (c.stats as unknown as Compared) : previewAnswer<Compared>("engineering_stats", { plan });
});
/** The grade of a blueprint that starts above grade 1, which the core raises a target to. */
const LOWEST: Record<string, number> = { CargoRack_IncreasedCapacity: 5 };
/** The recorded plan's result, for `plan`'s targets, with one material to collect for each. */
function costOf(plan: Plan): PlanResult {
  const r = structuredClone(sample.plan) as unknown as PlanResult;
  return { ...r, ship_id: plan.ship_id, farm: r.farm.slice(0, plan.targets.length), swaps: said, targets: plan.targets.map((t) => ({ ...(r.targets.find((x) => x.slot === t.slot) ?? r.targets[0]!), slot: t.slot, grade: Math.max(t.grade, LOWEST[t.blueprint] ?? 1) })) };
}
answer("engineering_plan", ({ plan }: { plan: Plan }) => costOf(plan));

beforeEach(() => {
  said = [];
  fleet = structuredClone(sample.fleet) as unknown as Fleet;
  fleet.ships.push(structuredClone(ships.fleet.ships[0]) as unknown as Fleet["ships"][number]);
  Object.assign(fleet.groups, ships.fleet.groups);
  Object.assign(fleet.module_groups, ships.fleet.module_groups);
});
afterEach(cleanup);

/** Open a ship on a loadout of its own. */
async function open(shipId: number, build: Partial<Build> = {}, activeId: string | null = null, others: Build[] = []) {
  saveShipBuilds(shipId, { activeId, builds: [{ id: "one", name: "One", ...blank, ...build }, ...others] });
  location.hash = `#/engineering/${shipId}?build=one`;
  render(View);
  await screen.findByRole("region", { name: "Core" });
  await idle();
}
const press = (name: string | RegExp, within_: HTMLElement = document.body) => fireEvent.click(within(within_).getByRole("button", { name }));
/** Open a slot's workshop. */
async function workshop(slot: string): Promise<HTMLElement> {
  await fireEvent.click(screen.getByRole("button", { name: (n) => n.startsWith(`${slot}: `) || n.startsWith(`${slot} (`) }));
  return screen.getByRole("group", { name: (n) => n.startsWith(slot) && n.endsWith(" workshop") });
}
const one = (shipId = 7) => shipBuilds(shipId).builds.find((b) => b.id === "one")!;

describe("a loadout's stats", () => {
  /** One stat as it reads: "24.87 → 18.71 ly (-6.16)". */
  function stat(group: string, label: string): string {
    const dt = within(screen.getByRole("region", { name: group })).getByText(label, { selector: "dt" });
    return dt.parentElement!.querySelector("dd")!.textContent!.replace(/\s+/g, " ").trim();
  }

  it("shows the ship's own figures until the loadout changes something", async () => {
    await open(krait);
    await press(/^Full ship specs/);
    expect(stat("Jump range", "Max")).toBe("24.87ly");
    expect(stat("Shields", "Thermal")).toBe("36.2%");
    expect(stat("Distributor", "Time to drain")).toBe("1:10");
    expect(stat("Weapons and hull", "DPS")).toBe("107.2");
    expect(["Pitch", "Roll", "Yaw"].map((r) => stat("Power and handling", r))).toEqual(["36°/s", "90°/s", "16°/s"]);
  });

  it("switching the distributor experimental changes drain against recharge", async () => {
    await open(krait);
    // Weapon focused G5 with the fitted Super Conduits, rolled to 100 % (plan_pd_super_conduits).
    const shop = await workshop("Power distributor");
    await press(/^Weapon focused(?!, grade)/, within(shop).getByRole("group", { name: "Blueprints" }));
    await fireEvent.click(await screen.findByRole("button", { name: /^Compare with fitted/ }));
    expect(stat("Distributor", "WEP capacity")).toBe("92.2 → 93.7MJ (+1.5)");
    expect(stat("Distributor", "Time to drain")).toBe("1:10 → 1:18 (+0:08)");
    // Then Cluster Capacitors (plan_pd_cluster_capacitors): more capacity, slower recharge.
    await press("Cluster Capacitors", shop);
    await waitFor(() => expect(stat("Distributor", "WEP capacity")).toBe("92.2 → 105.4MJ (+13.2)"));
    expect(stat("Distributor", "WEP recharge")).toBe("9.0 → 8.6MW (-0.4)");
    expect(stat("Distributor", "Time to drain")).toBe("1:10 → 1:01 (-0:09)");
    expect(one(krait).targets).toEqual([
      { slot: "PowerDistributor", blueprint: "PowerDistributor_PriorityWeapons", grade: 5, experimental: "special_powerdistributor_capacity" },
    ]);
  });

  it("switching the FSD blueprint changes the jump range", async () => {
    // Faster boot sequence G5, keeping Mass Manager (plan_fsd_fast_boot).
    await open(krait, { targets: [{ slot: "FrameShiftDrive", blueprint: "FSD_FastBoot", grade: 5, experimental: "special_fsd_heavy" }] });
    await press(/^Compare with fitted/);
    expect(stat("Jump range", "Max")).toBe("24.87 → 18.71ly (-6.16)");
    expect(stat("Jump range", "Total")).toBe("163.74 → 123.19ly (-40.55)");
    expect(stat("Speed and mass", "Mass")).toBe("820 → 814t (-6)");
  });

  it("each thermal-resistant booster raises thermal resistance and lowers shield strength", async () => {
    // Four thermal-resistant boosters instead of two (plan_thermal_boosters_4).
    const booster = (slot: string) => ({ slot, blueprint: "ShieldBooster_Thermic", grade: 5, experimental: "special_shieldbooster_thermic" });
    await open(krait, { targets: [booster("TinyHardpoint1"), booster("TinyHardpoint2")] });
    await press(/^Compare with fitted/);
    expect(stat("Shields", "Thermal")).toBe("36.2 → 49.5% (+13.3)");
    expect(stat("Shields", "Strength")).toBe("1428 → 967MJ (-461)");
    expect(stat("Shields", "Explosive")).toBe("52.9 → 49.0% (-3.9)");
  });
});

describe("named loadouts", () => {
  it("deleting the active loadout leaves the drafts as drafts, and Undo makes it the active one again", async () => {
    await open(7, { targets: [dirty(4)] }, "one", [{ id: "two", name: "Two", ...blank, targets: [dirty(5)] }]);
    await press("Loadout options");
    await fireEvent.click(screen.getByRole("menuitem", { name: "Delete" }));
    expect(shipBuilds(7)).toMatchObject({ activeId: null, builds: [{ id: "two" }] });
    expect(await screen.findByRole("button", { name: "Fitted", pressed: true })).toBeTruthy();
    await press("Undo");
    expect(shipBuilds(7)).toMatchObject({ activeId: "one", builds: [{ id: "one" }, { id: "two" }] });
  });

  it("a duplicate is a draft of its own, with the engineering, swaps and rolls of the one it copies", async () => {
    const swaps = [{ slot: "TinyHardpoint1", item: null }];
    await open(7, { targets: [dirty(4)], swaps, rolls: [1, 1, 1, 1, 9] }, "one");
    await press("Loadout options");
    await fireEvent.click(screen.getByRole("menuitem", { name: "Duplicate" }));
    const { activeId, builds } = shipBuilds(7);
    expect(activeId).toBe("one");
    expect(builds[1]).toMatchObject({ name: "One copy", targets: [dirty(4)], swaps, rolls: [1, 1, 1, 1, 9] });
    // Editing the copy leaves the first alone.
    await screen.findByRole("button", { name: "One copy", pressed: true });
    await press("Rolls");
    await fireEvent.change(screen.getByLabelText("G5"), { target: { value: "7" } });
    expect(shipBuilds(7).builds.map((b) => b.rolls[4])).toEqual([9, 7]);
  });

  it("Escape gives up a rename; Enter keeps it", async () => {
    await open(7);
    const rename = async () => {
      await press("Loadout options");
      await fireEvent.click(screen.getByRole("menuitem", { name: "Rename" }));
      const box = screen.getByRole("textbox", { name: "Loadout name" });
      await fireEvent.input(box, { target: { value: "Miner" } });
      return box;
    };
    await fireEvent.keyDown(await rename(), { key: "Escape" });
    expect(one().name).toBe("One");
    await fireEvent.submit((await rename()).closest("form")!);
    expect(one().name).toBe("Miner");
  });
});

describe("a slot's workshop", () => {
  it("shows the target's materials against what is held, and its engineers", async () => {
    await open(7, sample.plan_input as unknown as Partial<Build>);
    const shop = await workshop("Frame shift drive");
    const target = sample.plan.targets.find((t) => t.slot === "FrameShiftDrive")!;
    const lines = within(within(shop).getByRole("list", { name: "Materials for 5A Frame Shift Drive" })).getAllByRole("listitem");
    expect(lines.map((l) => l.textContent!.replace(/\s+/g, " ").trim())).toEqual(
      target.materials.map(([id, need]) => {
        const m = sample.plan.materials.find((x) => x.id === id)!;
        return `${m.name} ${m.have} / ${need}`;
      }),
    );
    expect(within(shop).getByRole("link", { name: target.engineers.join(", ") }).getAttribute("href")).toBe("#/unlocks?q=Frame%20Shift%20Drive");
  });

  it("a grade's hexagon plans that grade, and pressing it again takes it out", async () => {
    await open(7);
    const shop = await workshop("Thrusters");
    await press("Dirty, grade 4", shop);
    expect(one().targets).toEqual([dirty(4)]);
    await press("Dirty, grade 4", shop);
    expect(one().targets).toEqual([]);
  });

  it("offers the blueprints of a kind of module no ship in the fleet has", async () => {
    // The sample fleet has no multi-cannon.
    expect(fleet.ships.find((s) => s.id === 7)!.modules.some((m) => /multicannon/i.test(m.item))).toBe(false);
    await open(7, { swaps: [{ slot: "MediumHardpoint1", item: "hpt_multicannon_gimbal_medium" }] });
    const shop = await workshop("Medium hardpoint 1");
    await press(/^Overcharged$/, within(shop).getByRole("group", { name: "Blueprints" }));
    expect(one().targets).toMatchObject([{ slot: "MediumHardpoint1", grade: 5 }]);
  });

  it("Escape closes it and leaves the keyboard on its card", async () => {
    await open(7);
    const shop = await workshop("Thrusters");
    within(shop).getByRole("button", { name: "Swap module" }).focus();
    await fireEvent.keyDown(document.activeElement!, { key: "Escape" });
    await waitFor(() => expect(screen.queryByRole("group", { name: "Thrusters workshop" })).toBeNull());
    await waitFor(() => expect(document.activeElement).toBe(screen.getByRole("button", { name: /^Thrusters: / })));
  });

  it("fits a stored module by its own reference, and a bigger one takes the target it can", async () => {
    await open(7, { targets: [{ slot: "FrameShiftDrive", blueprint: "FSD_LongRange", grade: 5, experimental: null }, dirty(5)] });
    const shop = await workshop("Frame shift drive");
    await press("Swap module", shop);
    await fireEvent.click(within(within(shop).getByRole("group", { name: "In storage" })).getByRole("button"));
    const s = fleet.stored_modules.find((m) => m.blueprint === "FSD_LongRange")!;
    expect(one().swaps).toEqual([
      { slot: "FrameShiftDrive", item: s.item, stored: { item: s.item, storage_slot: s.storage_slot, key: s.key, system: s.system, blueprint: s.blueprint, grade: s.grade } },
    ]);
    expect(one().targets).toHaveLength(2);
    await press("Reset slot", shop);
    expect(one()).toMatchObject({ swaps: [], targets: [dirty(5)] });
  });

  it("an emptied slot opens on what it takes", async () => {
    const ship = fleet.ships.find((s) => s.id === 7)!;
    ship.modules = ship.modules.filter((m) => m.slot !== "Slot01_Size6");
    await open(7);
    const card = screen.getByRole("button", { name: "Optional 1 (size 6): Empty" });
    await fireEvent.click(card);
    const shop = screen.getByRole("group", { name: "Optional 1 (size 6) workshop" });
    expect(within(shop).queryByRole("button", { name: "Engineering" })).toBeNull();
    await fireEvent.input(within(shop).getByRole("searchbox", { name: "Filter modules" }), { target: { value: "fuel sc" } });
    await press("Fuel Scoop", shop);
    await press("6A Fuel Scoop", shop);
    expect(one().swaps).toEqual([{ slot: "Slot01_Size6", item: "int_fuelscoop_size6_class5" }]);
    expect(screen.getByRole("button", { name: "Optional 1 (size 6): 6A Fuel Scoop" })).toBeTruthy();
  });

  it("keeps what is fitted in a slot whose swap the core refuses, and says why", async () => {
    // Saved while the slot was thought bigger; the picker itself offers nothing over size 6 here.
    const swap = { slot: "Slot01_Size6", item: "int_fuelscoop_size7_class5" };
    const note = "7A Fuel Scoop is too big for Optional 1 (size 6): it takes class 6.";
    said = [{ ...swap, slot_name: "Optional 1 (size 6)", name: "7A Fuel Scoop", state: "ignored", stored: null, note }];
    await open(7, { swaps: [swap] });
    const card = screen.getByRole("button", { name: "Optional 1 (size 6): 6A Shield Generator" });
    expect(card.closest("li")!.textContent).toContain(note);
    const shop = await workshop("Optional 1");
    expect(within(shop).queryByRole("link", { name: "Find to buy" })).toBeNull();
    await press("Reset slot", shop);
    expect(one().swaps).toEqual([]);
  });

  /** The sample's stored drive, engineered to grade 3, and the swap to it. */
  const drive = () => fleet.stored_modules.find((m) => m.blueprint === "FSD_LongRange")!;
  const toDrive = () => swapFromStored("FrameShiftDrive", drive());
  const status = (more: Partial<SwapStatus>): SwapStatus => ({ slot: "FrameShiftDrive", slot_name: "Frame shift drive", item: drive().item, name: drive().name, state: "stored", stored: drive().key, note: null, ...more });

  it("a stored module that is gone is a plain one to buy, engineered from grade 1", async () => {
    const swap = toDrive();
    said = [status({ state: "buy", stored: null, note: "That stored module is gone or already used; counted as a new one." })];
    fleet.stored_modules = [];
    await open(7, { swaps: [swap] });
    const card = screen.getByRole("button", { name: "Frame shift drive: 5A Frame Shift Drive" });
    expect(card.textContent).toContain("Buy");
    expect(within(card).queryByRole("img")).toBeNull();
    const shop = await workshop("Frame shift drive");
    await press("Increased range, grade 1", shop);
    expect(one().targets).toEqual([{ slot: "FrameShiftDrive", blueprint: "FSD_LongRange", grade: 1, experimental: null }]);
  });

  it("marks the copy the core takes, when it is another just like the one asked for", async () => {
    const swap = toDrive();
    const twin = { ...drive(), key: "twin", storage_slot: 9, system: "Deciat" };
    fleet.stored_modules = [{ ...drive(), key: "other", system: "Sol" }, twin];
    said = [status({ item: twin.item, name: twin.name, stored: "twin" })];
    await open(7, { swaps: [swap] });
    const shop = await workshop("Frame shift drive");
    await press("Swap module", shop);
    const rows = within(within(shop).getByRole("group", { name: "In storage" }));
    expect(rows.getByRole("button", { pressed: true }).textContent).toContain("Deciat");
    expect(rows.getByRole("button", { pressed: false }).textContent).toContain("Sol");
  });

  it("a target that names no experimental leaves the fitted one on the card", async () => {
    await open(7, { targets: [{ ...dirty(4), experimental: null }] });
    const card = screen.getByRole("button", { name: /^Thrusters: / });
    expect(within(card).getByRole("img", { name: "Grade 3 of 5, grade 4 planned" })).toBeTruthy();
    expect(card.textContent).toContain("Drag Drives");
  });

  it("shows the grade the core raises a target to", async () => {
    await open(7, { swaps: [{ slot: "Slot01_Size6", item: "int_cargorack_size6_class1" }], targets: [{ slot: "Slot01_Size6", blueprint: "CargoRack_IncreasedCapacity", grade: 2, experimental: null }] });
    expect(within(screen.getByRole("button", { name: /^Optional 1 / })).getByRole("img", { name: "Grade 0 of 5, grade 5 planned" })).toBeTruthy();
  });
});

describe("the core's shopping list", () => {
  /** The lists sent, as their materials' ids. */
  const lists = (set: ReturnType<typeof watch>) => set.mock.calls.map(([a]) => (JSON.parse(a as string) as { materials: { id: string }[] }).materials.map((m) => m.id));
  const [first, second] = sample.plan.farm.map((f) => f.id);

  it("follows the active loadout and never a draft", async () => {
    const set = watch("shopping_set");
    await open(7, {}, "two", [{ id: "two", name: "Two", ...blank, targets: [dirty(5)] }]);
    expect(lists(set).at(-1)).toEqual([first]);
    set.mockClear();
    const shop = await workshop("Thrusters");
    await press("Dirty, grade 4", shop);
    await idle();
    expect(set).not.toHaveBeenCalled();
  });

  it("changes with the active loadout's targets, and empties with the last of them", async () => {
    const set = watch("shopping_set");
    const fsd = { slot: "FrameShiftDrive", blueprint: "FSD_LongRange", grade: 5, experimental: null };
    await open(7, { targets: [dirty(4), fsd] }, "one");
    expect(lists(set).at(-1)).toEqual([first, second]);
    await press("Reset slot", await workshop("Frame shift drive"));
    await idle();
    expect(lists(set).at(-1)).toEqual([first]);
    await press("Reset slot", await workshop("Thrusters"));
    await idle();
    expect(lists(set).at(-1)).toEqual([]);
  });

  it("empties when the active loadout is deactivated or deleted, and fills for the one made active", async () => {
    const set = watch("shopping_set");
    await open(7, { targets: [dirty(4)] }, "one");
    await press("Set as active");
    await idle();
    expect(lists(set).at(-1)).toEqual([]);
    await press("Set as active");
    await idle();
    expect(lists(set).at(-1)).toEqual([first]);
    await press("Loadout options");
    await fireEvent.click(screen.getByRole("menuitem", { name: "Delete" }));
    await idle();
    expect(lists(set).at(-1)).toEqual([]);
  });

  it("a cost that arrives after the loadout was deactivated or replaced doesn't bring its list back", async () => {
    const set = watch("shopping_set");
    await open(7, { targets: [dirty(4)] }, "one", [{ id: "two", name: "Two", ...blank, targets: [dirty(5), { ...dirty(5), slot: "FrameShiftDrive", blueprint: "FSD_LongRange" }] }]);
    set.mockClear();
    // Every cost from here on waits until the test lets it go, newest first.
    const waiting: (() => void)[] = [];
    answer("engineering_plan", ({ plan }: { plan: Plan }) => new Promise<PlanResult>((done) => waiting.push(() => done(costOf(plan)))));
    const shop = await workshop("Thrusters");
    await press("Dirty, grade 5", shop); // an edit, its cost still out
    await press("Set as active"); // off
    await press("Two");
    await screen.findByRole("button", { name: "Two", pressed: true });
    await press("Set as active"); // the other one, its cost out too
    await screen.findByRole("button", { name: "Set as active", pressed: true });
    await press("Set as active"); // and off again
    await waitFor(() => expect(waiting.length).toBeGreaterThanOrEqual(3));
    for (const go of waiting.reverse()) go();
    await idle();
    expect(lists(set).every((l) => l.length === 0)).toBe(true);
  });
});
