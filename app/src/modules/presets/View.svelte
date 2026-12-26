<script lang="ts">
  // Presets (docs/V1-DESIGN.md §2.3): every preset in the Bindings folder and the game's built-in
  // ones, which is active per context (StartPreset), the health check's problems, copies,
  // switching, and astromech's backups with restore.
  import { tip } from "../../lib/ui/tip";
  import Button from "../../lib/ui/Button.svelte";
  import Input from "../../lib/ui/Input.svelte";
  import { when } from "../../lib/logbook";
  import { binds } from "../../lib/store.svelte";
  import { api, CONTEXTS, type Preset } from "../../lib/binds";

  binds.start();
  let sel = $state<string | null>(null);
  let copyName = $state("");
  let msg = $state<string | null>(null);
  let msgErr = $state(false);
  const p = $derived(binds.state?.presets.find((x) => x.path === sel) ?? binds.state?.presets[0]);
  const fileOf = (path: string) => path.split("\\").pop() ?? path;

  async function run(f: () => Promise<unknown>, ok: string) {
    msg = null;
    msgErr = false;
    try {
      await f();
      msg = ok;
      await binds.load();
    } catch (e) {
      msgErr = true;
      msg = String(e);
    }
  }
  const useFor = (x: Preset, i: number) => run(() => api.setActive(x.name, [i]), `${x.name} is now used for ${CONTEXTS[i]}. StartPreset backed up first.`);
  const useAll = (x: Preset) => run(() => api.setActive(x.name, [0, 1, 2, 3]), `${x.name} is now used everywhere. StartPreset backed up first.`);
</script>

