<script lang="ts">
  // A page's content at its full width, and the inspector drawer that describes the item selected
  // in it (DESIGN.md Inspector drawer), shared by Board and ListDetail. The drawer runs from the
  // page's top to the status bar, right beside the content (`.beside` in tokens.css) where the
  // window has the room, else over the page's right edge, and the content never narrows or dims,
  // so the next item is still one click away. It moves only when the selected item would be under
  // the drawer: it then slides left until the item is clear. × and Escape close it.
  import type { Snippet } from "svelte";
  import IconButton from "../IconButton.svelte";
  import { layer } from "../layers";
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

  /** The least the item keeps between itself and the drawer, in px: under the drawer's own gap to the
   * content (`--sp-8`), so moving the content never moves the drawer. */
  const CLEAR = 12;
  let split = $state<HTMLElement>();
  let content = $state<HTMLElement>();
  /** How far the content is slid left. */
  let slid = 0;
  /** The width and Text size it was slid at. */
  let slidAt = "";
  // Bring the selected item (the content's `.sel`) out from under the drawer, as a scroll would, and
  // no further. It stays put while another item is selected that is clear, so the next click lands
  // where it was aimed; a new width or Text size works it out afresh, since the drawer may cover
  // nothing now. An item wider than what is left of the page keeps its start in view.
  $effect(() => {
    void selected;
    const at = `${width}/${scale.step}`;
    if (at !== slidAt) slid = 0;
    slidAt = at;
    if (!content || !split) return;
    content.style.left = ""; // the drawer stands where the content at rest puts it
    const item = drawer && content.querySelector(".sel")?.getBoundingClientRect();
    if (!item) {
      slid = 0;
      return;
    }
    const least = item.right + CLEAR - drawer!.getBoundingClientRect().left;
    const most = item.left - split.getBoundingClientRect().left;
    slid = Math.max(0, Math.min(Math.max(slid, least), most));
    if (slid) content.style.left = `${-slid}px`;
  });

  function close() {
    const back = drawer?.contains(document.activeElement) ? opener : null;
    onclose?.();
    back?.focus();
  }

  const closable = $derived(!!panel && !!onclose);
  $effect(() => {
    if (closable) return layer("page", close);
  });
</script>

<div class="split" bind:clientWidth={width} bind:this={split}>
  <div class="content" bind:this={content}>{@render children()}</div>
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
  .content { position: relative; }
  /* Docked to the page column (App.svelte's `main`, the --page anchor), whatever the frame above it
     takes; to the window where there is no frame. Its left edge is a gap past the content it
     describes (the --beside anchor), but never so far that it runs off the page, where it lies
     over the content's right end; content with no --beside fills the page. Under the frame's
     popovers (20) and the route drawer (30). */
  aside { position: fixed; position-anchor: --page; z-index: 10; top: anchor(top, 0px); left: max(0px, min(anchor(--beside right, 100vw) + var(--sp-8), anchor(right, 100vw) - var(--drawer))); bottom: anchor(bottom, 0px); display: flex; flex-direction: column; box-sizing: border-box; width: min(var(--drawer), 100vw); background: var(--surface-solid); border-left: 1px solid var(--accent); border-right: 1px solid var(--line); }
  .bar { display: flex; flex: none; align-items: center; justify-content: space-between; padding: var(--sp-2) var(--sp-3) var(--sp-2) var(--sp-5); border-bottom: 1px solid var(--line); }
  .body { flex: 1; min-height: 0; overflow-y: auto; overscroll-behavior: contain; padding: var(--sp-5) var(--sp-5) var(--sp-8); }
</style>
