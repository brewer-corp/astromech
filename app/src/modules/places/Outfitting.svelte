<script lang="ts">
  // The Outfitting finder: the nearest stations selling a module, on the search kit. The main
  // input is the module; its class, rating and mount narrow it. #/places/outfitting/<module>
  // [?class=&rating=&mount=] picks the module (Find or plot links there), so back and
  // reload keep it. What the active loadouts have still to buy is one press each, above the search.
  import { CATEGORIES, MODULES, choices, moduleRoute, parseModuleRoute, settle } from "../../lib/outfitting";
  import { rememberAnswer, type Finder } from "../../lib/places";
  import type { Filters, Origin } from "../../lib/search";
  import { stations, toResults, type ModuleWant, type Mount } from "../../lib/stations";
  import SearchKit from "../../lib/ui/SearchKit.svelte";
  import Choice, { type ChoiceOpt } from "../../lib/ui/Choice.svelte";
  import { followAddress } from "../../lib/finderAddress.svelte";
  import { useQuests } from "../../lib/activeQuests.svelte";
  import { purchases } from "../../lib/quests";
  import FinderPage from "./FinderPage.svelte";
  import MainInput from "./MainInput.svelte";

  let { finder }: { finder: Finder } = $props();

  const DEFAULT: ModuleWant = { name: "Frame Shift Drive", class: 5, rating: "A", mount: null };
  let want = $state<ModuleWant>(parseModuleRoute(location.hash) ?? DEFAULT);
  const opts = $derived(choices(want));
  const items = MODULES.map((m) => ({ label: m.name, detail: CATEGORIES.find((c) => c.id === m.category)?.title }));

  // The address always names the module, so back and the tile reopen it.
  followAddress("outfitting", { read: () => parseModuleRoute(location.hash) ?? DEFAULT, route: moduleRoute, get: () => want, set: (q) => (want = q) });

  function pick(next: Partial<ModuleWant>) {
    want = settle({ ...want, ...next });
    location.hash = `#/${moduleRoute(want)}`;
  }

  /** "5A Gimballed Pulse Laser": the size and mount picked, then the module. */
  const named = $derived([`${want.class ?? ""}${want.rating ?? ""}`, want.mount ?? "", want.name].filter(Boolean).join(" "));

  const { quests, own } = useQuests();
  if (own) $effect(() => quests.start());
  /** One option per search: two ships after the same module share it. */
  const buys = $derived.by(() => {
    const out: Record<string, { name: string; ships: string[] }> = {};
    for (const { ship, swap, want: w } of purchases(quests.active.flatMap((a) => quests.needs(a.shipId) ?? []))) {
      if (!w) continue;
      const route = moduleRoute(w);
      const name = `${swap.name}${w.mount ? ` ${w.mount}` : ""}`;
      out[route] = { name, ships: [...(out[route]?.ships ?? []), quests.shipName(ship)] };
    }
    return Object.entries(out).map(([value, { name, ships }]) => {
      const n = ships.length;
      return { value, label: n > 1 ? `${n} × ${name}` : name, tip: `For ${ships.filter((s, i) => ships.indexOf(s) === i).join(", ")}` };
    });
  });

  // A new function per module, so the kit searches again when it changes.
  const run = $derived.by(() => {
    const w = { kind: "module" as const, ...want };
    return async (origin: Origin, filters: Filters) => toResults(await stations(w, origin, filters));
  });

  /** "Any" and the values, each named with its field ("Class 5") for screen readers. */
  const withAny = (field: string, values: string[]): ChoiceOpt[] =>
    ["", ...values].map((v) => ({ value: v, label: v || "Any", ariaLabel: `${field} ${v || "Any"}` }));
  const classOpts = $derived(withAny("Class", opts.classes.map(String)));
  const ratingOpts = $derived(withAny("Rating", opts.ratings));
  const mountOpts = $derived(withAny("Mount", opts.mounts));
</script>

<FinderPage {finder}>
  {#snippet input()}
    <MainInput label={finder.input} current={want.name} {items} placeholder="Type a module" onpick={(name) => pick({ name, class: null, rating: null, mount: null })} />
  {/snippet}
  {#if buys.length}
    <div class="buys"><span class="type-label">To buy for loadouts</span><Choice label="To buy for loadouts" value={moduleRoute(want)} options={buys} onchange={(to) => (location.hash = `#/${to}`)} /></div>
  {/if}
  <SearchKit
    lookup="stations.module"
    offers={["pad", "carriers", "odyssey", "age", "arrival"]}
    {run}
    title="Nearest"
    noun="stations"
    busyText="Asking Spansh…"
    onanswer={(top) => rememberAnswer(finder.id, top && { ...top, context: named, route: moduleRoute(want) })}
  >
    {#snippet lead()}
      <div class="want">
        <div class="field"><span class="type-label">Class</span><Choice label="Class" value={want.class != null ? String(want.class) : ""} options={classOpts} onchange={(v) => pick({ class: v ? Number(v) : null })} /></div>
        <div class="field"><span class="type-label">Rating</span><Choice label="Rating" value={want.rating ?? ""} options={ratingOpts} onchange={(v) => pick({ rating: v || null })} /></div>
        {#if opts.mounts.length}
          <div class="field"><span class="type-label">Mount</span><Choice label="Mount" value={want.mount ?? ""} options={mountOpts} onchange={(v) => pick({ mount: (v || null) as Mount | null })} /></div>
        {/if}
      </div>
    {/snippet}
  </SearchKit>
</FinderPage>

<style>
  .buys { display: flex; flex-wrap: wrap; align-items: center; gap: var(--sp-2) var(--sp-3); margin: 0 0 var(--sp-4); }
  .want { display: flex; flex-direction: column; gap: var(--sp-2); }
  .field { display: flex; align-items: center; gap: var(--sp-2); min-width: 0; }
  .field > span { flex: none; min-width: 5.5em; }
</style>