<div class="cols">
  <section>
    <h3 class="section" class:current={!!p}>Presets</h3>
    <!-- A table: a preset per row, a context per column (the heads name each cell). -->
    {#if binds.state?.presets.length}
      <div role="table" aria-label="Presets by context">
        <div class="head" role="row">
          <span role="columnheader">Name</span>
          {#each CONTEXTS as c (c)}<span role="columnheader">{c}</span>{/each}
          <span role="columnheader" aria-label="Issues"></span>
        </div>
        {#each binds.state.presets as x (x.path)}
          <div class="row" class:sel={p?.path === x.path} role="row">
            <span class="c" role="rowheader"><button class="name" onclick={() => (sel = x.path)}>{x.name}{#if x.source === "built-in"}<span class="lo"> · built-in</span>{/if}</button></span>
            {#each CONTEXTS as c, i (c)}
              <span class="c" role="cell"><button class="cell" class:on={x.active_for.includes(c)} {@attach tip(`Use ${x.name} for ${c}`)} onclick={() => void useFor(x, i)}>{x.active_for.includes(c) ? "Active" : ""}</button></span>
            {/each}
            <span class="mark" role="cell">{x.problems.length ? `! ${x.problems.length} issue${x.problems.length > 1 ? "s" : ""}` : ""}</span>
          </div>
        {/each}
      </div>
    {:else}
      <p class="lo">{binds.state ? "No presets found. Run Elite once, or set the Bindings folder in Settings." : binds.error ?? "Loading…"}</p>
    {/if}
    <p class="lo">Click a cell to use that preset there (this writes StartPreset, like picking it in the game's Controls menu). Restart Elite, or pick the preset in Options → Controls, for it to take effect.</p>
    {#if msg}<p class="msg" class:err={msgErr} role={msgErr ? "alert" : undefined}>{msg}</p>{/if}
    {#if binds.state && binds.error}<p class="msg err" role="alert">{binds.error}</p>{/if}

    <h3 class="section gap">Backups</h3>
    {#each binds.state?.backups ?? [] as b (b.path)}
      <div class="row b">
        <span class="name">{b.original}</span><span class="lo">{when(b.created)}</span>
        <Button onclick={() => void run(() => api.restore(b.path), `Restored ${b.original} (the current file was backed up first).`)}>Restore</Button>
      </div>
    {:else}
      <p class="lo">No backups yet. astromech makes one before every change, in {binds.state?.bindings_dir ?? "the Bindings folder"}\astromech-backups.</p>
    {/each}
  </section>
  {#if p}
    <aside>
      <div class="lbl">{p.source === "built-in" ? "Built-in preset" : "Your preset"}</div>
      <h2>{p.name}</h2>
      <p>{p.active_for.length ? `Active for ${p.active_for.join(", ").toLowerCase()}.` : "Not active anywhere."}</p>
      <div class="k">Health</div>
      {#each p.problems as pr (pr)}<p class="warn">! {pr}</p>{:else}<p>No problems found.</p>{/each}
      <div class="k">Devices</div>
      <p>{p.devices.join(", ") || "Keyboard and mouse only"}</p>
      <div class="k">Files</div>
      {#each p.files as f (f.path)}<p class:lo={f.path !== p.path}>{f.file_name}{f.path === p.path ? " (used by the game)" : ""}<span class="lo"> · {when(f.modified)}</span></p>{/each}
      <Button class="act" onclick={() => void binds.show(p.path).then(() => (location.hash = "#/keybinds"))}>Open in all keybinds</Button>
      <Button class="act" onclick={() => void useAll(p)}>Use everywhere</Button>
      <div class="k">Make a copy</div>
      <div class="copy">
        <Input class="grow" bind:value={copyName} aria-label="Name of the copy" placeholder="{p.name} copy" maxlength={40} />
        <Button onclick={() => void run(() => api.copy(p.path, copyName || `${p.name} copy`), `Copied to ${copyName || `${p.name} copy`}.`)}>Copy</Button>
      </div>
      <p class="lo">{fileOf(p.path)}</p>
    </aside>
  {/if}
</div>

<style>
  button { all: unset; cursor: pointer; box-sizing: border-box; }
  .cols { display: grid; grid-template-columns: minmax(0, 1fr) 23.75rem; gap: 1.75rem; padding-top: 1.125rem; }
  h3 { margin: 0 0 0.625rem; }
  h3.gap { margin-top: 2.125rem; }
  .head, .row { display: grid; grid-template-columns: 1fr repeat(4, 7.5rem) 8.125rem; gap: var(--gap); align-items: center; }
  .head { color: var(--label-grey); font-size: var(--fs-s); padding: 0 0 0.375rem; }
  .head span:not(:first-child) { padding-left: var(--sp-3); }
  .row { min-height: var(--row); margin-bottom: var(--gap); }
  /* A cell's wrapper is there for its role only: the button is the grid item. */
  .c { display: contents; }
  .row.b { grid-template-columns: 1fr 13.75rem 7.5rem; }
  .name { height: var(--row); display: flex; align-items: center; color: var(--options-grey); }
  /* Raised, without moving the name: the raise reaches past its left edge. */
  .row.sel .name { color: var(--text-hi); background: var(--surface-hi); box-shadow: calc(-1 * var(--sp-2)) 0 0 var(--surface-hi); }
  .cell { height: var(--row); display: flex; align-items: center; padding: 0 var(--sp-3); background: var(--cell-empty); color: var(--options-grey); font-weight: 500; }
  .cell.on { background: var(--cell); }
  .cell:hover { background: var(--cell-hover); }
  .mark { color: var(--accent); font-size: var(--fs-s); font-weight: 600; padding-left: 0.625rem; }
  .lo { color: var(--label-grey); }
  p.lo { color: var(--prose); }
  .msg, .warn { color: var(--accent); font-weight: 500; }
  .msg.err { color: var(--alarm); }
  .msg.err::before { content: "! "; font-weight: 600; }
  p { line-height: 1.45; }
  aside { padding: var(--sp-1) 0 1.25rem 1.75rem; border-left: 1px solid var(--line); }
  .lbl { color: var(--label-grey); font-size: var(--fs-s); }
  h2 { margin: 0.375rem 0 var(--sp-3); color: var(--text-hi); font-weight: 500; font-size: var(--fs-xl); }
  aside p { margin: 0 0 var(--sp-2); }
  .k { color: var(--label-grey); font-size: var(--fs-s); margin: 1.125rem 0 var(--sp-1); }
  aside > :global(.act) { display: flex; width: fit-content; margin: var(--sp-1) 0 0 calc(-1 * var(--sp-2)); }
  .copy { display: flex; gap: var(--sp-4); align-items: center; }
  .copy > :global(.grow) { flex: 1; }
  @container win (max-width: 75rem) {
    .cols { grid-template-columns: minmax(0, 1fr) 16.25rem; gap: 1.25rem; }
    .head, .row { grid-template-columns: minmax(0, 1fr) repeat(4, 4rem) 6.25rem; }
    .row.b { grid-template-columns: minmax(0, 1fr) 7.5rem 6.25rem; }
    aside { padding-left: 1.125rem; }
  }
</style>
