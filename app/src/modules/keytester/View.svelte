<script lang="ts">
  // Key tester: every press from every stick, pad and key, with its Elite name, the VKB control
  // it should be, and what the shown preset binds to it. Read-only.
  import { binds } from "../../lib/store.svelte";
  import { controlFor } from "../../lib/devices";
  import { control } from "../../lib/format";

  binds.start();
  $effect(() => binds.listen());
  const ctl = (d: string, k: string) => (binds.state ? controlFor(d, k, binds.state.overrides)?.control : undefined);
</script>

<section>
  <p class="lo">Press anything. Each press shows the name Elite uses and what {binds.view?.name ?? "the preset"} does with it. Axes show when they settle.</p>
  <div class="grid">
    <div>
      <div class="head"><span>Control</span><span>Elite name</span><span>Bound to</span></div>
      {#each binds.log as p, i (p.t_ms + p.key + i)}
        {@const rows = binds.rowsFor(p.device, p.key)}
        <div class="row" class:new={i === 0}>
          <span>{control(p.device, p.key)}{#if ctl(p.device, p.key)}<span class="lo"> · {ctl(p.device, p.key)}</span>{/if}</span>
          <span class="id">{p.device} {p.key}</span>
          <span>{rows.map((r) => r.name).join(", ") || "—"}</span>
        </div>
      {:else}
        <div class="row empty"><span class="lo">Waiting for a press…</span></div>
      {/each}
    </div>
    <div>
      <div class="head"><span>Connected controllers</span></div>
      {#each binds.state?.inventory.controllers ?? [] as c (c.elite_id)}
        <div class="dev"><span>{c.product.trim()}</span><span class="id">{c.elite_id}</span><span class="lo">{c.buttons} buttons, {c.axes.length} axes, {c.hats} hat{c.hats === 1 ? "" : "s"}</span></div>
      {:else}
        <p class="lo">None found.</p>
      {/each}
      {#if (binds.state?.inventory.controllers ?? []).some((c) => c.buttons > 32)}
        <p class="lo">Elite reads only buttons 1-32 on each device.</p>
      {/if}
    </div>
  </div>
</section>

<style>
  section { padding: 1.75rem 0; }
  p { margin: 0; }
  .grid { display: grid; grid-template-columns: minmax(0, 1fr) 23.75rem; gap: var(--gutter); margin-top: 1.25rem; }
  .head, .row { display: grid; grid-template-columns: 16.25rem 15rem 1fr; gap: var(--gap); }
  .head { color: var(--label-grey); font-size: var(--fs-s); padding-bottom: 0.375rem; }
  .row { min-height: 1.875rem; margin-bottom: var(--gap); }
  /* The press log and the device list are read-only: Seam outlines (Hull is the frame's), and the
     newest press is Orange Lit. */
  .row > span { outline: 1px solid var(--line); outline-offset: -1px; padding: 0 var(--sp-3); display: flex; align-items: center; color: var(--options-grey); }
  .row.new > span { color: var(--orange-lit); }
  .row.empty { grid-template-columns: 1fr; }
  /* Listening (DESIGN.md States): the cell filled orange, On Orange caps. */
  .row.empty > span { outline: 0; background: var(--accent); color: var(--on-accent); text-transform: uppercase; letter-spacing: var(--caps); font-weight: 600; }
  .row.empty .lo { color: var(--on-accent); }
  .dev { display: grid; gap: var(--gap); padding: var(--sp-2) var(--sp-3); outline: 1px solid var(--line); outline-offset: -1px; margin-bottom: var(--gap); }
  .id { font-size: var(--fs-s); }
  .lo { color: var(--label-grey); }
  p.lo { color: var(--prose); }
  @container win (max-width: 75rem) {
    .grid { grid-template-columns: minmax(0, 1fr) 17.5rem; gap: var(--sp-6); }
    .head, .row { grid-template-columns: 9.375rem 9.375rem minmax(0, 1fr); }
  }
</style>
