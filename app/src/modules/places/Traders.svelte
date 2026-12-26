<script lang="ts">
  // The Material traders finder: the Services lookup on the raw, manufactured and encoded trader
  // services (or any of them). The main input is the trader kind;
  // #/places/material-traders/<kind> keeps it on back and reload. Above the search, the swaps the
  // active loadouts need at that trader (lib/activeQuests.svelte.ts): those that can be made with what
  // is held, then those that wait for something to be collected. Each kind's button counts the ready ones.
  import { TRADERS, parseTraderRoute, rememberAnswer, traderRoute, type Finder, type TraderKind } from "../../lib/places";
  import type { Filters, Origin } from "../../lib/search";
  import { stations, toResults } from "../../lib/stations";
  import Choice from "../../lib/ui/Choice.svelte";
  import SearchKit from "../../lib/ui/SearchKit.svelte";
  import Stale from "../../lib/ui/Stale.svelte";
  import { followAddress } from "../../lib/finderAddress.svelte";
  import { useQuests } from "../../lib/activeQuests.svelte";
  import { shipsNeeding, swapsAt } from "../../lib/quests";
  import { tip } from "../../lib/ui/tip";
  import FinderPage from "./FinderPage.svelte";

  let { finder }: { finder: Finder } = $props();

  const DEFAULT: TraderKind = "raw";
  let kind = $state<TraderKind>(parseTraderRoute(location.hash) ?? DEFAULT);
  const trader = $derived(TRADERS.find((t) => t.kind === kind) ?? TRADERS[0]);

  const { quests, own } = useQuests();
  if (own) $effect(() => quests.start());
  const options = $derived(
    TRADERS.map((t) => {
      const n = t.kind === "any" ? 0 : swapsAt(quests.combined, t.kind).ready.length;
      return { value: t.kind, label: n ? `${t.label} ${n}` : t.label, ariaLabel: n ? `${t.name}, ${n} ${n === 1 ? "swap" : "swaps"} ready` : t.name };
    }),
  );
  const swaps = $derived(swapsAt(quests.combined, kind));
  /** Whose it is, once more than one ship has a loadout to feed. */
  const whose = (id: string) => (quests.active.length > 1 ? shipsNeeding(quests.combined, id).map((s) => quests.shipName(s)).join(", ") : "");

  // The address always names the kind, so back and the tile reopen it.
  followAddress("material-traders", { read: () => parseTraderRoute(location.hash) ?? DEFAULT, route: traderRoute, get: () => kind, set: (q) => (kind = q) });

  // A new function per kind, so the kit searches again when it changes.
  const run = $derived.by(() => {
    const service = trader.service;
    return async (origin: Origin, filters: Filters) => toResults(await stations({ kind: "service", service }, origin, filters));
  });
</script>

<FinderPage {finder}>
  {#snippet input()}
    <Choice label={finder.input} value={kind} {options} onchange={(k) => (location.hash = `#/${traderRoute(k as TraderKind)}`)} />
  {/snippet}
  {#if swaps.ready.length || swaps.later.length}
    <section class="framed swaps" aria-label="Swaps for active loadouts">
      <h2 class="section"><span {@attach tip("Swaps only spend what the loadouts don't need: 6 for 1 up a grade, 1 for 3 down a grade, 6 times worse across categories")}>Swaps for active loadouts</span></h2>
      {#if swaps.ready.length}
        <div>
          <h3 class="type-label">Ready now</h3>
          <ul>
            {#each swaps.ready as t, i (i)}
              <li><span class="type-figures">{t.give}</span> {t.give_name} → <span class="type-figures">{t.get}</span> {t.get_name}{#if whose(t.get_id)}<span class="type-label for">{whose(t.get_id)}</span>{/if}</li>
            {/each}
          </ul>
        </div>
      {/if}
      {#if swaps.later.length}
        <div>
          <h3 class="type-label">After collecting</h3>
          <ul>
            {#each swaps.later as { step, trades } (step.id)}
              {#each trades as t, i (i)}
                <li>{#if i === 0}<a class="link" href="#/materials/{encodeURIComponent(step.id)}">Collect {step.collect} {step.name}</a>, then&nbsp;{/if}<span class="planned">{t.give} → {t.get} {t.get_name}</span>{#if i === 0 && step.over_cap}<span class="type-label for" {@attach tip(`More than the ${step.capacity} cap with what you hold`)}><b class="mark">!</b> in batches</span>{/if}{#if whose(t.get_id)}<span class="type-label for">{whose(t.get_id)}</span>{/if}</li>
              {/each}
            {/each}
          </ul>
        </div>
      {/if}
    </section>
  {/if}
  <Stale error={quests.failed ?? quests.stale} />
  <SearchKit
    lookup="stations.service"
    offers={["pad", "carriers", "odyssey", "age", "arrival"]}
    {run}
    title="Nearest"
    noun="traders"
    busyText="Asking Spansh…"
    onanswer={(top) => rememberAnswer(finder.id, top && { ...top, context: trader.name, route: traderRoute(kind) })}
  />
</FinderPage>

<style>
  .swaps { display: flex; flex-direction: column; gap: var(--sp-4); width: fit-content; max-width: 100%; box-sizing: border-box; margin: 0 0 var(--sp-6); }
  h2, h3 { margin: 0; }
  ul { display: flex; flex-direction: column; gap: var(--sp-1); margin: var(--sp-2) 0 0; padding: 0; list-style: none; }
  .for { margin-left: var(--sp-3); }
  .mark { color: var(--accent); }
  .link { color: var(--accent); text-decoration: underline 1px var(--orange-mid); text-underline-offset: 3px; }
  .link:hover { color: var(--orange-lit); }
</style>
