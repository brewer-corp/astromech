<script lang="ts">
  // The route drawer (DESIGN.md Route drawer; docs/PLOTTING.md, layer 1): the route the core
  // follows, opened from the top bar's route chip over the right edge of any page. Its heading is
  // ROUTE, the one thing the commander should act on, and × to close it. Under it the plotter
  // (Title.svelte): plot, replot, the plot setup, and Import, Open on Spansh and Clear route in its
  // ⋯ menu; then the route as a timeline (Timeline.svelte), which scrolls on its own so the title's
  // dropdowns are never clipped. Its next waypoint is on the clipboard for the galaxy map's search
  // box; jumping into it copies the one after. Routes also come from the header's Find or plot
  // (PlotBar), the engineer trip, a search result's Add stop or Set destination, or the galaxy map
  // itself: a route plotted there is followed quietly. A route replaced by any of them is parked
  // to resume. Skip and Back are voice commands only. A failed action or first read is DESIGN.md's
  // hard error: a red "!", the words, and TRY AGAIN.
  import { TRIP_SOURCE, useQuests } from "../../lib/activeQuests.svelte";
  import { getRouteDetails, resumeRoute, routeLeft, routeWarning, type RouteView } from "../../lib/route";
  import Button from "../../lib/ui/Button.svelte";
  import Failure from "../../lib/ui/Failure.svelte";
  import IconButton from "../../lib/ui/IconButton.svelte";
  import Stale from "../../lib/ui/Stale.svelte";
  import { useFollow } from "./follow.svelte";
  import ImportDialog from "./ImportDialog.svelte";
  import Timeline from "./Timeline.svelte";
  import Title from "./Title.svelte";

  let { onclose }: { onclose?: () => void } = $props();

  const { follow, own } = useFollow();
  if (own) $effect(() => follow.start());
  const { quests, own: ownQuests } = useQuests();
  if (ownQuests) $effect(() => quests.start());

  /** The last action (Copy, Make next, Clear, import) failed; it stays until the next action. */
  let err = $state<string | null>(null);
  /** That action again, for TRY AGAIN. */
  let again = $state<(() => void) | null>(null);
  let importing = $state(false);

  /** Run a route action and show its view; false when it failed (shown here). */
  async function run(f: () => Promise<RouteView>): Promise<boolean> {
    try {
      await follow.run(f);
      err = null;
      return true;
    } catch (e) {
      err = String(e instanceof Error ? e.message : e);
      again = () => void run(f);
      return false;
    }
  }

  const view = $derived(follow.view);
  // The inhabited stops' details come from Spansh, once a stop: asked for while the drawer is
  // open, and whenever the route's stops change.
  const stopsKey = $derived(view?.route ? `${view.route.name}\n${view.route.waypoints.map((w) => w.system).join("\n")}` : "");
  $effect(() => {
    if (stopsKey) void follow.run(getRouteDetails, true);
  });

  const route = $derived(view?.route ?? null);
  /** What there is to craft at each stop, when the route is an engineer trip. */
  const trip = $derived(route?.source === TRIP_SOURCE ? quests.followed(route.name) : null);
  const done = $derived(route ? route.next >= route.waypoints.length : false);
  const warning = $derived(view ? routeWarning(view) : null);
  const parked = $derived(view?.parked ?? null);
</script>

<div class="side" role="complementary" aria-label="Route">
  <div class="head">
    <span class="heading">Route</span>
    {#if onclose}<IconButton icon="clear" label="Close the route" onclick={onclose} />{/if}
  </div>

  <div class="top">
    {#if warning}<p class="type-label warn"><b>!</b> {warning}</p>{/if}
    {#if view}
      <Title {view} onview={(v) => { follow.view = v; err = null; }} run={async (f) => void (await run(f))}>
        {#snippet where()}{#if route && !done}{`${route.next + 1} of ${route.waypoints.length} · ${view ? routeLeft(view) : ""}`}{/if}{/snippet}
      </Title>
    {/if}
    {#if err}<Failure text={err} onaction={() => again?.()} />{/if}
    {#if follow.readErr}<Failure text={follow.readErr} onaction={() => void follow.read()} />{/if}
    <Stale error={follow.stale} />

    {#if parked}
      <div class="parked type-label">
        <span><span class="paused">Paused</span> {parked.name} · {parked.waypoints.length - parked.next} waypoints left</span>
        <Button onclick={() => run(resumeRoute)}>Resume</Button>
      </div>
    {/if}
    {#if route && done}
      <p class="type-label">Route finished: you reached the last waypoint.</p>
    {:else if view && !route}
      <p class="type-label">No route. Type a destination above to plot one, or plot in the galaxy map, follow the engineer trip, or add a search result as a stop.</p>
      <Button onclick={() => (importing = true)}>Import a route</Button>
    {/if}
  </div>

  {#if route && view}
    <div class="tl"><Timeline {view} {trip} needs={trip ? quests.needs(trip.ship_id) : null} act={run} /></div>
  {/if}
</div>

{#if importing}
  <ImportDialog onclose={() => (importing = false)} onview={(v) => { importing = false; follow.view = v; }} />
{/if}

<style>
  /* DESIGN.md Route drawer: its heading ROUTE in the Nav role (caps, Label Grey) with × at its
     right; the plotter, then the timeline, which takes the rest and scrolls. */
  .side { box-sizing: border-box; display: flex; flex-direction: column; height: 100%; min-height: 0; background: var(--surface-solid); color: var(--prose); }
  .head { display: flex; align-items: center; justify-content: space-between; flex: none; padding: var(--sp-2) var(--sp-3) var(--sp-2) var(--sp-5); border-bottom: 1px solid var(--line); }
  .heading { text-transform: uppercase; letter-spacing: var(--caps); font-weight: 400; color: var(--label-grey); }
  .top { display: flex; flex-direction: column; gap: var(--sp-3); flex: none; align-items: stretch; padding: var(--sp-4) var(--sp-5); }
  .tl { flex: 1 1 0; min-height: 0; overflow-y: auto; padding: 0 var(--sp-4) var(--sp-6) var(--sp-5); scrollbar-gutter: stable; }
  p { margin: 0; }
  .top > :global(.btn) { align-self: start; }
  .warn { color: var(--accent); }
  .paused { color: var(--label-grey); }
  .parked { display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: var(--sp-2) var(--sp-3); padding: var(--sp-2) 0; border-bottom: 1px solid var(--line); color: var(--prose); }
</style>
