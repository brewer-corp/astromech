<script lang="ts">
  // Journal-fed trader grids: the in-game inventory is a flat list with no grades. Where to
  // find raw sites and the systems a material's source needs are Places finders: this page
  // links into them with the site kind or faction state filled in (decision astromech-g8d5, item 5).
  // On foot is a kind beside them: the ShipLocker and Backpack by the game's categories, with
  // what a bartender gives (moved whole from the On foot page, astromech-5a01).
  // What the active loadouts need is marked on the grids themselves (lib/activeQuests.svelte.ts): a
  // tile still short is in Plan with the count to hold, each kind says how many are short, and the
  // drawer says how to get the rest. There is no separate list of it.
  import { pollFailure } from "../../lib/ui/errors";
  import Choice from "../../lib/ui/Choice.svelte";
  import { hashParam, pageHash } from "../../lib/hashstate";
  import Stale from "../../lib/ui/Stale.svelte";
  import { loadMaterials, type Cell, type Inventory } from "../../lib/materials";
  import { when } from "../../lib/logbook";
  import { factionRoute, siteRoute, traderRoute } from "../../lib/places";
  import { useQuests } from "../../lib/activeQuests.svelte";
  import type { Trade } from "../../lib/engineering";
  import { overCap, traderOf, usedBy, wantedMaterials, type Wanted } from "../../lib/quests";
  import { SITE_KINDS } from "../../lib/sites";
  import ExtLinks from "../../lib/ui/ExtLinks.svelte";
  import SystemChip from "../../lib/ui/SystemChip.svelte";
  import Board from "../../lib/ui/layout/Board.svelte";
  import Tiles from "../../lib/ui/layout/Tiles.svelte";
  import { cutTip, tip } from "../../lib/ui/tip";
  import { CATEGORIES, loadOdyssey, type ItemLine, type OdysseyView } from "../../lib/odyssey";

  /** Between the raw-site links (a literal space at a tag edge would be trimmed). */
  const SEP = ", ";
  let inv = $state<Inventory | null>(null);
  let failed = $state<string | null>(null);
  let foot = $state<OdysseyView | null>(null);
  let footFailed = $state<string | null>(null);
  let heldOnly = $state(true);
  /** An on-foot item's selection: its id after this, so it never meets a material's id. */
  const FOOT = "onfoot/";
  // A material opens at #/materials/<id> (Find or plot links there), an on-foot item at
  // #/materials/onfoot/<id>, and a kind at #/materials?kind=encoded, so back and reload keep them.
  const readSel = () => {
    const m = /^#\/materials\/([^?]+)/.exec(location.hash);
    if (!m?.[1]) return null;
    try {
      return decodeURIComponent(m[1]);
    } catch {
      return null; // a mangled link opens the page with nothing selected
    }
  };
  let selId = $state<string | null>(readSel());
  let wantKind = $state(hashParam("kind"));
  /** Only what the active loadouts need. */
  let neededOnly = $state(hashParam("needed") !== null);

  const { quests, own } = useQuests();
  if (own) $effect(() => quests.start());
  const wanted = $derived(wantedMaterials(quests.combined));
  /** What the active loadouts want of a material while there is less of it than that. */
  const shortOf = (c: Pick<Cell, "id" | "count">): Wanted | null => {
    const w = wanted.get(c.id);
    return w && c.count < w.until ? w : null;
  };
  const cellsOf = (kd: Inventory["kinds"][number]) => kd.groups.flatMap((g) => g.cells);
  const filtered = $derived(neededOnly && wanted.size > 0);

  const kinds = $derived([
    ...(inv?.kinds.map((k) => {
      const n = cellsOf(k).filter(shortOf).length;
      return { value: k.id, label: n ? `${k.title} ${n}` : k.title, ...(n && { ariaLabel: `${k.title}, ${n} short`, tip: `${n} ${n === 1 ? "material" : "materials"} still short for the active loadouts` }) };
    }) ?? []),
    ...(inv && inv.other.length ? [{ value: "other", label: "Other" }] : []),
    { value: "onfoot", label: "On foot" },
  ]);
  // The selected material's kind, else the one the link asks for, else Raw.
  const selKind = $derived.by(() => {
    const id = selId;
    if (id?.startsWith(FOOT)) return "onfoot";
    if (!inv || !id) return undefined;
    if (inv.other.some((c) => c.id === id)) return "other";
    return inv.kinds.find((kd) => kd.groups.some((g) => g.cells.some((c) => c.id === id)))?.id;
  });
  // With only the needed ones shown, the first kind that has any: the loadout may need none of Raw.
  const firstKind = $derived((filtered && inv?.kinds.find((k) => cellsOf(k).some((c) => wanted.has(c.id)))?.id) || "raw");
  const kindId = $derived(selKind ?? (kinds.some((k) => k.value === wantKind) || wantKind === "onfoot" ? wantKind! : firstKind));
  const kind = $derived(inv?.kinds.find((k) => k.id === kindId) ?? inv?.kinds[0]);
  /** The rows shown. */
  const groups = $derived(kind?.groups.filter((g) => !filtered || g.cells.some((c) => wanted.has(c.id))) ?? []);
  const sel = $derived(
    kindId === "onfoot"
      ? undefined
      : kindId === "other"
      ? inv?.other.find((c) => c.id === selId)
      : kind?.groups.flatMap((g) => g.cells).find((c) => c.id === selId),
  );

  $effect(() => {
    const onHash = () => {
      selId = readSel();
      wantKind = hashParam("kind");
      neededOnly = hashParam("needed") !== null;
    };
    window.addEventListener("hashchange", onHash);
    return () => window.removeEventListener("hashchange", onHash);
  });

  $effect(() => {
    const load = () =>
      loadMaterials()
        .then((v) => {
          inv = v;
          failed = null;
        })
        .catch((e: unknown) => (failed = pollFailure("read the materials", e, inv !== null)));
    void load();
    // 1 s poll + recompute keeps journal changes on screen within 2 s (astromech-txzq).
    const t = setInterval(() => void load(), 1000);
    return () => clearInterval(t);
  });

  // The ShipLocker is read only while On foot is chosen, every 2 s as the On foot page did.
  const onFoot = $derived(kindId === "onfoot");
  $effect(() => {
    if (!onFoot) return;
    const load = () =>
      loadOdyssey()
        .then((v) => {
          foot = v;
          footFailed = null;
        })
        .catch((e: unknown) => (footFailed = pollFailure("read the inventory", e, foot !== null)));
    void load();
    const t = setInterval(() => void load(), 2000);
    return () => clearInterval(t);
  });
  const heldOf = (i: ItemLine) => i.locker + i.backpack;
  const sections = $derived(
    CATEGORIES.map((c) => ({
      ...c,
      items: (foot?.items ?? []).filter((i) => i.category === c.value && (!heldOnly || heldOf(i) + i.mission > 0)),
    })).filter((c) => c.items.length),
  );
  const footHeld = $derived((foot?.items ?? []).reduce((n, i) => n + heldOf(i), 0));
  const footWorth = $derived((foot?.items ?? []).reduce((n, i) => n + (i.value ?? 0) * heldOf(i), 0));
  const footSel = $derived.by(() => {
    const id = selId;
    return id?.startsWith(FOOT) ? foot?.items.find((i) => i.id === id.slice(FOOT.length)) : undefined;
  });
  const catLabel = (c: string) => CATEGORIES.find((k) => k.value === c)?.label ?? c;
  /** What the Barter line means, in its Tip. */
  const BARTER = "What one is worth traded at a bartender (assets only)";

  // DESIGN.md's material tile: a 2 px Mark Off track along the bottom edge fills Prose Grey with
  // count / cap, Orange Lit at the cap. A tile with none has no track.
  function track(c: Cell) {
    const p = c.capacity > 0 ? Math.min(1, c.count / c.capacity) : 0;
    // A few units of a 300-cap is otherwise a 1px sliver; keep a readable min fill while held.
    const vis = c.count > 0 ? Math.max(p, 0.04) : 0;
    const ink = p >= 1 ? "var(--orange-lit)" : "var(--prose)";
    return `${ink} ${vis * 100}%, var(--mark-off) ${vis * 100}%`;
  }

  const pickFoot = (id: string) => (location.hash = `#/materials/${FOOT}${encodeURIComponent(id)}`);
  const needed = $derived(neededOnly ? "1" : null);
  function pick(id: string) {
    location.hash = pageHash(`materials/${encodeURIComponent(id)}`, { needed });
  }
  /** The kind for the address: Raw goes without saying, except where the page would open on another. */
  const kindParam = (k: string, only: boolean) => (k === "raw" && !only ? null : k);
  const chooseKind = (k: string) => (location.hash = pageHash("materials", { kind: kindParam(k, neededOnly), needed }));
  const showNeeded = (on: boolean) => (location.hash = pageHash(selId ? `materials/${encodeURIComponent(selId)}` : "materials", { kind: selId ? null : kindParam(kindId, on), needed: on ? "1" : null }));
  /** Closing the drawer stays on the kind. */
  const close = () => chooseKind(kindId);

  /** Each grade's storage cap, the same for every material of that grade, so the column head
   * states it once ("Grade 1 · max 300", DESIGN.md Material tile). */
  const caps = $derived(new Map(kind?.groups.flatMap((g) => g.cells).map((c) => [c.grade, c.capacity]) ?? []));
  /** What a screen reader says for a tile: its name first, then how many of how many. */
  const said = (c: Cell) => {
    const w = shortOf(c);
    return `${c.name}, ${c.count} of ${c.capacity}${w ? `, ${w.until} needed` : ""}${w && overCap(w) ? ", more than fits at once" : ""}`;
  };
  const gained = (ts: Trade[]) => ts.reduce((n, t) => n + t.get, 0);
