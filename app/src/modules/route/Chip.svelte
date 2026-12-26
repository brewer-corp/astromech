<script lang="ts">
  // DESIGN.md's route chip: the route followed, in the top bar on every page. The route mark, the
  // next system, where it is in the route ("4/10") and a copy mark; a press opens the route drawer,
  // and another closes it. When the commander should act, one orange "!" with a word or two takes
  // the system's place, with the whole sentence in the Tip and at the top of the drawer. With no
  // route, or one that is finished, it is the mark alone. `name` is the room the top bar
  // has for the system's name: whole up to a point, cut shorter, or none.
  import { copyNext, routeLeft, routeWarning, stopFlags } from "../../lib/route";
  import { failure } from "../../lib/ui/errors";
  import Glyph from "../../lib/ui/Glyph.svelte";
  import IconButton from "../../lib/ui/IconButton.svelte";
  import { tip } from "../../lib/ui/tip";
  import { useFollow } from "./follow.svelte";

  let { name = "long" }: { name?: "long" | "short" | "none" } = $props();
  const brief = $derived(name === "none");

  const { follow, own } = useFollow();
  if (own) $effect(() => follow.start());

  const view = $derived(follow.view);
  const route = $derived(view?.route ?? null);
  const next = $derived(view?.next ?? null);

  let copyErr = $state<string | null>(null);
  let copied = $state(false);
  let timer: ReturnType<typeof setTimeout> | undefined;
  async function copy() {
    try {
      await follow.run(copyNext);
      copyErr = null;
    } catch (e) {
      copyErr = failure("copy the next waypoint", e);
      return;
    }
    copied = !follow.view?.clipboard_error;
    clearTimeout(timer);
    timer = setTimeout(() => (copied = false), 1200);
  }

  /** What to act on, most pressing first: a word or two for the chip, and the sentence. */
  const trouble = $derived.by((): { word: string; line: string } | null => {
    if (copyErr) return { word: "Not copied", line: copyErr };
    if (next && view?.clipboard_error) return { word: "Not copied", line: `Not on the clipboard: ${view.clipboard_error}` };
    if (follow.readErr) return { word: "Not read", line: follow.readErr };
    if (follow.stale) return { word: "Not updating", line: follow.stale };
    const warning = view ? routeWarning(view) : null;
    return warning ? { word: warning === "Off route" ? warning : "Refuel", line: `${warning}.` } : null;
  });

  const words = $derived.by((): { title: string; fact?: string; note?: string } => {
    if (route && next && view) {
      const at = stopFlags(next.label).join(" · ");
      return { title: trouble?.line ?? `Next: ${next.system}`, fact: trouble ? `Next: ${next.system}` : at || undefined, note: `${route.next + 1} of ${route.waypoints.length} · ${routeLeft(view)}` };
    }
    if (trouble) return { title: trouble.line };
    if (view?.parked) return { title: "Route paused", fact: view.parked.name };
    return { title: route ? "Route finished" : "No route" };
  });
</script>

<div class="chip" class:open={follow.open} class:set={!!next || !!trouble} role="group" aria-label="Route">
  <button class="main type-label" aria-label={follow.open ? "Close the route" : "Show the route"} aria-expanded={follow.open} onclick={() => (follow.open = !follow.open)} {@attach tip(words)}>
    <span class="mark"><Glyph name="route" /></span>
    {#if trouble}
      <span class="warn"><b>!</b>{#if !brief}<span class="word">{trouble.word}</span>{/if}</span>
    {:else if next && !brief}
      <span class="sys" class:short={name === "short"}>{next.system}</span>
    {:else if view?.parked && !next && !brief}
      <span class="step">Paused</span>
    {/if}
    {#if route && next}<span class="step">{route.next + 1}/{route.waypoints.length}</span>{/if}
  </button>
  {#if next}
    <IconButton icon={copied ? "copied" : "copy"} label={copied ? `Copied ${next.system}` : `Copy ${next.system}`} tip={copied ? "Copied" : `Copy ${next.system}`} onclick={() => void copy()} />
  {/if}
</div>

<style>
  .chip { display: flex; align-items: center; flex: none; height: var(--row); outline: 1px solid transparent; outline-offset: -1px; }
  .chip.set { background: var(--cell); outline-color: var(--line); }
  .chip.set:hover { outline-color: var(--line-hi); }
  .chip.open { background: var(--surface-hi); outline-color: var(--accent); }
  .main { all: unset; box-sizing: border-box; cursor: pointer; display: flex; align-items: center; gap: var(--sp-2); height: 100%; padding: 0 var(--sp-2); min-width: 0; }
  .main:focus-visible { outline: 1px solid var(--accent); outline-offset: 2px; }
  .mark { display: flex; color: var(--label-grey); }
  .set .mark, .open .mark { color: var(--accent); }
  .main:hover .mark { color: var(--orange-lit); }
  /* The next system is the route's main value; a long name is cut here and whole in the Tip. */
  .sys { max-width: 9rem; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; color: var(--orange-lit); font-weight: 500; }
  .sys.short { max-width: 6.5rem; }
  .step { color: var(--label-grey); white-space: nowrap; }
  .warn { color: var(--accent); white-space: nowrap; }
  .warn b { font-weight: 600; }
  .word { margin-left: var(--sp-1); }
</style>
