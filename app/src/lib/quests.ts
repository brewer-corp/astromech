/**
 * What the active loadouts leave to do, read from the core's combined answer (`engineering_plans`,
 * kept by activeQuests.svelte.ts): the Now page's one line per objective, and what the engineering
 * pages mark. Pure: every state of a swap, count and trade is the core's own word.
 */
import { pageHash } from "./hashstate";
import type { CombinedPlanResult, FarmStep, Job, MatLine, PlanResult, ShipNeeds, SwapStatus, TargetCost, Trade, Trip, TripStop } from "./engineering";
import { moduleRoute, wantFor } from "./outfitting";
import { traderRoute, TRADERS, type TraderKind } from "./places";
import type { ModuleWant } from "./stations";

// ---- Materials

/** A material the active loadouts wait for, with all the core says of it. */
export interface Wanted {
  id: string;
  name: string;
  kind: string | null;
  /** Hold this many: what is needed, or more where some of it is collected to be traded. */
  until: number;
  /** Null for one that is only collected to be traded away. */
  line: MatLine | null;
  /** What to collect of it, and the trades after. */
  farm: FarmStep | null;
  /** Trades for it that can be made with what is held now. */
  ready: Trade[];
  /** Trades for it once something else is collected. */
  later: Trade[];
}

export function wantedMaterials(c: CombinedPlanResult | null): Map<string, Wanted> {
  const out = new Map<string, Wanted>();
  for (const line of c?.materials ?? []) {
    out.set(line.id, { id: line.id, name: line.name, kind: line.kind, until: line.need, line, farm: null, ready: [], later: [] });
  }
  for (const farm of c?.farm ?? []) {
    const w = out.get(farm.id) ?? { id: farm.id, name: farm.name, kind: farm.kind, until: 0, line: null, farm: null, ready: [], later: [] };
    out.set(farm.id, { ...w, farm, until: Math.max(w.until, farm.have + farm.collect) });
  }
  for (const t of c?.trades ?? []) out.get(t.get_id)?.ready.push(t);
  for (const t of c?.farm.flatMap((f) => f.then ?? []) ?? []) out.get(t.get_id)?.later.push(t);
  return out;
}

/** The material needs more room than there is, whole or with what is collected to trade. */
export const overCap = (w: Wanted): boolean => !!w.line?.over_cap || !!w.farm?.over_cap;

/** The ships' own parts of a material: whose, and what for ("Thrusters (Dirty)"). */
export function usedBy(c: CombinedPlanResult | null, id: string): { ship: number; jobs: string[] }[] {
  return (c?.ships ?? [])
    .map((s) => ({ ship: s.ship_id, jobs: s.targets.filter((t) => t.materials.some(([m]) => m === id)).map((t) => `${t.slot_name} (${t.blueprint_name})`) }))
    .filter((u) => u.jobs.length);
}

/** The faction-state lookups that find something still to collect, each with what it finds. */
export function neededLookups(c: CombinedPlanResult | null): { query: string; finds: FarmStep[] }[] {
  const out = new Map<string, FarmStep[]>();
  for (const f of c?.farm ?? []) {
    for (const q of new Set(f.sources?.flatMap((s) => s.query ?? []) ?? [])) out.set(q, [...(out.get(q) ?? []), f]);
  }
  return [...out].map(([query, finds]) => ({ query, finds }));
}

// ---- Trades

/** The trader kind of a trade ("Raw material trader" is the raw one). */
export const traderOf = (t: Trade): TraderKind => TRADERS.find((k) => t.trader.toLowerCase().startsWith(k.kind))?.kind ?? "any";

export interface TraderSwaps {
  ready: Trade[];
  /** Each step has only the trades of this trader. */
  later: { step: FarmStep; trades: Trade[] }[];
}

/** The trades at one trader kind: ready with what is held, and after collecting something. */
export function swapsAt(c: CombinedPlanResult | null, kind: TraderKind): TraderSwaps {
  const here = (t: Trade) => kind === "any" || traderOf(t) === kind;
  return {
    ready: (c?.trades ?? []).filter(here),
    later: (c?.farm ?? []).map((step) => ({ step, trades: (step.then ?? []).filter(here) })).filter((x) => x.trades.length),
  };
}

