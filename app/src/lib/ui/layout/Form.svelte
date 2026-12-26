<script lang="ts">
  // DESIGN.md's Form: Settings rows in one column, a 200 px label and a cell up to 700 px, 900 px
  // in all. Its rows are Rows.svelte, under <h3 class="section"> headings; they lay out on --form-label.
  import type { Snippet } from "svelte";

  let { children }: { children: Snippet } = $props();
</script>

<div class="form">{@render children()}</div>

<style>
  .form { --form-label: 12.5rem; max-width: var(--form-w); padding: var(--sp-6) 0 var(--sp-12); }
  .form > :global(h3.section) { margin: var(--sp-6) 0 var(--sp-2); }
  .form > :global(h3.section:first-child) { margin-top: 0; }
</style>
