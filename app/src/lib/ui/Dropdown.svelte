<script lang="ts">
  // DESIGN.md's dropdown: a cell like the input, the value in Options Grey, a grey chevron at the
  // right. It is a native <select>, so keyboard use and screen readers work as everywhere; where
  // the engine supports a styled picker (appearance: base-select) the open list is DESIGN's
  // popover (opaque, a grey edge, rows as high as the cell), elsewhere it is the system list. Pass the <option>s as children; `end` sits in the cell after the chevron (a
  // Settings row's action word). Name it with `aria-label` or a <label>.
  import type { Snippet } from "svelte";
  import type { HTMLSelectAttributes } from "svelte/elements";
  import Glyph from "./Glyph.svelte";

  let {
    value = $bindable(),
    children,
    end,
    class: cls = "",
    ...rest
  }: Omit<HTMLSelectAttributes, "value" | "children"> & {
    value?: unknown;
    children: Snippet;
    end?: Snippet;
    class?: string;
  } = $props();
</script>

<span class="dropdown {cls}" class:off={rest.disabled}>
  <span class="pick">
    <select bind:value {...rest}><button><selectedcontent></selectedcontent></button>{@render children()}</select>
    <span class="chev"><Glyph name="chevron" /></span>
  </span>
  {#if end}<span class="end">{@render end()}</span>{/if}
</span>

<style>
  .dropdown { display: inline-flex; align-items: center; min-width: 7.5rem; outline: 1px solid var(--line); outline-offset: -1px; background: var(--cell); color: var(--options-grey); }
  .dropdown:hover { outline-color: var(--line-hi); background: var(--cell-hover); }
  .dropdown.off { outline-color: var(--line); background: var(--cell-empty); color: var(--grey-dim); }
  .pick { position: relative; display: flex; flex: 1; min-width: 0; }
  select { all: unset; box-sizing: border-box; display: flex; align-items: center; flex: 1; min-width: 0; height: var(--row); padding: 0 calc(var(--sp-3) + var(--sp-4) + var(--sp-2)) 0 var(--sp-3); color: inherit; font-size: var(--fs); font-weight: 500; cursor: pointer; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  select:disabled { cursor: default; }
  select:focus-visible { outline: 1px solid var(--accent); outline-offset: 2px; }
  .chev { position: absolute; right: var(--sp-3); top: 50%; transform: translateY(-50%); pointer-events: none; color: var(--label-grey); }
  .dropdown.off .chev { color: inherit; }
  .end { display: flex; align-items: center; flex: none; padding-right: var(--sp-1); }
  select :global(:is(option, optgroup)) { background: var(--surface-solid); color: var(--options-grey); font-weight: 500; }

  /* The open list as DESIGN.md draws it, where the engine can style it. */
  @supports (appearance: base-select) {
    select, select::picker(select) { appearance: base-select; }
    /* The picked option's text: named here so that a long one (a microphone) ends in an ellipsis. */
    select > button { all: unset; min-width: 0; }
    selectedcontent { display: block; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
    select::picker-icon { display: none; }
    select::picker(select) { max-height: 24rem; margin: var(--gap) 0 0; padding: 0; border: 1px solid var(--line-hi); background: var(--surface-solid); }
    select :global(option) { display: flex; align-items: center; min-height: var(--row); padding: 0 var(--sp-3); color: var(--options-grey); font-size: var(--fs); font-weight: 500; }
    select :global(optgroup) { padding-top: var(--sp-2); color: var(--label-grey); font-size: var(--fs-s); font-weight: 400; }
    select :global(option::checkmark) { display: none; }
    /* The current option in Orange Lit; the highlighted row (pointer or keyboard) a lit cell. */
    select :global(option:checked) { color: var(--orange-lit); }
    select :global(option:is(:hover, :focus-visible)) { background: var(--cell-hover); outline: none; }
  }
</style>
