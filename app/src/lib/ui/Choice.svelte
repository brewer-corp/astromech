<script lang="ts" module>
  import type { GlyphName } from "./Glyph.svelte";

  /** One option. `mark` is a glyph before its label (the ship you are flying on its pad size);
   * `tip` explains it in a Tip (`title` is refused, so an old option can't lose its words). */
  export type ChoiceOpt = { value: string; label: string; tip?: string; title?: never; mark?: GlyphName; ariaLabel?: string };
</script>

<script lang="ts" generics="V extends string | string[]">
  // DESIGN.md's choice: a row of cells, 2 px apart, in Label size. The chosen option is marked,
  // not filled. A string value is a single choice; an array is a multiple choice, where each
  // chosen option is marked. Both look the same. Use it when every option fits on one row; a
  // longer list is a Dropdown, and a setting that is on or off is a Toggle.
  import Glyph from "./Glyph.svelte";
  import { tip } from "./tip";

  let {
    label,
    options,
    value,
    onchange,
    class: cls = "",
  }: {
    /** The group's accessible name. */
    label: string;
    options: ChoiceOpt[];
    value: V;
    onchange: (v: V) => void;
    class?: string;
  } = $props();

  const on = (v: string) => (Array.isArray(value) ? value.includes(v) : value === v);

  function pick(v: string) {
    if (Array.isArray(value)) onchange((on(v) ? value.filter((x) => x !== v) : [...value, v]) as V);
    else onchange(v as V);
  }
</script>

<span class="choices {cls}" role="group" aria-label={label}>
  {#each options as o (o.value)}
    <button type="button" class:on={on(o.value)} aria-pressed={on(o.value)} aria-label={o.ariaLabel} onclick={() => pick(o.value)} {@attach tip(o.tip)}
      >{#if o.mark}<Glyph name={o.mark} />{/if}{o.label}</button>
  {/each}
</span>

<style>
  .choices { display: inline-flex; flex-wrap: wrap; gap: var(--gap); min-width: 0; }
  button { all: unset; box-sizing: border-box; cursor: pointer; display: inline-flex; align-items: center; justify-content: center; gap: var(--sp-1); min-width: var(--row); height: var(--row); padding: 0 var(--sp-3); background: var(--cell); color: var(--prose); font-size: var(--fs-s); font-weight: 500; white-space: nowrap; }
  button:hover { background: var(--cell-hover); color: var(--text-hi); }
  button:focus-visible { outline: 1px solid var(--accent); outline-offset: 2px; }
  /* DESIGN.md Choice: the chosen option is marked, not filled: Orange Lit at 600 on its cell with
     a 2 px orange underline along the cell's foot (The One Fill Per Page Rule). */
  button.on, button.on:hover { color: var(--orange-lit); font-weight: 600; box-shadow: inset 0 -2px var(--accent); }
</style>