/** The ships that need a material, by id. */
export const shipsNeeding = (c: CombinedPlanResult | null, id: string): number[] => (c?.ships ?? []).filter((s) => s.materials.some(([m]) => m === id)).map((s) => s.ship_id);

// ---- Modules

/** One module still to buy, with its search; null when stations can't be searched for it (armour). */
export interface Purchase {
  ship: number;
  swap: SwapStatus;
  want: ModuleWant | null;
}

export function purchases(ships: Pick<ShipNeeds, "ship_id" | "swaps">[]): Purchase[] {
  return ships.flatMap((s) => s.swaps.filter((x) => x.state === "buy").map((swap) => ({ ship: s.ship_id, swap, want: swap.item ? wantFor(swap.item) : null })));
}

/** The stored copies kept for a loadout, by the copy's key (`Stored.key`): the ship and its slot. */
export function earmarks(c: CombinedPlanResult | null): Map<string, { ship: number; slot: string }> {
  return new Map((c?.ships ?? []).flatMap((s) => s.swaps.flatMap((x) => (x.state === "stored" && x.stored ? [[x.stored, { ship: s.ship_id, slot: x.slot_name }] as const] : []))));
}

// ---- Engineering

/** Something of the target is still to craft. */
export const toCraft = (t: TargetCost): boolean => t.steps.length > 0 || t.experimental_needed;

/** The module is as the target asks. A target with nothing to craft that isn't is one the core turned
 * down, with why in `note`. */
function crafted(t: TargetCost): boolean {
  return !toCraft(t) && t.from?.blueprint.toLowerCase() === t.blueprint.toLowerCase() && t.from.grade >= t.grade;
}

/** Whether a trip's job is still to do, by what the core says is left on that module. */
export function jobLeft(j: Job, needs: ShipNeeds): boolean {
  const t = needs.targets.find((x) => x.slot === j.slot && x.blueprint === j.blueprint);
  return !!t && (j.kind === "experimental" ? t.experimental_needed : t.steps.length > 0);
}

/** An engineer trip as it was followed, for the route drawer: the core's route keeps only the stops. */
export interface FollowedTrip {
  ship_id: number;
  stops: TripStop[];
}

/** The trip's stop at one of the route's: the engineers it is labelled with, in that system. */
export function stopJobs(trip: FollowedTrip, system: string, label: string | null | undefined): TripStop[] {
  const names = (label ?? "").split(", ");
  return trip.stops.filter((s) => s.system.toLowerCase() === system.toLowerCase() && names.includes(s.engineer));
}

// ---- The quest

/** One objective: a line on Now. */
export interface Step {
  id: "refused" | "buy" | "stored" | "strip" | "collect" | "trade" | "craft" | "unlock" | "finished";
  text: string;
  /** Which ones, after the text. */
  detail?: string;
  /** The page that does it; null for the engineer trip, which is followed. */
  go: { href: string; label: string } | null;
}

export interface Quest {
  /** The loadout's changes made, of all it makes. */
  done: number;
  total: number;
  steps: Step[];
}

const list = (xs: string[]): string => [...new Set(xs)].join(", ");
const plural = (n: number, one: string): string => `${n} ${one}${n === 1 ? "" : "s"}`;

/** The lines for what is collected, traded for and crafted. They name the materials without amounts: the
 * core's cover every ship that needs one, so they are said on Materials and not under one ship's name. */
