<script lang="ts">
  // My controller (docs/V1-DESIGN.md §3.1-3.3), the default screen: one stick on VKB's sheet.
  // "All" shows every binding on it; choosing an activity lights that activity's actions and
  // lists what is still unbound (Bind this), what is on the other stick and what lives off the
  // sticks. Clicking an action shows its slots and issues, with Bind another control. The chosen
  // activity is remembered. Button numbers come
  // from VKB's factory profile. If a press lands somewhere the map doesn't expect (a remapped
  // stick), astromech asks about that one control and remembers the answer.
  import Button from "../../lib/ui/Button.svelte";
  import Choice from "../../lib/ui/Choice.svelte";
  import catalog from "../../../../data/catalog/activities.json";
  import { binds } from "../../lib/store.svelte";
  import { api, type Press, type Row } from "../../lib/binds";
  import { maps, controlsWithOverrides, controlFor, type MapControl } from "../../lib/devices";
  import { control, shortKey, keyName, bound, slotText } from "../../lib/format";
  import Sheet, { type Cell } from "../../lib/ui/Sheet.svelte";
  import About from "../../lib/ui/About.svelte";
  import BindDialog from "../../lib/ui/BindDialog.svelte";
  import PresetPicker from "../../lib/ui/PresetPicker.svelte";
  import { previewOption } from "../../lib/transport";
  import { getWindowState, setWindowState } from "../../lib/windowState.svelte";
  import { scale } from "../../lib/scale.svelte";

  type Act = { id: string; title: string; actions: { id: string; important: boolean; alternatives: string[] }[] };
  const acts = catalog.activities as Act[];

  binds.start();
  $effect(() => binds.listen());
  let dev = $state(previewOption("device") ?? maps[0]!.device_id);
  const m = $derived(maps.find((x) => x.device_id === dev) ?? maps[0]!);
  const ov = $derived(binds.state?.overrides ?? {});
  const controls = $derived(controlsWithOverrides(m, ov));
  let picked = $state<MapControl | null>(null);
  let unknown = $state<Press | null>(null);
  let asking = $state<Press | null>(null);
  // The sheet fills its column, up to 1180 px at 100 percent Text size (73.75rem).
  let w = $state(1180);
  /** "all" or an activity id. */
  const ACTIVITY_KEY = "astromech.activity";
  const actId = $derived(getWindowState(ACTIVITY_KEY) ?? previewOption("activity") ?? "all");
  const act = $derived(acts.find((a) => a.id === actId));
  let bind = $state<{ row: Row; slot: string } | null>(null);
  /** The action whose detail is open. */
  let selId = $state<string | null>(null);

  const byId = $derived(new Map(binds.rows.map((r) => [r.id, r])));
  const ids = $derived(new Set(act?.actions.flatMap((a) => [a.id, ...a.alternatives])));
  const isBound = (r: Row | undefined) => !!r && r.slots.some(bound);
  const slotHere = (r: Row) => r.slots.find((s) => bound(s) && s.device === m.device_id);
  /** The list: every action bound on this device, or only the chosen activity's. */
  const listed = $derived(binds.rows.filter((r) => slotHere(r) && (!act || ids.has(r.id))));
  const notBound = $derived(
    (act?.actions ?? []).filter((a) => !isBound(byId.get(a.id)) && !a.alternatives.some((x) => isBound(byId.get(x)))).map((a) => ({ ...a, row: byId.get(a.id) })),
  );
  const otherSticks = $derived(maps.filter((x) => x.device_id !== m.device_id));
  const onOther = (r: Row) => r.slots.find((s) => bound(s) && otherSticks.some((x) => x.device_id === s.device));
  /** The activity's actions bound only on the other stick: not on this one, and not "elsewhere". */
  const otherStick = $derived(
    (act?.actions ?? []).map((a) => byId.get(a.id)).filter((r): r is Row => !!r && !slotHere(r) && !!onOther(r)),
  );
  const sel = $derived(selId ? byId.get(selId) : undefined);
  const elsewhere = $derived(
    (act?.actions ?? []).map((a) => byId.get(a.id)).filter((r): r is Row => !!r && isBound(r) && !r.slots.some((s) => bound(s) && maps.some((x) => x.device_id === s.device))),
  );
  function firstFree(r: Row): string {
    if (r.analogue) return "Binding";
    return r.slots.find((s) => s.slot === "Primary" && !bound(s)) ? "Primary" : "Secondary";
  }
  function choose(id: string) {
    setWindowState(ACTIVITY_KEY, id);
    picked = null;
    selId = null;
  }
  /** Open an action's detail, and light its control when it is on this stick. */
  function showRow(r: Row) {
    selId = r.id;
    const s = slotHere(r);
    picked = (s && controls.find((c) => c.joy === s.key)) || null;
  }

  const cells = $derived.by(() => {
    const out: Record<string, Cell> = {};
    for (const c of controls) {
      if (!c.joy) continue;
      const rows = binds.rowsFor(m.device_id, c.joy);
      if (!rows.length) continue;
      const mine = rows.filter((r) => ids.has(r.id));
      // The box shows the activity's action, else the ship's or general one (the same control can
      // also be an SRV or on-foot action).
      const first = mine[0] ?? rows.find((r) => r.context === "Ship" || r.context === "General") ?? rows[0]!;
      const n = act ? mine.length : rows.length;
      const here = picked?.sheet_field === c.sheet_field;
      out[c.sheet_field] = {
        text: first.name + (n > 1 ? ` +${n - 1}` : ""),
        other: shortKey(first.slots.find((s) => s.device === "Keyboard")),
        sel: here,
        hi: here || mine.length > 0,
      };
    }
    if (picked && !out[picked.sheet_field]) out[picked.sheet_field] = { text: "Not bound", hi: true, sel: true };
    return out;
  });

  let seen = binds.presses;
  $effect(() => {
    const p = binds.last;
    if (binds.presses === seen || !p || binds.capturing) return;
    seen = binds.presses;
    const mm = maps.find((x) => x.device_id === p.device);
    if (!mm) return;
    dev = mm.device_id;
    const c = controlFor(p.device, p.key, ov);
    // What was just pressed replaces any action detail that was open.
    selId = null;
    if (c) {
      picked = c;
      unknown = null;
    } else if (p.kind !== "axis") {
      picked = null;
      unknown = p;
    }
  });

  async function pick(c: MapControl) {
    if (asking) {
      await api.setOverride(m.device_id, c.sheet_field, asking.key);
      asking = null;
      unknown = null;
      selId = null;
      await binds.load();
      picked = controlsWithOverrides(m, binds.state?.overrides ?? {}).find((x) => x.sheet_field === c.sheet_field) ?? c;
      return;
    }
    picked = c;
    selId = null;
    unknown = null;
  }
  async function reset(c: MapControl) {
    await api.setOverride(m.device_id, c.sheet_field, null);
    await binds.load();
    picked = null;
  }
  const rowsFor = (joy: string | null) => (joy ? binds.rowsFor(m.device_id, joy) : []);
  const connected = $derived(binds.state?.inventory.controllers.some((c) => c.elite_id === m.device_id) ?? false);
  const yours = $derived(Object.keys(ov[m.device_id] ?? {}).length);
