<script lang="ts">
  // The sidebar (DESIGN.md Sidebar): the pages of the domain open in the top bar, in groups under
  // their headings (lib/nav.ts), the open one lit. In Fleet the commander's ships come first, the
  // one being flown at the top: the ship selector, which scrolls on its own over the pages pinned
  // under it. In a narrow window (`across`) it is one band of the same entries across the top of
  // the page column, the ships a dropdown in it.
  import { FINDERS } from "../places";
  import { loadFleet, shipTitle, type Fleet, type Ship } from "../engineering";
  import { useFrame } from "../frame.svelte";
  import { findModule } from "../modules";
  import type { Domain, NavItem } from "../nav";
  import Dropdown from "./Dropdown.svelte";
  import Glyph from "./Glyph.svelte";
  import ShipIcon from "./ShipIcon.svelte";
  import { tip } from "./tip";

  let {
    domain,
    item,
    route,
    ongo,
    across = false,
  }: {
    domain: Domain;
    /** The entry the page open is at; null, a ship. */
    item: NavItem | null;
    /** The page open, without "#/". */
    route: string;
    ongo: (route: string) => void;
    /** One band across the page column, in a narrow window. */
    across?: boolean;
  } = $props();

  const { frame } = useFrame();
  const inFleet = $derived(domain.id === "fleet");
  let fleet = $state.raw<Fleet | null>(null);
  // Read on the frame's 2 s tick while the ships are shown: a transfer or a new ship appears by
  // itself. A failed read keeps the last list; the page itself says what failed.
  $effect(() => {
    if (!inFleet) return;
    void frame.status;
    void loadFleet()
      .then((f) => (fleet = f))
      .catch(() => {});
  });
  const ships = $derived([...(fleet?.ships ?? [])].sort((a, b) => Number(b.current) - Number(a.current)));

  /** The ship the Ships page shows: the one its link names, else the one being flown. */
  const shown = $derived.by((): number | null => {
    if (!inFleet || item) return null;
    const id = /^engineering\/(-?\d+)/.exec(route)?.[1];
    return id ? Number(id) : (ships[0]?.id ?? null);
  });
  /** A ship's page, on the view open now (its Loadout or its Plan). */
  const shipRoute = (id: number) => `engineering/${id}${/^engineering\/-?\d+\/plan\b/.test(route) ? "/plan" : ""}`;
  const where = (s: Ship) => (s.current ? "Flying" : s.system ? (s.in_transit ? `To ${s.system}` : s.system) : s.in_transit ? "In transit" : "Stored");

  /** What an entry's page is for: its finder's or its manifest's line. */
  const about = (i: NavItem) => FINDERS.find((f) => `places/${f.id}` === i.route)?.what ?? findModule(i.route)?.summary;
</script>

