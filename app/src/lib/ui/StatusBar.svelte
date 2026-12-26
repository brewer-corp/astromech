<script lang="ts">
  // DESIGN.md Status bar: the foot of every page. On the left the core's one-line state and where
  // the commander is (docked_here); on the right the current ship (its name, type and unladen
  // maximum jump range, from engineering_fleet), while Elite runs its fuel and cargo
  // (ship_status), and at its right end the first thing voice still needs set up, which opens
  // Settings. App.svelte asks for `status` and `ship` on its 2 s tick; the fleet is read again when the game's view of the ship
  // changes (another ship, or the same one refitted or renamed), or after a failed read; the
  // place every third tick while Elite runs, since the core reads the journal for it.
  import { untrack } from "svelte";
  import type { Fleet } from "../api/types/Fleet";
  import { headerState, type CoreStatus, type ShipStatus } from "../core";
  import { loadFleet } from "../engineering";
  import { loadHere, type DockedHere } from "../station";
  import Glyph from "./Glyph.svelte";
  import StationKind from "./StationKind.svelte";
  import { tip } from "./tip";

  let {
    status,
    ship,
    setup = [],
    onsetup,
  }: {
    status: CoreStatus | null;
    ship: ShipStatus | null;
    /** What is left to set up, each a few words, the most pressing first; none, no cue. */
    setup?: string[];
    onsetup?: () => void;
  } = $props();

  let fleet = $state<Fleet | null>(null);
  let reading = false;
  /** The ship as the game last reported it when the fleet was read (`undefined`: never read). */
  let readFor: string | undefined;
  const current = $derived(fleet?.ships.find((s) => s.current) ?? null);

  async function read(key: string) {
    reading = true;
    readFor = key;
    try {
      fleet = await loadFleet();
    } catch {
      fleet = null;
    } finally {
      reading = false;
    }
  }

  // Runs once per tick (a new `status` and `ship` each time the core answers), never on the
  // fleet's own change: one read per change the game reports, and a failed read is retried on the
  // next tick, not in a loop.
  $effect(() => {
    void status;
    const key = JSON.stringify([ship?.ship_id ?? null, ship?.ship_name ?? null, ship?.max_jump_range ?? null]);
    untrack(() => {
      if (reading) return;
      // Outside a session the game reports no ship: keep the fleet read while it was in one.
      if (!fleet || (ship?.ship_id != null && key !== readFor)) void read(key);
    });
  });

  let here = $state<DockedHere | null>(null);
  /** Ticks until the place is read again. */
  let wait = 0;
  $effect(() => {
    void ship;
    const running = status?.game === "running";
    untrack(() => {
      if (!status || (here && !running) || wait-- > 0) return;
      wait = 2;
      loadHere()
        .then((h) => (here = h))
        .catch(() => (here = null));
    });
  });

  const tonnes = (t: number) => String(Math.round(t));
  const fuel = $derived(ship?.fuel != null ? ship.fuel.toFixed(1) : null);
  const cargo = $derived(ship?.cargo != null ? tonnes(ship.cargo) : null);
</script>

<footer class="bar">
  <span class="state" class:live={status?.game === "running"} class:warn={!status || status.game === "not_running"}><span class="pip"></span>{headerState(status)}</span>
  {#if here?.system}
    <span class="cut"></span>
    <span class="place">
      {#if here.docked && here.station}
        <StationKind type={here.station_type} /><span class="name">{here.station}</span><span class="more">{here.system}</span>
      {:else}
        <Glyph name="here" /><span class="name">{here.system}</span>
      {/if}
    </span>
  {/if}
  <span class="grow"></span>
  {#if current}
    <span class="ship"><Glyph name="ship" /><span class="name">{current.name ?? current.type_name}</span>{#if current.name}<span class="more">{current.type_name}</span>{/if}</span>
    {#if current.max_jump_range}
      <span class="stat jump" {@attach tip("The game's own figure, from your last loadout: one jump's fuel, no cargo")}><span class="label">Jump</span><span>{current.max_jump_range.toFixed(1)}<span class="unit">ly</span></span></span>
    {/if}
  {/if}
  {#if fuel !== null}
    <span class="stat"><span class="label">Fuel</span><span>{fuel}{#if ship?.fuel_capacity != null}<span class="sep">|</span>{tonnes(ship.fuel_capacity)}{/if}<span class="unit">t</span></span></span>
  {/if}
  {#if cargo !== null}
    <span class="stat"><span class="label">Cargo</span><span>{cargo}{#if ship?.cargo_capacity != null}<span class="sep">|</span>{ship.cargo_capacity}{/if}<span class="unit">t</span></span></span>
  {/if}
  {#if setup.length}
    <span class="cut"></span>
    <button type="button" class="cue" aria-label="Setup: {setup.join(', ')}" onclick={onsetup} {@attach tip(setup.length > 1 ? setup.join(", ") : null)}>
      <b>!</b><span class="name">Setup: {setup[0]}</span>{#if setup.length > 1}<span class="count">+{setup.length - 1}</span>{/if}
    </button>
  {/if}
</footer>

<style>
  /* DESIGN.md Status bar: a band of Hull with a 1 px Seam rule over it, one line. The place and
     the ship's name are cut before anything runs off it; in a narrow window the facts another
     page shows go first. */
  .bar { container: bar / inline-size; box-sizing: border-box; display: flex; align-items: center; gap: var(--sp-4); height: var(--status-bar); padding: 0 var(--sp-4); background: var(--surface); border-top: 1px solid var(--line); white-space: nowrap; overflow: hidden; font-size: var(--fs-s); }
  .state, .place, .ship { display: flex; align-items: center; gap: var(--sp-2); }
  .state { flex: none; color: var(--label-grey); }
  .state.live { color: var(--options-grey); }
  .state.warn { color: var(--accent); }
  .pip { width: 0.4rem; height: 0.4rem; background: currentColor; transform: rotate(45deg); }
  .cut { flex: none; width: 1px; height: 0.85rem; background: var(--line-hi); transform: skewX(-18deg); }
  .place, .ship { min-width: 0; color: var(--label-grey); }
  .place > :global(*), .ship > :global(*) { flex: none; }
  .place > .name, .ship > .name { flex: 0 1 auto; min-width: 3em; overflow: hidden; text-overflow: ellipsis; color: var(--options-grey); font-weight: 500; }
  /* The one thing here to act on, so it keeps its place when the ship's figures go. */
  .cue { all: unset; box-sizing: border-box; cursor: pointer; display: flex; flex: 0 1 auto; align-items: center; gap: var(--sp-2); min-width: 9em; height: 100%; margin-right: calc(-1 * var(--sp-2)); padding: 0 var(--sp-2); color: var(--accent); font-weight: 500; }
  .cue > .name { min-width: 0; overflow: hidden; text-overflow: ellipsis; }
  .cue b { font-weight: 600; }
  .cue:hover { background: var(--row-hover); }
  .cue:focus-visible { outline: 1px solid var(--accent); outline-offset: -3px; }
  .more, .label, .unit, .sep { color: var(--label-grey); }
  .grow { flex: 1 1 0; }
  .stat { display: flex; align-items: baseline; gap: var(--sp-2); flex: none; color: var(--prose); }
  .sep { margin: 0 var(--sp-1); }
  .unit { margin-left: var(--sp-1); }
  @container bar (max-width: 76rem) {
    .more { display: none; }
  }
  @container bar (max-width: 58rem) {
    .jump { display: none; }
  }
  @container bar (max-width: 44rem) {
    .place, .state + .cut { display: none; }
  }
</style>
