// The active loadouts of the whole fleet and what they still need, asked of the core once for the
// window (`engineering_plans`): one answer for all the ships together, so no two of them count the same
// material or spend the same trade. The Now page's quests and every engineering page that marks what a
// loadout needs read it here. It is also the only owner of the core's shopping list (`shopping_set`,
// what the arrival callouts listen for). The frame (App.svelte) makes one and hands it down by context;
// a page drawn on its own (a test) makes its own and starts it.
import { getContext, setContext, untrack } from "svelte";
import type { CollectUntil } from "./api/types/CollectUntil";
import { coreCall } from "./core";
import { activeBuild, engineeringRevision, evaluatePlans, loadEngineers, loadFleet, planOf, planTrip, shipsWithBuilds, type Build, type CombinedPlanResult, type Engineers, type Fleet, type Plan, type Ship, type ShipNeeds, type Trip } from "./engineering";
import type { FollowedTrip } from "./quests";
import { followRoute, type RouteView } from "./route";
import { pollFailure } from "./ui/errors";
import { getWindowState, hydrateWindowState, setWindowState, windowStateReady } from "./windowState.svelte";

/** A ship whose active loadout changes something. */
export interface Active {
  shipId: number;
  build: Build;
}

/** What the core is asked, and whose loadouts it is for. */
interface Asked {
  plans: Plan[];
  /** Ship id to loadout id. */
  builds: Record<number, string>;
}

const unique = (ids: number[]) => ids.filter((id, i) => ids.indexOf(id) === i);

/** The followed engineer trips by their route's name, one a ship (`FollowedTrip`). */
const TRIPS = "astromech.route.trips";
export const TRIP_SOURCE = "engineer trip";

export class ActiveQuests {
  fleet = $state.raw<Fleet | null>(null);
  /** The core's answer for every active loadout together; null before one, and with none active. */
  combined = $state.raw<CombinedPlanResult | null>(null);
  /** No answer yet, and why; the next read is the recovery. */
  failed = $state<string | null>(null);
  /** The last read failed while an answer is shown. */
  stale = $state<string | null>(null);
  /** Engineer progress, which the trips depend on, could not be read or refreshed. */
  engineersErr = $state<string | null>(null);

  /** The loadouts `combined` is for, by ship. */
  #answered = $state.raw<Record<number, string>>({});
  #trips = $state.raw<Record<number, { build: string; trip: Trip | null; error: string | null }>>({});
  #engineers: Engineers | null = null;

