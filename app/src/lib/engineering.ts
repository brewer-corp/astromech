/**
 * Ship engineering planner: fleet loadouts from the journal, plans per ship (kept by the core's
 * window state), and the materials and ship stats a plan gives, computed by the core.
 */
import type { Applied } from "./api/types/Applied";
import type { Compared } from "./api/types/Compared";
import type { Engineers } from "./api/types/Engineers";
import type { Fitted } from "./api/types/Fitted";
import type { Fleet } from "./api/types/Fleet";
import type { GroupOptions } from "./api/types/GroupOptions";
import type { Headline } from "./api/types/Headline";
import type { ModuleSwap } from "./api/types/ModuleSwap";
import type { Plan } from "./api/types/Plan";
import type { PlanResult } from "./api/types/PlanResult";
import type { PlanTarget as Target } from "./api/types/PlanTarget";
import type { Rolls } from "./api/types/Rolls";
import type { Ship } from "./api/types/Ship";
import type { Trip } from "./api/types/Trip";
import { coreCall } from "./core";
import { call, previewOption } from "./transport";
import { getWindowState, setWindowState } from "./windowState.svelte";

export type { Applied } from "./api/types/Applied";
export type { Fitted } from "./api/types/Fitted";
export type { KnownSlot } from "./api/types/KnownSlot";
export type { Ship } from "./api/types/Ship";
export type { Choice } from "./api/types/Choice";
export type { GroupOptions } from "./api/types/GroupOptions";
export type { Stored as StoredModule } from "./api/types/Stored";
export type { Fleet } from "./api/types/Fleet";
export type { PlanTarget as Target } from "./api/types/PlanTarget";
export type { Plan } from "./api/types/Plan";
export type { ModuleSwap } from "./api/types/ModuleSwap";
export type { CombinedPlanResult } from "./api/types/CombinedPlanResult";
export type { Rolls } from "./api/types/Rolls";
export type { TargetCost } from "./api/types/TargetCost";
export type { MatLine } from "./api/types/MatLine";
export type { Trade } from "./api/types/Trade";
export type { FarmStep } from "./api/types/FarmStep";
export type { PlanResult } from "./api/types/PlanResult";
export type { SwapStatus } from "./api/types/SwapStatus";
export type { EngineerView } from "./api/types/EngineerView";
export type { Engineers } from "./api/types/Engineers";
export type { Hop } from "./api/types/Hop";
export type { Job } from "./api/types/Job";
export type { Trip } from "./api/types/Trip";
export type { Capacitor } from "./api/types/Capacitor";
export type { ShipSide as ShipStats } from "./api/types/ShipSide";
export type { ShipComparison as StatsComparison } from "./api/types/ShipComparison";
/** The plan's stats now and done, or the hull the stats tables don't know. */
export type { Compared } from "./api/types/Compared";
export type { Headline } from "./api/types/Headline";

/** The game's outfitting groups, in its order. */
export const LOADOUT_GROUPS = ["Hardpoints", "Utility", "Core", "Optional"] as const;
export type LoadoutGroup = (typeof LOADOUT_GROUPS)[number];

const CORE = new Set(["Armour", "PowerPlant", "MainEngines", "FrameShiftDrive", "LifeSupport", "PowerDistributor", "Radar", "FuelTank"]);

/**
 * The outfitting group a slot is listed under, from its journal name; null for the cosmetic and
 * fixed slots the loadout leaves out (the planetary approach suite, cockpit, cargo hatch, paint,
 * decals and the rest). Military slots, and the bays some hulls keep for cargo, limpets or fighters,
 * are Optional, as the game lists them.
 */
export function slotGroup(slot: string): LoadoutGroup | null {
  if (/^TinyHardpoint/.test(slot)) return "Utility";
  if (/Hardpoint/.test(slot)) return "Hardpoints";
  if (CORE.has(slot)) return "Core";
  if (/^(Slot|Military|Cargo|LimpetController|FighterBay)\d/i.test(slot)) return "Optional";
  return null;
}

/** A loadout's listed modules (or slots) in the game's groups, empty groups left out. */
export function loadoutGroups<T extends { slot: string }>(mods: T[]): { title: LoadoutGroup; mods: T[] }[] {
  return LOADOUT_GROUPS.map((title) => ({ title, mods: mods.filter((m) => slotGroup(m.slot) === title) })).filter((g) => g.mods.length);
}

export function fittedLine(m: Fitted): string {
  const e = m.engineering;
  if (!m.group) return "";
  if (!e) return "Not engineered";
  const pct = e.quality >= 1 ? "" : ` ${Math.round(e.quality * 100)}%`;
  return `G${e.grade}${pct} ${e.blueprint_name}${e.experimental_name ? ` · ${e.experimental_name}` : ""}`;
}

