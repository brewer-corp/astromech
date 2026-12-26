<script lang="ts">
  // The in-flight corner popups' switch ([popups] corner), which applies at once, then each
  // callout's switch and cooldown, written to [callouts.<id>] in astromech.toml by the core, which
  // apply from the next session. The cooldown is how long a callout stays quiet after it speaks,
  // so a burst of the same event gives one line.
  import Button from "../../lib/ui/Button.svelte";
  import Input from "../../lib/ui/Input.svelte";
  import RowError from "../../lib/ui/layout/RowError.svelte";
  import Rows from "../../lib/ui/layout/Rows.svelte";
  import { rowErrors } from "../../lib/ui/rowErrors.svelte";
  import { notify } from "../../lib/ui/Toasts.svelte";
  import Toggle from "../../lib/ui/Toggle.svelte";
  import { changeCallout, loadCallouts, parseCooldown, setCornerPopups, type CalloutSetting } from "../../lib/callouts";

  let list = $state<CalloutSetting[]>([]);
  /** Null until the core has answered. */
  let cornerPopups = $state<boolean | null>(null);
  const errors = rowErrors();

  async function reload() {
    const settings = await loadCallouts();
    list = settings.callouts;
    cornerPopups = settings.cornerPopups;
  }
  $effect(() => {
    reload().catch((e: unknown) => errors.say("load", String(e)));
  });

  /** `box`: the cooldown box the change came from; it goes back to the saved value if refused. */
  async function change(c: CalloutSetting, what: { enabled: boolean } | { cooldown_s: number | null }, box?: HTMLInputElement) {
    errors.clear(c.id);
    try {
      await changeCallout(c.id, what);
      await reload();
      notify("Saved. It applies the next time Elite starts.");
    } catch (e) {
      if (box) box.value = String(c.cooldown_s);
      errors.say(c.id, String(e));
    }
  }

  async function changeCornerPopups(on: boolean) {
    errors.clear("popups");
    try {
      await setCornerPopups(on);
      await reload();
      notify(on ? "Corner popups are on." : "Corner popups are off.");
    } catch (e) {
      errors.say("popups", String(e));
    }
  }

  function setCooldown(c: CalloutSetting, box: HTMLInputElement) {
    const s = parseCooldown(box.value);
    if (s === "invalid") {
      box.value = String(c.cooldown_s);
      errors.say(c.id, "Enter a number of seconds from 0 to 86400.");
      return;
    }
    void change(c, { cooldown_s: s }, box);
  }
</script>

<Rows>
  {#if cornerPopups !== null}
    <dt class="type-name">In-flight corner popups</dt>
    <dd class="bare">
      <Toggle checked={cornerPopups} label="In-flight corner popups" onchange={changeCornerPopups} />
      <span class="type-label">A small card, top right of the game, for six seconds</span>
    </dd>
  {/if}
  <RowError text={errors.of("popups")} />
  <RowError text={errors.of("load")} />
</Rows>

{#if list.length}
  <div class="callouts" role="table" aria-label="Callouts">
    <div class="line type-label" role="row">
      <span role="columnheader">Callout</span>
      <span role="columnheader">Spoken</span>
      <span role="columnheader">Cooldown</span>
    </div>
    {#each list as c (c.id)}
      <div class="line" role="row">
        <span class="type-name" class:off={!c.enabled} role="rowheader">{c.title}</span>
        <span role="cell"><Toggle checked={c.enabled} label={c.title} onchange={(enabled) => change(c, { enabled })} /></span>
        <span role="cell">
          <Input short type="text" inputmode="decimal" aria-label={`${c.title} cooldown, seconds`} value={c.cooldown_s} onchange={(e) => setCooldown(c, e.currentTarget)}>
            {#snippet end()}s{/snippet}
          </Input>
          {#if c.cooldown_s !== c.default_cooldown_s}
            <Button onclick={() => change(c, { cooldown_s: null })} aria-label={`Reset ${c.title} to ${c.default_cooldown_s} s`}>Reset to {c.default_cooldown_s} s</Button>
          {/if}
        </span>
        {#if errors.of(c.id)}<span class="fail type-label" role="cell"><span role="alert">{errors.of(c.id)}</span></span>{/if}
      </div>
    {/each}
  </div>
{/if}

<style>
  .callouts { display: grid; grid-template-columns: var(--form-label) auto minmax(0, 1fr); gap: var(--gap); margin-top: var(--sp-4); }
  .line { display: contents; }
  .line > span { display: flex; align-items: center; gap: var(--sp-3); min-height: var(--row); }
  .line > span:first-child { padding-left: var(--sp-3); }
  .line > span:nth-child(2) { padding-right: var(--sp-6); }
  .line.type-label > span { color: var(--label-grey); }
  .type-name { color: var(--options-grey); }
  .type-name.off { color: var(--grey-dim); }
  .line > .fail { grid-column: 2 / -1; min-height: 0; padding-bottom: var(--sp-2); color: var(--alarm); }
  .fail > span::before { content: "! "; font-weight: 600; }
</style>
