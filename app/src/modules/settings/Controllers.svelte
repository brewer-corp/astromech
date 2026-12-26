<script lang="ts">
  // Settings → Controllers: the sticks, throttles and pads Elite can see (the same scan as the
  // Controls pages), and a check that a press reaches astromech. The core listens for presses only
  // while the check runs.
  import { api, isWindowClick, type Controller } from "../../lib/binds";
  import { mapFor } from "../../lib/devices";
  import { control } from "../../lib/format";
  import { binds } from "../../lib/store.svelte";
  import Button from "../../lib/ui/Button.svelte";
  import RowError from "../../lib/ui/layout/RowError.svelte";
  import Rows from "../../lib/ui/layout/Rows.svelte";
  import { rowErrors } from "../../lib/ui/rowErrors.svelte";

  let controllers = $state<Controller[] | null>(null);
  let testing = $state(false);
  let last = $state<string | null>(null);
  let seen = 0;
  const errors = rowErrors();

  async function scan() {
    errors.clear("scan");
    try {
      controllers = (await api.refreshDevices()).inventory.controllers;
    } catch (e) {
      errors.say("scan", String(e));
    }
  }
  $effect(() => {
    void scan();
  });

  function toggle() {
    testing = !testing;
    last = null;
    seen = binds.presses;
  }
  $effect(() => {
    if (testing) return binds.listen();
  });
  $effect(() => {
    const p = binds.last;
    // Clicks on Stop arrive as Mouse_1.
    if (testing && p && binds.presses !== seen && !isWindowClick(p)) last = control(p.device, p.key);
  });
</script>

<Rows>
  <dt class="type-name">Connected</dt>
  <dd class="value">
    <span>{controllers ? (controllers.length ? String(controllers.length) : "No sticks, throttles or pads found") : "—"}</span>
    <Button onclick={scan}>Check again</Button>
  </dd>
  <RowError text={errors.of("scan")} />
  {#if controllers?.length === 0}
    <dd class="hint type-label"><span>Keyboard keys work for push-to-talk too.</span></dd>
  {/if}
  {#each controllers ?? [] as c (c.elite_id)}
    <dt></dt>
    <dd><span>{c.product.trim()}</span><span class="type-label">{c.elite_id} · {c.buttons} buttons{mapFor(c.elite_id) ? " · stock map" : ""}</span></dd>
  {/each}
  {#if controllers?.some((c) => c.buttons > 32)}
    <dd class="hint type-label"><span>Elite reads only buttons 1 to 32 on each device.</span></dd>
  {/if}
  <dt class="type-name">Test a button</dt>
  <dd class="value">
    <span aria-live="polite">{testing ? (last ?? "Press a button, hat or key…") : "Not testing"}</span>
    <Button onclick={toggle}>{testing ? "Stop" : "Test"}</Button>
  </dd>
</Rows>
