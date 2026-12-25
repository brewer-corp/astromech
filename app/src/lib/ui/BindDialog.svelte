<script lang="ts">
  // Press-to-bind (docs/V1-DESIGN.md §3.3 "Bind this"): wait for one press, show what else uses
  // that control, then write it into the slot. Built-in presets are never edited: the first edit
  // makes a named copy in your Bindings folder. Every write makes a backup first.
  import Button from "./Button.svelte";
  import Input from "./Input.svelte";
  import { api, isWindowClick, type Press, type Row, type Slot } from "../binds";
  import { binds } from "../store.svelte";
  import { control, slotText } from "../format";
  import { controlFor } from "../devices";

  let { row, slot, onclose }: { row: Row; slot: string; onclose: () => void } = $props();
  let got = $state<Press | null>(null);
  let copyName = $state(`${binds.view?.name ?? "My preset"} astromech`);
  let busy = $state(false);
  let error = $state<string | null>(null);
  let done = $state<string | null>(null);
  const seen = binds.presses;
  const editable = $derived(binds.view?.editable ?? false);
  const current = $derived(row.slots.find((s) => s.slot === slot));
  const others = $derived(got ? binds.rowsFor(got.device, got.key).filter((r) => r.id !== row.id) : []);
  const ctl = $derived(got && binds.state ? controlFor(got.device, got.key, binds.state.overrides) : undefined);

  $effect(() => binds.listen());
  $effect(() => {
    binds.capturing = true;
    const esc = (e: KeyboardEvent) => {
      if (e.key === "Escape") onclose();
    };
    window.addEventListener("keydown", esc);
    return () => {
      binds.capturing = false;
      window.removeEventListener("keydown", esc);
    };
  });
  $effect(() => {
    const p = binds.last;
    if (binds.presses === seen || !p || got) return;
    // A click in this dialog arrives as Mouse_1; it is not the binding.
    if (isWindowClick(p)) return;
    // Axes only for axis rows; buttons and keys for everything else.
    if ((p.kind === "axis") !== row.analogue) return;
    got = p;
  });

  async function save(clear = false) {
    if (!binds.view) return;
    busy = true;
    error = null;
    try {
      let path = binds.view.path;
      if (!editable) {
        path = await api.copy(path, copyName);
        const ctx = (binds.state?.active ?? []).flatMap((n, i) => (n === binds.view?.name ? [i] : []));
        if (ctx.length) await api.setActive(copyName.trim(), ctx);
      }
      const binding: Slot | null = clear || !got ? null : { slot, device: got.device, key: got.key, modifiers: [] };
      const r = await api.setSlot({ path, action: row.id, slot, analogue: row.analogue, binding });
      done = `Saved to ${path.split("\\").pop()}. Backup: ${r.backup.split("\\").pop()}.`;
      await binds.show(path);
    } catch (e) {
      error = String(e);
    }
    busy = false;
  }
</script>

<div class="shade" role="presentation">
  <div class="dlg" role="dialog" aria-modal="true" aria-label="Bind {row.name}">
    <div class="lbl">{row.analogue ? "Bind an axis" : `Bind · ${slot.toLowerCase()} slot`}</div>
    <h2>{row.name}</h2>
    <p class="lo">Now: {slotText(current) || "not bound"}</p>
    {#if done}
      <p>{done}</p>
      <p class="lo">Elite reads bindings when it starts. If it's running, open Options → Controls and pick the preset again, or restart it.</p>
      <div class="acts"><Button onclick={onclose}>Close</Button></div>
    {:else}
      <div class="press" class:got>
        {#if got}
          {control(got.device, got.key)}{#if ctl}<span class="lo"> · {ctl.control}</span>{/if}
        {:else}
          {row.analogue ? "Move an axis… Esc to cancel" : "Press a button, hat or key… Esc to cancel"}
        {/if}
      </div>
      {#if others.length}
        <p class="warn"><b>!</b> Also used by {others.map((o) => o.name).join(", ")}. Both will respond to it.</p>
      {/if}
      {#if !editable}
        <label class="copy">
          <span>This preset can't be edited. Save into a copy named</span>
          <Input bind:value={copyName} maxlength={40} />
          <span class="lo">The copy goes in your Bindings folder and replaces this preset where it's active.</span>
        </label>
      {:else}
        <p class="lo">Writes to {binds.view?.path.split("\\").pop()} after making a backup.</p>
      {/if}
      {#if error}<p class="err" role="alert"><b>!</b> {error}</p>{/if}
      <div class="acts">
        <Button kind="primary" disabled={!got || busy} onclick={() => save()}>Save</Button>
        {#if got}<Button onclick={() => (got = null)}>Press again</Button>{/if}
        {#if current?.device}<Button disabled={busy} onclick={() => save(true)}>Clear</Button>{/if}
        <Button onclick={onclose}>Cancel</Button>
      </div>
    {/if}
  </div>
</div>

<style>
  .shade { position: fixed; inset: 0; background: var(--scrim); display: grid; place-items: center; z-index: 10; }
  .dlg { width: 35rem; background: var(--bg); border-top: 2px solid var(--accent); border-bottom: 2px solid var(--accent); padding: var(--sp-6); }
  .lbl { color: var(--label-grey); font-size: var(--fs-s); }
  h2 { margin: var(--sp-1) 0 var(--sp-1); color: var(--text-hi); font-weight: 500; font-size: var(--fs-xl); }
  p { margin: var(--sp-2) 0; line-height: 1.45; }
  .lo { color: var(--prose); }
  .warn { color: var(--accent); font-weight: 500; }
  .err { color: var(--alarm); }
  b { font-weight: 600; }
  .press { margin: var(--sp-4) 0; height: 3rem; display: flex; align-items: center; padding: 0 var(--sp-3); background: var(--accent); color: var(--on-accent); font-size: var(--fs-l); font-weight: 600; text-transform: uppercase; letter-spacing: var(--caps); }
  .press.got { background: var(--cell); color: var(--options-grey); text-transform: none; letter-spacing: 0; font-weight: 500; }
  .press.got .lo { color: var(--accent); }
  .copy { display: grid; gap: var(--sp-1); margin: var(--sp-3) 0; }
  .acts { display: flex; align-items: center; gap: var(--sp-4); margin-top: var(--sp-4); }
</style>
