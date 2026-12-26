<script lang="ts">
  // The Faction states finder: the nearest systems with a faction in a state, for wake scanning
  // (Famine) or a High Grade Emissions pool (an allegiance, Boom, War, Civil Unrest, Outbreak),
  // from Spansh with the states seen on the commander's own visits. HGE pools are ranked by
  // population and distance, the rest by jumps. The main input is the lookup;
  // #/places/faction-states/<id> keeps it on back and reload. Each keeps the filters it was
  // remembered under on Materials (`faction.<id>`), which its voice query uses too. The states that
  // drop something the active loadouts still have to collect are one press each, above the search.
  import { FACTION_STATES, nearby, nearbyResults } from "../../lib/galaxy";
  import { factionRoute, parseFactionRoute, rememberAnswer, type Finder } from "../../lib/places";
  import type { Filters, Origin } from "../../lib/search";
  import Dropdown from "../../lib/ui/Dropdown.svelte";
  import SearchKit from "../../lib/ui/SearchKit.svelte";
  import { followAddress } from "../../lib/finderAddress.svelte";
  import { useQuests } from "../../lib/activeQuests.svelte";
  import { neededLookups } from "../../lib/quests";
  import Choice from "../../lib/ui/Choice.svelte";
  import FinderPage from "./FinderPage.svelte";

  let { finder }: { finder: Finder } = $props();

  const DEFAULT = "proto";
  let query = $state(parseFactionRoute(location.hash) ?? DEFAULT);
  const current = $derived(FACTION_STATES.find((q) => q.id === query) ?? FACTION_STATES[0]);

  // The address always names the lookup, so back and the tile reopen it.
  followAddress("faction-states", { read: () => parseFactionRoute(location.hash) ?? DEFAULT, route: factionRoute, get: () => query, set: (q) => (query = q) });

  const { quests, own } = useQuests();
  if (own) $effect(() => quests.start());
  const needed = $derived(
    neededLookups(quests.combined).flatMap(({ query: q, finds }) => {
      const state = FACTION_STATES.find((s) => s.id === q);
      const what = finds.map((f) => `${f.collect} ${f.name}`);
      return state ? [{ value: q, label: `${what[0]}${what.length > 1 ? ` +${what.length - 1}` : ""}`, tip: `${state.name}: ${what.join(", ")}`, ariaLabel: `${state.name}, for ${what.join(", ")}` }] : [];
    }),
  );

  // A new function per lookup, so the kit searches again when it changes.
  const run = $derived.by(() => {
    const q = query;
    return async (origin: Origin, filters: Filters) => nearbyResults(await nearby(q, origin, filters));
  });
</script>

<FinderPage {finder}>
  {#snippet input()}
    <Dropdown aria-label={finder.input} value={query} onchange={(e) => (location.hash = `#/${factionRoute(e.currentTarget.value)}`)}>
      {#each FACTION_STATES as q (q.id)}<option value={q.id}>{q.name}</option>{/each}
    </Dropdown>
  {/snippet}
  {#if needed.length}
    <div class="needed"><span class="type-label">Needed by loadouts</span><Choice label="Needed by loadouts" value={query} options={needed} onchange={(q) => (location.hash = `#/${factionRoute(q)}`)} /></div>
  {/if}
  <SearchKit
    lookup={`faction.${current.id}`}
    offers={["age"]}
    {run}
    noun="systems"
    busyText="Looking up live faction states…"
    onanswer={(top) => rememberAnswer(finder.id, top && { ...top, context: current.name, route: factionRoute(current.id) })}
  >
    {#snippet lead()}<p class="type-label about">{current.about}</p>{/snippet}
  </SearchKit>
</FinderPage>

<style>
  .about { margin: 0; max-width: var(--measure); }
  .needed { display: flex; flex-wrap: wrap; align-items: center; gap: var(--sp-2) var(--sp-3); margin: 0 0 var(--sp-4); }
</style>
