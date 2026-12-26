// The active loadouts followed for the whole window: what the core is asked, and the shopping list it
// is given for its arrival callouts (`shopping_set`). Now's quests are the host here, since the context
// starts in a component.
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { cleanup, render, screen } from "@testing-library/svelte";
import QuestLog from "../modules/now/QuestLog.svelte";
import { answer, idle, previewAnswer, startPreview, watch } from "../test/transport";
import { answerFor, buildOf, combined, flyQuests, journalMoves } from "../test/quests";
import { saveShipBuilds, type Build, type CombinedPlanResult, type Fleet, type Plan } from "./engineering";
import { setWindowState } from "./windowState.svelte";

const set = watch("shopping_set");
const asked = watch("engineering_plans");
const reads = [asked, watch("engineering_fleet"), watch("engineering_engineers")];
/** The lists sent, as [ship, its materials' ids]. */
const lists = () => set.mock.calls.map(([a]) => JSON.parse(a as string) as { ship_id: number; materials: { id: string }[] }).map((l) => [l.ship_id, l.materials.map((m) => m.id)] as const);
const last = (ship: number) => lists().filter(([id]) => id === ship).at(-1)?.[1];
const shopping = (ship: number) => combined.ships.find((s) => s.ship_id === ship)!.shopping.map((m) => m.id);
const tick = async () => {
  await vi.advanceTimersByTimeAsync(1000);
  await idle();
};
async function start() {
  render(QuestLog);
  await idle();
}
const save = (ship: number, activeId: string | null, ...builds: Build[]) => saveShipBuilds(ship, { activeId, builds });

beforeEach(() => {
  vi.useFakeTimers({ toFake: ["setInterval", "clearInterval"] });
  startPreview("/?core=ready"); // the core takes the lists
  flyQuests();
});
afterEach(cleanup);

describe("the question", () => {
  it("is one for all the active loadouts, so no material held is counted for two ships", async () => {
    await start();
    expect(asked).toHaveBeenCalledTimes(1);
    expect((asked.mock.lastCall![0] as { plans: Plan[] }).plans.map((p) => p.ship_id)).toEqual([3, 7]);
  });

  it("is not asked again while the journal says nothing new", async () => {
    await start();
    await tick(); // the first word on the revision
    reads.forEach((r) => r.mockClear());
    await tick();
    await tick();
    expect(reads.map((r) => r.mock.calls.length)).toEqual([0, 0, 0]);
    journalMoves();
    await tick();
    expect(reads.map((r) => r.mock.calls.length)).toEqual([1, 1, 1]);
  });

  it("is asked again after an answer that was on its way when the journal moved", async () => {
    await start();
    await tick();
    const waiting: (() => void)[] = [];
    answer("engineering_plans", ({ plans }: { plans: Plan[] }) => new Promise<CombinedPlanResult>((done) => waiting.push(() => done(answerFor(plans)))));
    const fleet = reads[1]!;
    fleet.mockClear();
    for (const n of [1, 2]) {
      journalMoves();
      await vi.advanceTimersByTimeAsync(1000);
      await vi.waitFor(() => expect(fleet).toHaveBeenCalledTimes(n));
    }
    expect(waiting).toHaveLength(1);
    waiting[0]!();
    await idle();
    await vi.advanceTimersByTimeAsync(1000);
    await vi.waitFor(() => expect(waiting).toHaveLength(2));
  });

  it("is asked again while nothing but the inventory changes, and the quest follows", async () => {
    await start();
    expect(screen.getByText("Collect 12 materials")).toBeTruthy();
    answer("engineering_plans", ({ plans }: { plans: Plan[] }) => {
      const r = structuredClone(answerFor(plans));
      for (const s of r.ships) s.shopping = s.shopping.filter((m) => m.id !== "selenium");
      return r;
    });
    journalMoves();
    await tick();
    expect(screen.getByText("Collect 11 materials")).toBeTruthy();
    expect(last(7)).toEqual(shopping(7).filter((id) => id !== "selenium"));
  });
});

