<script lang="ts">
  // One finder's page (DESIGN.md Places home, mockup Finder.svelte), on the List with detail
  // layout: the finder's title, its main input with its
  // name, then the search kit with the finder's result rows, whose selected row fills the
  // drawer. A finder has no level of pages of its own (The Two Levels Rule). A finder that asks
  // nothing (Sell my cargo) has no main input.
  import type { Snippet } from "svelte";
  import type { Finder } from "../../lib/places";
  import ListDetail from "../../lib/ui/layout/ListDetail.svelte";

  let { finder, input, children }: { finder: Finder; input?: Snippet; children: Snippet } = $props();
</script>

<ListDetail>
  <div class="head">
    <h1 class="type-title">{finder.title}</h1>
    {#if input}
      <div class="main finder-main">
        <span class="type-label">{finder.input}</span>
        {@render input()}
      </div>
    {/if}
  </div>
  {@render children()}
</ListDetail>

<style>
  .head { display: flex; flex-wrap: wrap; align-items: flex-end; gap: var(--sp-4) var(--sp-8); margin: 0 0 var(--sp-4); }
  h1 { margin: 0; }
  .main { display: flex; align-items: center; gap: var(--sp-3); }
</style>
