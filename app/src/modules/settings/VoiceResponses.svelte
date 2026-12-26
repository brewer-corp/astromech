<script lang="ts">
  // Settings → Voice responses: who speaks, through which filter and how fast. The next reply uses
  // a change.
  import { coreCall, type Colour, type VoiceSettings } from "../../lib/core";
  import Button from "../../lib/ui/Button.svelte";
  import Choice from "../../lib/ui/Choice.svelte";
  import Dropdown from "../../lib/ui/Dropdown.svelte";
  import RowError from "../../lib/ui/layout/RowError.svelte";
  import Rows from "../../lib/ui/layout/Rows.svelte";
  import { rowErrors } from "../../lib/ui/rowErrors.svelte";
  import { notify } from "../../lib/ui/Toasts.svelte";

  type Part = "speaker" | "speed" | "colour";
  let voice = $state<VoiceSettings | null>(null);
  /** What Preview is saying. */
  let line = $state("");
  const errors = rowErrors();

  async function load() {
    const r = await coreCall("voice_settings");
    if (r.ok) voice = r;
    else errors.say("speaker", String(r.error));
  }
  $effect(() => {
    void load();
  });

  /** `undo` puts back what the control showed when the core refuses the change. */
  async function save(part: Part, change: { speaker?: string; speed?: number; colour?: Colour }, undo?: () => void) {
    errors.clear(part);
    line = "";
    const r = await coreCall("set_voice", change);
    if (r.ok) notify("Saved. The next reply uses it.");
    else {
      undo?.();
      errors.say(part, String(r.error));
    }
    await load();
  }
  const pick = (part: "speaker" | "speed", list: HTMLSelectElement, saved: string) =>
    save(part, part === "speaker" ? { speaker: list.value } : { speed: Number(list.value) }, () => (list.value = saved));

  async function preview() {
    errors.clear("speaker");
    line = "Speaking…";
    const r = await coreCall("voice_preview");
    line = r.ok ? `“${r.line}”` : "";
    if (!r.ok) errors.say("speaker", String(r.error));
  }

  const FILTERS: { value: Colour; label: string }[] = [
    { value: "natural", label: "Natural" },
    { value: "cockpit", label: "Cockpit" },
    { value: "harsh", label: "Harsh" },
  ];
  // A hand-edited speed (0.94, 2.0) shows as the nearest step the picker offers.
  const speed = $derived(voice ? Math.min(voice.speeds[1], Math.max(voice.speeds[0], Math.round(voice.speed * 10) / 10)).toFixed(1) : "");
  const speeds = $derived.by(() => {
    if (!voice) return [];
    const [lo, hi] = voice.speeds;
    const out: number[] = [];
    for (let x = Math.round(lo * 10); x <= Math.round(hi * 10); x++) out.push(x / 10);
    return out;
  });
</script>

<Rows>
  <dt class="type-name">Speaker</dt>
  {#if voice}
    {@const v = voice}
    <dd class="bare">
      <Dropdown class="grow" aria-label="Speaker" value={v.speaker} onchange={(e) => pick("speaker", e.currentTarget, v.speaker)}>
        {#each ["British", "American"] as accent (accent)}
          <optgroup label={accent}>
            {#each v.voices.filter((x) => x.accent === accent) as x (x.name)}
              <option value={x.name}>{x.label} · {x.gender}</option>
            {/each}
          </optgroup>
        {/each}
        {#snippet end()}<Button onclick={preview}>Preview</Button>{/snippet}
      </Dropdown>
    </dd>
    {#if line}<dd class="hint type-label" aria-live="polite"><span>{line}</span></dd>{/if}
    <RowError text={errors.of("speaker")} />
    <dt class="type-name">Filter</dt>
    <dd class="bare"><Choice label="Filter" value={v.colour} options={FILTERS} onchange={(colour) => save("colour", { colour })} /></dd>
    <dd class="hint type-label"><span>Cockpit sounds like the ship's PA, close to Elite's own voice.</span></dd>
    <RowError text={errors.of("colour")} />
    <dt class="type-name">Speed</dt>
    <dd class="bare">
      <Dropdown class="grow" aria-label="Speed" value={speed} onchange={(e) => pick("speed", e.currentTarget, speed)}>
        {#each speeds as x (x)}
          <option value={x.toFixed(1)}>{x === 1 ? "Normal" : `${x.toFixed(1)}×`}</option>
        {/each}
      </Dropdown>
    </dd>
    <RowError text={errors.of("speed")} />
  {:else}
    <dd><span>—</span></dd>
    <RowError text={errors.of("speaker")} />
  {/if}
</Rows>
