<script lang="ts">
  // A ship's stats in six blocks, three across where they fit. As fitted, or with a loadout's
  // changes beside them: "24.87 → 18.71 (-6.16)". Numbers use the precision Coriolis shows, so they
  // can be checked against it.
  import { tip } from "../../lib/ui/tip";
  import type { ShipStats } from "../../lib/engineering";
  import { handling } from "../../lib/manoeuvre";

  let { type, now, planned = null }: { type: string; now: ShipStats; /** With the loadout done; null shows the ship as fitted. */ planned?: ShipStats | null } = $props();

  /** Pitch, roll and yaw by hull: the same now and planned until the calculations include handling. */
  const turn = $derived(handling(type));

  interface Row {
    label: string;
    /** Longer explanation, shown on hover. */
    title?: string;
    get: (s: ShipStats) => number | null | undefined;
    digits: number;
    unit?: string;
    /** Shown as minutes:seconds; null reads as `nullText`. */
    time?: boolean;
    nullText?: string;
  }

  const pct = (x: number | undefined) => (x === undefined ? undefined : x * 100);

  const groups: { title: string; title_tip?: string; rows: Row[] }[] = $derived([
    {
      title: "Jump range",
      rows: [
        { label: "Max", title: "One jump's fuel aboard, no cargo", get: (s) => s.jump?.max, digits: 2, unit: "ly" },
        { label: "Full tank", get: (s) => s.jump?.unladen, digits: 2, unit: "ly" },
        { label: "Laden", title: "Full tank and full cargo", get: (s) => s.jump?.laden, digits: 2, unit: "ly" },
        { label: "Total", title: "Jumping until the tank is empty, no cargo", get: (s) => s.jump?.total_unladen, digits: 2, unit: "ly" },
      ],
    },
    {
      title: "Shields",
      rows: [
        { label: "Strength", get: (s) => s.shield?.strength, digits: 0, unit: "MJ" },
        { label: "Explosive", get: (s) => pct(s.shield?.explosive), digits: 1, unit: "%" },
        { label: "Kinetic", get: (s) => pct(s.shield?.kinetic), digits: 1, unit: "%" },
        { label: "Thermal", get: (s) => pct(s.shield?.thermal), digits: 1, unit: "%" },
      ],
    },
    {
      title: "Weapons and hull",
      rows: [
        { label: "DPS", title: "Damage per second while firing", get: (s) => s.weapons.dps, digits: 1 },
        { label: "Armour", get: (s) => s.armour.integrity, digits: 0 },
        { label: "Explosive", get: (s) => pct(s.armour.explosive), digits: 1, unit: "%" },
        { label: "Kinetic", get: (s) => pct(s.armour.kinetic), digits: 1, unit: "%" },
        { label: "Thermal", get: (s) => pct(s.armour.thermal), digits: 1, unit: "%" },
      ],
    },
    {
      title: "Distributor",
      rows: [
        { label: "WEP capacity", get: (s) => s.distributor?.weapons.capacity, digits: 1, unit: "MJ" },
        { label: "WEP recharge", title: "Four pips to weapons", get: (s) => s.distributor?.weapons.recharge, digits: 1, unit: "MW" },
        { label: "Weapon draw", title: "All weapons firing, counting reloads", get: (s) => s.weapons.sustained_eps, digits: 1, unit: "MW" },
        { label: "Time to drain", title: "Firing everything with four pips to weapons; never: the recharge keeps up", get: (s) => s.time_to_drain, digits: 0, time: true, nullText: "never" },
        { label: "SYS recharge", get: (s) => s.distributor?.systems.recharge, digits: 1, unit: "MW" },
        { label: "ENG recharge", get: (s) => s.distributor?.engines.recharge, digits: 1, unit: "MW" },
      ],
    },
    {
      title: "Speed and mass",
      rows: [
        { label: "Speed", get: (s) => s.speed, digits: 0, unit: "m/s" },
        { label: "Boost", get: (s) => s.boost, digits: 0, unit: "m/s" },
        { label: "Mass", title: "Unladen, full tank", get: (s) => s.unladen_mass, digits: 0, unit: "t" },
        { label: "Laden mass", title: "Full tank and full cargo", get: (s) => s.laden_mass, digits: 0, unit: "t" },
        { label: "Hull mass", get: (s) => s.hull_mass, digits: 0, unit: "t" },
        { label: "Cargo", get: (s) => s.cargo_capacity, digits: 0, unit: "t" },
        { label: "Fuel", get: (s) => s.fuel_capacity, digits: 1, unit: "t" },
      ],
    },
    {
      title: "Power and handling",
      title_tip: "Handling is a stand-in by hull at four pips to engines, until the ship calculations include it",
      rows: [
        { label: "Power retracted", title: "Hardpoints retracted", get: (s) => s.power.retracted, digits: 2, unit: "MW" },
        { label: "Power use", title: "Hardpoints deployed", get: (s) => s.power.deployed, digits: 2, unit: "MW" },
        { label: "Power plant", get: (s) => s.power.generation, digits: 2, unit: "MW" },
        { label: "Pitch", get: () => turn?.pitch, digits: 0, unit: "°/s" },
        { label: "Roll", get: () => turn?.roll, digits: 0, unit: "°/s" },
        { label: "Yaw", get: () => turn?.yaw, digits: 0, unit: "°/s" },
      ],
    },
  ]);

  /** Coriolis rounds times down to whole seconds. */
  function clock(sec: number): string {
    const t = Math.floor(Math.abs(sec));
    return `${sec < 0 ? "-" : ""}${Math.floor(t / 60)}:${String(t % 60).padStart(2, "0")}`;
  }

  function figure(r: Row, v: number | null | undefined): string {
    if (v === null || v === undefined) return r.nullText ?? "–";
    return r.time ? clock(v) : v.toFixed(r.digits);
  }

  /** The figure with the loadout done and the change, at the shown precision; null when it doesn't change. */
  function change(r: Row, s: ShipStats): { to: string; by: string } | null {
    if (!planned) return null;
    const a = r.get(s);
    const b = r.get(planned);
    const to = figure(r, b);
    if (to === figure(r, a)) return null;
    // Something gained or lost altogether (a shield generator stripped) has no difference to show.
    if (a == null || b == null) return { to, by: "" };
    const d = r.time ? Math.floor(b) - Math.floor(a) : Number(b.toFixed(r.digits)) - Number(a.toFixed(r.digits));
    return { to, by: `${d > 0 ? "+" : "-"}${r.time ? clock(Math.abs(d)) : Math.abs(d).toFixed(r.digits)}` };
  }
