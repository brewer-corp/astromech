<script lang="ts">
  // Settings → Voice: push-to-talk and the kill switch, set by pressing them. astromech only
  // listens to the press; nothing goes to the game. The core listens for every key and stick only
  // while a row here waits for one.
  import { tick } from "svelte";
  import { coreCall, parseButton, type CoreStatus } from "../../lib/core";
  import { isWindowClick, type Press } from "../../lib/binds";
  import { binds } from "../../lib/store.svelte";
  import { control } from "../../lib/format";
  import Button from "../../lib/ui/Button.svelte";
  import { layer } from "../../lib/ui/layers";
  import RowError from "../../lib/ui/layout/RowError.svelte";
  import { rowErrors } from "../../lib/ui/rowErrors.svelte";
  import { notify } from "../../lib/ui/Toasts.svelte";

  let { status, refresh }: { status: CoreStatus; refresh: () => Promise<void> } = $props();

  type Which = "ptt" | "kill_switch";
  const ROWS: Record<Which, { name: string; clash: string; inGame: string }> = {
    ptt: { name: "Push-to-talk", clash: "That's already the kill switch. Press another.", inGame: "That's fine if you want both." },
    kill_switch: { name: "Kill switch", clash: "That's already the push-to-talk button. Press another.", inGame: "The game would act on it too." },
  };

  let capturing = $state<Which | null>(null);
  let got = $state<Press | null>(null);
  let seen = 0;
  let slot = $state<HTMLElement>();
  let rows = $state<Partial<Record<Which, HTMLElement>>>({});
  const errors = rowErrors();

  // The presets, for what the game does with the button that was pressed.
  binds.start();

  async function capture(which: Which) {
    errors.clear(which);
    got = null;
    seen = binds.presses;
    capturing = which;
    // On the slot, so that a key pressed to bind it doesn't also press a button on the page.
    await tick();
    slot?.focus();
  }
  async function stop() {
    const was = capturing;
    const held = !!slot && rows[was!]?.contains(document.activeElement);
    capturing = null;
    got = null;
    await tick();
    if (was && held) rows[was]?.querySelector("button")?.focus();
  }
  /** Keep a pressed key from scrolling the page or reloading it; Tab and Escape still leave. */
  function hold(e: KeyboardEvent) {
    if (e.key !== "Tab" && e.key !== "Escape") e.preventDefault();
  }

  const waiting = $derived(capturing !== null);
  $effect(() => {
    if (!waiting) return;
    binds.capturing = true;
    const unlisten = binds.listen();
    const leave = layer("page", () => void stop());
    return () => {
      leave();
      unlisten();
      binds.capturing = false;
    };
  });
  $effect(() => {
    const p = binds.last;
    if (!capturing || got || !p || binds.presses === seen || p.kind === "axis" || isWindowClick(p)) return;
    got = p;
  });

  const other = $derived(capturing === "ptt" ? status.kill_switch : status.ptt);
  const clash = $derived(!!got && other === `${got.device} ${got.key}`);
  const inGame = $derived(got ? binds.rowsFor(got.device, got.key).map((r) => r.name) : []);

  async function save() {
    if (!capturing || !got) return;
    const which = capturing;
    const r = await coreCall(which === "ptt" ? "set_ptt" : "set_kill_switch", { device: got.device, key: got.key });
    if (!r.ok) {
      errors.say(which, String(r.error));
      return;
    }
    errors.clear(which);
    notify(`${ROWS[which].name} saved.${r.applies_next_session ? " Voice uses it the next time Elite starts." : ""}`);
    await refresh();
    await stop();
  }

  const shown = (which: Which) => {
    const b = parseButton(status[which]);
    return b ? control(b.device, b.key) : null;
  };
</script>

{#snippet row(which: Which)}
  <dt class="type-name">{ROWS[which].name}</dt>
  {#if capturing === which}
    <dd class="bare capture" bind:this={rows[which]}>
      <button type="button" class="slot" class:got aria-live="polite" bind:this={slot} onkeydown={hold}><span class={got ? "type-cell" : "type-action"}>{got ? control(got.device, got.key) : "Press a button, hat or key…"}</span></button>
      {#if got}
        <Button kind="primary" disabled={clash} onclick={save}>Save</Button>
        <Button onclick={() => capture(which)}>Press again</Button>
      {/if}
      <Button onclick={stop}>Cancel</Button>
    </dd>
    {#if clash}
      <dd class="hint warn type-label"><span>{ROWS[which].clash}</span></dd>
    {:else if inGame.length}
      <dd class="hint warn type-label"><span>Elite also uses it for {inGame.join(", ")}. {ROWS[which].inGame}</span></dd>
    {/if}
  {:else}
    <!-- Voice can't work without push-to-talk; the kill switch is up to the commander. -->
    <dd class="value" class:warn={which === "ptt" && !shown(which)} bind:this={rows[which]}>
      <span>{shown(which) ?? (which === "ptt" ? "Not set" : "Not set (recommended)")}</span>
      <Button onclick={() => capture(which)} aria-label="{shown(which) ? 'Change' : 'Set'} {ROWS[which].name.toLowerCase()}">{shown(which) ? "Change" : "Set"}</Button>
    </dd>
  {/if}
  <RowError text={errors.of(which)} />
{/snippet}

{@render row("ptt")}
{@render row("kill_switch")}

<style>
  .capture { flex-wrap: wrap; }
  /* DESIGN.md's binding cell: filled while it listens, an ordinary cell once it has a button. */
  .slot { all: unset; box-sizing: border-box; display: flex; flex: 1 1 14rem; align-items: center; min-width: 0; height: var(--row); padding: 0 var(--sp-3); overflow: hidden; background: var(--accent); }
  .slot > span { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .slot > .type-action { color: var(--on-accent); }
  .slot:focus-visible { outline: 1px solid var(--on-accent); outline-offset: -3px; }
  .slot.got { background: var(--cell); }
  .slot.got:focus-visible { outline-color: var(--accent); }
</style>
