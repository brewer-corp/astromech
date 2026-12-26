<script lang="ts">
  // What went wrong with the Settings row above it (Rows.svelte), under that row until the next
  // try. `rowErrors` (lib/ui/rowErrors.svelte.ts) holds a page's.
  let { text }: { text: string } = $props();
</script>

{#if text}<dd class="fail type-label"><span role="alert">{text}</span></dd>{/if}
