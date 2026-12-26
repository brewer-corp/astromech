<script lang="ts" module>
  export type MenuItem = { label: string; hint?: string; disabled?: boolean; onselect: () => void };
</script>

<script lang="ts">
  // An icon button that opens a short menu of one-off actions (the route sidebar's ⋯: Import,
  // Open on Spansh, Clear route). The menu is DESIGN.md's popover: opaque, a grey edge, rows
  // in Orange, a lit cell under the pointer, a Label line under an item that needs one. It
  // opens under the button at its right edge, or at its left edge where the window has no room
  // to the left (the button near the window's left edge, as in the sidebar). Arrows move, Enter
  // or a click runs an item and closes the menu, Escape or a click outside closes it.
  import type { GlyphName } from "./Glyph.svelte";
  import IconButton from "./IconButton.svelte";
  import { layer } from "./layers";

  let { icon = "more", label, items }: { icon?: GlyphName; label: string; items: MenuItem[] } = $props();

  let open = $state(false);
  /** Open from the button's left edge: there is no room for the menu to its left. */
  let start = $state(false);
  let box = $state<HTMLElement>();
  let list = $state<HTMLElement>();
  const id = `menu-${Math.random().toString(36).slice(2, 8)}`;

  const buttons = () => [...(list?.querySelectorAll<HTMLButtonElement>('[role="menuitem"]:not(:disabled)') ?? [])];
  const trigger = () => box?.querySelector<HTMLButtonElement>(".ibtn");

  function toggle() {
    open = !open;
    if (open) queueMicrotask(() => buttons()[0]?.focus());
  }

  function run(item: MenuItem) {
    open = false;
    trigger()?.focus();
    item.onselect();
  }

  $effect(() => {
    if (!open) return;
    return layer("popover", () => {
      open = false;
      trigger()?.focus();
    });
  });

  function key(e: KeyboardEvent) {
    if (!open) return;
    if (e.key === "ArrowDown" || e.key === "ArrowUp") {
      const all = buttons();
      const n = all.length;
      if (!n) return;
      const i = all.indexOf(document.activeElement as HTMLButtonElement);
      all[(i + (e.key === "ArrowDown" ? 1 : n - 1) + (i < 0 ? 1 : 0)) % n]?.focus();
    } else return;
    e.preventDefault();
    e.stopPropagation();
  }

  // Where the menu opens: measured once it is drawn, before it is painted.
  $effect(() => {
    if (!open || !list || !box) return void (start = false);
    start = box.getBoundingClientRect().right - list.offsetWidth < 0;
  });

  $effect(() => {
    if (!open) return;
    const outside = (e: Event) => {
      if (box && !box.contains(e.target as Node)) open = false;
    };
    window.addEventListener("pointerdown", outside);
    window.addEventListener("focusin", outside);
    return () => {
      window.removeEventListener("pointerdown", outside);
      window.removeEventListener("focusin", outside);
    };
  });
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<span class="menu" bind:this={box} onkeydown={key}>
  <IconButton {icon} {label} aria-haspopup="menu" aria-expanded={open} aria-controls={id} onclick={toggle} />
  {#if open}
    <div class="pop" class:start {id} role="menu" aria-label={label} bind:this={list}>
      {#each items as item (item.label)}
        <button type="button" role="menuitem" class="item" disabled={item.disabled} tabindex="-1" onclick={() => run(item)}>
          <span>{item.label}</span>
          {#if item.hint}<span class="type-label">{item.hint}</span>{/if}
        </button>
      {/each}
    </div>
  {/if}
</span>

<style>
  .menu { position: relative; display: inline-flex; }
  .pop { position: absolute; z-index: 20; right: 0; top: 100%; margin-top: var(--gap); width: max-content; max-width: min(22.5rem, calc(100vw - 2rem)); background: var(--surface-solid); border: 1px solid var(--line-hi); }
  .pop.start { right: auto; left: 0; }
  .item { all: unset; box-sizing: border-box; cursor: pointer; display: flex; flex-direction: column; justify-content: center; width: 100%; min-height: var(--row); padding: var(--sp-2) var(--sp-3); color: var(--accent); font-weight: 500; }
  .item:hover:not(:disabled) { background: var(--cell-hover); }
  .item:focus-visible { outline: 1px solid var(--accent); outline-offset: -2px; }
  .item:disabled { cursor: default; color: var(--orange-dim); }
  .item:disabled .type-label { color: var(--orange-dim); }
</style>
