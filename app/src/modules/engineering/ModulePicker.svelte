<script lang="ts">
  // The workshop's Swap module side: what the slot takes. The copies in storage come first, since
  // they cost nothing to fit; then everything sold for it, each kind with its sizes as a grid of
  // class by rating. A core slot has a few kinds, so they are a Choice; the rest have a list to
  // filter, and can be left empty. The core says when a swap can't be done (the card's note).
  import { tip } from "../../lib/ui/tip";
  import Button from "../../lib/ui/Button.svelte";
  import Choice from "../../lib/ui/Choice.svelte";
  import Glyph from "../../lib/ui/Glyph.svelte";
  import Hexes from "../../lib/ui/Hexes.svelte";
  import Input from "../../lib/ui/Input.svelte";
  import { canStrip, moduleOptions, storedFor, swapFromStored, type ModuleOption, type ModuleSize } from "../../lib/moduleCatalog";
  import type { Fleet, Ship } from "../../lib/engineering";
  import type { Bay, ShipPlan } from "./plan.svelte";

  let { fleet, ship, sp, bay }: { fleet: Fleet; ship: Ship; sp: ShipPlan; bay: Bay } = $props();

  const options = $derived(moduleOptions(bay, ship.ship_type));
  /** Copies this loadout already takes for another slot are not offered twice. */
  const taken = $derived(new Set(sp.bays(fleet, ship).filter((b) => b.slot !== bay.slot).map((b) => b.stored)));
  const stored = $derived(storedFor(bay, ship.ship_type, fleet.stored_modules).filter((m) => !taken.has(m.key)));
  const strip = $derived(canStrip(bay.slot));
  const armour = $derived(bay.slot.toLowerCase() === "armour");

  const same = (a: string | null | undefined, b: string | null | undefined) => !!a && a.toLowerCase() === b?.toLowerCase();
  const current = $derived(options.find((o) => o.sizes.some((s) => same(s.item, bay.module?.item)))?.name ?? null);
  /** The kind whose sizes show: the one pressed, else the module's own. */
  let picked = $state<string | null>(null);
  const kind = $derived(picked ?? current ?? (strip ? null : (options[0]?.name ?? null)));
  let query = $state("");
  const found = $derived(options.filter((o) => o.name.toLowerCase().includes(query.trim().toLowerCase())).sort((a, b) => a.name.localeCompare(b.name)));

  const classes = (o: ModuleOption) => [...new Set(o.sizes.map((s) => s.class))];
  const known = (o: ModuleOption) => o.sizes.some((s) => s.item);

  /** Scrolls the list, and only the list, until a kind's sizes show under its row. */
  function inView(el: HTMLElement) {
    const list = el.parentElement!;
    const row = el.previousElementSibling!.getBoundingClientRect();
    const box = list.getBoundingClientRect();
    const below = el.getBoundingClientRect().bottom - box.bottom;
    if (below > 0) list.scrollTop += Math.min(below, row.top - box.top);
  }

  function pick(s: ModuleSize) {
    if (s.item) sp.swap(bay, { slot: bay.slot, item: s.item });
  }
</script>

