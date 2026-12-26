/**
 * Which modules a ship's slot takes, for swapping one in a loadout: the sizes the stations sell
 * (outfitting.json) that the ship calculations know (ships.json), by the group each belongs to. The
 * core has the last word on a swap (plan.rs `misfit`); this only leaves out what it would refuse,
 * and what the calculations can't work out.
 */
import shipData from "../../../data/catalog/ships.json";
import type { KnownSlot, ModuleSwap, StoredModule } from "./engineering";
import { MODULES, type ModuleKind } from "./outfitting";

/** What the calculations know of a module: its group ("pp", "sg"), class and rating. */
const KNOWN = shipData.modules as unknown as Record<string, { grp: string; class: number; rating: string }>;

/** One size of a module. `item` is its journal symbol; null when the calculations don't know it (a
 * pre-engineered variant has no symbol of its own), so it can't be put in a loadout. */
export interface ModuleSize {
  class: number;
  rating: string;
  mount?: string;
  item: string | null;
}

export interface ModuleOption {
  name: string;
  sizes: ModuleSize[];
}

/** The suffix of each bulkhead's symbol, after "<hull>_armour_", lightest first. */
const BULKHEADS = ["grade1", "grade1_default", "grade2", "grade3", "mirrored", "reactive"];

/** The one group each core slot takes. */
const CORE: Record<string, string> = { powerplant: "pp", mainengines: "t", frameshiftdrive: "fsd", lifesupport: "ls", powerdistributor: "pd", radar: "s", fueltank: "ft" };
/** A core group an optional slot never takes. Fuel tanks go in both. */
const CORE_ONLY = new Set(["pp", "t", "fsd", "ls", "pd", "s"]);
/** Never swapped: the planetary approach suite comes with the hull. */
const FIXED = new Set(["pas"]);
/** What the game allows in a military slot: shield cells, and hull, module and shield reinforcement. */
const MILITARY = new Set(["scb", "hr", "mrp", "ghrp", "gmrp", "gsrp", "mahr"]);
const WEAPONS: Record<string, number> = { small: 1, medium: 2, large: 3, huge: 4 };

interface Kind {
  name: string;
  category: ModuleKind["category"];
  group: string | null;
  sizes: ModuleSize[];
}

const known = (symbols: string[] | undefined) => symbols?.map((s) => s.toLowerCase()).find((s) => Object.hasOwn(KNOWN, s)) ?? null;
const groupOf = (sizes: ModuleSize[]) => KNOWN[sizes.find((s) => s.item)?.item ?? ""]?.grp ?? null;

/** Every module sold but armour, which is sold per hull. */
const KINDS: Kind[] = (() => {
  const kinds = MODULES.map((m): Kind => {
    const sizes = m.sizes
      .map((s) => ({ class: s.class, rating: s.rating, mount: s.mount, item: known(s.symbols) }))
      .sort((a, b) => b.class - a.class || a.rating.localeCompare(b.rating) || (a.mount ?? "").localeCompare(b.mount ?? ""));
    return { name: m.name, category: m.category, group: groupOf(sizes), sizes };
  });
  // A pre-engineered variant has no symbol to give its group, but is named after its base module
  // ("Balanced Power Distributor").
  for (const k of kinds) k.group ??= kinds.find((b) => b.group && k.name.endsWith(` ${b.name}`))?.group ?? null;
  return kinds.filter((k) => k.group !== "bh");
})();

const NAMES = new Map(MODULES.flatMap((m) => m.sizes.flatMap((s) => (s.symbols ?? []).map((sym) => [sym.toLowerCase(), { m, s }] as const))));

/** A module's name as the fleet names it ("2F Pulse Laser"), from its journal symbol. */
export function moduleName(item: string): string {
  const hit = NAMES.get(item.toLowerCase());
  if (!hit) return item;
  if (/_armour_/i.test(item)) return hit.m.name;
  return `${hit.s.class}${hit.s.rating} ${hit.m.name}`;
}

/** How a weapon is mounted ("Gimballed"), from its journal symbol; null for anything else. */
export function mountOf(item: string): string | null {
  return NAMES.get(item.toLowerCase())?.s.mount ?? null;
}

/** Whether a module of this kind and class goes in the slot. */
function takes(slot: KnownSlot): (k: Pick<Kind, "category" | "group">, cls: number) => boolean {
  const s = slot.slot.toLowerCase();
  const core = CORE[s];
  if (core) {
    // Only these two are known to be as big as their bay; the journal doesn't give the others' size.
    const most = core === "ls" || core === "s" ? (slot.class ?? 8) : 8;
    return (k, cls) => k.group === core && cls <= most;
  }
  if (s.startsWith("tinyhardpoint")) return (k) => k.category === "utility";
  const weapon = WEAPONS[/^([a-z]+)hardpoint\d/.exec(s)?.[1] ?? ""];
  if (weapon) return (k, cls) => k.category === "hardpoint" && cls <= weapon;
  const military = s.startsWith("military");
  const most = Number(/_size(\d+)$/.exec(s)?.[1] ?? 8);
  return (k, cls) => {
    const g = k.group ?? "";
    const internal = k.category === "internal" || g === "ft";
    return internal && !CORE_ONLY.has(g) && !FIXED.has(g) && (!military || MILITARY.has(g)) && cls <= most;
  };
}

/** The modules a slot takes, each with the sizes that go in it, largest first. */
export function moduleOptions(slot: KnownSlot, shipType: string): ModuleOption[] {
  if (slot.slot.toLowerCase() === "armour") {
    return BULKHEADS.flatMap((suffix) => {
      const item = `${shipType}_armour_${suffix}`;
      const sold = NAMES.get(item);
      return sold ? [{ name: sold.m.name, sizes: [{ class: sold.s.class, rating: sold.s.rating, item: known([item]) }] }] : [];
    });
  }
  const goes = takes(slot);
  return KINDS.map((k) => ({ name: k.name, sizes: k.sizes.filter((s) => goes(k, s.class)) })).filter((o) => o.sizes.length);
}

/** The stored modules that go in the slot, best first: the largest, then the most engineered. */
export function storedFor(slot: KnownSlot, shipType: string, stored: StoredModule[]): StoredModule[] {
  const armour = slot.slot.toLowerCase() === "armour";
  const goes = takes(slot);
  const fits = (m: StoredModule) => {
    const item = m.item.toLowerCase();
    if (armour) return item.startsWith(`${shipType}_armour_`);
    const hit = NAMES.get(item);
    const kind = KINDS.find((k) => k.name === hit?.m.name);
    return !!hit && !!kind && goes(kind, hit.s.class);
  };
  const cls = (m: StoredModule) => NAMES.get(m.item.toLowerCase())?.s.class ?? 0;
  return stored.filter(fits).sort((a, b) => cls(b) - cls(a) || (b.grade ?? 0) - (a.grade ?? 0));
}

/** A swap to one stored copy, naming it so the core finds that one again. */
export function swapFromStored(slot: string, m: StoredModule): ModuleSwap {
  return {
    slot,
    item: m.item,
    stored: {
      item: m.item,
      key: m.key,
      ...(m.storage_slot !== null && { storage_slot: m.storage_slot }),
      ...(m.system !== null && { system: m.system }),
      ...(m.blueprint !== null && { blueprint: m.blueprint }),
      ...(m.grade !== null && { grade: m.grade }),
    },
  };
}

/** Whether a slot can be left empty: every core slot but the fuel tank's must hold a module to fly. */
export function canStrip(slot: string): boolean {
  const s = slot.toLowerCase();
  return s !== "armour" && !Object.hasOwn(CORE, s);
}
