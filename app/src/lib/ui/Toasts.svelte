<script lang="ts" module>
  /** What a toast says: a callout from the core, that something the commander did took, or that it failed. */
  export type ToastKind = "info" | "ok" | "error";
  /** The window's one stack, while it is up. */
  let stack: ((text: string, kind: ToastKind) => void) | null = null;

  /** Say in the toast stack that an action took, or that it failed. An error the commander must fix
   * also stays beside its control: a toast goes away. */
  export function notify(text: string, kind: ToastKind = "ok"): void {
    stack?.(text, kind);
  }
</script>

<script lang="ts">
  // DESIGN.md's toast stack, in the corner over the status bar: callouts from the core
  // (V1-DESIGN.md: callouts speak, toast or notify) and what `notify` is told. Each shows for a few
  // seconds, the newest at the foot; saying the same thing again restarts it instead of stacking.
  import { onDestroy, untrack } from "svelte";
  import { freshToasts, type CoreStatus } from "../core";
  import Glyph from "./Glyph.svelte";

  let { status }: { status: CoreStatus | null } = $props();
  /** How long each kind shows: a callout is news, a confirmation only an echo of a click. */
  const SHOW_MS: Record<ToastKind, number> = { info: 8000, ok: 3500, error: 8000 };
  let lastSeen: number | null = null;
  let serial = 0;
  let shown = $state<{ id: number; text: string; kind: ToastKind }[]>([]);
  const timers: Record<number, ReturnType<typeof setTimeout>> = {};

  function add(text: string, kind: ToastKind) {
    const id = ++serial;
    shown = [...shown.filter((t) => t.text !== text || t.kind !== kind), { id, text, kind }];
    timers[id] = setTimeout(() => {
      delete timers[id];
      shown = shown.filter((t) => t.id !== id);
    }, SHOW_MS[kind]);
  }

  stack = add;
  onDestroy(() => {
    if (stack === add) stack = null;
    Object.values(timers).forEach(clearTimeout);
  });

  $effect(() => {
    if (!status) return;
    const { show, last } = freshToasts(status.toasts ?? [], lastSeen);
    lastSeen = last;
    untrack(() => show.forEach((t) => add(t.text, "info")));
  });
</script>

<!-- Always there, so a screen reader is listening before the first toast arrives. A status region is
  read whole on every change unless aria-atomic says otherwise: only the new toast is news. -->
<div class="toasts" role="status" aria-live="polite" aria-atomic="false">
  {#each shown as t (t.id)}
    <p class={t.kind}>
      {#if t.kind === "ok"}<Glyph name="check" />{:else if t.kind === "error"}<b>!</b>{/if}
      <span>{t.text}</span>
    </p>
  {/each}
</div>

<style>
  .toasts { position: fixed; z-index: 900; right: var(--side); bottom: calc(var(--status-bar) + var(--sp-4)); display: flex; flex-direction: column; align-items: flex-end; gap: var(--sp-2); max-width: min(24rem, calc(100vw - 2 * var(--side))); pointer-events: none; }
  p { display: flex; gap: var(--sp-2); margin: 0; padding: var(--sp-2) var(--sp-3); background: var(--surface-solid); color: var(--options-grey); border: 1px solid var(--line-hi); font-size: var(--fs-s); line-height: 1.35; }
  .ok :global(.glyph) { color: var(--text-hi); }
  .error { color: var(--alarm); }
</style>