function supplies(collect: FarmStep[], trades: Trade[], trip: Trip | null): Step[] {
  const steps: Step[] = [];
  if (collect.length) {
    const kind = collect[0]!.kind;
    steps.push({ id: "collect", text: `Collect ${plural(collect.length, "material")}`, detail: list(collect.map((f) => f.name)), go: { href: pageHash("materials", { kind: kind === "raw" ? null : kind, needed: "1" }), label: "Materials" } });
  }
  if (trades.length)
    steps.push({ id: "trade", text: `Trade for ${plural(new Set(trades.map((t) => t.get_id)).size, "material")}`, detail: list(trades.map((t) => t.get_name)), go: { href: `#/${traderRoute(traderOf(trades[0]!))}`, label: "Material traders" } });

  if (trip?.stops.length) steps.push({ id: "craft", text: `Visit ${trip.stops.length === 1 ? trip.stops[0]!.engineer : plural(trip.stops.length, "engineer")}`, detail: trip.stops.length === 1 ? trip.stops[0]!.system : list(trip.stops.map((s) => s.engineer)), go: null });
  const blocked = (trip?.blocked ?? []).map(({ job }) => `${job.slot_name}: ${job.what}`);
  if (blocked.length) steps.push({ id: "unlock", text: `Unlock an engineer for ${blocked.length === 1 ? blocked[0]! : plural(blocked.length, "job")}`, ...(blocked.length > 1 && { detail: list(blocked) }), go: { href: "#/unlocks", label: "Engineers" } });
  return steps;
}

/** What one ship's active loadout has left: Now's quest, and Fleet's line on that loadout. The supplies
 * come out of the answer for all the active ones, the core's own list of what this ship waits for.
 * `trip` is null until the core has planned it. */
export const questOf = (c: CombinedPlanResult, needs: ShipNeeds, trip: Trip | null, buildId: string): Quest =>
  left(
    needs,
    supplies(
      needs.shopping.flatMap((w) => c.farm.find((f) => f.id === w.id) ?? []),
      c.trades.filter((t) => needs.materials.some(([id]) => id === t.get_id)),
      trip,
    ),
    buildId,
  );

/** What a loadout that isn't active has left, counted alone: the same lines. */
export const questAlone = (r: PlanResult, trip: Trip | null, buildId: string): Quest => left({ ...r, swaps: r.swaps ?? [] }, supplies(r.farm, r.trades, trip), buildId);

/** The changes still to make to the ship, then the supplies. */
function left(needs: Pick<ShipNeeds, "ship_id" | "swaps" | "targets">, needed: Step[], buildId: string): Quest {
  const swaps = needs.swaps.filter((s) => s.state !== "ignored");
  const of = (state: SwapStatus["state"]) => needs.swaps.filter((s) => s.state === state);
  const fleet = { href: pageHash(`engineering/${needs.ship_id}`, { build: buildId }), label: "Fleet" };
  const steps: Step[] = [];

  const refused = [
    ...of("ignored").map((s) => `${s.slot_name}: ${s.note ?? "this swap can't be made"}`),
    ...needs.targets.filter((t) => !toCraft(t) && !crafted(t)).map((t) => `${t.slot_name}: ${t.note ?? "this can't be engineered"}`),
  ];
  if (refused.length) steps.push({ id: "refused", text: `${plural(refused.length, "change")} can't be made`, detail: list(refused), go: fleet });

  const buy = purchases([needs]);
  if (buy.length) {
    const at = buy.find((b) => b.want)?.want;
    steps.push({
      id: "buy",
      text: buy.length === 1 ? `Buy ${buy[0]!.swap.name}` : `Buy ${buy.length} modules`,
      ...(buy.length > 1 && { detail: list(buy.map((b) => b.swap.name ?? "")) }),
      go: at ? { href: `#/${moduleRoute(at)}`, label: "Outfitting" } : fleet,
    });
  }
  const stored = of("stored");
  if (stored.length)
    steps.push({ id: "stored", text: stored.length === 1 ? `Fit ${stored[0]!.name} from storage` : `Fit ${stored.length} modules from storage`, ...(stored.length > 1 && { detail: list(stored.map((s) => s.name ?? "")) }), go: { href: "#/stored", label: "Stored modules" } });
  const strip = of("strip");
  if (strip.length)
    steps.push({ id: "strip", text: strip.length === 1 ? `Empty ${strip[0]!.slot_name}` : `Empty ${strip.length} slots`, ...(strip.length > 1 && { detail: list(strip.map((s) => s.slot_name)) }), go: fleet });

  steps.push(...needed);

  const done = swaps.filter((s) => s.state === "done").length + needs.targets.filter(crafted).length;
  const total = needs.swaps.length + needs.targets.length;
  if (total > 0 && done === total) steps.push({ id: "finished", text: "Everything is fitted", go: fleet });
  return { done, total, steps };
}
