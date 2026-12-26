<script lang="ts">
  // The ship and suit trees side by side while the width the layout gives them holds both, else
  // the suit tree below the ship tree. Decided from ListDetail's measured width rather than by
  // wrapping, so the list is only as wide as what it shows.
  import type { Snippet } from "svelte";
  import { useDetail } from "../../lib/ui/layout/detail.svelte";

  let { children, both }: { children: Snippet; /** px at 100 percent the two trees need side by side. */ both: number } = $props();
  const detail = useDetail();
  const stacked = $derived((detail?.room ?? 0) > 0 && detail!.room < both);
</script>

<div class="trees beside" class:stacked>{@render children()}</div>

<style>
  .trees { display: flex; width: fit-content; max-width: 100%; align-items: start; gap: var(--sp-8) var(--sp-12); }
  .trees.stacked { flex-direction: column; }
</style>
