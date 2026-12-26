<script lang="ts">
  // Settings (docs/V1-DESIGN.md §2.3): one list, label left, value right, actions on the row, and
  // everything set where it is shown. There is no setup flow: a fresh install starts here from the
  // status bar's cue, so what voice needs comes near the top. A change is confirmed by a toast; an
  // error stays under its row.
  import { coreCall, coreStatus, openUrl, type BareCoreCmd, type CoreStatus } from "../../lib/core";
  import Button from "../../lib/ui/Button.svelte";
  import Choice from "../../lib/ui/Choice.svelte";
  import Form from "../../lib/ui/layout/Form.svelte";
  import RowError from "../../lib/ui/layout/RowError.svelte";
  import Rows from "../../lib/ui/layout/Rows.svelte";
  import Stale from "../../lib/ui/Stale.svelte";
  import Toggle from "../../lib/ui/Toggle.svelte";
  import { notify } from "../../lib/ui/Toasts.svelte";
  import { pollFailure } from "../../lib/ui/errors";
  import { rowErrors } from "../../lib/ui/rowErrors.svelte";
  import { scale, setTextSize, STEPS } from "../../lib/scale.svelte";
  import Buttons from "./Buttons.svelte";
  import Callouts from "./Callouts.svelte";
  import Controllers from "./Controllers.svelte";
  import Elite from "./Elite.svelte";
  import Microphone from "./Microphone.svelte";
  import ProspectorThresholds from "./ProspectorThresholds.svelte";
  import VoiceResponses from "./VoiceResponses.svelte";

  let status = $state<CoreStatus | null>(null);
  const errors = rowErrors();

  /** A status read failed after a good one: the last status stays, with a line saying so. A failed
   * read is null (coreStatus), so the window can't tell a stopped core from one that didn't answer. */
  let statusErr = $state<string | null>(null);
  /** No good status read yet: still waiting for the first, or the reads so far failed. */
  let unread = $state<"checking" | "failed">("checking");
  async function refresh() {
    const s = await coreStatus();
    if (s) {
      status = s;
      statusErr = null;
    } else if (status) statusErr = pollFailure("read the status", "the core did not answer", true);
    else unread = "failed";
  }
  $effect(() => {
    void refresh();
    const t = setInterval(() => void refresh(), 1000);
    return () => clearInterval(t);
  });

  /** Run `cmd` for `row`: `done` in a toast when it took, the core's error under the row when not. */
  async function run(row: string, cmd: BareCoreCmd, done = "") {
    errors.clear(row);
    const r = await coreCall(cmd);
    if (!r.ok) errors.say(row, String(r.error));
    else if (done) notify(done);
    await refresh();
  }

  const SIZES = STEPS.map((s) => ({ value: String(s), label: `${s}%` }));
  async function chooseSize(size: string) {
    errors.clear("size");
    const err = await setTextSize(Number(size));
    if (err) errors.say("size", err);
  }

  const u = $derived(status?.update);
  const busy = $derived(u?.status === "checking" || u?.status === "downloading" || u?.status === "applying");

  function updateLine(): string {
    if (!u) return "—";
    if (u.status === "checking") return "Checking…";
    if (u.status === "downloading") return `Downloading ${u.latest ?? "update"}…`;
    if (u.status === "applying") return `Installing ${u.latest ?? "update"}; astromech will reopen`;
    if (u.status === "error") return u.error ?? "Check failed";
    if (u.ready && u.latest) return `${u.latest} is ready to install`;
    if (u.status === "available" && u.latest) return `${u.latest} is available`;
    return u.last_check ? "Up to date" : "Not checked yet";
  }
</script>

