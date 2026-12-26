<script lang="ts">
  // Settings → Elite: where the game keeps its keybindings and journals (core setup.rs
  // `find_elite`), each of which can be pointed elsewhere, and whether the active preset gives
  // voice what it needs: a keyboard key for every action it presses. "Bind a key" is All
  // keybinds' own press-to-bind dialog.
  import { coreCall, type Found } from "../../lib/core";
  import { api, type Row } from "../../lib/binds";
  import { binds } from "../../lib/store.svelte";
  import BindDialog from "../../lib/ui/BindDialog.svelte";
  import Button from "../../lib/ui/Button.svelte";
  import Input from "../../lib/ui/Input.svelte";
  import RowError from "../../lib/ui/layout/RowError.svelte";
  import Rows from "../../lib/ui/layout/Rows.svelte";
  import { rowErrors } from "../../lib/ui/rowErrors.svelte";
  import { notify } from "../../lib/ui/Toasts.svelte";

  type Folder = "bindings_dir" | "journal_dir";
  const NAMES: Record<Folder, string> = { bindings_dir: "Bindings folder", journal_dir: "Journal folder" };

  let found = $state<Found | null>(null);
  /** What is in each box; `found` has what is saved. */
  let typed = $state<Record<Folder, string>>({ bindings_dir: "", journal_dir: "" });
  let busy = $state(false);
  let listed = $state(false);
  let bind = $state<{ row: Row; slot: string } | null>(null);
  const errors = rowErrors();

  const edited = (f: Folder) => found !== null && typed[f].trim() !== (found[f] ?? "");

  /** Ask the core where the folders are. `saved` is the one just saved and what was sent for it: its
   * box takes the core's answer (for an emptied box, Elite's usual folder). */
  async function find(saved?: { folder: Folder; text: string }) {
    const r = await coreCall("find_elite");
    if (!r.ok) {
      errors.say("install", String(r.error));
      return;
    }
    errors.clear("install");
    // A box being edited keeps what is typed in it.
    const kept = (f: Folder) => edited(f) && !(f === saved?.folder && typed[f].trim() === saved.text);
    const keep = { bindings_dir: kept("bindings_dir"), journal_dir: kept("journal_dir") };
    found = r.found;
    for (const f of ["bindings_dir", "journal_dir"] as const) if (!keep[f]) typed[f] = r.found[f] ?? "";
  }
  $effect(() => {
    void find();
    // Read afresh: the game may have saved another preset since the window last looked.
    void binds.load();
  });

  /** Look again for the folders, and read the presets in them again. */
  async function again(saved?: { folder: Folder; text: string }) {
    busy = true;
    await api.reset().catch(() => undefined);
    await Promise.all([find(saved), binds.load()]);
    busy = false;
  }

  async function save(f: Folder) {
    busy = true;
    errors.clear(f);
    const text = typed[f].trim();
    const r = await coreCall("set_folders", { [f]: text });
    busy = false;
    if (!r.ok) {
      errors.say(f, String(r.error));
      return;
    }
    notify(`${NAMES[f]} saved.`);
    await again({ folder: f, text });
  }

  const bad = $derived(binds.rows.filter((r) => r.issues.some((i) => i.level === "error")));
  const keyless = $derived(bad.filter((r) => r.issues.some((i) => i.code === "no_keyboard")));
  const check = $derived.by(() => {
    if (binds.error) return binds.error;
    if (!binds.state) return "Reading your presets…";
    if (!binds.view) return "No preset found to check";
    if (!bad.length) return `${binds.view.name}: no problems`;
    return `${binds.view.name}: ${bad.length} ${bad.length === 1 ? "action needs" : "actions need"} fixing`;
  });
</script>

{#snippet folder(f: Folder, there: boolean)}
  <dt class="type-name"><label for={f}>{NAMES[f]}</label></dt>
  <dd class="bare">
    <Input class="grow" id={f} bind:value={typed[f]} disabled={!found} placeholder="Elite's usual folder" autocomplete="off" spellcheck="false" onkeydown={(e) => e.key === "Enter" && edited(f) && !busy && void save(f)}>
      {#snippet end()}
        {#if edited(f)}
          <Button disabled={busy} onclick={() => save(f)} aria-label="Save {NAMES[f].toLowerCase()}">Save</Button>
        {:else if found}
          <span class="there" class:missing={!there}>{#if !there}<b>!</b>{/if} {there ? "Found" : "Not found"}</span>
        {/if}
      {/snippet}
    </Input>
  </dd>
  <RowError text={errors.of(f)} />
{/snippet}

<Rows>
  {@render folder("bindings_dir", !!found?.bindings_found)}
  {@render folder("journal_dir", !!found?.journal_found)}
  {#if found && !(found.bindings_found && found.journal_found)}
    <dd class="hint type-label"><span>Elite makes both the first time it runs on this Windows account. Run it once and check again, or put in where they are.</span></dd>
  {/if}
  <dt class="type-name">Game install</dt>
  <dd class="value">
    <span class="type-label">{found ? (found.install ? `${found.install}${found.install_source ? ` · ${found.install_source}` : ""}` : "Not found") : "—"}</span>
    <Button disabled={busy} onclick={() => again()}>Check again</Button>
  </dd>
  {#if found && !found.install}
    <dd class="hint type-label"><span>Only Elite's built-in presets need it. Your own work without it.</span></dd>
  {/if}
  <RowError text={errors.of("install")} />
  <dt class="type-name">Keybindings</dt>
  <dd class:value={bad.length > 0} class:warn={!!binds.error || (!!binds.state && !binds.view) || keyless.length > 0}>
    <span>{check}</span>
    {#if bad.length}<Button aria-expanded={listed} onclick={() => (listed = !listed)}>{listed ? "Hide" : "Show"}</Button>{/if}
  </dd>
  {#if listed}
    {#each bad as r (r.id)}
      {@const issue = r.issues.find((i) => i.level === "error")}
      <dt class="type-label">{r.name}</dt>
      <dd class:value={issue?.code === "no_keyboard"}>
        <span class="type-label">{issue?.text}</span>
        {#if issue?.code === "no_keyboard"}
          <Button onclick={() => (bind = { row: r, slot: r.slots.find((x) => !x.device)?.slot ?? "Secondary" })} aria-label="Bind a key to {r.name}">Bind a key</Button>
        {/if}
      </dd>
    {/each}
  {/if}
</Rows>

{#if bind}
  <BindDialog row={bind.row} slot={bind.slot} onclose={() => { bind = null; void binds.load(); }} />
{/if}

<style>
  .there { color: var(--label-grey); }
  .there.missing { color: var(--accent); font-weight: 500; }
  .there b { font-weight: 600; }
</style>