/**
 * A module's engineering once `t` is done, as the core has it (`planned_modules` in
 * crates/astromech-engineering/src/plan.rs): its replies give the stats and the cost, not this. A
 * grade already past the target stays, and so does an experimental unless the target names another
 * the module takes; a target the module can't take changes nothing. The core's test and this one's
 * read the same cases (crates/astromech-engineering/tests/planned-modules.json), so change both.
 */
export function plannedEngineering(group: GroupOptions | undefined, now: Applied | undefined, t: Target): Applied | undefined {
  const same = (a: string | null | undefined, b: string | null | undefined) => !!a && a.toLowerCase() === b?.toLowerCase();
  const blueprint = group?.blueprints.find((b) => same(b.id, t.blueprint));
  if (!blueprint) return now;
  const from = same(now?.blueprint, blueprint.id) ? now : undefined;
  const grade = Math.min(t.grade, blueprint.max_grade ?? 5);
  const kept = from && (from.grade > grade || (from.grade === grade && from.quality >= 1)) ? from : null;
  const named = group?.experimentals.find((x) => same(x.id, t.experimental));
  return {
    blueprint: blueprint.id,
    blueprint_name: blueprint.name,
    grade: kept?.grade ?? grade,
    quality: kept?.quality ?? 1,
    experimental: named?.id ?? from?.experimental ?? null,
    experimental_name: named?.name ?? from?.experimental_name ?? null,
    engineer: null,
  };
}

export const DEFAULT_ROLLS: Rolls = [1, 2, 3, 4, 5];

export async function loadFleet(): Promise<Fleet> {
  return await call("engineering_fleet");
}

/** What the plan costs. The browser preview has no planner: only the sample ship's sample plan
 * has a result, and any other fails. */
export async function evaluatePlan(plan: Plan): Promise<PlanResult> {
  return await call("engineering_plan", { plan });
}

/** One material for the core's shopping list: collect it until holding `until`. */
export interface Want {
  id: string;
  until: number;
}

/**
 * What the core's arrival briefing listens for: the materials this plan still has to collect, each
 * with the count to hold when done. The core compares that with the materials held, so collecting
 * in game needs no new list. An empty plan sends an empty list, which drops the ship.
 */
export function shoppingChange(r: PlanResult): { ship_id: number; materials: Want[] } {
  return { ship_id: r.ship_id, materials: r.farm.map((f) => ({ id: f.id, until: f.have + f.collect })) };
}

/** The last list sent; the next waits for it, so two sent close together arrive in order. */
let shopping: Promise<unknown> = Promise.resolve();

function sendShopping(change: { ship_id: number; materials: Want[] }): void {
  // Best effort: an older or stopped core is ignored.
  shopping = shopping.then(() => coreCall("shopping_set", JSON.stringify(change))).catch(() => {});
}

/** Per ship, the last sync's number and the loadout it was for. */
const synced = new Map<number, { turn: number; build: string | null }>();

/**
 * Keep the core's shopping list for a ship what its active loadout still needs, so arriving in a
 * system whose state gives one of them is spoken (core callouts.rs `shopping_set`). Call it when
 * the active loadout, or the inventory, changes. With no active loadout, or none of its targets
 * left, the list empties at once; so it does when another loadout becomes the active one, before
 * that one's cost is known. A cost that arrives after a newer call for the ship is dropped, so it
 * can't bring back a list that was cleared.
 */
export function syncShopping(shipId: number, active: Build | null): void {
  const last = synced.get(shipId);
  const turn = (last?.turn ?? 0) + 1;
  synced.set(shipId, { turn, build: active?.id ?? null });
  const clear = () => sendShopping({ ship_id: shipId, materials: [] });
  if (!active?.targets.length) return clear();
  if (last?.build && last.build !== active.id) clear();
  evaluatePlan(planOf(shipId, active)).then(
    (r) => {
      if (synced.get(shipId)?.turn === turn) sendShopping(shoppingChange(r));
    },
    (e: unknown) => {
      // A ship that left the fleet keeps no list in the core.
      if (synced.get(shipId)?.turn === turn && String(e).includes("not in the fleet")) clear();
    },
  );
}

const targetKey = (t: Target) => [t.slot, t.blueprint, t.grade, t.experimental ?? ""].join("|");
const swapKey = ({ slot, item, stored: s }: ModuleSwap) =>
  JSON.stringify([slot, item, s ? [s.storage_slot, s.key, s.system, s.blueprint, s.grade] : null]);

