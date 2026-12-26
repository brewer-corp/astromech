<script lang="ts">
  // DESIGN.md's toggle: a setting that is on or off, as one square-cut switch that takes effect
  // at once. Off, a cell with a grey pip at its left; on, filled orange with the pip at its right,
  // since it says what is live. Its width is fixed and the word sits in the half the pip leaves,
  // so flipping it moves nothing around it. The words beside it say what it turns on; `label` is
  // its accessible name. More than two answers is a Choice.
  import type { HTMLButtonAttributes } from "svelte/elements";

  let {
    checked,
    label,
    onchange,
    class: cls = "",
    ...rest
  }: Omit<HTMLButtonAttributes, "onchange" | "children" | "role" | "type"> & {
    checked: boolean;
    /** Its accessible name. */
    label: string;
    onchange: (next: boolean) => void;
  } = $props();
</script>

<button type="button" role="switch" class="toggle {cls}" class:on={checked} aria-checked={checked} aria-label={label} onclick={() => onchange(!checked)} {...rest}>
  <span class="word" aria-hidden="true">{checked ? "On" : "Off"}</span>
</button>

<style>
  .toggle { all: unset; box-sizing: border-box; cursor: pointer; position: relative; display: inline-flex; flex: none; width: 4rem; height: 1.75rem; outline: 1px solid var(--line); outline-offset: -1px; background: var(--cell); color: var(--label-grey); font-size: var(--fs-xs); font-weight: 600; font-stretch: var(--face-wide); letter-spacing: var(--caps); text-transform: uppercase; }
  .toggle::before { content: ""; position: absolute; top: 0.3125rem; bottom: 0.3125rem; left: 0.3125rem; width: 0.75rem; background: var(--grey-dim); }
  .word { position: absolute; inset: 0 0 0 1.25rem; display: grid; place-items: center; }
  .toggle:hover { background: var(--cell-hover); color: var(--text-hi); }
  .on { outline-color: transparent; background: var(--accent); color: var(--on-accent); }
  .on::before { left: auto; right: 0.3125rem; background: var(--on-accent); }
  .on .word { inset: 0 1.25rem 0 0; }
  .on:hover { background: var(--orange-lit); color: var(--on-accent); }
  .toggle:focus-visible { outline: 1px solid var(--accent); outline-offset: 2px; }
  .toggle:disabled { cursor: default; background: var(--cell-empty); color: var(--grey-dim); }
  .toggle:disabled::before { background: var(--mark-off); }
</style>
