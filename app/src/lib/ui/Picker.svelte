<script lang="ts" module>
  export type PickerOption<V> = { value: V; label: string; hint?: string; disabled?: boolean };
</script>

<script lang="ts" generics="T extends string">
  // DESIGN.md's dropdown where the open list needs more than a native <select> holds: each option
  // a name with a Label line under it, and `extra` under the options (the neutron star file's
  // status and download, under Worked out). The cell is the Dropdown's: `label` in Label, the
  // current option in Options Grey, the chevron. The open list is DESIGN.md's popover, the
  // current option in Orange Lit. Arrows move between options, Enter or a click picks,
  // Escape or a click outside closes it. `inline` opens the list in the flow under the cell
  // instead of over the page, for a container that scrolls and would clip it (the header's plot
  // panel). `bare` leaves the label off the cell, for a narrow column (the route sidebar): the
  // cell's Tip and accessible name still give it.
  import type { Snippet } from "svelte";
  import Glyph from "./Glyph.svelte";
  import { layer } from "./layers";
  import { tip } from "./tip";

  let {
    label,
    value,
    options,
    onchange,
    extra,
    shown,
    inline = false,
    bare = false,
  }: {
    label: string;
    value: T;
    options: PickerOption<T>[];
    onchange: (v: T) => void;
    extra?: Snippet;
    /** What the cell says, when it isn't the current option's label. */
    shown?: string;
    inline?: boolean;
    bare?: boolean;
  } = $props();

  let open = $state(false);
  let box = $state<HTMLElement>();
  let cell = $state<HTMLButtonElement>();
  let list = $state<HTMLElement>();
  const id = `picker-${Math.random().toString(36).slice(2, 8)}`;
  const current = $derived(options.find((o) => o.value === value));

  const items = () => [...(list?.querySelectorAll<HTMLButtonElement>('[role="option"]:not([aria-disabled="true"])') ?? [])];

  function toggle() {
    open = !open;
    if (open) queueMicrotask(() => (items().find((b) => b.getAttribute("aria-selected") === "true") ?? items()[0])?.focus());
  }

  function pick(o: PickerOption<T>) {
    if (o.disabled) return;
    open = false;
    cell?.focus();
    if (o.value !== value) onchange(o.value);
  }

  /** The arrows move between options only from the cell or an option: a control under the
   * options (the Efficiency field) keeps its own. */
  const onList = (t: EventTarget | null) => t === cell || (t instanceof Element && t.getAttribute("role") === "option");

  $effect(() => {
    if (!open) return;
    return layer("popover", () => {
      open = false;
      cell?.focus();
    });
  });

  function key(e: KeyboardEvent) {
    if ((e.key === "ArrowDown" || e.key === "ArrowUp") && open && onList(e.target)) {
      const all = items();
      const i = all.indexOf(document.activeElement as HTMLButtonElement);
      const n = all.length;
      if (!n) return;
      all[(i + (e.key === "ArrowDown" ? 1 : n - 1) + (i < 0 ? 1 : 0)) % n]?.focus();
    } else if (e.key === "ArrowDown" && !open && document.activeElement === cell) toggle();
    else return;
    e.preventDefault();
    e.stopPropagation();
  }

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
<span class="picker" class:inline bind:this={box} onkeydown={key}>
  <button bind:this={cell} type="button" class="cell" aria-haspopup="listbox" aria-expanded={open} aria-controls={id} aria-label={bare ? `${label}: ${shown ?? current?.label ?? ""}` : undefined} onclick={toggle} {@attach tip(bare ? label : null)}>
    {#if !bare}<span class="type-label">{label}</span>{/if}
    <span class="val">{shown ?? current?.label ?? ""}</span>
    <Glyph name="chevron" />
  </button>
  {#if open}
    <div class="pop" {id}>
      <div bind:this={list} role="listbox" aria-label={label}>
        {#each options as o (o.value)}
          <button type="button" role="option" class="opt" class:on={o.value === value} aria-selected={o.value === value} aria-disabled={o.disabled} tabindex="-1" onclick={() => pick(o)}>
            <span>{o.label}</span>
            {#if o.hint}<span class="type-label hint">{o.hint}</span>{/if}
          </button>
        {/each}
      </div>
      {#if extra}<div class="extra">{@render extra()}</div>{/if}
    </div>
  {/if}
</span>

<style>
  .picker { position: relative; display: inline-flex; }
  .cell { all: unset; box-sizing: border-box; cursor: pointer; display: inline-flex; align-items: center; gap: var(--sp-3); height: var(--row); padding: 0 var(--sp-3); outline: 1px solid var(--line); outline-offset: -1px; background: var(--cell); color: var(--options-grey); white-space: nowrap; }
  .cell:hover { outline-color: var(--line-hi); background: var(--cell-hover); }
  .cell:focus-visible { outline: 1px solid var(--accent); outline-offset: 2px; }
  .cell :global(.glyph) { color: var(--label-grey); }
  .val { font-weight: 500; }
  .pop { position: absolute; z-index: 20; left: 0; top: 100%; margin-top: var(--gap); min-width: 100%; width: max-content; max-width: min(26.25rem, calc(100vw - 2rem)); background: var(--surface-solid); border: 1px solid var(--line-hi); }
  .opt { all: unset; box-sizing: border-box; cursor: pointer; display: flex; flex-direction: column; justify-content: center; width: 100%; min-height: var(--row); padding: var(--sp-2) var(--sp-3); color: var(--options-grey); font-weight: 500; }
  .opt:hover { background: var(--cell-hover); }
  .opt:focus-visible { outline: 1px solid var(--accent); outline-offset: -2px; }
  .opt.on { color: var(--orange-lit); }
  .opt[aria-disabled="true"], .opt[aria-disabled="true"] .hint { cursor: default; color: var(--grey-dim); }
  .hint { margin-top: var(--gap); }
  .inline { display: flex; flex-direction: column; align-items: flex-start; }
  .inline .pop { position: static; width: auto; max-width: none; align-self: stretch; }
  .extra { padding: var(--sp-2) var(--sp-3) var(--sp-3); border-top: 1px solid var(--line); }
</style>
