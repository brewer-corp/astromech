// A ship's named loadouts and the one being looked at: its bays (each slot with the module it has
// there), what it costs, and every edit. Edits are saved at once (lib/engineering.ts), and the active
// loadout is followed from there by lib/activeQuests.svelte.ts, the only owner of the core's shopping list.
import {
  DEFAULT_ROLLS, evaluatePlan, plannedEngineering, planOf, planTrip, saveShipBuilds, shipBuilds,
  type Applied, type Build, type Fitted, type Fleet, type ModuleSwap, type Plan, type PlanResult, type Rolls, type Ship, type ShipBuilds, type SwapStatus, type Target, type Trip,
} from "../../lib/engineering";
import { moduleName } from "../../lib/moduleCatalog";

/** The top grade of a blueprint for a module (5 when the data has none). */
export function maxGrade(fleet: Fleet, m: Fitted, blueprint: string | undefined): number {
  return fleet.groups[m.group ?? ""]?.blueprints.find((b) => b.id === blueprint)?.max_grade ?? 5;
}

/**
 * The loadout with the module's target changed by `patch`, or removed (`null`, or a blueprint the
 * module's group lacks). A new blueprint starts at its top grade; the experimental is kept from
 * the old target, else from the module.
 */
export function withTarget(build: Build, fleet: Fleet, m: Fitted, patch: Partial<Target> | null): Build {
  const others = build.targets.filter((t) => t.slot !== m.slot);
  const old = build.targets.find((t) => t.slot === m.slot);
  let next: Target | null = null;
  if (patch) {
    const blueprint = patch.blueprint ?? old?.blueprint ?? m.engineering?.blueprint ?? "";
    const choice = fleet.groups[m.group ?? ""]?.blueprints.find((b) => b.id === blueprint);
    if (choice) {
      const top = choice.max_grade ?? 5;
      const grade = patch.grade ?? (old?.blueprint === blueprint ? old.grade : top);
      const experimental = patch.experimental !== undefined ? patch.experimental : (old?.experimental ?? m.engineering?.experimental ?? null);
      next = { slot: m.slot, blueprint, grade: Math.min(grade, top), experimental: experimental || null };
    }
  }
  return { ...build, targets: next ? [...others, next] : others };
}

/**
 * The loadout with the slot's module swapped, or put back to the fitted one (`null`). A target the
 * new module can't take goes with it; one it can (the same blueprint on a bigger drive) stays.
 */
export function withSwap(build: Build, fleet: Fleet, slot: string, swap: ModuleSwap | null, fitted: Fitted | null): Build {
  const item = swap ? swap.item : (fitted?.item ?? null);
  const group = fleet.groups[fleet.module_groups[item?.toLowerCase() ?? ""] ?? ""];
  return {
    ...build,
    swaps: [...build.swaps.filter((s) => s.slot !== slot), ...(swap ? [swap] : [])],
    targets: build.targets.filter((t) => t.slot !== slot || group?.blueprints.some((b) => b.id === t.blueprint)),
  };
}

/** One slot of a ship as a loadout has it. */
export interface Bay {
  slot: string;
  slot_name: string;
  /** The largest class seen in it (KnownSlot). */
  class: number | null;
  /** What the ship has there now; null, nothing. */
  fitted: Fitted | null;
  /** The swap still to do; null when there is none, the ship already has it, or the core refuses it. */
  swap: ModuleSwap | null;
  /** The stored copy the swap fits, by its key: the one the core found, which may be another just like
   * the one asked for. Null when the module is to be bought. */
  stored: string | null;
  /** What the loadout has there; null, nothing. */
  module: Fitted | null;
  /** The core's word on the swap: why it can't be done, or a stored copy that is gone. */
  note: string | null;
  /** The core leaves the swap out, for the reason in `note`, so the slot keeps what is fitted. */
  refused: boolean;
}

/** A module to be swapped in, as it arrives (the core's `refit`): bought, it is plain; `copy`, a
 * stored one, has its blueprint and grade. The journal gives a stored module neither its roll nor its
 * experimental; the core takes the roll as done. */
function arriving(fleet: Fleet, slot: string, slot_name: string, item: string, copy: { blueprint?: string | null; grade?: number | null } | null): Fitted {
  const group = fleet.module_groups[item.toLowerCase()] ?? null;
  const engineering: Applied | undefined = copy?.blueprint
    ? { blueprint: copy.blueprint, blueprint_name: fleet.groups[group ?? ""]?.blueprints.find((b) => b.id === copy.blueprint)?.name ?? copy.blueprint, grade: copy.grade ?? 0, quality: 1, experimental: null, experimental_name: null, engineer: null }
    : undefined;
  return { slot, slot_name, item, name: moduleName(item), group, ...(engineering && { engineering }) };
}

