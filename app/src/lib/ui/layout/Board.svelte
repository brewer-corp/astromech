<script lang="ts">
  // DESIGN.md's Board: blocks or tiles across the width, each with its own main value; where a
  // tile can be selected, the inspector drawer describes it. Tiles go in a Tiles grid. Spare width
  // stays empty; it never stretches a tile.
  import type { Snippet } from "svelte";
  import Split from "./Split.svelte";

  let {
    children,
    panel = null,
    selected = null,
    onclose,
  }: {
    children: Snippet;
    /** What the selected tile is; none, no drawer. */
    panel?: Snippet | null;
    selected?: unknown;
    /** Clear the selection. */
    onclose?: () => void;
  } = $props();
</script>

<Split {panel} {selected} {onclose}>{@render children()}</Split>
