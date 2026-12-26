<script lang="ts">
  // DESIGN.md's Hexagons: an engineer rank or a blueprint grade as a row of the engineer
  // hexagon (app/public/engineers/access.svg, used as a mask so it takes the colour), one per
  // step. The states, by DESIGN.md's "Engineer rank and blueprint grade" row:
  // - reached (`n`: a rank held, a grade fitted, a grade the held rank gets today): the full mark, Orange;
  // - `plan`: the steps after `n` up to it, what a plan adds: the full mark, steel-blue (--plan-icon);
  // - `offers`: the steps after `n` up to it, a grade the engineer offers that is neither reached
  //   nor planned: the ring alone without its centre (access-ring.svg), Label Grey;
  // - the rest, unreached: the full mark, Mark Off.
  // A row takes `plan` or `offers`, not both. `label` ("Rank 3 of 5") is its accessible name;
  // without one it is hidden from assistive tech, for a mark whose words sit beside it.
  // With `onpick` each step is a button that plans the grade it stands for: under the pointer or
  // the keyboard the row shows the plan it would make, `label` names the row ("Dirty Drive Tuning")
  // and the steps before `from` can't be picked.
  let {
    n,
    of = 5,
    plan = 0,
    offers = 0,
    label,
    from = 1,
    onpick,
  }: { n: number; of?: number; plan?: number; offers?: number; label?: string; from?: number; onpick?: (step: number) => void } = $props();

  let over = $state(0);
  const planned = $derived(over || plan);
</script>

{#if onpick}
  <span class="hexes pick" role="group" aria-label={label}>
    {#each Array.from({ length: of }, (_, i) => i + 1) as step (step)}
      <button
        type="button"
        aria-label="{label}, grade {step}"
        aria-pressed={plan === step}
        disabled={step < from}
        onclick={() => onpick(step)}
        onpointerenter={() => (over = step)}
        onpointerleave={() => (over = 0)}
        onfocus={(e) => e.currentTarget.matches(":focus-visible") && (over = step)}
        onblur={() => (over = 0)}><span class="hex" class:on={step <= n} class:plan={step > n && step <= planned}></span></button
      >
    {/each}
  </span>
{:else}
<span class="hexes" role={label ? "img" : undefined} aria-label={label} aria-hidden={label ? undefined : "true"}>
  {#each Array.from({ length: of }, (_, i) => i) as i (i)}<span
      class="hex"
      class:on={i < n}
      class:plan={i >= n && i < plan}
      class:offer={i >= n && i < offers}
    ></span>{/each}
</span>
{/if}

<style>
  .hexes { display: inline-flex; align-items: center; gap: var(--gap); flex: none; vertical-align: middle; }
  .hex { width: 0.75rem; height: 0.875rem; background: var(--mark-off); -webkit-mask: url("/engineers/access.svg") center / contain no-repeat; mask: url("/engineers/access.svg") center / contain no-repeat; }
  .hex.on { background: var(--accent); }
  .hex.plan { background: var(--plan-icon); }
  .hex.offer { background: var(--label-grey); -webkit-mask-image: url("/engineers/access-ring.svg"); mask-image: url("/engineers/access-ring.svg"); }
  .pick { gap: 0; }
  button { all: unset; box-sizing: border-box; cursor: pointer; display: grid; place-items: center; width: 1.5rem; height: var(--row); }
  button:hover:not(:disabled) { background: var(--cell-hover); }
  button:focus-visible { outline: 1px solid var(--accent); outline-offset: -1px; }
  button:disabled { cursor: default; }
</style>
