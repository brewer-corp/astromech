<script lang="ts">
  // Fleet > a ship: its head (name, where it is, the builder links), then the ship as fitted or one
  // of its named loadouts, with its figures and its modules. Fitted is what the journal says and can't
  // be changed; a loadout is where the commander tries engineering and swaps, and the active one is a
  // quest: Now and the engineering pages follow what it needs (lib/activeQuests.svelte.ts). Any loadout,
  // a draft too, has one line on what it costs. The sidebar's ship selector (lib/ui/NavSidebar.svelte)
  // picks the ship. The link is #/engineering/<id>, with ?build=<loadout> for a loadout; an old link's
  // /plan opens the active one.
  import { tip } from "../../lib/ui/tip";
  import Button from "../../lib/ui/Button.svelte";
  import Choice from "../../lib/ui/Choice.svelte";
  import Glyph from "../../lib/ui/Glyph.svelte";
  import { failure, pollFailure } from "../../lib/ui/errors";
  import Stale from "../../lib/ui/Stale.svelte";
  import { DEFAULT_ROLLS, loadFleet, loadHeadlines, shipStats, type Compared, type Fleet, type Headline, type Ship, type ShipStats, type Build as Saved } from "../../lib/engineering";
  import { openUrl } from "../../lib/core";
  import { when } from "../../lib/logbook";
  import { useQuests } from "../../lib/activeQuests.svelte";
  import { hashParam, pageHash } from "../../lib/hashstate";
  import { questAlone, questOf, toCraft } from "../../lib/quests";
  import { moduleName } from "../../lib/moduleCatalog";
  import Board from "../../lib/ui/layout/Board.svelte";
  import Input from "../../lib/ui/Input.svelte";
  import Menu from "../../lib/ui/Menu.svelte";
  import Meter from "../../lib/ui/Meter.svelte";
  import ShipIcon from "../../lib/ui/ShipIcon.svelte";
  import SystemChip from "../../lib/ui/SystemChip.svelte";
  import ExtLinks from "../../lib/ui/ExtLinks.svelte";
  import Loadout from "./Loadout.svelte";
  import Stats from "./Stats.svelte";
  import { ShipPlan } from "./plan.svelte";

  let fleet = $state<Fleet | null>(null);
  let headlines = $state<Record<string, Headline>>({});
  let headlinesErr = $state<string | null>(null);
  let fleetErr = $state<string | null>(null);
  let linkErr = $state<string | null>(null);
  /** The ship as fitted, and with the loadout on screen done. */
  let compared = $state<Compared | null>(null);
  let statsNote = $state<string | null>(null);
  let planned = $state<ShipStats | null>(null);
  let plannedNote = $state<string | null>(null);
  let statsSeq = 0;
  let plannedSeq = 0;
  /** The slot whose workshop is open. */
  let openSlot = $state<string | null>(null);
  let showStats = $state(false);
  let showRolls = $state(false);
  /** The new name being typed; null while not renaming. */
  let naming = $state<string | null>(null);
  /** The loadout just deleted, with the way to bring it back. */
  let deleted = $state<{ name: string; undo: () => void } | null>(null);

  const readHash = () => {
    const m = /^#\/engineering(?:\/(-?\d+)(\/plan)?)?(?:\?|$)/.exec(location.hash);
    return { id: m?.[1] ? Number(m[1]) : null, plan: !!m?.[2], build: hashParam("build") };
  };
  let want = $state(readHash());

  $effect(() => {
    const onHash = () => (want = readHash());
    window.addEventListener("hashchange", onHash);
    return () => window.removeEventListener("hashchange", onHash);
  });

  $effect(() => {
    let fleetKey = "";
    let headlinesKey = "";
    const tick = () => {
      void loadFleet()
        .then((f) => {
          fleetErr = null;
          const k = JSON.stringify(f);
          if (k !== fleetKey) {
            fleetKey = k;
            fleet = f;
          }
        })
        .catch((e: unknown) => (fleetErr = pollFailure("read the fleet", e, fleet !== null)));
      void loadHeadlines()
        .then((h) => {
          const k = JSON.stringify(h);
          if (k !== headlinesKey) {
            headlinesKey = k;
            headlines = h;
          }
          headlinesErr = null;
        })
        .catch((e: unknown) => {
          headlinesKey = "";
          headlines = {};
          headlinesErr = failure("work out shield, DPS and jump range", e);
        });
    };
    tick();
    const t = setInterval(tick, 1000);
    return () => clearInterval(t);
  });

  const ship = $derived.by((): Ship | undefined => {
    const ships = fleet?.ships ?? [];
    if (!ships.length) return undefined;
    return ships.find((s) => s.id === want.id) ?? ships.find((s) => s.current) ?? ships[0];
  });
  const sp: ShipPlan = new ShipPlan(() => fleet, () => ship?.id, () => want.build ?? (want.plan ? (sp.activeId ?? sp.builds[0]?.id ?? null) : null));
  /** The ship as fitted, worked out from its modules. */
  const stats = $derived(compared && "current" in compared ? compared.current : null);
  /** The game's own jump range, the one the status bar shows, while its last `Loadout` still has the
   * modules the ship has (no builder links: something was engineered since). */
  const gameJump = $derived(ship?.links ? ship.max_jump_range : null);
  /** The ship as the Fitted figures give it: the game's word where it has one. Beside a loadout both
   * sides are worked out, so that only what the loadout changes differs. */
  const fitted = $derived(!planned && stats?.jump && gameJump ? { ...stats, jump: { ...stats.jump, max: gameJump } } : stats);
  const unknownHull = $derived(compared && "unknown_hull" in compared ? compared.unknown_hull : null);
  const headline = $derived(ship ? headlines[ship.id] : undefined);
  /** Everything the figures leave out, by slot and name. */
  const unresolved = $derived([...new Set([...(stats?.unresolved ?? headline?.unresolved ?? []), ...(planned?.unresolved ?? [])])].map(named));
  const { quests, own } = useQuests();
  if (own) $effect(() => quests.start());
  /** What the loadout on screen has left, null until the core has answered. The active one's is Now's
   * quest, worked out together with the other ships' active loadouts; any other counts alone. */
  const cost = $derived.by(() => {
    const [r, b] = [sp.result, sp.build];
    if (!r || !b) return null;
    const needs = b.id === sp.activeId ? quests.needs(r.ship_id) : null;
    const { steps } = needs && quests.combined ? questOf(quests.combined, needs, quests.trip(r.ship_id), b.id) : questAlone(r, sp.trip, b.id);
    if (steps.length) return steps.map((s) => s.text).join(" · ");
    return r.targets.some(toCraft) ? null : "Nothing to collect or craft";
  });

  /** The stats' "MainEngines: int_engine_size9_class9" in the ship's own words. */
  function named(line: string): string {
    const [, slot = "", what = line] = /^(\w+): (.+)$/.exec(line) ?? [];
    const at = ship?.slots.find((s) => s.slot === slot)?.slot_name ?? slot;
    return at ? `${at}: ${moduleName(what)}` : what;
  }

  // Another ship or loadout starts with every workshop shut.
  let last = "";
  $effect.pre(() => {
    const now = `${ship?.id} ${sp.build?.id}`;
    if (now === last) return;
    last = now;
    openSlot = null;
    naming = null;
  });
  let lastShip: number | undefined;
  $effect.pre(() => {
    if (ship?.id !== lastShip) deleted = null;
    lastShip = ship?.id;
  });

  // The hero values: the ship as fitted, on its own request so a plan the stats can't work out
  // never blanks them.
  $effect(() => {
    const id = ship?.id;
    if (id === undefined) {
      compared = null;
      statsNote = null;
      return;
    }
    const mine = ++statsSeq;
    shipStats({ ship_id: id, targets: [], rolls: DEFAULT_ROLLS })
      .then((r) => {
        if (mine !== statsSeq) return;
        compared = r;
        statsNote = null;
      })
      .catch((e: unknown) => {
        if (mine !== statsSeq) return;
        compared = null;
        statsNote = String(e);
      });
  });

  // The loadout's own figures, once it changes something.
  $effect(() => {
    const plan = sp.plan;
    void fleet;
    const mine = ++plannedSeq;
    if (!plan || !(plan.targets.length || plan.swaps?.length)) {
      planned = null;
      plannedNote = null;
      return;
    }
    shipStats(plan)
      .then((r) => {
        if (mine !== plannedSeq) return;
        planned = "planned" in r ? r.planned : null;
        plannedNote = null;
      })
      .catch((e: unknown) => {
        if (mine !== plannedSeq) return;
        planned = null;
        plannedNote = String(e);
      });
  });

  function show(build: string | null) {
    if (ship) location.hash = pageHash(`engineering/${ship.id}`, { build });
  }

  function add(from?: Saved) {
    deleted = null;
    show(sp.create(from));
  }

  function rename(to: string | null) {
    if (to !== null && sp.build) sp.rename(sp.build.id, to);
    naming = null;
  }

  function remove() {
    const b = sp.build;
    if (!b) return;
    const restore = sp.remove(b.id);
    deleted = { name: b.name, undo: () => (restore(), (deleted = null), show(b.id)) };
    show(null);
  }

  function cr(n: number | null): string {
    if (n === null) return "–";
    if (n >= 1e6) return `${+(n / 1e6).toFixed(n >= 1e8 ? 0 : 1)}M`;
    if (n >= 1e3) return `${Math.round(n / 1e3)}k`;
    return String(n);
  }

  function progress(s: Ship): { done: number; total: number } {
    const mods = s.modules.filter((m) => m.group);
    return { done: mods.filter((m) => m.engineering).length, total: mods.length };
  }

  /** Why a hero figure is "–". */
  function missing(what: string): string {
    if (unknownHull) return "This hull is not in the ship data.";
    if (!stats) return statsNote ? `The stats could not be worked out: ${statsNote}` : "Working out the stats…";
    return what;
  }

  interface Gauge {
    label: string;
    now: number | null;
    /** With the loadout done, where it has been worked out. */
    then: number | null;
    digits: number;
    unit: string;
    why: string;
  }
  const gauges = $derived.by((): Gauge[] => {
    const s = planned ?? stats;
    const stale = ship?.current && !planned && !gameJump && ship.max_jump_range ? ` You engineered a module since the game last gave its own figure, ${ship.max_jump_range.toFixed(1)} ly, which the status bar shows until you re-dock or relog.` : "";
    return [
      {
        label: "Jump range",
        now: stats ? (fitted?.jump?.max ?? null) : (headline?.jump ?? null),
        then: planned?.jump?.max ?? null,
        digits: 1,
        unit: "ly",
        why: s?.jump ? `With one jump's fuel and no cargo; ${s.jump.unladen.toFixed(2)} ly on a full tank, ${s.jump.laden.toFixed(2)} ly laden.${stale}` : headline?.jump != null ? "With one jump's fuel and no cargo." : missing("No frame shift drive, or it is switched off."),
      },
      {
        label: "Shields",
        now: stats ? (stats.shield?.strength ?? null) : (headline?.shield ?? null),
        then: planned?.shield?.strength ?? null,
        digits: 0,
        unit: "MJ",
        why: (s ? s.shield?.strength : headline?.shield) == null ? missing("No shield generator.") : "Shield strength with the boosters fitted.",
      },
      {
        label: "Top speed",
        now: stats?.speed ?? null,
        then: planned?.speed ?? null,
        digits: 0,
        unit: "m/s",
        why: s?.speed == null ? missing("The ship can't thrust: its thrusters are missing or switched off.") : `With four pips to engines${s.boost == null ? "" : `; ${s.boost.toFixed(0)} m/s boosting`}.`,
      },
    ];
  });
  const power = $derived((planned ?? stats)?.power ?? null);
  const over = $derived(power ? Math.max(0, power.deployed - power.generation) : 0);

  const figure = (v: number | null, digits: number) => (v === null ? "–" : v.toFixed(digits));
  /** The change a loadout makes, as "+8.3"; "" when it makes none at the shown precision. */
  function change(g: Gauge): string {
    if (!planned || figure(g.now, g.digits) === figure(g.then, g.digits)) return "";
    if (g.now === null || g.then === null) return "";
    const d = Number(g.then.toFixed(g.digits)) - Number(g.now.toFixed(g.digits));
    return `${d > 0 ? "+" : "-"}${Math.abs(d).toFixed(g.digits)}`;
  }

  async function open(url: string) {
    linkErr = null;
    try {
      await openUrl(url);
    } catch (e) {
      linkErr = `Could not open the link: ${String(e)}`;
    }
  }