</script>

<div class="cols">
  <section bind:clientWidth={w}>
    <div class="top">
      <!-- The stick is a choice on the page, not a third level of pages (DESIGN.md The Two Levels Rule). -->
      <Choice label="Stick" options={maps.map((x) => ({ value: x.device_id, label: `${x.title} · ${x.device_id}` }))} value={m.device_id} onchange={(v) => { dev = v; picked = null; selId = null; }} />
      <PresetPicker compact />
    </div>
    <Choice class="acts" label="Activity" value={act?.id ?? "all"} options={[{ value: "all", label: "All" }, ...acts.map((a) => ({ value: a.id, label: a.title }))]} onchange={choose} />
    {#if asking}<p class="ask">Which control did you just press ({keyName(asking.key)})? Click it on the sheet.</p>{/if}
    <Sheet image={m.image} controls={controls} {cells} width={Math.min(1180 * scale.step / 100, w)} dimOthers={!!act} onpick={(c) => void pick(c)} />
    <p class="credit">
      {connected ? "Connected" : "Not connected"} · button numbers from VKB's factory profile{yours ? `, ${yours} set by you` : ""} · sheet © VKB Gaming, design by UntoldForce
    </p>
    <div class="band">
      <section>
        <h3 class="section" class:current={listed.some((r) => r.id === selId)}>{act ? `${act.title} on this stick` : "Everything on this stick"}</h3>
        {#each listed as r (r.id)}
          <button class="row" class:sel={selId === r.id} onclick={() => showRow(r)}>
            <span class="n">{r.name}</span><span class="v">{slotText(slotHere(r))}</span>
          </button>
        {:else}
          <p class="lo">{act ? `Nothing for ${act.title.toLowerCase()} is bound on this stick.` : "Nothing is bound on this stick."}</p>
        {/each}
      </section>
      {#if act}
        <section>
          <h3 class="section" class:current={notBound.some((a) => a.important && a.id === selId)}>Not bound yet</h3>
          {#each notBound.filter((a) => a.important) as a (a.id)}
            <div class="row" class:sel={selId === a.id}>
              {#if a.row}<button class="n" onclick={() => a.row && showRow(a.row)}>{a.row.name}</button>{:else}<span class="n">{a.id}</span>{/if}
              {#if a.row}<Button onclick={() => a.row && (bind = { row: a.row, slot: firstFree(a.row) })}>Bind this</Button>{/if}
            </div>
          {:else}
            <p class="lo">Everything important for {act.title.toLowerCase()} is bound.</p>
          {/each}
          {#if notBound.some((a) => !a.important)}
            <p class="lo more">Also unbound: {notBound.filter((a) => !a.important).map((a) => a.row?.name ?? a.id).join(", ")}</p>
          {/if}
          {#if otherStick.length}
            <h3 class="section gap" class:current={otherStick.some((r) => r.id === selId)}>On the other stick</h3>
            {#each otherStick as r (r.id)}
              <button class="row" class:sel={selId === r.id} onclick={() => showRow(r)}>
                <span class="n">{r.name}</span><span class="v">{slotText(onOther(r))}</span>
              </button>
            {/each}
          {/if}
          {#if elsewhere.length}
            <h3 class="section gap" class:current={elsewhere.some((r) => r.id === selId)}>Elsewhere (keyboard, mouse)</h3>
            {#each elsewhere as r (r.id)}
              <button class="row" class:sel={selId === r.id} onclick={() => showRow(r)}>
                <span class="n">{r.name}</span><span class="v">{slotText(r.slots.find(bound))}</span>
              </button>
            {/each}
          {/if}
        </section>
      {/if}
    </div>
  </section>
  {#if unknown}
    <About label="You pressed" title="{m.side} · {keyName(unknown.key)}">
      <p>VKB's factory profile has no control that sends {keyName(unknown.key)}. If you changed the stick's profile in VKBDevCfg, tell astromech which control it was and it remembers.</p>
      <p>Bound to: {binds.rowsFor(unknown.device, unknown.key).map((r) => r.name).join(", ") || "nothing"}</p>
      <Button class="act" onclick={() => (asking = unknown)}>Show me which control</Button>
    </About>
  {:else if sel}
    <About label="Action" title={sel.name}>
      <p class="lo">{sel.context}</p>
      {#each sel.slots as s (s.slot)}<p>{sel.analogue ? "Axis" : s.slot}: {slotText(s) || "nothing"}</p>{/each}
      {#each sel.issues as i (i.text)}<p class="warn">! {i.text}</p>{/each}
      <Button class="act" onclick={() => (bind = { row: sel, slot: firstFree(sel) })}>{isBound(sel) ? "Bind another control" : "Bind this"}</Button>
    </About>
  {:else if picked}
    {@const rows = rowsFor(picked.joy)}
    <About label={binds.last && picked.joy === binds.last.key ? "You pressed" : "Control"} title={picked.control}>
      <p>{picked.joy ? `${control(m.device_id, picked.joy)} on the ${m.side === "L" ? "left" : "right"} stick.` : "astromech doesn't know this control's number yet."}
        {#if picked.confidence === "low"}<span class="lo"> Not confirmed: press it to check.</span>{/if}
        {#if picked.confidence === "yours"}<span class="lo"> Set by you.</span>{/if}</p>
      <div class="k">Bound to</div>
      {#each rows as r (r.id)}<p>{r.name}<span class="lo"> · {r.context}</span></p>{:else}<p class="lo">Nothing in this preset.</p>{/each}
      <div class="k">Wrong box?</div>
      <p class="lo">If pressing this control lights a different box, your stick was remapped. Press it again: astromech asks which control it was.</p>
      {#if picked.confidence === "yours"}<Button class="act" onclick={() => picked && void reset(picked)}>Use VKB's number again</Button>{/if}
    </About>
  {:else}
    <About label="My controller" title={act?.title ?? m.product}>
      {#if act}
        <p>{act.actions.length} actions, {act.actions.filter((a) => a.important).length} of them important. Lit boxes are this activity.</p>
      {:else}
        <p>Press a control, or pick an activity to light its actions and see what is still unbound.</p>
      {/if}
    </About>
  {/if}
</div>
{#if bind}<BindDialog row={bind.row} slot={bind.slot} onclose={() => (bind = null)} />{/if}

<style>
  button { all: unset; cursor: pointer; }
  .cols { display: grid; grid-template-columns: minmax(0, 73.75rem) 22.5rem; gap: 1.75rem; padding-top: 0.875rem; }
  .top { display: flex; align-items: center; justify-content: space-between; gap: var(--sp-6); flex-wrap: wrap; }
  section > :global(.acts) { margin: var(--sp-3) 0 var(--sp-2); }
  .band { display: grid; grid-template-columns: 1fr 1fr; gap: var(--gutter); margin-top: 0.875rem; }
  h3 { margin: 0 0 var(--sp-2); }
  h3.gap { margin-top: 1.125rem; }
  .row { display: flex; justify-content: space-between; align-items: center; width: 100%; box-sizing: border-box; height: 1.875rem; margin-bottom: var(--sp-1); padding: 0 var(--sp-3); outline: 1px solid var(--line); outline-offset: -1px; } /* read-only rows: a Seam outline (Hull is the frame's) */
  button.row:hover { background: var(--row-hover); }
  /* The selected control: raised with its text lit (DESIGN.md Selected row or tile). */
  .row.sel { background: var(--surface-hi); }
  .row.sel .n { color: var(--text-hi); }
  .row { color: var(--options-grey); }
  .warn { color: var(--accent); font-weight: 500; }
  .more { margin-top: 0.625rem; font-size: var(--fs-s); line-height: 1.5; }
  .ask { color: var(--orange-lit); outline: 1px solid var(--line); outline-offset: -1px; padding: var(--sp-2) var(--sp-3); margin: 0 0 var(--sp-2); }
  .credit { color: var(--label-grey); font-size: var(--fs-s); }
  .lo { color: var(--label-grey); }
</style>
