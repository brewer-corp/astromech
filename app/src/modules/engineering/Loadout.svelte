<script lang="ts">
  // A ship's modules in the game's outfitting groups, one card a slot: the module, then its grade
  // as engineer hexagons with its blueprint and experimental. As fitted (no loadout on screen) the
  // cards only state what the journal says. In a loadout each card opens its workshop in place, to
  // engineer the module or swap it; what the loadout changes is steel-blue. Two columns of groups
  // where two fit, four in a very wide window.
  import { tick } from "svelte";
  import Choice from "../../lib/ui/Choice.svelte";
  import Button from "../../lib/ui/Button.svelte";
  import Glyph from "../../lib/ui/Glyph.svelte";
  import Hexes from "../../lib/ui/Hexes.svelte";
  import { layer } from "../../lib/ui/layers";
  import { moduleRoute, wantFor } from "../../lib/outfitting";
  import { mountOf } from "../../lib/moduleCatalog";
  import { loadoutGroups, type Fleet, type Ship } from "../../lib/engineering";
  import { maxGrade, type Bay, type ShipPlan } from "./plan.svelte";
  import ModulePicker from "./ModulePicker.svelte";
  import Engineer from "./Engineer.svelte";

  let {
    fleet,
    ship,
    sp,
    open,
    onopen,
  }: {
    fleet: Fleet;
    ship: Ship;
    sp: ShipPlan;
    /** The slot whose workshop is open. */
    open: string | null;
    onopen: (slot: string | null) => void;
  } = $props();

  type Tab = "engineering" | "swap";
  /** The workshop's tab, kept while a slot stays open. */
  let tab = $state<{ slot: string; tab: Tab } | null>(null);

  const editing = $derived(sp.build !== null);
  const groups = $derived(loadoutGroups(sp.bays(fleet, ship)));
  const isOpen = $derived(editing && open !== null);

  let root = $state<HTMLElement>();
  function close() {
    const card = root?.querySelector<HTMLElement>('[aria-expanded="true"]');
    const inside = card?.parentElement?.contains(document.activeElement);
    onopen(null);
    if (inside) void tick().then(() => card?.focus());
  }
  $effect(() => {
    if (isOpen) return layer("page", close);
  });

  /** The class a slot takes, where it is known: from its name, or the largest seen in it. */
  function size(b: Bay): string {
    const named = /_Size(\d)$/i.exec(b.slot)?.[1];
    const weapon = { tiny: "0", small: "1", medium: "2", large: "3", huge: "4" }[/^([a-z]+)Hardpoint/i.exec(b.slot)?.[1]?.toLowerCase() ?? ""];
    return named ?? weapon ?? (b.class === null ? "" : String(b.class));
  }

  /** "7A" and "Power Plant" from "7A Power Plant"; armour has no class. */
  function parts(b: Bay): [string, string] {
    if (!b.module) return [size(b), "Empty"];
    const m = /^(\d+[A-I])\s+(.+)$/.exec(b.module.name);
    return m ? [m[1]!, m[2]!] : ["", b.module.name];
  }

  /** What the slot is, where the module doesn't already say it. */
  function about(b: Bay): string {
    const cls = /^(\d+)/.exec(b.module?.name ?? "")?.[1];
    const named = /_Size(\d)$|Hardpoint/i.test(b.slot) && !/^Tiny/i.test(b.slot);
    return [
      b.module ? mountOf(b.module.item) : null,
      /^Military/i.test(b.slot) ? "military" : null,
      named && cls && cls !== size(b) ? `in a size ${size(b)} slot` : null,
    ].filter(Boolean).join(", ");
  }

  /** The card's second line: the hexagons, the blueprint and the experimental, planned or fitted. */
  function work(b: Bay) {
    const m = b.module;
    const e = m?.engineering;
    const t = m ? sp.target(b.slot) : undefined;
    if (!m || (!e && !t)) return null;
    const g = fleet.groups[m.group ?? ""];
    const same = !t || t.blueprint === e?.blueprint;
    const x = t ? t.experimental : (e?.experimental ?? null);
    const of = maxGrade(fleet, m, t?.blueprint ?? e?.blueprint);
    const now = same ? (e?.grade ?? 0) : 0;
    const blueprint = same ? e!.blueprint_name : (g?.blueprints.find((o) => o.id === t!.blueprint)?.name ?? t!.blueprint);
    return {
      n: now,
      plan: t?.grade ?? 0,
      of,
      label: `Grade ${now} of ${of}${t ? `, grade ${t.grade} planned` : ""}`,
      blueprint,
      newBlueprint: !same,
      experimental: x ? (g?.experimentals.find((o) => o.id === x)?.name ?? e?.experimental_name ?? x) : null,
      newExperimental: x !== (e?.experimental ?? null),
      // A stored module's roll isn't in the journal.
      quality: e && !b.swap && same ? `${Math.round(e.quality * 100)}%` : "",
    };
  }

  const canEngineer = (b: Bay) => !!fleet.groups[b.module?.group ?? ""];
  const tabOf = (b: Bay): Tab => (!canEngineer(b) ? "swap" : tab?.slot === b.slot ? tab.tab : "engineering");
  const changed = (b: Bay) => !!b.swap || !!sp.target(b.slot);
  /** Where to buy what a swap needs bought. */
  function buy(b: Bay): string | null {
    const want = b.swap?.item && !b.refused && (!b.swap.stored || b.note) ? wantFor(b.swap.item) : null;
    return want && `#/${moduleRoute(want)}`;
  }
