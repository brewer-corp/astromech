<script lang="ts">
  // The workshop's Engineering side: every blueprint the module takes, each with its grades as
  // hexagons to press, then its experimentals, then what the target costs: the rolls left, the
  // materials against what is held, and the engineers who apply the top grade. Pressing what is
  // planned takes it out of the loadout again.
  import { tip } from "../../lib/ui/tip";
  import Glyph from "../../lib/ui/Glyph.svelte";
  import Hexes from "../../lib/ui/Hexes.svelte";
  import type { Fitted, Fleet } from "../../lib/engineering";
  import type { ShipPlan } from "./plan.svelte";

  let { fleet, sp, m, stored }: { fleet: Fleet; sp: ShipPlan; m: Fitted; /** It comes from storage, so its roll is not known. */ stored: boolean } = $props();

  const g = $derived(fleet.groups[m.group ?? ""]);
  const e = $derived(m.engineering);
  const t = $derived(sp.target(m.slot));
  const cost = $derived(sp.cost(m.slot));
  const steps = $derived(cost ? [...cost.steps.map(([gr, n]) => `G${gr} × ${n}`), ...(cost.experimental_needed && cost.experimental_name ? [cost.experimental_name] : [])].join(" · ") : "");
  /** The target's materials, each with what is held and whether the loadout is short of it. */
  const mats = $derived(
    (cost?.materials ?? []).map(([id, need]) => {
      const line = sp.result?.materials.find((l) => l.id === id);
      return { id, name: line?.name ?? id, need, have: line?.have ?? 0, short: (line?.short ?? 0) > 0 };
    }),
  );

  function pickGrade(blueprint: string, grade: number) {
    sp.set(m, t?.blueprint === blueprint && t.grade === grade ? null : { blueprint, grade });
  }
  function pickBlueprint(blueprint: string, top: number) {
    sp.set(m, t?.blueprint === blueprint ? null : { blueprint, grade: top });
  }
  /** On a module with no target yet, the experimental goes on the blueprint it has. */
  function pickExperimental(id: string) {
    const next = t?.experimental === id ? null : id;
    if (t) sp.set(m, { experimental: next });
    else if (e) sp.set(m, { blueprint: e.blueprint, grade: e.grade, experimental: next });
  }
</script>

{#if g}
  <div class="blueprints" role="group" aria-label="Blueprints">
    {#each g.blueprints as b (b.id)}
      {@const fitted = e?.blueprint === b.id}
      {@const top = b.max_grade ?? 5}
      {@const planned = t?.blueprint === b.id}
      <div class="row" class:on={planned}>
        <button type="button" class="pick" aria-pressed={planned} onclick={() => pickBlueprint(b.id, top)}>
          <span class="nm" class:planned>{b.name}</span>
          {#if fitted && e && stored}<span class="type-label" {@attach tip({ title: "In storage", fact: `Grade ${e.grade}; the journal doesn't give its roll`, stop: false })}><span class="mark"><Glyph name="check" size={12} /></span> Stored</span>
          {:else if fitted && e}<span class="type-label" {@attach tip({ title: "Fitted now", fact: `Grade ${e.grade} at ${Math.round(e.quality * 100)}%`, stop: false })}><span class="mark"><Glyph name="check" size={12} label="Fitted" /></span> {Math.round(e.quality * 100)}%</span>{/if}
        </button>
        <Hexes n={fitted ? (e?.grade ?? 0) : 0} plan={planned ? t!.grade : 0} of={top} label={b.name} from={fitted ? (e?.grade ?? 1) : 1} onpick={(n) => pickGrade(b.id, n)} />
      </div>
    {/each}
  </div>

  {#if g.experimentals.length}
    <div class="part">
      <span class="type-label">Experimental</span>
      <div class="chips" role="group" aria-label="Experimental">
        {#each g.experimentals as x (x.id)}
          {@const planned = t?.experimental === x.id}
          <button type="button" class="chip" class:on={planned} class:planned aria-pressed={planned} disabled={!t && !e} onclick={() => pickExperimental(x.id)}
            >{#if e?.experimental === x.id}<span class="mark"><Glyph name="check" size={12} label="Fitted" /></span>{/if}{x.name}</button
          >
        {/each}
      </div>
    </div>
  {/if}

  {#if t && sp.failed}
    <p class="type-label">{sp.failed}</p>
  {:else if t && cost}
    {#if steps}<p class="type-label" {@attach tip("Rolls still to do at each grade, from the rolls per grade")}>{steps}</p>{/if}
    {#if cost.note}<p class="type-label">{cost.note}</p>{/if}
    {#if mats.length}
      <ul class="mats" aria-label="Materials for {m.name}">
        {#each mats as x (x.id)}
          <li><span>{x.name}</span> <span class="type-figures" class:planned={x.short} {@attach tip(x.short ? "The loadout needs more than you hold" : null)}>{x.have} / {x.need}</span></li>
        {/each}
      </ul>
    {/if}
    {#if cost.engineers.length}
      <p class="type-label">Engineers <a href="#/unlocks?q={encodeURIComponent(g.name)}">{cost.engineers.join(", ")}</a></p>
    {/if}
  {/if}
{/if}

<style>
  p { margin: 0; }
  button { all: unset; box-sizing: border-box; cursor: pointer; }
  button:focus-visible { outline: 1px solid var(--accent); outline-offset: -1px; }
  .blueprints { display: flex; flex-direction: column; gap: var(--gap); }
  .row { display: flex; align-items: center; background: var(--cell); outline: 1px solid transparent; outline-offset: -1px; }
  .row:hover { background: var(--cell-hover); }
  /* A chosen target is planned work, so it is marked steel-blue, not orange, and keeps its mark
     under the pointer. */
  .row.on, .row.on:hover, .chip.on, .chip.on:hover { background: var(--plan-soft); outline-color: var(--plan-border); }
  .pick { flex: 1; display: flex; align-items: center; justify-content: space-between; gap: var(--sp-3); min-width: 0; min-height: var(--row); padding: 0 var(--sp-3); }
  .nm { font-weight: 500; }
  .row:hover .nm:not(.planned) { color: var(--text-hi); }
  .mark { display: inline-flex; color: var(--accent); }
  .part { display: flex; flex-direction: column; gap: var(--sp-2); }
  .chips { display: flex; flex-wrap: wrap; gap: var(--gap); }
  .chip { display: inline-flex; align-items: center; gap: var(--sp-1); min-height: var(--row); padding: 0 var(--sp-3); background: var(--cell); outline: 1px solid transparent; outline-offset: -1px; font-weight: 500; }
  .chip:hover:not(:disabled, .on) { background: var(--cell-hover); color: var(--text-hi); }
  .chip:focus-visible { outline-color: var(--accent); }
  .chip:disabled { cursor: default; background: var(--cell-empty); color: var(--orange-dim); }
  .mats { display: grid; grid-template-columns: repeat(auto-fill, minmax(15rem, 1fr)); gap: var(--sp-1) var(--sp-6); margin: 0; padding: 0; list-style: none; }
  .mats li { display: flex; justify-content: space-between; gap: var(--sp-3); }
  a { color: var(--accent); text-decoration-color: var(--orange-mid); }
</style>
