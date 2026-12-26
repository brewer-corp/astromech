<script lang="ts">
  // DESIGN.md's List with detail: a list (rows or a tree) and the inspector drawer, which
  // describes the selected item. The page passes the drawer's contents, or a list inside fills it
  // (useDetail). The list keeps the width of its columns; spare width stays empty.
  import type { Snippet } from "svelte";
  import { provideDetail } from "./detail.svelte";
  import Split from "./Split.svelte";

  let {
    children,
    panel = null,
    selected = null,
    onclose,
  }: {
    children: Snippet;
    /** The selected item's details, when the page holds the selection. */
    panel?: Snippet | null;
    selected?: unknown;
    /** Clear the selection, when the page holds it. */
    onclose?: () => void;
  } = $props();

  const detail = provideDetail();
</script>

<Split panel={panel ?? detail.panel} selected={selected ?? detail.selected} onclose={onclose ?? detail.close ?? undefined} onroom={(w) => (detail.room = w)}>{@render children()}</Split>