/** The same keys, in any order. */
function sameKeys(a: string[], b: string[]): boolean {
  const sorted = [...b].sort();
  return a.length === b.length && [...a].sort().every((k, i) => k === sorted[i]);
}

/** Same ship and the same targets and module swaps, in any order. */
export function samePlan(a: Plan, b: Plan): boolean {
  return (
    a.ship_id === b.ship_id &&
    sameKeys(a.targets.map(targetKey), b.targets.map(targetKey)) &&
    sameKeys((a.swaps ?? []).map(swapKey), (b.swaps ?? []).map(swapKey))
  );
}

/** Current and planned stats. In the browser preview only the sample's precomputed plans have
 * them, and any other fails. */
export async function shipStats(plan: Plan): Promise<Compared> {
  return await call("engineering_stats", { plan });
}

/** Card stats by ship id, for every ship with a known loadout. */
export async function loadHeadlines(): Promise<Record<number, Headline>> {
  return await call("engineering_headlines");
}

/** A named loadout: what to change on a ship, and the rolls each grade is reckoned to take. */
export interface Build {
  id: string;
  name: string;
  targets: Target[];
  swaps: ModuleSwap[];
  rolls: Rolls;
}

/** A ship's loadouts. The active one is what the core's arrival callouts listen for; the rest are
 * drafts. */
export interface ShipBuilds {
  activeId: string | null;
  builds: Build[];
}

const key = (shipId: number) => `astromech.engineering.plan.${shipId}`;
const rollsFrom = (r: unknown): Rolls => (Array.isArray(r) && r.length === 5 ? (r as Rolls) : DEFAULT_ROLLS);
const listFrom = <T>(x: unknown): T[] => (Array.isArray(x) ? (x as T[]) : []);

/**
 * The loadouts in a saved entry; null for none, or a damaged one. The entry used to be the ship's
 * one plan, which reads as an active loadout. Its id is fixed, so it stays the same loadout until
 * the first edit saves it in the new form.
 */
function buildsFrom(raw: string | null): ShipBuilds | null {
  try {
    const p = raw ? (JSON.parse(raw) as Partial<ShipBuilds & Plan>) : null;
    if (Array.isArray(p?.builds)) {
      const builds = p.builds
        .filter((b) => typeof b?.id === "string" && typeof b.name === "string")
        .map((b): Build => ({ id: b.id, name: b.name, targets: listFrom(b.targets), swaps: listFrom(b.swaps), rolls: rollsFrom(b.rolls) }));
      return { activeId: builds.some((b) => b.id === p.activeId) ? p.activeId! : null, builds };
    }
    if (!Array.isArray(p?.targets)) return null;
    const old: Build = { id: "upgrade-plan", name: "Upgrade Plan", targets: p.targets, swaps: listFrom(p.swaps), rolls: rollsFrom(p.rolls) };
    const empty = !old.targets.length && !old.swaps.length && old.rolls.join() === DEFAULT_ROLLS.join();
    return empty ? { activeId: null, builds: [] } : { activeId: old.id, builds: [old] };
  } catch {
    return null;
  }
}

/** The ship's saved loadouts, else (the browser preview) the sample's, else none. Reactive. */
export function shipBuilds(shipId: number): ShipBuilds {
  const k = key(shipId);
  return buildsFrom(getWindowState(k)) ?? buildsFrom(previewOption(k)) ?? { activeId: null, builds: [] };
}

export function saveShipBuilds(shipId: number, b: ShipBuilds): void {
  setWindowState(key(shipId), JSON.stringify(b));
}

/** A loadout as the core takes it. */
export function planOf(shipId: number, b: Build): Plan {
  return { ship_id: shipId, targets: b.targets, rolls: b.rolls, swaps: b.swaps };
}

/** The ship's active loadout as a plan; with none active, one that changes nothing. */
export function savedPlan(shipId: number): Plan {
  const { activeId, builds } = shipBuilds(shipId);
  const active = builds.find((b) => b.id === activeId);
  return active ? planOf(shipId, active) : { ship_id: shipId, targets: [], rolls: DEFAULT_ROLLS };
}

export async function loadEngineers(): Promise<Engineers> {
  return await call("engineering_engineers");
}

/** The engineer trip for the plan. In the browser preview only the sample plan has one, and any
 * other fails. */
export async function planTrip(plan: Plan): Promise<Trip> {
  return await call("engineering_trip", { plan });
}

export function shipTitle(s: Ship): string {
  return s.name ? `${s.name} · ${s.type_name}` : s.type_name;
}