{#snippet entry(i: NavItem)}
  <button class="item" class:on={i === item} aria-current={i === item ? "page" : undefined} onclick={() => ongo(i.route)} {@attach tip(about(i))}>
    {#if !across}<Glyph name={i.icon} />{/if}<span class="name">{i.label}</span>
  </button>
{/snippet}

{#if across}
  <nav class="across" aria-label={domain.title}>
    {#if inFleet && ships.length}
      <span class="ships" class:on={shown !== null}>
        <Dropdown aria-label="Ship" value={shown ?? ""} onchange={(e) => ongo(shipRoute(Number(e.currentTarget.value)))}>
          {#if shown === null}<option value="" disabled>Ships</option>{/if}
          {#each ships as s (s.id)}<option value={s.id}>{shipTitle(s)}</option>{/each}
        </Dropdown>
      </span>
    {/if}
    {#each domain.groups as g (g.heading)}{#each g.items as i (i.route)}{@render entry(i)}{/each}{/each}
  </nav>
{:else}
  <nav class="rail" aria-label={domain.title}>
    {#if inFleet}
      <div class="group fleet">
        <div class="heading">Ships{#if ships.length}<span class="count">{ships.length}</span>{/if}</div>
        {#if ships.length}
          <div class="list">
            {#each ships as s (s.id)}
              <button class="item ship" class:on={s.id === shown} aria-current={s.id === shown ? "page" : undefined} onclick={() => ongo(shipRoute(s.id))}>
                <ShipIcon type={s.ship_type} size={32} />
                <span class="who">
                  <span class="name">{s.name ?? s.type_name}</span>
                  <span class="line">{#if s.name || s.ident}<span class="type">{s.name ? s.type_name : s.ident}</span>{/if}<span class:flying={s.current}>{where(s)}</span></span>
                </span>
              </button>
            {/each}
          </div>
        {:else if fleet}
          <p class="type-label">No ships yet</p>
        {/if}
      </div>
    {/if}
    {#each domain.groups as g (g.heading)}
      <div class="group">
        <div class="heading">{g.heading}</div>
        {#each g.items as i (i.route)}{@render entry(i)}{/each}
      </div>
    {/each}
  </nav>
{/if}

<style>
  /* DESIGN.md Sidebar: a column of Hull from the top bar to the status bar, with a Seam rule on
     its right, the page's edge. It scrolls when its entries are taller than the window. */
  .rail { display: flex; flex-direction: column; gap: var(--sp-6); width: var(--sidebar); min-height: 0; padding: var(--sp-6) var(--sp-4); overflow-y: auto; background: var(--surface); border-right: 1px solid var(--line); }
  .group { display: flex; flex-direction: column; flex: none; gap: var(--sp-1); }
  .heading { display: flex; justify-content: space-between; margin-bottom: var(--sp-1); color: var(--label-grey); font-size: var(--fs-xs); font-weight: 600; font-stretch: var(--face-wide); letter-spacing: var(--caps); text-transform: uppercase; }
  .count { font-weight: 400; }
  /* The ship selector gives way to the pages under it: it scrolls, they stay. */
  .fleet { flex: 0 1 auto; min-height: 12rem; }
  .list { display: flex; flex-direction: column; gap: var(--sp-1); min-height: 0; overflow-y: auto; }
  p { margin: 0; }

  /* An entry is a slab of the frame. The open one is white on an amber wash with an orange edge;
     a hovered one lights its icon. */
  .item { all: unset; box-sizing: border-box; cursor: pointer; display: flex; align-items: center; flex: none; gap: var(--sp-3); min-width: 0; min-height: 2.5rem; padding: 0 var(--sp-3); background: var(--panel-bg); border: 1px solid var(--panel-border); border-left: 3px solid transparent; color: var(--prose); }
  .item > :global(.glyph) { color: var(--label-grey); }
  .item:hover { background: var(--panel-bg-hi); border-color: var(--panel-border-hi); border-left-color: transparent; color: var(--text-hi); }
  .item:hover > :global(.glyph) { color: var(--orange-lit); }
  .item.on { background: color-mix(in srgb, var(--accent) 11%, transparent); border-color: color-mix(in srgb, var(--accent) 28%, transparent); border-left-color: var(--accent); color: var(--text-hi); }
  .item.on > :global(.glyph) { color: var(--accent); }
  .item:focus-visible { outline: 1px solid var(--accent); outline-offset: -1px; }
  .name { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .on .name { font-weight: 500; }

  .ship { min-height: 3.35rem; }
  .who { display: flex; flex-direction: column; min-width: 0; }
  .ship .name { font-weight: 500; color: var(--options-grey); }
  .ship.on .name { color: var(--text-hi); }
  .line { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-size: var(--fs-xs); color: var(--label-grey); }
  .type::after { content: " · "; }
  .flying { color: var(--accent); }

  /* Across the page column: a line of the same slabs, on a second line only where they don't fit. */
  .across { display: flex; flex-wrap: wrap; align-items: center; gap: var(--sp-1); padding: var(--sp-1) var(--sp-4); background: var(--surface); border-bottom: 1px solid var(--line); }
  .across .item { min-height: var(--row); border-left-width: 1px; border-left-color: var(--panel-border); border-bottom: 2px solid transparent; }
  .across .item.on { border-bottom-color: var(--accent); }
  .ships { display: flex; max-width: 18rem; border-bottom: 2px solid transparent; }
  .ships.on { border-bottom-color: var(--accent); }
</style>