  /** Every ship that may have a loadout: those with one saved, and the fleet's. */
  #ids = $derived.by(() => unique([...shipsWithBuilds(), ...(this.fleet?.ships.map((s) => s.id) ?? [])]).sort((a, b) => a - b));
  /** What to ask, as text so that an edit to a draft asks nothing. Empty until the saved loadouts are read. */
  #ask = $derived.by(() => {
    if (!windowStateReady()) return "";
    const active = this.#ids.flatMap((id): Active[] => {
      const build = activeBuild(id);
      return build && (build.targets.length || build.swaps.length) ? [{ shipId: id, build }] : [];
    });
    return JSON.stringify({ plans: active.map((a) => planOf(a.shipId, a.build)), builds: Object.fromEntries(active.map((a) => [a.shipId, a.build.id])) } satisfies Asked);
  });
  #asked = $derived.by((): Asked => (this.#ask ? (JSON.parse(this.#ask) as Asked) : { plans: [], builds: {} }));

  /** The active loadouts that change something, the ship being flown first. */
  active = $derived.by((): Active[] =>
    this.#asked.plans
      .flatMap((p): Active[] => {
        const build = activeBuild(p.ship_id);
        return build && !this.combined?.not_in_fleet.includes(p.ship_id) ? [{ shipId: p.ship_id, build }] : [];
      })
      .sort((a, b) => Number(this.ship(b.shipId)?.current ?? false) - Number(this.ship(a.shipId)?.current ?? false)),
  );

  ship(id: number): Ship | undefined {
    return this.fleet?.ships.find((s) => s.id === id);
  }

  /** "Long Way Round", or the ship's type while it has no name. */
  shipName(id: number): string {
    const s = this.ship(id);
    return s?.name ?? s?.type_name ?? `Ship ${id}`;
  }

  /** What the ship's active loadout needs; null until the core has answered for that loadout. */
  needs(id: number): ShipNeeds | null {
    if (this.#answered[id] === undefined || this.#answered[id] !== this.#asked.builds[id]) return null;
    return this.combined?.ships.find((s) => s.ship_id === id) ?? null;
  }

  /** The engineer trip for the ship's active loadout; null with nothing to craft, or not planned yet. */
  trip(id: number): Trip | null {
    const t = this.#trips[id];
    return t && t.build === this.#asked.builds[id] ? t.trip : null;
  }

  /** Why that trip could not be planned. */
  tripError(id: number): string | null {
    const t = this.#trips[id];
    return t && t.build === this.#asked.builds[id] ? t.error : null;
  }

  /** Hand the ship's trip to the core's route follower, and keep what is to be done at each stop. */
  async follow(id: number): Promise<RouteView> {
    const trip = this.trip(id);
    if (!trip?.stops.length) throw new Error("the trip has no stops left");
    const name = this.tripName(id);
    const view = await followRoute(name, TRIP_SOURCE, trip.stops.map((s) => ({ system: s.system, label: s.engineer })));
    setWindowState(TRIPS, JSON.stringify({ ...this.#followed, [name]: { ship_id: id, stops: trip.stops } satisfies FollowedTrip }));
    return view;
  }

  /** The route a ship's trip is followed as. */
  tripName(id: number): string {
    return `Engineer trip, ${this.shipName(id)}`;
  }

  #followed = $derived.by((): Record<string, FollowedTrip> => {
    try {
      const saved = JSON.parse(getWindowState(TRIPS) ?? "{}") as Record<string, FollowedTrip>;
      return Object.fromEntries(Object.entries(saved).filter(([, t]) => Array.isArray(t?.stops)));
    } catch {
      return {};
    }
  });

  /** The trip followed as the route of this name. */
  followed(route: string): FollowedTrip | null {
    return this.#followed[route] ?? null;
  }

  // ---- The core's shopping list: what each ship's list should be, and the last one sent.
  readonly #lists: Record<number, string> = {};
  readonly #sent: Record<number, string> = {};
  /** The last list sent; the next waits for it, so two sent close together arrive in order. */
  #sending: Promise<unknown> = Promise.resolve();

  #list(shipId: number, materials: CollectUntil[]): void {
    this.#lists[shipId] = JSON.stringify({ ship_id: shipId, materials });
  }

  /** Send every list the core doesn't have yet. One that failed goes again on the next tick. */
  #sync(): void {
    for (const id of Object.keys(this.#lists).map(Number)) {
      const list = this.#lists[id]!;
      if (this.#sent[id] === list) continue;
      this.#sent[id] = list;
      this.#sending = this.#sending.then(async () => {
        const r = await coreCall("shopping_set", list);
        if (!r.ok && this.#sent[id] === list) delete this.#sent[id];
      });
    }
  }

  // ---- Reading the core.
  /** Bumped by every change of the active loadouts: an answer to an earlier turn is dropped, so it can't
   * bring back a list or a quest that is gone. */
  #turn = 0;
  /** The turn whose answer is still to come; a poll doesn't ask the same again. */
  #waiting: number | null = null;
  #last = "";
  #before: Record<number, string> = {};
  #fleetWaiting = false;
  #engineersWaiting = false;
  /** The core's revision (`engineering_revision`) the reads were last made at; null before one. */
  #revision: number | null = null;
  /** Something has to be read again though the revision stays: a read failed, or was skipped because an
   * earlier one, which may have the older answer, was still waited for. */
  #again = false;
  #ticking = false;
  #lastFleet = "";

  /** The active loadouts changed: empty the lists of those that are gone, at once. */
  #changed(asked: Asked): void {
    this.#turn++;
    this.#waiting = null;
    this.#last = "";
    for (const id of unique([...shipsWithBuilds(), ...Object.keys(this.#before).map(Number)])) {
      const plan = asked.plans.find((p) => p.ship_id === id);
      const was = this.#before[id];
      // Another loadout's list must not be heard until this one's cost is known; an edit keeps the list.
      if (!plan?.targets.length || (was !== undefined && was !== asked.builds[id])) this.#list(id, []);
    }
    this.#before = asked.builds;
    if (!asked.plans.length) {
      this.combined = null;
      this.#answered = {};
      this.failed = this.stale = this.engineersErr = null;
    }
    this.#sync();
  }

  #read(asked: Asked): void {
    if (!asked.plans.length) return;
    if (this.#waiting === this.#turn) {
      this.#again = true;
      return;
    }
    const turn = this.#turn;
    this.#waiting = turn;
    evaluatePlans(asked.plans).then(
      (r) => {
        if (turn !== this.#turn) return;
        this.#waiting = null;
        this.failed = this.stale = null;
        const text = JSON.stringify(r);
        if (text !== this.#last) {
          this.#last = text;
          this.combined = r;
          this.#answered = asked.builds;
          for (const s of r.ships) this.#list(s.ship_id, s.shopping);
          for (const id of r.not_in_fleet) this.#list(id, []);
          this.#sync();
        }
        this.#planTrips(asked);
      },
      (e: unknown) => {
        if (turn !== this.#turn) return;
        this.#waiting = null;
        this.#again = true;
        const why = pollFailure("work out the active loadouts", e, this.combined !== null);
        if (this.combined) this.stale = why;
        else this.failed = why;
      },
    );
  }

  #readFleet(): void {
    if (this.#fleetWaiting) {
      this.#again = true;
      return;
    }
    this.#fleetWaiting = true;
    loadFleet()
      .then((f) => {
        // Often unchanged: the pages then have nothing to draw again.
        const text = JSON.stringify(f);
        if (text !== this.#lastFleet) this.fleet = f;
        this.#lastFleet = text;
      })
      .catch(() => (this.#again = true)) // the names stay as they were
      .finally(() => (this.#fleetWaiting = false));
  }

  async #readEngineers(): Promise<void> {
    if (this.#engineersWaiting) {
      this.#again = true;
      return;
    }
    this.#engineersWaiting = true;
    try {
      this.#engineers = await loadEngineers();
      this.engineersErr = null;
    } catch (e) {
      this.#again = true;
      this.engineersErr = pollFailure("read engineer progress", e, this.#engineers !== null);
    }
    this.#engineersWaiting = false;
    this.#planTrips(this.#asked);
  }

  /** Once a second: ask the core whether anything these answers come from has changed, and read them
   * again only then (three reads a second cost the core 5% of a CPU with 1,500 journals, this 1.5%). */
  async #tick(): Promise<void> {
    this.#sync();
    // With no active loadout only the ships' names are wanted, once.
    if (this.#ticking || (this.fleet && !this.#asked.plans.length)) return;
    this.#ticking = true;
    // A core that can't say is asked for the answers themselves, whose failures the pages show.
    const revision = await engineeringRevision().catch(() => null);
    this.#ticking = false;
    if (revision !== null && revision === this.#revision && !this.#again) {
      this.#planTrips(this.#asked); // one that failed
      return;
    }
    this.#revision = revision;
    this.#again = false;
    this.#readFleet();
    this.#read(this.#asked);
    if (this.#asked.plans.length) void this.#readEngineers();
  }

  readonly #tripKeys: Record<number, string> = {};

  /** Plan the trips again where the jobs, engineer access or the place it starts changed; the inventory
   * doesn't matter to them. */
  #planTrips(asked: Asked): void {
    // Before the first word on the engineers a trip would be planned twice.
    if (asked !== this.#asked || !(this.#engineers || this.engineersErr)) return;
    for (const plan of asked.plans) {
      const id = plan.ship_id;
      const build = asked.builds[id]!;
      const needs = this.needs(id);
      if (!needs) continue;
      const jobs = needs.targets.filter((t) => t.steps.length || t.experimental_needed).map((t) => [t.slot, t.blueprint, t.module, t.steps, t.experimental_needed]);
      const key = JSON.stringify([build, jobs, this.#engineers?.engineers.map((e) => [e.name, e.progress, e.rank]), this.#engineers?.here?.system]);
      if (this.#tripKeys[id] === key) continue;
      this.#tripKeys[id] = key;
      const set = (trip: Trip | null, error: string | null) => {
        if (this.#tripKeys[id] !== key) return; // a newer one is being planned
        this.#trips = { ...this.#trips, [id]: { build, trip, error } };
        if (error) delete this.#tripKeys[id]; // the next tick tries again
      };
      if (!jobs.length) set(null, null);
      else planTrip(plan).then((t) => set(t, null), (e: unknown) => set(null, String(e)));
    }
  }

  /** Follow the active loadouts until the returned stop is called. Call it in an effect. */
  start(): () => void {
    void hydrateWindowState();
    this.#readFleet();
    $effect(() => {
      const asked = this.#asked;
      if (!windowStateReady()) return;
      untrack(() => {
        this.#changed(asked);
        this.#read(asked);
        if (asked.plans.length) void this.#readEngineers();
      });
    });
    // As often as Materials reads the inventory: what is collected in game shows within 2 s.
    const t = setInterval(() => void this.#tick(), 1000);
    return () => clearInterval(t);
  }
}

const KEY = Symbol("active-quests");

/** The frame's side: one for the whole window. */
export function provideQuests(): ActiveQuests {
  const q = new ActiveQuests();
  setContext(KEY, q);
  return q;
}

/** A page's side: the frame's, or with no frame, one of its own (started by the caller). */
export function useQuests(): { quests: ActiveQuests; own: boolean } {
  const q = getContext<ActiveQuests | undefined>(KEY);
  return q ? { quests: q, own: false } : { quests: new ActiveQuests(), own: true };
}
