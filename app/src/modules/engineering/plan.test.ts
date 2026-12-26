import { expect, it } from "vitest";
import cases from "../../../../crates/astromech-engineering/tests/planned-modules.json";
import sample from "../../preview/fixtures/engineering.json";
import { DEFAULT_ROLLS, type Fleet, type StoredModule, type SwapStatus } from "../../lib/engineering";
import { swapFromStored } from "../../lib/moduleCatalog";
import { baysOf } from "./plan.svelte";

const fleet = sample.fleet as unknown as Fleet;
const krait = fleet.ships.find((s) => s.id === 7)!;

// The core's test reads the same cases (crates/astromech-engineering/tests/swaps.rs).
it.each(cases.swaps.map((c) => [c.case, c] as const))("a swapped module is what the core has there: %s", (_, c) => {
  const [blueprint, grade] = c.stored as [string | null, number | null];
  const copy: StoredModule = { key: "copy", storage_slot: 1, item: "int_hyperdrive_size4_class5", name: "4A Frame Shift Drive", system: "Sol", value: null, blueprint, blueprint_name: null, grade };
  const swap = swapFromStored("FrameShiftDrive", copy);
  const said: SwapStatus = { slot: swap.slot, slot_name: "Frame shift drive", item: swap.item, name: copy.name, state: c.state as SwapStatus["state"], stored: c.there ? copy.key : null, note: null };
  const bays = baysOf({ ...fleet, stored_modules: c.there ? [copy] : [] }, krait, { id: "a", name: "A", targets: [], swaps: [swap], rolls: DEFAULT_ROLLS }, [said]);
  const e = bays.find((b) => b.slot === "FrameShiftDrive")!.module!.engineering;
  expect(e ? [e.blueprint, e.grade, e.quality, e.experimental] : null).toEqual(c.then);
});
