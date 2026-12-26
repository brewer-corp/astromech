import { describe, expect, it } from "vitest";
import sample from "../preview/fixtures/engineering.json";
import type { KnownSlot, StoredModule } from "./engineering";
import { moduleName, moduleOptions, storedFor, swapFromStored } from "./moduleCatalog";

const slot = (slot: string, cls: number | null = null): KnownSlot => ({ slot, slot_name: slot, class: cls });
const names = (s: KnownSlot, hull = "krait_mkii") => moduleOptions(s, hull).map((o) => o.name);
const sizes = (s: KnownSlot, name: string) => moduleOptions(s, "krait_mkii").find((o) => o.name === name)!.sizes;
const stored = sample.fleet.stored_modules as StoredModule[];

describe("moduleOptions", () => {
  it("gives armour the hull's own bulkheads by their real symbols", () => {
    expect(moduleOptions(slot("Armour", 1), "krait_mkii").map((o) => o.sizes[0]!.item)).toEqual(
      ["grade1", "grade2", "grade3", "mirrored", "reactive"].map((g) => `krait_mkii_armour_${g}`),
    );
  });

  it("offers core slots their own kind, the Guardian hybrids and Mk II drives included, and optional slots none of them", () => {
    expect(names(slot("PowerPlant", 7))).toEqual(["Power Plant", "Guardian Hybrid Power Plant"]);
    expect(names(slot("FrameShiftDrive", 5))).toContain("Mk II Supercharge Optimised Frame Shift Drive (SCO)");
    const optional = names(slot("Slot01_Size6", 6));
    expect(optional).toContain("Shield Generator");
    expect(optional).toContain("Fuel Tank");
    expect(optional.filter((n) => /Power|Thrusters|Frame Shift Drive$|Sensors|Life Support|Approach/.test(n))).toEqual([]);
  });

  it("keeps to the size a slot's name gives, and to life support's and sensors' own, but limits no other core slot by what is fitted", () => {
    const most = (s: KnownSlot, name: string) => sizes(s, name)[0]!.class;
    expect(most(slot("Slot04_Size3", 2), "Cargo Rack")).toBe(3);
    expect(most(slot("MediumHardpoint1", 1), "Pulse Laser")).toBe(2);
    expect(most(slot("Radar", 6), "Sensors")).toBe(6);
    expect(most(slot("PowerPlant", 2), "Power Plant")).toBe(8);
    expect(most(slot("Military01", 2), "Hull Reinforcement Package")).toBe(5);
  });

  it("gives a size the calculations don't know no symbol, so it can't be picked", () => {
    const balanced = sizes(slot("PowerDistributor", 7), "Balanced Power Distributor");
    expect(balanced.map((s) => s.item)).toEqual([null]);
    const plain = sizes(slot("FrameShiftDrive", 5), "Frame Shift Drive");
    expect(plain.filter((s) => s.class === 8).every((s) => s.item === null)).toBe(true);
    // The one sold, not the one a new ship comes with.
    expect(plain.find((s) => s.class === 2 && s.rating === "E")!.item).toBe("int_hyperdrive_size2_class1");
  });

  it("offers only defences in a military slot", () => {
    expect(names(slot("Military01"))).toContain("Shield Cell Bank");
    expect(names(slot("Military01"))).not.toContain("Cargo Rack");
  });
});

describe("storedFor", () => {
  it("lists the stored modules that go in the slot, and names the copy in the swap", () => {
    expect(storedFor(slot("Slot01_Size6", 6), "krait_mkii", stored).map((m) => m.name)).toEqual(["5A Shield Generator"]);
    expect(storedFor(slot("Slot04_Size3", 3), "krait_mkii", stored)).toEqual([]);
    const [fsd] = storedFor(slot("FrameShiftDrive", 5), "krait_mkii", stored);
    expect(swapFromStored("FrameShiftDrive", fsd!)).toEqual({
      slot: "FrameShiftDrive",
      item: fsd!.item,
      stored: { item: fsd!.item, key: fsd!.key, storage_slot: 1, system: "Shinrarta Dezhra", blueprint: "FSD_LongRange", grade: 3 },
    });
  });
});

it("names a module as the core does", () => {
  for (const m of [...sample.fleet.ships.flatMap((s) => s.modules), ...stored]) expect(moduleName(m.item)).toBe(m.name);
});
