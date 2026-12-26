<script lang="ts">
  // Settings → Data sharing, EDSM (astromech-ah0i): your journal to your EDSM account, so its
  // flight log and map keep up. The API key goes to the OS keyring; it's never shown again.
  import Button from "../../lib/ui/Button.svelte";
  import Input from "../../lib/ui/Input.svelte";
  import { edsmStatus, flightLog, setEdsm, type EdsmStatus, type Visit } from "../../lib/edsm";
  import { when } from "../../lib/logbook";
  import { pollFailure } from "../../lib/ui/errors";
  import Stale from "../../lib/ui/Stale.svelte";
  import RowError from "../../lib/ui/layout/RowError.svelte";
  import Rows from "../../lib/ui/layout/Rows.svelte";
  import { rowErrors } from "../../lib/ui/rowErrors.svelte";
  import { notify } from "../../lib/ui/Toasts.svelte";
  import Toggle from "../../lib/ui/Toggle.svelte";

  let st = $state<EdsmStatus | null>(null);
  let commander = $state("");
  let key = $state("");
  let busy = $state(false);
  let visits = $state<Visit[] | null>(null);
  const errors = rowErrors();

  let readErr = $state<string | null>(null);
  /** The name field takes the saved commander once, from the first read that works. */
  let seeded = false;
  async function refresh() {
    try {
      st = await edsmStatus();
      readErr = null;
      if (!seeded) {
        seeded = true;
        commander = st.commander;
      }
    } catch (e) {
      readErr = pollFailure("read the EDSM status", e, st !== null);
    }
  }
  $effect(() => {
    void refresh();
    const t = setInterval(() => void refresh(), 2000);
    return () => clearInterval(t);
  });

  async function save(row: "upload" | "name" | "key", change: Parameters<typeof setEdsm>[0], done: string) {
    busy = true;
    errors.clear(row);
    const r = await setEdsm(change);
    busy = false;
    if (r.ok) notify(done);
    else errors.say(row, `Couldn't save: ${String(r.error)}`);
    // A saved key leaves the page at once.
    if (r.ok && change.api_key !== undefined) key = "";
    await refresh();
  }

  const upload = (enabled: boolean) =>
    save("upload", { enabled }, enabled ? "EDSM upload is on." : "EDSM upload is off. Anything waiting is discarded.");
  const saveName = () => save("name", { commander }, "Commander name saved.");
  const saveKey = () => save("key", { api_key: key }, "API key saved in Windows Credential Manager.");
  const forgetKey = () => save("key", { api_key: "" }, "API key removed.");

  async function showLog() {
    errors.clear("log");
    const r = await flightLog();
    if ("error" in r) {
      visits = null;
      errors.say("log", r.error);
    } else visits = r.visits;
  }

  /** What an upload that is on still needs before it sends anything. */
  const needs = $derived(!st?.enabled || st.uploading ? "" : st.commander ? "Needs your API key" : "Needs your commander name");
</script>

{#if st}
  <h3 class="section">EDSM</h3>
  <Stale error={readErr} />
  <Rows>
    <dt class="type-name">Upload to EDSM</dt>
    <dd class="bare">
      <Toggle checked={st.enabled} label="Upload to EDSM" onchange={upload} />
      {#if needs}<span class="needs">{needs}</span>{/if}
    </dd>
    <RowError text={errors.of("upload")} />
    <dt class="type-name"><label for="edsm-cmdr">Commander name</label></dt>
    <dd class="bare">
      <Input class="grow" id="edsm-cmdr" bind:value={commander} placeholder="As registered on EDSM" autocomplete="off" spellcheck="false">
        {#snippet end()}<Button onclick={saveName} disabled={busy || commander.trim() === st?.commander} aria-label="Save commander name">Save</Button>{/snippet}
      </Input>
    </dd>
    <RowError text={errors.of("name")} />
    <dt class="type-name"><label for="edsm-key">API key</label></dt>
    <dd class="bare">
      <Input class="grow" id="edsm-key" type="password" bind:value={key} placeholder={st.has_key ? "Saved (enter a new one to replace it)" : "From EDSM: Settings > My API Key"} autocomplete="off">
        {#snippet end()}
          {#if key.trim()}
            <Button onclick={saveKey} disabled={busy} aria-label="Save API key">Save</Button>
          {:else if st?.has_key}
            <Button onclick={forgetKey} disabled={busy} aria-label="Remove API key">Remove</Button>
          {/if}
        {/snippet}
      </Input>
    </dd>
    <RowError text={errors.of("key") || (st.key_error ?? "")} />
    <dt class="type-name">Waiting to send</dt>
    <dd><span>{st.pending}</span></dd>
    <dt class="type-name">Last sent</dt>
    <dd><span>{st.last_sent ? `${when(new Date(st.last_sent.at * 1000))} · ${st.last_sent.detail}` : "Nothing yet"}</span></dd>
    <dt class="type-name">Last error</dt>
    <dd class:warn={!!st.last_error}>
      <span>{st.last_error ? `${when(new Date(st.last_error.at * 1000))} · ${st.last_error.detail}` : "None"}</span>
    </dd>
    <dt class="type-name">Flight log</dt>
    <dd>
      <span>{visits ? `${visits.length} systems in the last week` : "On EDSM"}</span>
      <Button onclick={showLog} disabled={busy || !st.has_key || !st.commander} aria-label="Show flight log">Show</Button>
    </dd>
    <RowError text={errors.of("log")} />
  </Rows>
  {#if visits && visits.length}
    <table class="type-figures">
      <thead><tr class="type-label"><th>Arrived</th><th>System</th><th></th></tr></thead>
      <tbody>
        {#each visits as v (v.date + v.system)}
          <tr><td>{when(`${v.date.replace(" ", "T")}Z`)}</td><td>{v.system}</td><td>{v.first_discover ? "First to report" : ""}</td></tr>
        {/each}
      </tbody>
    </table>
  {/if}
  <div class="text type-body">
    <p>
      With upload on, astromech sends your journal to your own EDSM account as you play, the way EDMC did, so your
      EDSM flight log, map and profile stay up to date. Events EDSM doesn't use (chat, music, the game's own status)
      stay on your PC. Only live play is sent, never the game's beta. Your API key is kept in Windows Credential
      Manager, not in astromech's settings file.
    </p>
  </div>
{:else if readErr}
  <p class="type-body failed" role="alert">{readErr}</p>
{/if}

<style>
  .needs { color: var(--accent); font-weight: 500; }
  .needs::before { content: "! "; font-weight: 600; }
  .failed { color: var(--alarm); }
  .failed::before { content: "! "; font-weight: 600; }
  .text { max-width: var(--measure); margin-top: var(--sp-4); }
  .text p { margin: 0 0 var(--sp-3); }
  table { border-collapse: collapse; margin: var(--sp-3) 0 0 calc(var(--form-label) + var(--gap)); }
  th { color: var(--label-grey); font-weight: 400; text-align: left; padding: var(--sp-1) var(--sp-4) var(--sp-1) 0; }
  td { padding: var(--sp-1) var(--sp-4) var(--sp-1) 0; }
</style>