it("puts the ship just boarded first, and takes a new name, with nothing else changed", async () => {
  const fleet = await previewAnswer<Fleet>("engineering_fleet");
  await start();
  const quests = () => screen.getAllByRole("article").map((a) => a.getAttribute("aria-label"));
  expect(quests()).toEqual(["Heavy Lifter", "Long Way Round"]);
  answer("engineering_fleet", () => ({ ...fleet, ships: fleet.ships.map((s) => ({ ...s, current: s.id === 7, name: s.id === 7 ? "Short Cut" : s.name })) }));
  journalMoves();
  await tick();
  expect(quests()).toEqual(["Short Cut", "Heavy Lifter"]);
});

describe("the core's shopping list", () => {
  it("is each active loadout's own, sent once, and never a draft's", async () => {
    save(3, null, buildOf(3));
    await start();
    expect(lists().filter(([, l]) => l.length)).toEqual([[7, shopping(7)]]);
    set.mockClear();
    await tick();
    expect(set).not.toHaveBeenCalled();
  });

  it("empties when the loadout is deactivated, deleted or emptied, and leaves the other ship's alone", async () => {
    await start();
    expect(last(3)).toEqual(shopping(3));
    for (const gone of [
      () => save(7, null, buildOf(7)),
      () => save(7, null),
      () => save(7, "build-7", { ...buildOf(7), targets: [], swaps: [] }),
      () => setWindowState("astromech.engineering.plan.7", JSON.stringify({ activeId: null, builds: [] })),
    ]) {
      set.mockClear();
      gone();
      await idle();
      expect(last(7) ?? []).toEqual([]);
      save(7, "build-7", buildOf(7));
      await idle();
      expect(last(7)).toEqual(shopping(7));
    }
    expect(last(3) ?? shopping(3)).toEqual(shopping(3));
  });

  it("empties while the cost of the loadout made active instead is awaited", async () => {
    await start();
    let release = () => {};
    const held = new Promise<void>((r) => (release = r));
    answer("engineering_plans", async ({ plans }: { plans: Plan[] }) => {
      await held;
      return answerFor(plans);
    });
    save(7, "two", buildOf(7), buildOf(7, "two"));
    await vi.waitFor(() => expect(last(7)).toEqual([]));
    release();
    await idle();
    expect(last(7)).toEqual(shopping(7));
  });

  it("empties for a ship that has been sold", async () => {
    await start();
    answer("engineering_plans", ({ plans }: { plans: Plan[] }) => ({ ...answerFor(plans.filter((p) => p.ship_id !== 7)), not_in_fleet: [7] }));
    journalMoves();
    await tick();
    expect(last(7)).toEqual([]);
    expect(screen.queryByRole("article", { name: "Long Way Round" })).toBeNull();
  });

  it("a cost that arrives after its loadout was deactivated doesn't bring the list back", async () => {
    const waiting: (() => void)[] = [];
    answer("engineering_plans", ({ plans }: { plans: Plan[] }) => new Promise<CombinedPlanResult>((done) => waiting.push(() => done(answerFor(plans)))));
    render(QuestLog);
    await vi.waitFor(() => expect(waiting).toHaveLength(1));
    save(7, "build-7", { ...buildOf(7), swaps: [] }); // an edit
    await vi.waitFor(() => expect(waiting).toHaveLength(2));
    save(7, null, buildOf(7)); // off
    await vi.waitFor(() => expect(waiting).toHaveLength(3));
    for (const go of waiting.reverse()) go(); // newest first
    await idle();
    expect(lists().filter(([id]) => id === 7).every(([, l]) => l.length === 0)).toBe(true);
    expect(last(3)).toEqual(shopping(3));
  });

  it("goes again on the next tick when the core didn't take it", async () => {
    let fail = true;
    answer("shopping_set", () => (fail ? Promise.reject(new Error("the core didn't answer")) : { ok: true }));
    await start();
    fail = false;
    set.mockClear();
    await tick();
    expect(last(7)).toEqual(shopping(7));
  });
});