</script>

{#if !fleet}
  <p class="type-label state">{fleetErr ?? "Reading the journal…"}</p>
{:else if !ship}
  <p class="type-body state">No ships in the journal yet.</p>
  <Stale error={fleetErr} />
{:else}
  {@const p = progress(ship)}
  <div class="page">
    <div class="head">
      <ShipIcon type={ship.ship_type} size={72} />
      <div class="who">
        <div class="titlerow">
          <h2 class="type-title">{ship.name ?? "Unnamed"}</h2>
          {#if ship.links}
            {@const links = ship.links}
            <span class="open type-label">
              Open in
              <Button {@attach tip("Open this loadout in Coriolis")} onclick={() => open(links.coriolis)}>Coriolis <Glyph name="external" /></Button>
              <Button {@attach tip("Open this loadout in EDSY")} onclick={() => open(links.edsy)}>EDSY <Glyph name="external" /></Button>
            </span>
          {/if}
        </div>
        <p class="type-label line">
          <span>{ship.type_name}</span>
          {#if ship.ident}<span>{ship.ident}</span>{/if}
          {#if ship.loadout_ts}
            <span {@attach tip(`Modules as of ${when(ship.loadout_ts)}, of those that can be engineered. Read from: ${fleet.source}.`)}>{p.done} of {p.total} modules engineered</span>
          {:else}
            <span>modules unknown</span>
          {/if}
          {#if ship.current}
            <span>flying now</span>
          {:else if !ship.system}
            <span>{ship.in_transit ? "in transit" : "stored"}</span>
          {/if}
          <span {@attach tip("What the ship is worth: the shipyard's value for a stored ship, else hull and modules")}>value {cr(ship.value)}</span>
          <span {@attach tip("Insurance to pay if the ship is lost")}>rebuy {cr(ship.rebuy)}</span>
        </p>
        {#if ship.system && !ship.current}
          <p class="type-label line where">
            {#if ship.station && !ship.in_transit}
              <span>stored at {ship.station} <ExtLinks system={ship.system} station={ship.station} marketId={ship.market_id} /></span>
              <span><SystemChip name={ship.system} /> <ExtLinks system={ship.system} /></span>
            {:else}
              <span>{ship.in_transit ? "in transit to" : "stored at"} <SystemChip name={ship.system} /> <ExtLinks system={ship.system} /></span>
            {/if}
          </p>
        {/if}
        {#if !ship.links && ship.loadout_ts && ship.modules.some((m) => m.engineering)}
          <p class="type-label" {@attach tip("You engineered a module since the game last saved this loadout, so the link would show the old build.")}>Re-dock or relog to refresh the Coriolis / EDSY link</p>
        {/if}
      </div>
    </div>
    {#if linkErr}<p class="err" role="alert"><b>!</b> {linkErr}</p>{/if}
    <Stale error={fleetErr} />

    {#if ship.loadout_ts}
      {@const b = sp.build}
      <div class="bar">
        <Choice
          label="Loadout"
          options={[{ value: "", label: "Fitted" }, ...sp.builds.map((x) => ({ value: x.id, label: x.name, ...(x.id === sp.activeId && { mark: "check" as const, ariaLabel: `${x.name}, active` }) }))]}
          value={b?.id ?? ""}
          onchange={(id) => show(id || null)}
        />
        <Button onclick={() => add()}>+ New loadout</Button>
        {#if b && naming !== null}
          <form
            class="own"
            onsubmit={(e) => {
              e.preventDefault();
              rename(naming);
            }}
          >
            <Input
              bind:value={naming}
              aria-label="Loadout name"
              maxlength={40}
              {@attach (el: HTMLInputElement) => el.select()}
              onkeydown={(e) => {
                if (e.key !== "Escape") return;
                e.preventDefault();
                rename(null);
              }}
            />
            <Button type="submit">Save</Button>
          </form>
        {:else if b}
          <span class="own">
            <button type="button" class="type-cell active" class:lit={b.id === sp.activeId} aria-label="Set as active" aria-pressed={b.id === sp.activeId} {@attach tip(b.id === sp.activeId ? "Now and the Engineering pages follow what it still needs, and arrival callouts name it. Press to stop." : "Follow what it still needs on Now and the Engineering pages, and hear on arrival when a system has it")} onclick={() => sp.setActive(b.id === sp.activeId ? null : b.id)}
              >{#if b.id === sp.activeId}<Glyph name="check" size={12} />Active{:else}Set as active{/if}</button
            >
            <Button aria-expanded={showRolls} onclick={() => (showRolls = !showRolls)}>Rolls <span class="turn" class:up={showRolls}><Glyph name="chevron" size={12} /></span></Button>
            <Menu
              label="Loadout options"
              items={[
                { label: "Rename", onselect: () => (naming = b.name) },
                { label: "Duplicate", onselect: () => add(b) },
                { label: "Delete", onselect: remove },
              ]}
            />
          </span>
        {/if}
      </div>
      {#if deleted}<p class="type-label gone" role="status">Deleted {deleted.name}. <Button onclick={deleted.undo}>Undo</Button></p>{/if}
      {#if b && showRolls}
        <div class="rolls" role="group" aria-label="Rolls per grade">
          <span class="type-label" {@attach tip("Each roll costs one full grade recipe; how many a grade takes depends on engineer rank and luck. A grade must be finished before the next opens, and a different blueprint starts again at grade 1.")}>Rolls per grade</span>
          {#each b.rolls as n, i (i)}
            <label class="type-label">G{i + 1} <Input short type="number" min="1" max="20" value={n} onchange={(e) => sp.setRolls(i, Number(e.currentTarget.value))} /></label>
          {/each}
          {#if b.rolls.join() !== DEFAULT_ROLLS.join()}<Button onclick={() => sp.resetRolls()}>Reset to 1–5</Button>{/if}
        </div>
      {/if}

      <section class="framed card" aria-label="Ship stats">
        <div class="gauges">
          {#each gauges as g (g.label)}
            {@const by = change(g)}
            {@const differs = !!planned && figure(g.now, g.digits) !== figure(g.then, g.digits)}
            <div class="gauge" {@attach tip(g.why)}>
              <span class="type-label">{g.label}</span>
              <span><span class="type-value-l" class:planned={differs}>{figure(planned ? g.then : g.now, g.digits)}</span><span class="type-unit">{g.unit}</span>{#if by}<span class="type-label planned by">{by}</span>{/if}</span>
            </div>
          {/each}
          <div class="gauge power" {@attach tip(power ? `Hardpoints deployed; ${power.retracted.toFixed(1)} MW retracted.` : missing(""))}>
            <span class="type-label">Power used</span>
            <span
              >{#if over}<b class="mark">!</b>&nbsp;{/if}<span class="type-value-l" class:planned={!!planned && !!stats && (planned.power.deployed.toFixed(1) !== stats.power.deployed.toFixed(1) || planned.power.generation.toFixed(1) !== stats.power.generation.toFixed(1))}>{power ? power.deployed.toFixed(1) : "–"}</span><span class="type-unit">{power ? `of ${power.generation.toFixed(1)} MW` : "MW"}</span></span
            >
            {#if power}
              {#each [power.retracted, power.deployed] as used, i (i)}<span class="notched"><Meter thin value={power.generation > 0 ? used / power.generation : 1} /></span>{/each}
            {/if}
          </div>
        </div>

        {#if unknownHull}
          <p class="type-label" {@attach tip(`Hull: ${unknownHull}`)}><b class="mark">!</b> Incomplete: this hull is not in the ship data</p>
        {:else if unresolved.length}
          <p class="type-label" {@attach tip(unresolved.length > 3 ? unresolved.join("\n") : null)}>
            <b class="mark">!</b> Incomplete, left out of these figures: {unresolved.slice(0, 3).join(", ")}{unresolved.length > 3 ? ` and ${unresolved.length - 3} more` : ""}
          </p>
        {/if}
        {#if statsNote && !stats}<p class="type-label">{statsNote}</p>{/if}
        {#if plannedNote}<p class="type-label"><b class="mark">!</b> These are the figures as fitted. {plannedNote}</p>{/if}
        {#if headlinesErr}<p class="type-label"><b class="mark">!</b> {headlinesErr}</p>{/if}

        {#if stats}
          {#if showStats}<Stats type={ship.ship_type} now={fitted ?? stats} {planned} />{/if}
          <div class="foot"><Button aria-expanded={showStats} onclick={() => (showStats = !showStats)}>{planned ? "Compare with fitted" : "Full ship specs"} <span class="turn" class:up={showStats}><Glyph name="chevron" size={12} /></span></Button></div>
        {/if}
      </section>

      {#if b}
        {#if sp.failed}
          <p class="err" role="alert"><b>!</b> {sp.failed}</p>
        {:else if cost}
          <p class="cost" role="status" {@attach tip(b.id === sp.activeId ? null : "Set it as active to see which, on Now and the Engineering pages")}>
            <span class="planned">{cost}</span>{#if b.id === sp.activeId}<a class="type-label link" href="#/materials?needed=1">Materials</a>{/if}
          </p>
        {/if}
        {#if sp.tripFailed}<p class="type-label"><b class="mark">!</b> The engineer trip could not be planned: {sp.tripFailed}</p>{/if}
      {/if}
    {/if}
  </div>

  {#if !ship.loadout_ts}
    <p class="type-body state">The journal has no loadout for this ship, so its modules are unknown: it has not been flown since your oldest journal file.</p>
  {:else}
    <Board><Loadout {fleet} {ship} {sp} open={openSlot} onopen={(slot) => (openSlot = slot)} /></Board>
  {/if}
{/if}

<style>
  .state { margin: 0; padding: var(--sp-6) 0; }
  .page { display: grid; grid-template-columns: minmax(0, 1fr); justify-items: start; gap: var(--sp-4); padding-top: var(--sp-6); }
  /* As wide as the module cards under it (Loadout.svelte's two columns). */
  @container win (min-width: 64rem) {
    .page { grid-template-columns: minmax(0, calc(80rem + var(--sp-12))); }
  }
  /* The head is as wide as what it holds: the builder links sit right after the ship's name and its
     line, never at the far edge of a wide page (The Next To It Rule). */
  .head { display: flex; align-items: center; gap: var(--sp-6); }
  .who { display: flex; flex-direction: column; gap: var(--sp-1); min-width: 0; }
  .who h2 { margin: 0; }
  .titlerow { display: flex; flex-wrap: wrap; align-items: baseline; gap: var(--sp-2) var(--sp-6); }
  .who p { margin: 0; }
  .line { display: flex; flex-wrap: wrap; align-items: baseline; column-gap: var(--sp-2); }
  .line > span + span::before { content: "·"; margin-right: var(--sp-2); }
  .where { align-items: center; }
  .where > span { display: inline-flex; flex-wrap: wrap; align-items: center; column-gap: var(--sp-1); }
  .where :global(.chip) { align-items: center; }
  .open { display: inline-flex; align-items: center; gap: var(--sp-1); }
  .err { margin: 0; color: var(--alarm); }
  .err b { font-weight: 600; }
  .mark { color: var(--accent); font-weight: 600; }
  .bar, .own, .rolls, .cost { display: flex; flex-wrap: wrap; align-items: center; gap: var(--sp-2) var(--sp-3); }
  .page p { margin: 0; }
  .link { color: var(--accent); text-decoration: underline 1px var(--orange-mid); text-underline-offset: 3px; }
  .link:hover { color: var(--orange-lit); }
  .gone { display: flex; align-items: center; gap: var(--sp-1); margin: 0; }
  /* A quiet outline, never a fill: tracking a loadout is a state, not the page's next step. */
  .active { all: unset; box-sizing: border-box; cursor: pointer; display: inline-flex; align-items: center; justify-content: center; gap: var(--sp-1); height: var(--row); padding: 0 var(--sp-3); border: 1px solid var(--line-hi); background: var(--panel-bg); color: var(--options-grey); }
  .active:hover { background: var(--panel-bg-hi); color: var(--text-hi); }
  .active:focus-visible { outline: 1px solid var(--accent); outline-offset: 2px; }
  .active.lit { color: var(--orange-lit); }
  .turn { display: inline-flex; }
  .turn.up { transform: rotate(180deg); }
  .rolls label { display: inline-flex; align-items: center; gap: var(--sp-1); }
  .card { display: flex; flex-direction: column; gap: var(--sp-4); justify-self: stretch; }
  .card p { margin: 0; }
  .gauges { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: var(--sp-4) var(--sp-8); }
  @container win (min-width: 48rem) {
    .gauges { grid-template-columns: repeat(3, minmax(0, 1fr)) minmax(0, 1.5fr); }
  }
  .gauge { display: flex; flex-direction: column; gap: var(--sp-2); }
  .by { margin-left: var(--sp-2); }
  /* A tick at every tenth of what the power plant gives, cut out of the bar. */
  .notched { position: relative; }
  .notched::after { content: ""; position: absolute; inset: 0; background: repeating-linear-gradient(90deg, transparent 0 calc(10% - 1px), var(--bg) calc(10% - 1px) 10%); }
  .foot { display: flex; margin: 0 calc(-1 * var(--sp-2)); }
</style>