{#snippet pill(o: ModuleOption, s: ModuleSize, label: string)}
  {@const on = !!bay.swap && !bay.stored && same(s.item, bay.swap.item)}
  <button
    type="button"
    class="pill"
    class:on
    class:planned={on}
    aria-pressed={on}
    aria-label={armour ? o.name : `${s.class}${s.rating} ${o.name}${s.mount ? `, ${s.mount.toLowerCase()}` : ""}`}
    disabled={!s.item}
    {@attach tip(s.item ? null : "The ship calculations have no figures for this one")}
    onclick={() => pick(s)}>{#if same(s.item, bay.fitted?.item)}<span class="mark"><Glyph name="check" size={12} label="Fitted" /></span>{/if}{label}</button
  >
{/snippet}

{#snippet sizes(o: ModuleOption)}
  <div class="sizes" role="group" aria-label="{o.name} sizes">
    {#each classes(o) as cls (cls)}
      <span class="type-label">{cls}</span>
      <span class="ratings">
        {#each o.sizes.filter((s) => s.class === cls) as s (`${s.rating}${s.mount}${s.item}`)}{@render pill(o, s, s.mount ? `${s.rating} ${s.mount}` : s.rating)}{/each}
      </span>
    {/each}
  </div>
{/snippet}

{#if stored.length}
  <div class="part">
    <span class="type-label">In storage</span>
    <div class="list" role="group" aria-label="In storage">
      {#each stored as m (m.key)}
        {@const on = bay.stored === m.key}
        <button type="button" class="kind" class:on aria-pressed={on} onclick={() => sp.swap(bay, on ? null : swapFromStored(bay.slot, m))}>
          <span class="nm" class:planned={on}>{m.name}</span>
          {#if m.blueprint}<Hexes n={m.grade ?? 0} label={m.grade === null ? "Grade not known" : `Grade ${m.grade} of 5`} /><span>{m.blueprint_name}</span>{/if}
          <span class="type-label far">{m.system ?? "In transit"}</span>
        </button>
      {/each}
    </div>
  </div>
{/if}

{#if armour}
  <div class="ratings" role="group" aria-label="Bulkheads">
    {#each options as o (o.name)}{@render pill(o, o.sizes[0]!, o.name)}{/each}
  </div>
{:else if !strip}
  {#if options.length > 1}
    <Choice label="Module" options={options.map((o) => ({ value: o.name, label: o.name }))} value={kind ?? ""} onchange={(v) => (picked = v)} />
  {/if}
  {#each options.filter((o) => o.name === kind) as o (o.name)}{@render sizes(o)}{/each}
{:else}
  <div class="part">
    <div class="find">
      <Input type="search" bind:value={query} aria-label="Filter modules" placeholder="Filter modules" />
      <Button disabled={!bay.module} onclick={() => sp.swap(bay, { slot: bay.slot, item: null })}>Strip slot</Button>
    </div>
    <div class="list scroll" role="group" aria-label="Modules">
      {#each found as o (o.name)}
        {@const shown = kind === o.name}
        <button type="button" class="kind" aria-expanded={shown} onclick={() => (picked = shown ? "" : o.name)}>
          <span class="nm" class:off={!known(o)}>{o.name}</span>
          {#if o.name === current}<span class="type-label far">{bay.swap ? "In this loadout" : "Fitted"}</span>{/if}
        </button>
        {#if shown}<div class="open" {@attach inView}>{@render sizes(o)}</div>{/if}
      {:else}
        <p class="type-label">No module of that name goes in this slot.</p>
      {/each}
    </div>
  </div>
{/if}

<style>
  p { margin: 0; }
  button { all: unset; box-sizing: border-box; cursor: pointer; }
  button:focus-visible { outline: 1px solid var(--accent); outline-offset: -1px; }
  .part { display: flex; flex-direction: column; gap: var(--sp-2); }
  .list { display: flex; flex-direction: column; gap: var(--gap); }
  .scroll { max-height: 24rem; overflow-y: auto; overscroll-behavior: contain; }
  .find { display: flex; align-items: center; gap: var(--sp-3); }
  .find > :global(.field) { flex: 1; }
  .kind { display: flex; flex: none; align-items: center; gap: var(--sp-2); min-height: var(--row); padding: 0 var(--sp-3); background: var(--cell); outline: 1px solid transparent; outline-offset: -1px; }
  .kind:hover { background: var(--cell-hover); }
  .nm { font-weight: 500; }
  .nm.off { color: var(--grey-dim); }
  .far { margin-left: auto; }
  .open { padding: var(--sp-2) var(--sp-3) var(--sp-3); }
  .sizes { display: grid; grid-template-columns: max-content minmax(0, 1fr); gap: var(--gap) var(--sp-3); align-items: center; }
  .ratings { display: flex; flex-wrap: wrap; gap: var(--gap); }
  .pill { display: inline-flex; align-items: center; justify-content: center; gap: var(--sp-1); min-width: 3.5rem; height: var(--row); padding: 0 var(--sp-3); background: var(--cell); outline: 1px solid transparent; outline-offset: -1px; font-weight: 500; }
  .pill:hover:not(:disabled, .on) { background: var(--cell-hover); color: var(--text-hi); }
  .pill:disabled { cursor: default; background: var(--cell-empty); color: var(--grey-dim); }
  /* What the loadout changes is steel-blue, and keeps its mark under the pointer. */
  .on, .on:hover { background: var(--plan-soft); outline-color: var(--plan-border); }
  .kind:focus-visible, .pill:focus-visible { outline-color: var(--accent); }
  .mark { display: inline-flex; color: var(--accent); }
</style>
