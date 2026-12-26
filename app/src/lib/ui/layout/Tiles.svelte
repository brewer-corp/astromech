<script lang="ts">
  // A Board's tile grid: columns of 200–240 px with 8 px gaps (DESIGN.md Page layouts). `cols`
  // fixes the column count (a grid of grades), with `heads` a leading column for row heads;
  // without it, as many columns as fit. A fixed grid's tiles narrow to 160 px as the page does; on a
  // page too narrow for that beside the row heads (`.rowhead`, after a `.corner`), each head takes a
  // line of its own over its tiles, which share the whole width, so the page never scrolls sideways. `wide` makes each tile a card two tracks wide
  // (408–488 px), for a card that holds lines of its own (Biology's body cards).
  import type { Snippet } from "svelte";

  let {
    children,
    cols,
    heads = false,
    label,
    list = false,
    wide = false,
  }: {
    children: Snippet;
    cols?: number;
    heads?: boolean;
    label?: string;
    /** Its tiles are list items (role listitem). */
    list?: boolean;
    /** Each tile is two tracks and the gap between them wide. */
    wide?: boolean;
  } = $props();
</script>

<div class="tiles" class:beside={cols != null} class:fixed={cols != null} class:heads class:five={cols != null && cols > 4} class:wide style:--n={cols} role={list ? "list" : label ? "group" : undefined} aria-label={label}>{@render children()}</div>

<style>
  .tiles { display: grid; gap: var(--sp-2); grid-template-columns: repeat(auto-fill, minmax(12.5rem, 15.5rem)); align-content: start; }
  .wide { grid-template-columns: repeat(auto-fill, minmax(25.5rem, 30.5rem)); }
  .fixed { grid-template-columns: repeat(var(--n), minmax(10rem, 15rem)); }
  .fixed.beside { width: fit-content; max-width: 100%; }
  .fixed.heads { grid-template-columns: max-content repeat(var(--n), minmax(10rem, 15rem)); }
  /* The page widths (its side margins included) that four and five 160 px tiles need beside their heads. */
  @container win (max-width: 52.25rem) {
    .fixed.heads { width: auto; grid-template-columns: repeat(var(--n), minmax(0, 15rem)); }
    .heads > :global(.corner) { display: none; }
    .heads > :global(.rowhead) { grid-column: 1 / -1; min-height: 0; padding: var(--sp-2) 0 0; }
  }
  @container win (max-width: 66.5rem) {
    .fixed.heads.five { width: auto; grid-template-columns: repeat(var(--n), minmax(0, 15rem)); }
    .five > :global(.corner) { display: none; }
    .five > :global(.rowhead) { grid-column: 1 / -1; min-height: 0; padding: var(--sp-2) 0 0; }
  }
</style>
