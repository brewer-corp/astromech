<script lang="ts">
  // Settings → Microphone: the recording device by name (the core records that one, not whatever
  // Windows makes the default, such as SteamVR's switch to the headset), a two second level check,
  // and calibration, which stores the level under which a clip is ignored.
  import { coreCall, type Level, type MicList } from "../../lib/core";
  import Button from "../../lib/ui/Button.svelte";
  import CalibrationDialog from "../../lib/ui/CalibrationDialog.svelte";
  import Dropdown from "../../lib/ui/Dropdown.svelte";
  import RowError from "../../lib/ui/layout/RowError.svelte";
  import Rows from "../../lib/ui/layout/Rows.svelte";
  import { rowErrors } from "../../lib/ui/rowErrors.svelte";
  import { notify } from "../../lib/ui/Toasts.svelte";

  let mics = $state<MicList | null>(null);
  let level = $state<Level | null>(null);
  let checking = $state(false);
  let calibrating = $state(false);
  const errors = rowErrors();

  async function load() {
    const r = await coreCall("mic_list");
    if (r.ok) mics = r;
    else errors.say("device", String(r.error));
  }
  $effect(() => {
    void load();
  });

  /** What the list shows: the device found for the saved name, that name when it isn't connected,
   * or "" for Windows' default. */
  const picked = $derived(mics?.setting ? (mics.chosen ?? mics.setting) : "");
  const missing = $derived(!!mics && mics.names.length > 0 && !!mics.setting && !mics.chosen);
  const gate = $derived(mics?.calibration.min_level_dbfs);

  async function pick(list: HTMLSelectElement) {
    errors.clear("device");
    level = null;
    const r = await coreCall("set_mic", { mic: list.value });
    if (r.ok) notify(`Microphone saved.${r.applies_next_session ? " Voice uses it the next time Elite starts." : ""}`);
    else {
      list.value = picked;
      errors.say("device", String(r.error));
    }
    await load();
  }

  async function check() {
    checking = true;
    errors.clear("device");
    level = null;
    const r = await coreCall("mic_check");
    checking = false;
    if (r.ok) level = r.level;
    else errors.say("device", String(r.error));
  }

  /** The core's verdicts (astromech-audio's level check): ok, quiet or silent. */
  const VERDICT: Record<string, string> = {
    ok: "Good level.",
    quiet: "Quiet. Level correction will boost it; moving the mic closer helps more.",
    silent: "Nothing heard. Is it the right mic, or muted?",
  };
</script>

<Rows>
  <dt class="type-name">Device</dt>
  {#if mics && !mics.names.length}
    <dd class="value warn"><span>No microphone found</span><Button onclick={load}>Check again</Button></dd>
  {:else}
    <dd class="bare">
      <Dropdown class="grow" aria-label="Microphone" disabled={!mics} value={picked} onchange={(e) => pick(e.currentTarget)}>
        <option value="">Windows default{mics?.default ? ` · ${mics.default}` : ""}</option>
        {#if missing}<option value={mics?.setting}>{mics?.setting} (not connected)</option>{/if}
        {#each mics?.names ?? [] as n (n)}<option value={n}>{n}</option>{/each}
        {#snippet end()}
          {#if missing}<Button onclick={load}>Check again</Button>{:else}<Button disabled={checking || !mics} onclick={check}>Check level</Button>{/if}
        {/snippet}
      </Dropdown>
    </dd>
    {#if missing}
      <dd class="hint warn type-label"><span>It isn't connected. Plug it in, or pick another.</span></dd>
    {:else if checking || level}
      <dd class="hint type-label" class:warn={level && level.verdict !== "ok"} aria-live="polite">
        <span>{level ? `${level.peak_dbfs.toFixed(0)} dBFS · ${VERDICT[level.verdict] ?? level.verdict}` : "Speak now, for two seconds…"}</span>
      </dd>
    {/if}
  {/if}
  <RowError text={errors.of("device")} />
  <dt class="type-name">Calibration</dt>
  <!-- Recommended, like the kill switch: voice works without it, so no "!" and the setup cue leaves it out. -->
  <dd class="value">
    <span>{gate != null ? `Ignores clips quieter than ${gate.toFixed(0)} dBFS` : mics ? "Not calibrated (recommended)" : "—"}</span>
    <Button onclick={() => (calibrating = true)}>{gate != null ? "Run again" : "Calibrate"}</Button>
  </dd>
  {#if mics && gate == null}
    <dd class="hint type-label"><span>A moment of silence and three phrases, so quiet speech is heard and room noise isn't.</span></dd>
  {/if}
</Rows>

{#if calibrating}
  <CalibrationDialog device={mics?.calibration.device ?? "Microphone"} ondone={() => void load()} onclose={() => (calibrating = false)} />
{/if}