<Form>
  {#if !status}
    <p class="type-body">{unread === "checking" ? "Reading your settings…" : "astromech didn't answer, so settings can't be shown. If this stays, see Diagnostics."}</p>
  {:else}
    {@const s = status}
    <Stale error={statusErr} />
    <!-- First, and not only beside the file: a file astromech can't read puts every setting below at its default. -->
    {#if s.config_note}
      <p class="note type-label"><b>!</b> <span>{s.config_note}</span> <Button onclick={() => run("config", "open_config")}>Open the file</Button></p>
    {/if}

    <h3 class="section">Window and startup</h3>
    <Rows>
      <dt class="type-name">Text size</dt>
      <dd class="bare"><Choice label="Text size" value={String(scale.step)} options={SIZES} onchange={(v) => void chooseSize(v)} /></dd>
      <RowError text={errors.of("size")} />
      <dt class="type-name">Start with Windows</dt>
      <dd class="bare">
        <Toggle
          checked={s.autostart}
          label="Start with Windows"
          onchange={(on) => run("autostart", on ? "autostart_on" : "autostart_off", on ? "astromech starts with Windows." : "astromech no longer starts with Windows.")}
        />
        <span class="type-label">In the tray, waiting for Elite</span>
      </dd>
      <RowError text={errors.of("autostart")} />
    </Rows>

    <h3 class="section">Voice</h3>
    <Rows>
      <Buttons status={s} {refresh} />
      <dt class="type-name">Speech models</dt>
      <dd class:value={s.models_missing && !s.models_progress} class:warn={s.models_missing && !s.models_progress}>
        <span>{s.models_progress ?? (s.models_missing ? "Not downloaded (about 800 MB)" : "Installed")}</span>
        {#if s.models_missing && !s.models_progress}<Button onclick={() => run("models", "download_models")}>Download</Button>{/if}
      </dd>
      <RowError text={errors.of("models")} />
      <dt class="type-name">Listen while Elite runs</dt>
      <dd class="bare">
        <Toggle
          checked={!s.voice_paused}
          label="Listen while Elite runs"
          onchange={(on) => run("voice", on ? "resume_voice" : "pause_voice", on ? "Listening for push-to-talk." : "Voice is paused. Callouts carry on.")}
        />
      </dd>
      <RowError text={errors.of("voice")} />
    </Rows>

    <h3 class="section">Microphone</h3>
    <Microphone />

    <h3 class="section">Elite</h3>
    <Elite />

    <h3 class="section">Controllers</h3>
    <Controllers />

    <h3 class="section">Voice responses</h3>
    <VoiceResponses />

    <h3 class="section">Callouts</h3>
    <Callouts />

    <h3 class="section">Prospector callouts</h3>
    <ProspectorThresholds />

    <h3 class="section">Updates and files</h3>
    <Rows>
      <dt class="type-name">Version</dt>
      <dd>
        <span>{s.version}</span>
        <Button onclick={() => openUrl("https://github.com/brewer-corp/astromech/releases")}>Release notes</Button>
      </dd>
      <dt class="type-name">Updates</dt>
      <dd class="value" class:warn={u?.status === "error"}>
        <span>{updateLine()}</span>
        {#if u?.ready && u.status !== "applying"}
          <Button onclick={() => run("update", "install_update")}>Install and restart</Button>
        {:else}
          <Button disabled={busy} onclick={() => run("update", "check_update")}>Check now</Button>
        {/if}
      </dd>
      {#if u?.apply_error}
        <dd class="fail type-label"><span>The last update didn't install: {u.apply_error}. Try again, or run the setup.exe from the release page.</span></dd>
      {:else if u?.ready}
        <dd class="hint type-label"><span>Installing closes astromech for a few seconds and reopens it. Elite can keep running.</span></dd>
      {/if}
      <RowError text={errors.of("update")} />
      <dt class="type-name">Config file</dt>
      <dd><span class="type-label">{s.config}</span><Button onclick={() => run("config", "open_config")}>Open</Button></dd>
      <RowError text={errors.of("config")} />
      <dt class="type-name">Logs</dt>
      <dd><span class="type-label">{s.log_dir}</span><Button onclick={() => openUrl(s.log_dir)}>Open folder</Button></dd>
    </Rows>
  {/if}
</Form>

<style>
  .note { display: flex; align-items: center; gap: var(--sp-2); margin: 0 0 var(--sp-6); color: var(--accent); font-weight: 500; }
  .note b { font-weight: 600; }
  .note span { min-width: 0; overflow-wrap: anywhere; }
</style>