</script>

{#snippet card(b: Bay)}
  {@const [cls, name] = parts(b)}
  {@const w = work(b)}
  {@const sub = about(b)}
  <span class="line">
    <span class="type-figures cls" class:planned={b.swap}>{cls}</span>
    <span class="type-name name" class:planned={b.swap} class:none={!b.module && !b.swap}>{name}</span>
    {#if sub}<span class="type-label">{sub}</span>{/if}
    {#if editing}
      <span class="end">
        {#if b.swap && !b.refused}<span class="type-label planned">{b.swap.item === null ? "Strip" : b.swap.stored && !b.note ? "Stored" : "Buy"}</span>{/if}
        <span class="go" class:up={open === b.slot} aria-hidden="true"><Glyph name="chevron" size={12} /></span>
      </span>
    {/if}
  </span>
  {#if w}
    <span class="line work">
      <Hexes n={w.n} plan={w.plan} of={w.of} label={w.label} />
      <span class="bp"><span class:planned={w.newBlueprint}>{w.blueprint}</span>{#if w.experimental}&nbsp;· <span class:planned={w.newExperimental}>{w.experimental}</span>{/if}</span>
      {#if w.quality}<span class="type-label end">{w.quality}</span>{/if}
    </span>
  {/if}
{/snippet}

<div class="loadout" class:pair={groups.length > 1} bind:this={root}>
  {#each [groups.filter((g) => g.title === "Hardpoints" || g.title === "Utility"), groups.filter((g) => g.title === "Core" || g.title === "Optional")].filter((c) => c.length) as col, c (c)}
    <div class="col">
      {#each col as g (g.title)}
        <section aria-label={g.title}>
          <h3 class="section" class:current={isOpen && g.mods.some((b) => b.slot === open)}>{g.title}</h3>
          <ul class="cards">
            {#each g.mods as b (b.slot)}
              {#if !editing}
                <li class="card" class:empty={!b.module} aria-label="{b.slot_name}: {b.module?.name ?? 'Empty'}"><div class="face">{@render card(b)}</div></li>
              {:else}
                {@const shown = open === b.slot}
                <li class="card" class:open={shown} class:empty={!b.module} class:changed={changed(b)}>
                  <button type="button" class="face" aria-expanded={shown} aria-label="{b.slot_name}: {b.module?.name ?? 'Empty'}" onclick={() => onopen(shown ? null : b.slot)}>{@render card(b)}</button>
                  {#if b.note}<p class="type-label note"><span><b>!</b> {b.note}</span></p>{/if}
                  {#if shown}
                    {@const on = tabOf(b)}
                    {@const shop = buy(b)}
                    <div class="workshop" role="group" aria-label="{b.slot_name} workshop">
                      <div class="bar">
                        <Choice
                          label="Workshop"
                          options={[...(canEngineer(b) ? [{ value: "engineering", label: "Engineering" }] : []), { value: "swap", label: "Swap module" }]}
                          value={on}
                          onchange={(v) => (tab = { slot: b.slot, tab: v as Tab })}
                        />
                        {#if shop}<a class="type-action" href={shop}>Find to buy</a>{/if}
                        {#if changed(b)}<Button onclick={() => sp.reset(b.slot)}>Reset slot</Button>{/if}
                      </div>
                      {#if on === "engineering" && b.module}
                        <Engineer {fleet} {sp} m={b.module} />
                      {:else}
                        <ModulePicker {fleet} {ship} {sp} bay={b} />
                      {/if}
                    </div>
                  {/if}
                </li>
              {/if}
            {/each}
          </ul>
        </section>
      {/each}
    </div>
  {/each}
</div>

<style>
  .loadout { display: grid; grid-template-columns: minmax(0, 40rem); gap: var(--sp-8) var(--sp-12); align-items: start; }
  .col { display: flex; flex-direction: column; gap: var(--sp-8); min-width: 0; }
  @container win (min-width: 64rem) {
    .pair { grid-template-columns: repeat(2, minmax(0, 40rem)); }
  }
  @container win (min-width: 180rem) {
    .pair { grid-template-columns: repeat(2, max-content); }
    .pair .col { display: grid; grid-auto-flow: column; grid-auto-columns: 40rem; gap: var(--sp-12); }
  }
  section { display: flex; flex-direction: column; gap: var(--sp-3); min-width: 0; }
  .cards { display: flex; flex-direction: column; gap: var(--sp-1); margin: 0; padding: 0; list-style: none; }
  /* A Seam outline round the module; only what is inside its workshop is a cell (DESIGN.md Surfaces
     and cells). Dashed where the slot is empty, steel-blue where the loadout changes it. */
  .card { border: 1px solid var(--line); }
  .card.empty { border-style: dashed; }
  .card.changed { background: var(--plan-soft); border-color: var(--plan-border); }
  .card.open { background: var(--panel-bg); }
  .face { display: flex; flex-direction: column; justify-content: center; gap: var(--sp-1); min-height: var(--row); padding: var(--sp-2) var(--sp-3); }
  button.face { all: unset; box-sizing: border-box; cursor: pointer; display: flex; flex-direction: column; justify-content: center; gap: var(--sp-1); width: 100%; min-height: var(--row); padding: var(--sp-2) var(--sp-3); }
  button.face:hover { background: var(--row-hover); }
  .changed button.face:hover { background: var(--plan-soft); }
  button.face:focus-visible { outline: 1px solid var(--accent); outline-offset: -1px; }
  .line { display: grid; grid-template-columns: 2rem max-content minmax(0, 1fr) max-content; column-gap: var(--sp-3); align-items: center; min-width: 0; }
  .line > .end { grid-column: 4; grid-row: 1; }
  .work > :global(.hexes) { grid-column: 2; }
  .bp { color: var(--prose); }
  .none { color: var(--label-grey); font-style: italic; }
  .open .name:not(.planned, .none) { color: var(--text-hi); }
  .end { display: inline-flex; align-items: center; gap: var(--sp-3); }
  .go { display: inline-flex; color: var(--label-grey); }
  .face:hover .go { color: var(--orange-mid); }
  .go.up { color: var(--orange-lit); transform: rotate(180deg); }
  .note { display: grid; grid-template-columns: 2rem minmax(0, 1fr); column-gap: var(--sp-3); margin: 0; padding: 0 var(--sp-3) var(--sp-2); color: var(--prose); }
  .note span { grid-column: 2; }
  .note b { color: var(--accent); }
  .workshop { display: flex; flex-direction: column; gap: var(--sp-4); padding: var(--sp-5) var(--sp-3); border-top: 1px solid var(--line); }
  .bar { display: flex; flex-wrap: wrap; align-items: center; gap: var(--sp-2) var(--sp-4); }
  .bar a { text-decoration: none; }
  .bar a:hover { color: var(--orange-lit); }
</style>