/**
 * A ship's slots in outfitting's order, with `build`'s swaps made; with no build, as fitted. The core
 * decides what becomes of a swap (`said`): done, refused, bought, or which stored copy it takes. Until
 * it has answered, a swap is taken as asked.
 */
export function baysOf(fleet: Fleet, ship: Ship, build: Build | null, said: SwapStatus[] = []): Bay[] {
  return ship.slots.map(({ slot, slot_name, class: cls }) => {
    const fitted = ship.modules.find((m) => m.slot === slot) ?? null;
    const asked = build?.swaps.find((s) => s.slot === slot) ?? null;
    const status = asked ? said.find((s) => s.slot === slot && s.item === asked.item) : undefined;
    const refused = status?.state === "ignored";
    // Unanswered, a swap to what is fitted already counts as done; one to a stored copy may be to a
    // twin of it.
    const done = status ? status.state === "done" : asked !== null && !asked.stored && asked.item?.toLowerCase() === fitted?.item.toLowerCase();
    const swap = done || refused ? null : asked;
    const stored = !swap ? null : status ? status.stored : (swap.stored?.key ?? null);
    const copy = stored === null ? null : (fleet.stored_modules.find((m) => m.key === stored) ?? swap?.stored ?? null);
    const module = !swap ? fitted : swap.item === null ? null : arriving(fleet, slot, slot_name, swap.item, copy);
    return { slot, slot_name, class: cls, fitted, swap, stored, module, note: ((swap || refused) && status?.note) || null, refused };
  });
}

/** The selected ship's loadouts. Make it while a component starts (it has effects). */
export class ShipPlan {
  #fleet: () => Fleet | null;
  #shipId: () => number | undefined;
  #view: () => string | null;
  #seq = 0;
  #shown = "";

