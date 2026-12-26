<script lang="ts" generics="T">
  // The popover under an Input that suggests values as you type (system names, commodities,
  // what to find). It is DESIGN.md's open dropdown list: opaque, a grey edge, rows in Options
  // Grey, the highlighted one on a lit cell. Put it in the Input's
  // children so it hangs from the cell. A `.sub` span in `item` is a Label-size aside (a category).
  import type { Snippet } from "svelte";

  let {
    items,
    sel,
    key,
    onpick,
    item,
    id,
  }: {
    items: T[];
    /** The highlighted suggestion, which Enter takes. */
    sel: number;
    key: (t: T, i: number) => string;
    onpick: (t: T) => void;
    item: Snippet<[T]>;
    /** The listbox id; option i is `${id}-${i}`, for aria-activedescendant. */
    id?: string;
  } = $props();
</script>

<ul {id} class="hits" role="listbox">
  {#each items as h, i (key(h, i))}
    <li>
      <button
        type="button"
        id={id ? `${id}-${i}` : undefined}
        role="option"
        aria-selected={i === sel}
        class:on={i === sel}
        onmousedown={(e) => e.preventDefault()}
        onclick={() => onpick(h)}>{@render item(h)}</button
      >
    </li>
  {/each}
</ul>

<style>
  .hits { position: absolute; z-index: 20; top: 100%; left: 0; right: 0; margin: var(--gap) 0 0; padding: 0; list-style: none; background: var(--surface-solid); border: 1px solid var(--line-hi); }
  button { all: unset; box-sizing: border-box; cursor: pointer; display: flex; align-items: center; width: 100%; min-height: var(--row); padding: 0 var(--sp-3); color: var(--options-grey); font-size: var(--fs); font-weight: 500; }
  /* The highlighted row, by pointer or keyboard. */
  button:is(:hover, .on) { background: var(--cell-hover); }
  button :global(.sub) { margin-left: var(--sp-2); font-size: var(--fs-s); color: var(--label-grey); }
</style>
