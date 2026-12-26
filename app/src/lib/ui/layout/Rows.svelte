<script lang="ts">
  // DESIGN.md's Settings rows, inside a Form: each <dt> a label, each <dd> its value beside it.
  // A <dd>'s class says what it is:
  //   (none)  a fact, on the page;
  //   value   a value the commander changes with the action word at its right end: a cell;
  //   bare    a control of its own (a toggle, a choice, an input, a dropdown), so no cell round it;
  //   warn    the row needs the commander: an orange "!" and words;
  //   hint    words about the row above, or the group;
  //   fail    what went wrong with the row above (RowError.svelte).
  import type { Snippet } from "svelte";

  let { children }: { children: Snippet } = $props();
</script>

<dl class="rows">{@render children()}</dl>

<style>
  .rows { display: grid; grid-template-columns: var(--form-label) minmax(0, 1fr); gap: var(--gap); margin: 0; }
  .rows > :global(:is(dt, dd)) { box-sizing: border-box; display: flex; align-items: center; margin: 0; padding: 0 var(--sp-3); min-height: var(--row); }
  .rows > :global(dt) { grid-column: 1; color: var(--options-grey); }
  .rows > :global(dd) { grid-column: 2; justify-content: space-between; gap: var(--sp-6); color: var(--prose); }
  .rows > :global(dd:not(.bare) > span) { min-width: 0; padding-block: var(--sp-1); overflow-wrap: anywhere; }
  .rows > :global(dd.value) { background: var(--cell); color: var(--options-grey); font-weight: 500; }
  .rows > :global(dd.bare) { justify-content: flex-start; gap: var(--sp-3); padding: 0; }
  .rows > :global(dd.bare > .grow) { flex: 1; }
  .rows > :global(dd.warn) { color: var(--accent); font-weight: 500; }
  .rows > :global(dd.warn > :first-child)::before { content: "! "; font-weight: 600; }
  /* Words under a row take their own height, and a little air before the next row. */
  .rows > :global(dd:is(.hint, .fail)) { justify-content: flex-start; min-height: 0; padding: 0 0 var(--sp-1); color: var(--prose); }
  .rows > :global(dd.hint.warn) { color: var(--accent); }
  .rows > :global(dd.fail) { color: var(--alarm); }
  .rows > :global(dd.fail > :first-child)::before { content: "! "; font-weight: 600; }
</style>