  #all = $derived.by((): ShipBuilds => {
    const id = this.#shipId();
    return id === undefined ? { activeId: null, builds: [] } : shipBuilds(id);
  });
  /** The loadout on screen; null shows the ship as fitted. */
  build = $derived.by((): Build | null => this.#all.builds.find((b) => b.id === this.#view()) ?? null);
  /** It as the core takes it. As text, so that saving another loadout doesn't work this one out again. */
  #planKey = $derived.by(() => {
    const id = this.#shipId();
    return this.build && id !== undefined ? JSON.stringify(planOf(id, this.build)) : "";
  });
  plan = $derived.by((): Plan | null => (this.#planKey ? (JSON.parse(this.#planKey) as Plan) : null));

  /** What the loadout on screen costs. */
  result = $state<PlanResult | null>(null);
  /** The plan `result` is for; an edit's own result comes after it. */
  #answered = $state<Plan | null>(null);
  /** It could not be worked out: why. */
  failed = $state<string | null>(null);
  /** The engineers it takes; null with nothing to craft, or while it is being planned. */
  trip = $state<Trip | null>(null);
  tripFailed = $state<string | null>(null);

  constructor(fleet: () => Fleet | null, shipId: () => number | undefined, view: () => string | null) {
    this.#fleet = fleet;
    this.#shipId = shipId;
    this.#view = view;

    // Work it out on every edit and every fleet re-read (the inventory changes what is short).
    $effect(() => {
      const plan = this.plan;
      void fleet();
      const mine = ++this.#seq;
      const shown = plan ? `${plan.ship_id} ${this.build?.id}` : "";
      if (shown !== this.#shown) {
        this.#shown = shown;
        this.result = null;
        this.failed = null;
        this.trip = null;
        this.tripFailed = null;
      }
      if (!plan) return;
      evaluatePlan(plan)
        .then((r) => {
          if (mine !== this.#seq) return; // a newer request (another ship or loadout, a later edit) is in flight
          this.result = r;
          this.#answered = plan;
          this.failed = null;
          if (!r.targets.some((t) => t.steps.length || t.experimental_needed)) {
            this.trip = null;
            this.tripFailed = null;
            return;
          }
          planTrip(plan).then(
            (t) => {
              if (mine !== this.#seq) return;
              this.trip = t;
              this.tripFailed = null;
            },
            (e: unknown) => {
              if (mine !== this.#seq) return;
              this.trip = null;
              this.tripFailed = String(e);
            },
          );
        })
        .catch((e: unknown) => {
          if (mine !== this.#seq) return;
          this.result = null;
          this.trip = null;
          this.failed = String(e);
        });
    });
  }

  get builds(): Build[] {
    return this.#all.builds;
  }

  get activeId(): string | null {
    return this.#all.activeId;
  }

  /** The core's last answer, where it was for the swaps the loadout has now. */
  #current = $derived.by(() => (this.result && JSON.stringify(this.#answered?.swaps) === JSON.stringify(this.plan?.swaps) ? this.result : null));

  /** The ship's slots as the loadout on screen has them. */
  bays(fleet: Fleet, ship: Ship): Bay[] {
    return baysOf(fleet, ship, this.build, this.#current?.swaps);
  }

  /** The slot's target, at the grade the core gives it: a blueprint may start above grade 1. */
  target(slot: string): Target | undefined {
    const t = this.build?.targets.find((x) => x.slot === slot);
    const answered = this.#answered?.targets.find((x) => x.slot === slot);
    const grade = t && JSON.stringify(t) === JSON.stringify(answered) ? this.#current?.targets.find((x) => x.slot === slot)?.grade : undefined;
    return t && grade !== undefined ? { ...t, grade } : t;
  }

  /** The module's engineering with its target done; without one, as it is. */
  planned(fleet: Fleet, m: Fitted): Applied | undefined {
    const t = this.target(m.slot);
    return t ? plannedEngineering(fleet.groups[m.group ?? ""], m.engineering, t) : m.engineering;
  }

  /** What the loadout costs for one module, if it has a target. */
  cost(slot: string) {
    return this.result?.targets.find((t) => t.slot === slot);
  }

  set(m: Fitted, patch: Partial<Target> | null) {
    const fleet = this.#fleet();
    if (fleet) this.#edit((b) => withTarget(b, fleet, m, patch));
  }

  /** Swap the bay's module; `null`, or the one it already has, puts the fitted one back. */
  swap(bay: Bay, swap: ModuleSwap | null) {
    const fleet = this.#fleet();
    const same = swap && !swap.stored && (swap.item?.toLowerCase() ?? null) === (bay.fitted?.item.toLowerCase() ?? null);
    if (fleet) this.#edit((b) => withSwap(b, fleet, bay.slot, same ? null : swap, bay.fitted));
  }

  /** The slot as the ship has it: no swap and no target. */
  reset(slot: string) {
    this.#edit((b) => ({ ...b, swaps: b.swaps.filter((s) => s.slot !== slot), targets: b.targets.filter((t) => t.slot !== slot) }));
  }

  setRolls(i: number, v: number) {
    if (!Number.isFinite(v)) return;
    this.#edit((b) => {
      const rolls: Rolls = [...b.rolls];
      rolls[i] = Math.max(1, Math.min(20, Math.round(v)));
      return { ...b, rolls };
    });
  }

  resetRolls() {
    this.#edit((b) => ({ ...b, rolls: DEFAULT_ROLLS }));
  }

  /** A new draft, empty or a copy of `from`. Returns its id. */
  create(from?: Build): string {
    const taken = this.builds.map((b) => b.name);
    const base = from ? `${from.name} copy` : "Loadout";
    let n = 1;
    const name = () => (from ? (n === 1 ? base : `${base} ${n}`) : `${base} ${n}`);
    while (taken.includes(name())) n++;
    const id = crypto.randomUUID();
    this.#save({ ...this.#all, builds: [...this.builds, { targets: [], swaps: [], rolls: DEFAULT_ROLLS, ...from, id, name: name() }] });
    return id;
  }

  rename(id: string, name: string) {
    const to = name.trim();
    if (to) this.#save({ ...this.#all, builds: this.builds.map((b) => (b.id === id ? { ...b, name: to } : b)) });
  }

  /** Deleting the active loadout leaves none active: no draft is promoted in its place. The
   * return brings it back, active again unless another has been made so since. */
  remove(id: string): () => void {
    const { activeId, builds } = this.#all;
    const at = builds.findIndex((b) => b.id === id);
    this.#save({ activeId: activeId === id ? null : activeId, builds: builds.filter((b) => b.id !== id) });
    return () => {
      const now = this.#all;
      const gone = builds[at];
      if (gone && !now.builds.some((b) => b.id === id)) this.#save({ activeId: now.activeId ?? (activeId === id ? id : null), builds: [...now.builds.slice(0, at), gone, ...now.builds.slice(at)] });
    };
  }

  setActive(id: string | null) {
    this.#save({ ...this.#all, activeId: id });
  }

  #edit(change: (b: Build) => Build) {
    const mine = this.build;
    if (mine) this.#save({ ...this.#all, builds: this.builds.map((b) => (b.id === mine.id ? change(b) : b)) });
  }

  #save(b: ShipBuilds) {
    const id = this.#shipId();
    if (id !== undefined) saveShipBuilds(id, b);
  }
}
