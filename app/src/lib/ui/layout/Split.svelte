<script lang="ts">
  // A page's content at its full width, and the inspector drawer that describes the item selected
  // in it (DESIGN.md Inspector drawer), shared by Board and ListDetail. The drawer opens over the
  // page's right edge, from the page's top to the status bar, and the content under it never
  // moves, narrows or dims, so the next item is still one click away. × and Escape close it.
  import type { Snippet } from "svelte";
  import IconButton from "../IconButton.svelte";
  import { at100 } from "./layout";
  import PanelBoundary from "./PanelBoundary.svelte";
  import { scale } from "../../scale.svelte";

  let {
    children,
    panel,
    selected = null,
    label = "Details",
    onclose,
    onroom,
  }: {
    children: Snippet;
    /** The drawer's contents; none, no drawer. */
    panel?: Snippet | null;
    /** What the drawer describes, by key. */
    selected?: unknown;
    /** What the drawer is, in its bar and as its accessible name. */
    label?: string;
    /** Clear the selection, from × or Escape. */
    onclose?: () => void;
    /** Told the width the content is given, in px at 100 percent Text size, whenever it changes. */
    onroom?: (width: number) => void;
  } = $props();

  let width = $state(0);
  $effect.pre(() => onroom?.(at100(width, scale.step)));

  let split = $state<HTMLElement>();
  let drawer = $state<HTMLElement>();
  let body = $state<HTMLElement>();
  /** Where the keyboard was when the item was selected, to go back to on closing. */
  let opener: HTMLElement | null = null;
  $effect(() => {
    if (!drawer || selected == null) return;
    const at = document.activeElement;
    if (at instanceof HTMLElement && at !== document.body && !drawer.contains(at)) opener = at;
    // Another item starts at its top.
    if (body) body.scrollTop = 0;
  });

  function close() {
    const back = drawer?.contains(document.activeElement) ? opener : null;
    onclose?.();
    back?.focus();
  }

  // Escape belongs to the innermost thing open: a control that took it, a dialog, an open dropdown
  // list, or something outside the page (the route sidebar over it) comes first.
  function key(e: KeyboardEvent) {
    if (e.key !== "Escape" || e.defaultPrevented || !panel || !onclose) return;
    const at = e.target instanceof Element ? e.target : document.body;
    if (at !== document.body && !split?.contains(at)) return;
    if (at.closest("select")?.matches(":open") || document.querySelector("dialog:modal")) return;
    e.preventDefault();
    close();
  }
</script>

<svelte:window onkeydown={key} />

<div class="split" bind:this={split} bind:clientWidth={width}>
  {@render children()}
  {#if panel}
    <aside aria-label={label} bind:this={drawer}>
      <div class="bar">
        <span class="type-label">{label}</span>
        {#if onclose}<IconButton icon="clear" label={`Close ${label.toLowerCase()}`} onclick={close} />{/if}
      </div>
      <div class="body" bind:this={body}><PanelBoundary>{@render panel()}</PanelBoundary></div>
    </aside>
  {/if}
</div>

<style>
  .split { min-width: 0; padding: var(--sp-6) 0 var(--sp-12); }
  /* Docked to the page column (App.svelte's `main`, the --page anchor), whatever the header, the
     route strip and the page tabs above it take; to the window where there is no frame. Under the
     frame's popovers (20) and the route sidebar over the page (30). */
  aside { position: fixed; position-anchor: --page; z-index: 10; top: anchor(top, 0px); right: anchor(right, 0px); bottom: anchor(bottom, 0px); display: flex; flex-direction: column; box-sizing: border-box; width: min(var(--drawer), 100vw); background: var(--surface-solid); border-left: 1px solid var(--accent); }
  .bar { display: flex; flex: none; align-items: center; justify-content: space-between; padding: var(--sp-2) var(--sp-3) var(--sp-2) var(--sp-5); border-bottom: 1px solid var(--line); }
  .body { flex: 1; min-height: 0; overflow-y: auto; overscroll-behavior: contain; padding: var(--sp-5) var(--sp-5) var(--sp-8); }
</style>