</script>

<div class="stats">
  {#each groups as g (g.title)}
    <section aria-label={g.title}>
      <h4 class="type-label" {@attach tip(g.title_tip)}>{g.title}</h4>
      <dl>
        {#each g.rows as r (r.label)}
          {@const v = r.get(now)}
          {@const d = change(r, now)}
          <div class="row">
            <dt class="type-label" {@attach tip(r.title)}>{r.label}</dt>
            <dd class="type-figures">
              <span class:was={d}>{figure(r, v)}</span>{#if d}&nbsp;→ <span class="planned">{d.to}</span>{/if}{#if r.unit && (v != null || d)}<span class="type-unit" class:pc={r.unit === "%"}>{r.unit}</span>{/if}{#if d?.by}&nbsp;<span class="planned">({d.by})</span>{/if}
            </dd>
          </div>
        {/each}
      </dl>
    </section>
  {/each}
</div>

<style>
  .stats { display: grid; grid-template-columns: minmax(0, 1fr); gap: var(--sp-6) var(--sp-8); margin-top: var(--sp-2); }
  @container win (min-width: 44rem) {
    .stats { grid-template-columns: repeat(2, minmax(0, 1fr)); }
  }
  @container win (min-width: 72rem) {
    .stats { grid-template-columns: repeat(3, minmax(0, 1fr)); }
  }
  section { display: flex; flex-direction: column; gap: var(--sp-2); min-width: 0; }
  h4 { margin: 0; padding-bottom: var(--sp-1); border-bottom: 1px solid var(--line); color: var(--prose); font-weight: 600; }
  dl { display: flex; flex-direction: column; gap: var(--sp-1); margin: 0; }
  .row { display: flex; align-items: baseline; justify-content: space-between; gap: var(--sp-3); }
  dt { white-space: nowrap; }
  dd { margin: 0; text-align: right; }
  .was { color: var(--label-grey); }
  .pc { margin-left: 0; }
</style>
