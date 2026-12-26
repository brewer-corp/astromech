<script lang="ts">
  // The window frame (docs/V1-DESIGN.md §2.2, §4; DESIGN.md Frame): the top bar with the domains,
  // Find or plot, the route chip and the utilities; under it the sidebar with the open domain's
  // pages and the page; then the status bar. Where everything sits is lib/nav.ts's; the hash route
  // says which page is open. There is no Route page: whatever opens it (#/route, the palette, the
  // tray) opens the route drawer over the page and keeps the page. Opens on Now: what the
  // commander is doing at the moment. Onboarding replaces the frame on first launch (until finished or skipped) and
  // at #/setup or #/setup/<step>. Find or plot (PlotBar) finds a page, finder, material, module or
  // ship, or plots to a system, from any page; Ctrl+K puts the cursor in it.
  import { untrack } from "svelte";
  import { layer } from "./lib/ui/layers";
  import { tip } from "./lib/ui/tip";
  import { findModule, modules } from "./lib/modules";
  import { CLUSTERS, locate, UTILITIES, type Domain } from "./lib/nav";
  import { MOVED_FINDERS } from "./lib/places";
  import { collect } from "./lib/palette";
  import Glyph from "./lib/ui/Glyph.svelte";
  import IconButton from "./lib/ui/IconButton.svelte";
  import NavSidebar from "./lib/ui/NavSidebar.svelte";
  import { coreStatus, onRoute } from "./lib/core";
  import { provideFrame } from "./lib/frame.svelte";
  import { provideQuests } from "./lib/activeQuests.svelte";
  import StatusBar from "./lib/ui/StatusBar.svelte";
  import Toasts from "./lib/ui/Toasts.svelte";
  import Onboarding from "./lib/onboarding/Onboarding.svelte";
  import { openHelp } from "./lib/help";
  import PlotBar from "./modules/route/PlotBar.svelte";
  import Chip from "./modules/route/Chip.svelte";
  import Drawer from "./modules/route/Drawer.svelte";
  import { provideFollow } from "./modules/route/follow.svelte";
  import { scale, startScale } from "./lib/scale.svelte";
  import { binds } from "./lib/store.svelte";
  import { hydrateWindowState } from "./lib/windowState.svelte";
  import { at100, SIDEBAR, TOP_BAR } from "./lib/ui/layout/layout";

  const DEFAULT = "now";
  // Pages that were merged into another keep working as links: the route's first part moves,
  // and what followed it stays ("services/black_market" opens "places/services/black_market").
  const MOVED: Record<string, string> = { activities: "controller", ...MOVED_FINDERS };
  // On foot was split up (astromech-5a01): each of its views went to a different page, so its
  // links go by the view and drop the rest.
  const ON_FOOT: Record<string, string> = { blueprints: "suits", engineers: "unlocks?kind=suit" };
  const moved = (r: string) => {
    const [, head = "", rest = ""] = /^([^/?]*)(.*)$/.exec(r) ?? [];
    if (head === "odyssey") return ON_FOOT[/[?&]view=([^&]*)/.exec(rest)?.[1] ?? ""] ?? "materials?kind=onfoot";
    return Object.hasOwn(MOVED, head) ? MOVED[head] + rest : null;
  };
  const resolve = (r: string) => moved(r) ?? (r || DEFAULT);
  /** The route's own address, kept from when it was a page: it opens the route drawer. */
  const isRoute = (r: string) => /^route(?:[/?]|$)/.test(r);
  const raw = location.hash.replace(/^#\//, "");
  const start = isRoute(raw) ? DEFAULT : resolve(raw);
  let route = $state(start);
  // A moved link opened from outside (a bookmark) is rewritten in place, as one followed in the
  // window is, so Back doesn't land on the old address.
  if (location.hash && location.hash !== `#/${start}`) history.replaceState(null, "", `#/${start}`);
  // A page may route within itself ("engineering/7" opens that ship) or keep its choices in a
  // query ("materials?kind=encoded", lib/hashstate.ts): the module is the first part.
  const current = $derived(findModule(route.split(/[/?]/)[0] ?? "") ?? findModule(DEFAULT));
  const at = $derived(locate(route) ?? locate(DEFAULT)!);

  // DESIGN.md Route drawer: one poll of the route for the chip and the drawer, which slides over
  // the page's right edge, dimmed behind it, until ×, Escape (lib/ui/layers.ts), the chip or a
  // press outside it. The keyboard goes back to where it was.
  const follow = provideFollow();
  $effect(() => follow.start());
  // Opened at #/route (a bookmark, an old link): the default page, with the drawer over it.
  if (isRoute(raw)) follow.open = true;
  let drawer = $state<HTMLElement>();
  let chip = $state<HTMLElement>();
  $effect(() => {
    if (!follow.open || !drawer) return;
    const close = () => (follow.open = false);
    const el = drawer;
    const from = document.activeElement;
    // Untracked: focus runs other parts' focusin listeners here, and what they read (Find or plot's
    // open list and panel) would run this again and take the keyboard back from them.
    untrack(() => el.focus());
    const leave = layer("frame", close);
    const down = (e: PointerEvent) => {
      const t = e.target instanceof Element ? e.target : null;
      if (!t || el.contains(t) || chip?.contains(t) || t.closest("dialog, .tip")) return;
      close();
    };
    window.addEventListener("pointerdown", down);
    return () => {
      leave();
      window.removeEventListener("pointerdown", down);
      const now = document.activeElement;
      if (now && now !== document.body && !el.contains(now)) return;
      const back = from instanceof HTMLElement && from !== document.body && from.isConnected ? from : chip?.querySelector("button");
      back?.focus();
    };
  });
  // The core's status and the ship's, polled once for the frame and any page that reads them.
  const frame = provideFrame();
  // The active loadouts, for every page that marks what they need and for the core's shopping list.
  const quests = provideQuests();
  $effect(() => quests.start());
  const status = $derived(frame.status);
  const ship = $derived(frame.ship);
  const setup = $derived(status?.setup_needed ?? []);
  const showSetup = $derived(setup.length > 0 && current?.id !== "settings");

  // DESIGN.md Frame: what the top bar and the sidebar give up as the window narrows, by its width
  // at 100 percent Text size (lib/ui/layout/layout.ts).
  let width = $state(0);
  const room = $derived(at100(width, scale.step));
  const bar = $derived({
    utilities: room >= TOP_BAR.utilities,
    icons: room >= TOP_BAR.icons,
    wordmark: room >= TOP_BAR.wordmark,
    find: room >= TOP_BAR.find,
    labels: room >= TOP_BAR.labels,
    active: room >= TOP_BAR.active,
  });
  const across = $derived(room < SIDEBAR);
  const onboarding = $derived(route === "setup" || route.startsWith("setup/") || status?.onboarded === false);

  function go(id: string) {
    if (isRoute(id)) {
      follow.open = true;
      return;
    }
    route = resolve(id);
    location.hash = `#/${route}`;
  }

  $effect(() => {
    // An old link followed in the window is rewritten in place before the page reads it
    // (this listener is added before any page's).
    const hash = () => {
      const raw = location.hash.replace(/^#\//, "");
      if (isRoute(raw)) {
        // The page stays: the address goes back to it.
        history.replaceState(null, "", `#/${route}`);
        follow.open = true;
        return;
      }
      const to = moved(raw);
      if (to) history.replaceState(null, "", `#/${to}`);
      route = to ?? resolve(raw);
    };
    window.addEventListener("hashchange", hash);
    return () => window.removeEventListener("hashchange", hash);
  });

  /** Every page, and the route, which opens the drawer. */
  const paletteItems = async () => [
    ...(await collect(modules)),
    { label: "Route", detail: "The route drawer", route: "route", keywords: "route followed waypoints next stop timeline import" },
  ];

  async function finishSetup() {
    frame.status = await coreStatus();
    go(DEFAULT);
  }

  // DESIGN.md The Text Size Rule: the saved Text size, onboarding included. Asked again on each
  // status poll until the core has answered (it may start after the window), along with any
  // remembered window state that wasn't hydrated before mount.
  $effect(() => {
    void status;
    void startScale();
    void hydrateWindowState().then((ok) => ok && binds.syncShown());
  });

  $effect(() => onRoute((r) => go(r)));
  $effect(() => frame.start());
</script>

{#if onboarding}
  <Onboarding start={route.split("/")[1]} onfinish={finishSetup} />
{:else}
{#snippet domain(d: Domain, icon: boolean, label: boolean)}
  <button class="domain" class:on={d === at.domain} class:tight={!icon || !label} aria-label={d.title} aria-current={d === at.domain ? "true" : undefined} onclick={() => go(d.route)} {@attach tip(label ? null : d.title)}>
    {#if icon || !label}<Glyph name={d.icon} />{/if}{#if label}<span>{d.title}</span>{/if}
  </button>
{/snippet}
<div class="frame" bind:clientWidth={width}>
  <header>
    <span class="brand"><span class="emblem"><Glyph name="nav-engineering" /></span>{#if bar.wordmark}<span class="type-wordmark">Astromech</span>{/if}</span>
    <nav aria-label="Areas">
      {#each CLUSTERS as cluster, i (i)}
        {#if i > 0}<span class="cut"></span>{/if}
        {#each cluster as d (d.id)}{@render domain(d, bar.icons, bar.labels || (bar.active && d === at.domain))}{/each}
      {/each}
    </nav>
    <div class="end">
      <PlotBar load={paletteItems} onpick={go} compact={!bar.find} />
      <div class="route" bind:this={chip}><Chip name={bar.labels ? "long" : bar.active ? "short" : "none"} /></div>
      <nav aria-label="Controls and settings">
        <span class="cut"></span>
        {#each UTILITIES as d (d.id)}{@render domain(d, true, bar.utilities)}{/each}
        {#if current}
          <IconButton icon="help" label="Help" tip="Open this page's guide in your browser" onclick={() => void openHelp(current.help)} />
        {/if}
      </nav>
    </div>
  </header>
  <div class="body">
    {#if !across}<NavSidebar domain={at.domain} item={at.item} {route} ongo={go} />{/if}
    <div class="col">
      {#if across}<NavSidebar across domain={at.domain} item={at.item} {route} ongo={go} />{/if}
      <main>
        {#if current}
          {#await current.load() then view}
            <view.default />
          {/await}
        {/if}
      </main>
    </div>
    {#if follow.open}
      <div class="scrim"></div>
      <div class="drawer" tabindex="-1" bind:this={drawer}><Drawer onclose={() => (follow.open = false)} /></div>
    {/if}
  </div>
  <StatusBar {status} {ship} setup={showSetup ? setup : []} onsetup={() => go("setup/health")} />
  <Toasts {status} />
</div>
{/if}

<style>
  /* DESIGN.md Frame: the top bar, then the sidebar and the page column, then the status bar. The
     page column is the container a page's narrow-window rules ask (`@container win`, in rem), so
     they measure the page beside the sidebar: a container query's rem is the root font size, so a
     breakpoint moves with Text size, where a media query's rem is the browser's default. */
  .frame { height: 100vh; display: flex; flex-direction: column; }
  .frame > :global(*) { flex: none; }
  .frame > .body { position: relative; flex: 1 1 0; display: flex; min-height: 0; }
  .body > :global(*) { flex: none; }
  .body > .col { container: win / inline-size; flex: 1 1 0; min-width: 0; display: flex; flex-direction: column; }
  .col > :global(*) { flex: none; }
  /* --page: what an inspector drawer docks to (lib/ui/layout/Split.svelte). */
  .col > main { anchor-name: --page; flex: 1 1 0; min-height: 0; overflow: auto; padding: 0 var(--side); scrollbar-gutter: stable; }

  /* DESIGN.md Route drawer: over the page from the right, under the top bar, an orange line on its
     open edge and everything under the top bar dimmed behind it (The Dimmed Page Rule). */
  .scrim, .drawer { position: absolute; inset: 0 0 0 auto; z-index: 30; }
  .scrim { width: 100%; background: var(--scrim-route); }
  .drawer { box-sizing: border-box; width: min(var(--route), 100%); border-left: 1px solid var(--accent); }
  .drawer:focus { outline: none; }

  /* DESIGN.md Top bar: one row, always. What doesn't fit goes in steps (TOP_BAR), never onto a
     second row. An orange line runs along its top from the left and fades. */
  header { position: relative; box-sizing: border-box; display: flex; align-items: center; gap: var(--sp-4); height: var(--top-bar); padding: 0 var(--sp-4); background: linear-gradient(90deg, var(--accent), transparent 45%) top / 100% 1px no-repeat, var(--surface); border-bottom: 1px solid var(--line); }
  .brand, header > nav, .end > nav { flex: none; }
  .brand { display: flex; align-items: center; gap: var(--sp-3); }
  .emblem { display: grid; place-items: center; width: 2rem; height: 2rem; color: var(--accent); background: var(--panel-bg); border: 1px solid var(--line-hi); }
  nav { display: flex; align-items: center; height: 100%; }
  /* Between clusters: a short hairline, slanted. */
  .cut { flex: none; width: 1px; height: 1.35rem; margin: 0 var(--sp-2); background: var(--line-hi); transform: skewX(-18deg); }
  .domain { all: unset; box-sizing: border-box; cursor: pointer; display: flex; align-items: center; gap: var(--sp-2); height: 100%; padding: 0 var(--sp-3); color: var(--label-grey); border-bottom: 2px solid transparent; font-size: var(--fs-s); font-weight: 500; font-stretch: var(--face-wide); letter-spacing: var(--caps); text-transform: uppercase; }
  .domain.tight { padding: 0 var(--sp-2); }
  .domain:hover { color: var(--options-grey); }
  .domain:hover > :global(.glyph) { color: var(--orange-lit); }
  /* The open domain: white on an orange underline that glows up into the bar. */
  .domain.on { color: var(--text-hi); border-bottom-color: var(--accent); background: linear-gradient(transparent 40%, color-mix(in srgb, var(--accent) 12%, transparent)); }
  .domain.on > :global(.glyph) { color: var(--accent); }
  .domain:focus-visible { outline: 1px solid var(--accent); outline-offset: -3px; }
  .end { display: flex; flex: 1; align-items: center; justify-content: flex-end; gap: var(--sp-2); min-width: 0; height: 100%; }
  .route { flex: none; }
</style>