</script>

<!-- DESIGN.md Board with its drawer: the grid of grades and categories, and the selected material. -->
<Board panel={sel || footSel ? about : null} selected={sel?.id ?? footSel?.id} onclose={close}>
  <div class="find">
    <div class="query">
      <div class="bar">
        <Choice label="Kind" options={kinds} value={kindId} onchange={chooseKind} />
        {#if onFoot}
          <Choice
            class="tog"
            label="Which items"
            value={heldOnly ? "held" : "all"}
            options={[{ value: "all", label: "All items" }, { value: "held", label: "Held only" }]}
            onchange={(v) => (heldOnly = v === "held")}
          />
        {:else if wanted.size && kindId !== "other"}
          <Choice
            label="Which materials"
            value={neededOnly ? "needed" : "all"}
            options={[{ value: "all", label: "All materials" }, { value: "needed", label: "Needed by loadouts" }]}
            onchange={(v) => showNeeded(v === "needed")}
          />
        {/if}
        <p class="type-label">
          {#if onFoot}
            {#if foot}
              {footHeld.toLocaleString()} held · a bartender pays {footWorth.toLocaleString()} CR for them · {foot.source}{foot.locker_ts ? ` · ${when(foot.locker_ts)}` : " · not written yet (log in on foot once)"}
            {:else}
              {footFailed ?? "Reading the ShipLocker…"}
            {/if}
          {:else if inv}
            {kindId === "other" ? "Guardian, Thargoid and anything the journal named that is not on a trader." : (kind?.trader ?? "")}
            {#if kindId !== "other" && kind}
              · {kind.held.toLocaleString()} / {kind.capacity.toLocaleString()}
            {/if}
            · {inv.source}{inv.snapshot_ts ? ` ${when(inv.snapshot_ts)}` : ""}
          {:else}
            {failed ?? "Reading the journal…"}
          {/if}
        </p>
      </div>
      <Stale error={onFoot ? (foot ? footFailed : null) : inv ? failed : null} />
      {#if !onFoot}<Stale error={quests.failed ?? quests.stale} />{/if}
      {#if kindId === "manufactured" && inv?.here}
        <p class="type-label here">
          <SystemChip name={inv.here.system} />{inv.here.line.startsWith(inv.here.system) ? inv.here.line.slice(inv.here.system.length) : ` · ${inv.here.line}`} <ExtLinks system={inv.here.system} />
        </p>
      {/if}
    </div>

    <div class="out">
      {#if onFoot}
        <!-- Until the ShipLocker is read, nothing: the line above says it is reading or why it failed. -->
        {#if foot}
        {#each sections as c (c.value)}
          <h3 class="section sec" class:current={footSel?.category === c.value}>{c.label}</h3>
          <Tiles label={c.label}>
            {#each c.items as i (i.id)}
              <button class="cell" class:sel={footSel?.id === i.id} class:empty={heldOf(i) === 0} aria-label={`${i.name}, ${heldOf(i)} held`} onclick={() => pickFoot(i.id)} {@attach cutTip(i.name, ".n")}>
                <span class="type-value-xl q">{heldOf(i)}</span>
                <span class="type-label n">{i.name}</span>
                {#if i.mission}<span class="type-meta mark">{i.mission} mission</span>{/if}
              </button>
            {/each}
          </Tiles>
        {:else}
          <p class="type-label">Nothing held here.</p>
        {/each}
        <p class="type-meta foot" {@attach tip(`${foot.data_uncertain.length} values are unsure or blank on the wiki`)}>Game data: {foot.data_source}, {foot.data_date}</p>
        {/if}
      {:else if kindId === "other" && inv}
        <Tiles label="Other materials">
          {#each inv.other as c (c.id)}
            <!-- Off-trader caps differ by material, so each tile's corner mark states its own. -->
            <button class="cell" class:sel={selId === c.id} class:empty={c.count === 0} style:--track={track(c)} aria-label={said(c)} onclick={() => pick(c.id)} {@attach cutTip(c.name, ".n")}>
              <span class="type-value-xl q">{c.count}</span>
              <span class="type-label n">{c.name}</span>
              <span class="type-meta mark">max {c.capacity}</span>
            </button>
          {:else}
            <p class="type-label">No off-trader materials in the journal.</p>
          {/each}
        </Tiles>
      {:else if kind}
        {#if groups.length}
        <Tiles cols={kind.grades.length} heads label={kind.title}>
          <div class="corner"></div>
          {#each kind.grades as g (g)}
            <div class="gh type-label">Grade {g}{#if caps.has(g)}{` · max ${caps.get(g)}`}{/if}</div>
          {/each}
          {#each groups as g (g.name)}
            <div class="rowhead type-label">{g.name}</div>
            {#each g.cells as c (c.id)}
              {@const w = shortOf(c)}
              {#if filtered && !wanted.has(c.id)}
                <span class="gone"></span>
              {:else}
                <button class="cell" class:sel={selId === c.id} class:empty={c.count === 0} class:short={w} style:--track={track(c)} aria-label={said(c)} onclick={() => pick(c.id)} {@attach cutTip(c.name, ".n")}>
                  <span><span class="type-value-xl q">{c.count}</span>{#if w}<span class="type-value-l planned until">/ {w.until}</span>{:else if wanted.has(c.id)}<span class="type-label until">/ {wanted.get(c.id)!.until}</span>{/if}</span>
                  <span class="type-label n">{c.name}</span>
                  {#if w && overCap(w)}
                    <span class="type-meta mark over" {@attach tip(w.line?.over_cap ? "The loadouts need more than you can store at once: engineer in batches" : `More than the ${c.capacity} cap with what you hold: collect and trade in batches`)}><b>!</b> over cap</span>
                  {:else if w?.ready.length}
                    <span class="type-meta mark planned" {@attach tip(`Trade for ${gained(w.ready)} with what you hold`)}>+{gained(w.ready)} trade</span>
                  {/if}
                </button>
              {/if}
            {/each}
          {/each}
        </Tiles>
        {:else}
          <p class="type-label">The active loadouts need no {kind.title.toLowerCase()} materials.</p>
        {/if}
        {#if kindId === "manufactured" && inv?.farm && inv.farm.length}
          <ul class="farm">
            {#each inv.farm as f (f.id)}
              <li>
                <button class="type-name" class:on={selId === f.id} onclick={() => pick(f.id)}>{f.name}</button>
                <span class="type-figures fq">{f.count}<span class="type-unit">of {f.capacity}</span></span>
                <span class="type-label">{f.summary}</span>
              </li>
            {/each}
          </ul>
        {/if}
        {#if kindId === "raw"}
          <p class="sites type-label">
            Raw sites near you:
            {#each SITE_KINDS as k, i (k.id)}{#if i}<span aria-hidden="true">{SEP}</span>{/if}<a href="#/{siteRoute(k.id)}">{k.label}</a>{/each}
          </p>
        {/if}
      {/if}
    </div>
  </div>

</Board>

{#snippet about()}
  <div class="about">
    {#if footSel}
      <h3 class="type-title">{footSel.name}</h3>
      <p class="type-label">On foot · {catLabel(footSel.category)}</p>
      <p class="qty"><span class="type-value-xl main">{heldOf(footSel)}</span><span class="type-unit">held</span></p>
      <dl class="lines">
        <dt class="type-label">Ship locker</dt><dd>{footSel.locker}</dd>
        <dt class="type-label">Backpack</dt><dd>{footSel.backpack}</dd>
        <dt class="type-label" {@attach tip("Mission items go back when the mission ends and don't count towards blueprints")}>Mission</dt><dd>{footSel.mission}</dd>
        {#if footSel.barter != null}<dt class="type-label" {@attach tip(BARTER)}>Barter</dt><dd>{footSel.barter}</dd>{/if}
        {#if footSel.value != null}<dt class="type-label">A bartender pays</dt><dd>{footSel.value.toLocaleString()} CR</dd>{:else if footSel.category !== "consumables"}<dt class="type-label">A bartender pays</dt><dd>?</dd>{/if}
      </dl>
    {:else if sel}
      <h3 class="type-title">{sel.name}</h3>
      <p class="type-label">{sel.kind === "raw" ? "Raw" : sel.kind === "encoded" ? "Encoded" : "Manufactured"} · grade {sel.grade} · {sel.group} · {sel.rarity}</p>
      {@const w = wanted.get(sel.id)}
      <p class="qty"><span class="type-value-xl main">{sel.count}</span><span class="type-unit">of {sel.capacity} held</span></p>
      {#if w}{@render need(sel, w)}{/if}
      {@const sources = sel.sources?.length ? sel.sources : (w?.farm?.sources ?? [])}
      {#if sources.length}
        {#each sources as s, i (i)}
          <p>{s.summary}</p>
          <p class="type-label">{s.hint}</p>
        {/each}
      {/if}
      <p class="type-label">{sel.trader ? "Shown on the matching material trader." : "Not traded at material traders."}</p>
      {@const lookup = sources.find((s) => s.query)?.query}
      {#if lookup}<p><a class="link" href="#/{factionRoute(lookup)}">Find the nearest systems</a></p>{/if}
    {/if}
  </div>
{/snippet}

<!-- What the active loadouts want of the material, and how to come by it: DESIGN.md's drawer, planned
     amounts in Plan. -->
{#snippet need(c: Cell, w: Wanted)}
  <div class="need">
    <p><span class="type-value-l planned">{w.until}</span><span class="type-unit">{w.line ? "needed" : "to hold, for trades"}{c.count >= w.until ? ", all held" : ` · ${w.until - c.count} short`}</span></p>
    {#if w.line?.over_cap}<p><b class="warn">!</b> The loadouts need more than you can store at once: engineer in batches.</p>{/if}
    {#each w.ready as t, i (i)}
      <p>Trade {t.give} {t.give_name} for {t.get}. <a class="link" href="#/{traderRoute(traderOf(t))}">{t.trader}</a></p>
    {/each}
    {#each w.later as t, i (i)}
      {#if t.give_id !== c.id}<p>Collect {t.give} <a class="link" href="#/materials/{encodeURIComponent(t.give_id)}">{t.give_name}</a>, then trade for {t.get}.</p>{/if}
    {/each}
    {#if w.farm && (w.farm.then?.length || w.farm.collect !== w.until - c.count)}
      <p>Collect <span class="planned">{w.farm.collect}</span>{w.farm.then?.length ? ", then trade:" : " more."}</p>
      {#each w.farm.then ?? [] as t, i (i)}
        <p class="planned">{t.give} → {t.get} {t.get_name}</p>
      {/each}
    {/if}
    {#if w.farm?.over_cap}
      <p><b class="warn">!</b> That is more than the {w.farm.capacity} cap with what you hold: do it in batches.</p>
    {/if}
    {#each usedBy(quests.combined, c.id) as u (u.ship)}
      <p class="type-label"><a class="link" href="#/engineering/{u.ship}?build={encodeURIComponent(quests.active.find((a) => a.shipId === u.ship)?.build.id ?? "")}">{quests.shipName(u.ship)}</a>: {u.jobs.join(", ")}</p>
    {/each}
  </div>
{/snippet}

<style>
  button { all: unset; cursor: pointer; box-sizing: border-box; }
  .find { min-width: 0; }
  /* The kind is a choice on the page, not a third level of pages (DESIGN.md The Two Levels Rule). */
  .query { display: flex; flex-direction: column; gap: var(--sp-3); }
  .query p { margin: 0; }
  .bar { display: flex; flex-wrap: wrap; align-items: center; gap: var(--sp-2) var(--sp-4); }
  .here { color: var(--prose); }
  .out { padding: var(--sp-6) 0 0; min-width: 0; }
  .farm { list-style: none; margin: var(--sp-6) 0 0; padding: 0; display: flex; flex-direction: column; }
  .farm li { display: grid; grid-template-columns: minmax(9.375rem, 13.125rem) 5.625rem minmax(0, var(--measure)); gap: var(--sp-2) var(--sp-4); align-items: baseline; padding: var(--sp-3) var(--sp-2); border-bottom: 1px solid var(--line); }
  .farm button:hover { color: var(--orange-lit); }
  .farm .on { color: var(--text-hi); }
  .fq { text-align: right; }
  .gh, .rowhead, .corner { min-height: 2.5rem; display: flex; align-items: center; }
  .gh { padding: 0 var(--sp-3); }
  .rowhead { padding: 0 var(--sp-3) 0 0; }
  /* DESIGN.md Material tile: an 80 px tile in a 1 px Seam outline on Void, the count in Value XL
     (Options Grey) top left, the name below in Label size and Prose Grey, at most one Meta corner
     mark top right, and the 2 px track along the bottom edge. None held is all Grey Dim; the
     selected one, which the drawer explains, is Hull Raised with its count and name White. */
  .cell { position: relative; display: grid; grid-template-rows: auto 1fr; height: var(--tile); padding: var(--sp-2) var(--sp-3); text-align: left; background: linear-gradient(90deg, var(--track)) bottom / 100% 2px no-repeat, var(--bg); outline: 1px solid var(--line); outline-offset: -1px; }
  /* Two lines at most, up from the bottom edge, and a little past the padding on the right: at 875 px every
     name but the longest (Exceptional Scrambled Emission Data) is whole, and its Tip and the drawer have that one. */
  .n { align-self: end; color: var(--prose); overflow: hidden; display: -webkit-box; -webkit-box-orient: vertical; -webkit-line-clamp: 2; line-clamp: 2; line-height: 1.2; margin-right: calc(-1 * var(--sp-2)); }
  .q { line-height: 1; }
  .mark { position: absolute; top: 0.625rem; right: var(--sp-3); }
  .cell:hover { background-color: var(--row-hover); }
  .cell.empty :is(.n, .q, .mark:not(.planned, .over)) { color: var(--grey-dim); }
  /* DESIGN.md Material tile, wanted by a loadout: the Plan Border outline and the Plan Soft wash until
     enough is held, at none held too. */
  .cell.short { background-image: linear-gradient(90deg, var(--track)), linear-gradient(var(--plan-soft), var(--plan-soft)); background-size: 100% 2px, 100% 100%; background-position: bottom, center; background-repeat: no-repeat; outline-color: var(--plan-border); }
  .cell.short.empty .n { color: var(--prose); }
  .until { margin-left: var(--sp-1); }
  .over, .warn { color: var(--accent); }
  /* The Seam outline must not hide the focus ring (review astromech-hdht). */
  .cell:focus-visible { outline: 1px solid var(--accent); outline-offset: 2px; }
  .cell.sel, .cell.sel:hover { background-color: var(--surface-hi); }
  .cell.sel :is(.n, .q) { color: var(--text-hi); }
  /* DESIGN.md Inspector drawer: the title in white, the key value in Value XL, Orange Lit. */
  .about h3 { margin: 0 0 var(--sp-1); }
  .about p { margin: 0 0 var(--sp-2); }
  .about .qty { margin: var(--sp-4) 0; }
  .need { margin: 0 0 var(--sp-4); padding: var(--sp-3) 0; border-block: 1px solid var(--line); }
  .need p:last-child { margin: 0; }
  .sites { margin: var(--sp-6) 0 0; }
  /* On foot: a section per ShipLocker category, then the game data's date. */
  .sec { margin: var(--sp-6) 0 var(--sp-3); }
  .sec:first-child { margin-top: 0; }
  .foot { margin: var(--sp-6) 0 0; }
  .bar > :global(.tog) { margin-left: auto; }
  .lines { display: grid; grid-template-columns: auto auto; justify-content: start; align-items: baseline; gap: var(--sp-2) var(--sp-6); margin: 0 0 var(--sp-4); }
  .lines dd { margin: 0; text-align: right; }
  /* Links to somewhere else (DESIGN.md Buttons → Links). */
  .sites a, .link { color: var(--accent); text-decoration: underline 1px var(--orange-mid); text-underline-offset: 3px; }
  .sites a:hover, .link:hover { color: var(--orange-lit); }
</style>
