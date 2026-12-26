/**
 * Active loadouts on two ships for UI tests: the plans and the core's combined answer recorded in
 * preview/fixtures/quests.json. Ship 7 ("Long Way Round") has a swap in each state and a job no unlocked
 * engineer does; ship 3 ("Heavy Lifter", the ship flown) wants some of the same materials and has a swap
 * the core refuses.
 */
import recorded from "../preview/fixtures/quests.json";
import { saveShipBuilds, type Build, type CombinedPlanResult, type Plan } from "../lib/engineering";
import { answer, previewAnswer } from "./transport";

const loadouts = recorded.loadouts as unknown as Plan[];
/** The core's answer for both ships together. */
export const combined = recorded.combined as unknown as CombinedPlanResult;

/** A recorded loadout as the window saves it. */
export function buildOf(shipId: number, id = `build-${shipId}`): Build {
  const { targets, rolls, swaps = [] } = loadouts.find((p) => p.ship_id === shipId)!;
  return { id, name: `Loadout ${shipId}`, targets, rolls, swaps };
}

/** The recorded answer, cut down to the ships asked about. */
export function answerFor(plans: Plan[]): CombinedPlanResult {
  return { ...combined, ships: combined.ships.filter((s) => plans.some((p) => p.ship_id === s.ship_id)) };
}

let revision = 1;
/** The journal said something the engineering answers are made from: they are read again on the next tick. */
export function journalMoves(): void {
  const next = ++revision;
  answer("engineering_revision", () => next);
}

/** Make the ships' recorded loadouts active and answer the core's questions about them from the recording. */
export function flyQuests(ships: number[] = [7, 3]): void {
  for (const id of ships) saveShipBuilds(id, { activeId: `build-${id}`, builds: [buildOf(id)] });
  answer("engineering_plans", ({ plans }: { plans: Plan[] }) => answerFor(plans));
  answer("engineering_trip", ({ plan }: { plan: Plan }) => (plan.ship_id === 7 ? recorded.trip : previewAnswer("engineering_trip", { plan })));
}
