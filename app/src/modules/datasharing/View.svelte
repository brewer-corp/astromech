<script lang="ts">
  // Settings → Data sharing (astromech-09s3): one section per service, EDDN then EDSM
  // (astromech-ah0i). Inara joins when its upload exists.
  import { eddnLog, schemaName, setEddn, type EddnLog } from "../../lib/eddn";
  import { when } from "../../lib/logbook";
  import { pollFailure } from "../../lib/ui/errors";
  import Stale from "../../lib/ui/Stale.svelte";
  import Form from "../../lib/ui/layout/Form.svelte";
  import RowError from "../../lib/ui/layout/RowError.svelte";
  import Rows from "../../lib/ui/layout/Rows.svelte";
  import { rowErrors } from "../../lib/ui/rowErrors.svelte";
  import { notify } from "../../lib/ui/Toasts.svelte";
  import Toggle from "../../lib/ui/Toggle.svelte";
  import Edsm from "./Edsm.svelte";

  let eddn = $state<EddnLog | null>(null);
  let loaded = $state(false);
  let failed = $state<string | null>(null);
  const errors = rowErrors();

  async function refresh() {
    try {
      eddn = await eddnLog();
      failed = null;
    } catch (e) {
      failed = pollFailure("read the sharing log", e, eddn !== null);
    }
    loaded = true;
  }
  $effect(() => {
    void refresh();
    const t = setInterval(() => void refresh(), 2000);
    return () => clearInterval(t);
  });

  async function share(on: boolean) {
    errors.clear("share");
    const r = await setEddn(on);
    if (r.ok) notify(on ? "Sharing is on. Live game data goes to EDDN from now on." : "Sharing is off. Nothing more is sent, and anything waiting is discarded.");
    else errors.say("share", `Couldn't save: ${String(r.error)}`);
    await refresh();
  }
</script>

<Form>
  <Stale error={eddn ? failed : null} />
  {#if !loaded}
    <p class="type-body">Reading the sharing log…</p>
  {:else if !eddn}
    <!-- A hard error: the page reads again on its own, so the next read is the recovery (DESIGN.md States). -->
    <p class="type-body failed" role="alert">{failed}</p>
  {:else}
    <h3 class="section">EDDN</h3>
    <Rows>
      <dt class="type-name">Share with EDDN</dt>
      <dd class="bare">
        <Toggle checked={eddn.enabled} label="Share with EDDN" onchange={share} />
        {#if eddn.test}<span class="type-label">Test schemas</span>{/if}
      </dd>
      <RowError text={errors.of("share")} />
      <dt class="type-name">Waiting to send</dt>
      <dd><span>{eddn.pending}</span></dd>
      <dt class="type-name">Last sent</dt>
      <dd><span>{eddn.last_sent ? `${when(new Date(eddn.last_sent.at * 1000))} · ${schemaName(eddn.last_sent.schema_ref)}` : "Nothing yet"}</span></dd>
      <dt class="type-name">Last error</dt>
      <dd class:warn={!!eddn.last_error}>
        <span>{eddn.last_error ? `${when(new Date(eddn.last_error.at * 1000))} · ${schemaName(eddn.last_error.schema_ref)} · ${eddn.last_error.detail}` : "None"}</span>
      </dd>
    </Rows>

    <h3 class="section">What gets sent</h3>
    <div class="text type-body">
      <p>
        The Elite Dangerous Data Network collects what players see in game, so tools like Inara, Spansh and EDSM stay
        current. With sharing on, astromech sends it as you play:
      </p>
      <ul>
        <li>station markets, outfitting, shipyards and carrier materials when you open them;</li>
        <li>stations you dock at, where you are when you log in, and systems you jump to;</li>
        <li>bodies you scan, signals and codex finds;</li>
        <li>routes you plot, and docking granted or denied.</li>
      </ul>
      <p>
        Your commander name goes with each message (EDDN asks for it and obfuscates it before passing messages on).
        Your credits, reputation, cargo, missions and
        anything personal are removed first. Only live play is sent: never the game's beta, never old journals when
        astromech starts, and nothing the game wrote more than 5 minutes ago. A message that can't be delivered
        within 30 minutes is dropped.
      </p>
    </div>
    <Edsm />
  {/if}
</Form>

<style>
  .failed { color: var(--alarm); }
  .failed::before { content: "! "; font-weight: 600; }
  /* What sharing sends: the group's description, kept in full since it is what the commander agrees
     to by turning sharing on. */
  .text { max-width: var(--measure); }
  .text p, .text ul { margin: 0 0 var(--sp-3); }
  .text ul { padding-left: var(--sp-6); }
</style>
