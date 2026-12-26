<script lang="ts">
  // A ship by its journal type: its EDAssets art, astromech's own drawing for a hull newer than
  // that set, or the plain ship mark when it has neither or the art fails to load. It is
  // decoration beside the ship's name, so it has no accessible name.
  // size: px at 100 percent Text size, drawn in rem.
  import { shipIcon, shipSilhouette } from "../shipIcon";
  import Glyph from "./Glyph.svelte";

  let { type, size = 48 }: { type: string; size?: number } = $props();
  const src = $derived(shipIcon(type));
  const drawn = $derived(shipSilhouette(type));
  const side = $derived(`${size / 16}rem`);
  /** The art that failed to load, so another ship's is tried. */
  let broken = $state<string | null>(null);
</script>

{#if src && src !== broken}
  <img class="art" {src} alt="" style:width={side} style:height={side} onerror={() => (broken = src)} />
{:else if drawn}
  <svg class="drawn" viewBox="0 0 64 64" style:width={side} style:height={side} aria-hidden="true">
    <path class="hull" d={drawn.hull} />
    <path class="detail" d={drawn.detail} />
  </svg>
{:else}
  <span class="fallback" style:width={side} style:height={side}><Glyph name="ship" size={size / 2} /></span>
{/if}

<style>
  .art { display: block; object-fit: contain; flex: none; }
  .drawn { display: block; flex: none; fill: none; stroke-linecap: round; stroke-linejoin: round; }
  .hull { fill: var(--cell); stroke: var(--options-grey); stroke-width: 1.6; }
  .detail { stroke: var(--label-grey); stroke-width: 1.2; }
  .fallback { display: grid; place-items: center; color: var(--label-grey); flex: none; }
</style>
