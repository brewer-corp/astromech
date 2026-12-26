<script lang="ts">
  // Per-ore prospector thresholds: a rock with this much of the ore or more is called out.
  // Empty turns the ore off (a motherlode is always called out).
  import Button from "../../lib/ui/Button.svelte";
  import Input from "../../lib/ui/Input.svelte";
  import RowError from "../../lib/ui/layout/RowError.svelte";
  import Rows from "../../lib/ui/layout/Rows.svelte";
  import { rowErrors } from "../../lib/ui/rowErrors.svelte";
  import { notify } from "../../lib/ui/Toasts.svelte";
  import { loadThresholds, parseThreshold, setThreshold, type OreThreshold } from "../../lib/prospector";

  let ores = $state<OreThreshold[]>([]);
  const errors = rowErrors();

  $effect(() => {
    loadThresholds()
      .then((o) => (ores = o))
      .catch((e: unknown) => errors.say("load", String(e)));
  });

  /** `box`: the threshold box the change came from; it goes back to the saved value if refused. */
  async function change(o: OreThreshold, value: string | "reset", box?: HTMLInputElement) {
    const saved = String(o.threshold ?? "");
    errors.clear(o.ore);
    const t = value === "reset" ? "reset" : parseThreshold(value);
    if (t === "invalid") {
      if (box) box.value = saved;
      errors.say(o.ore, "Enter a percentage from 0 to 100, or leave it empty to turn it off.");
      return;
    }
    try {
      ores = await setThreshold(o.ore, t);
      const now = ores.find((x) => x.ore === o.ore)?.threshold ?? null;
      notify(now === null ? `${o.name} is off.` : `${o.name} is called out from ${now}%.`);
    } catch (e) {
      if (box) box.value = saved;
      errors.say(o.ore, String(e));
    }
  }
</script>

<Rows>
  <RowError text={errors.of("load")} />
  {#each ores.filter((o) => o.default !== null || o.threshold !== null) as o (o.ore)}
    <dt class="type-name">{o.name}</dt>
    <dd class="bare">
      <Input
        short
        type="text"
        inputmode="decimal"
        aria-label={`${o.name} threshold, percent`}
        value={o.threshold ?? ""}
        placeholder="Off"
        onchange={(e) => change(o, e.currentTarget.value, e.currentTarget)}
      >
        {#snippet end()}%{/snippet}
      </Input>
      <span class="type-label">or more</span>
      {#if o.threshold !== o.default}
        <Button onclick={() => change(o, "reset")}>Reset to {o.default ?? "off"}{o.default !== null ? "%" : ""}</Button>
      {/if}
    </dd>
    <RowError text={errors.of(o.ore)} />
  {/each}
</Rows>
