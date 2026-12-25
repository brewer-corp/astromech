<script lang="ts">
  // Stops a ListDetail context from leaking into content rendered inside its own side panel
  // (e.g. a Nearby SearchKit inside Ships > Plan's material panel).
  import type { Snippet } from "svelte";
  import { clearDetail } from "./detail.svelte";

  let { children }: { children: Snippet } = $props();
  clearDetail();
</script>

{@render children()}
