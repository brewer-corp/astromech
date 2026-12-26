<script lang="ts">
  // Now's Active Quests (DESIGN.md Page layouts, Board): what the commander set out to do and hasn't
  // finished, one line an objective, each with the one press that gets on with it. A quest is the route
  // followed, or a ship's active loadout. The lines name what and how many; the amounts, trades and
  // sources are the pages' they lead to. A line goes when the journal says it is done.
  import { useQuests } from "../../lib/activeQuests.svelte";
  import { jumps } from "../../lib/galaxy";
  import { pageHash } from "../../lib/hashstate";
  import { questOf, type Quest } from "../../lib/quests";
  import { failedNote, followedNote, routeLeft, type FollowNote, type Waypoint } from "../../lib/route";
  import Button from "../../lib/ui/Button.svelte";
  import FollowNoteLine from "../../lib/ui/FollowNote.svelte";
  import Glyph from "../../lib/ui/Glyph.svelte";
  import Meter from "../../lib/ui/Meter.svelte";
  import ShipIcon from "../../lib/ui/ShipIcon.svelte";
  import Stale from "../../lib/ui/Stale.svelte";
  import { tip } from "../../lib/ui/tip";
  import { useFollow } from "../route/follow.svelte";

  const { quests, own } = useQuests();
  if (own) $effect(() => quests.start());
  const { follow, own: ownFollow } = useFollow();
  if (ownFollow) $effect(() => follow.start());

  const route = $derived(follow.view?.route ?? null);
  const going = $derived(route && route.next < route.waypoints.length ? route : null);
  const next = $derived(going?.waypoints[going.next] ?? null);
  const following = (id: number) => going?.name === quests.tripName(id);
  const ships = $derived(
    quests.active.map(({ shipId, build }) => {
      const needs = quests.needs(shipId);
      const trip = quests.trip(shipId);
      return { id: shipId, build, trip, quest: needs && quests.combined ? questOf(quests.combined, needs, trip, build.id) : null };
    }),
  );

  /** An engineer trip being followed is its loadout's own line, not a quest of its own. */
  const ownLine = $derived(ships.some((s) => following(s.id) && s.quest?.steps.some((x) => x.id === "craft")));

  /** The line under the trip just followed. */
  let note = $state<{ ship: number; note: FollowNote | null } | null>(null);
  async function followTrip(id: number) {
    try {
      const v = await quests.follow(id);
      const said = followedNote(v);
      note = said.replaced || v.clipboard_error ? { ship: id, note: said } : null;
      follow.open = true;
    } catch (e) {
      note = { ship: id, note: failedNote("Could not follow it", e, () => void followTrip(id)) };
    }
  }
  /** The lines still to do, as listed; the meter is how far the loadout is. */
  const left = (q: Quest) => q.steps.filter((s) => s.id !== "finished").length;
  const made = (q: Quest) => `${q.done} of ${q.total} changes to this loadout are made`;
</script>

{#if going || ships.length}
  <section aria-label="Active quests">
    <h3 class="section">Active quests</h3>
    <Stale error={quests.stale} />
    <div class="quests">
      {#if going && next && !ownLine}
        <article class="framed quest" aria-label={going.name}>
          <div class="head">
            <span class="icon"><Glyph name="route" size={24} /></span>
            <h4 class="type-name">{going.name}</h4>
            <span class="type-label">stop {going.next + 1} of {going.waypoints.length}</span>
          </div>
          <Meter thin value={going.next / going.waypoints.length} />
          <ul>
            <li>
              {@render jump(next)}
              <Button onclick={() => (follow.open = true)}>Open route</Button>
            </li>
          </ul>
        </article>
      {/if}
      {#each ships as { id, build, quest, trip } (id)}
        <article class="framed quest" aria-label={quests.shipName(id)}>
          <div class="head">
            <span class="icon"><ShipIcon type={quests.ship(id)?.ship_type ?? ""} size={32} /></span>
            <h4><a class="name" href={pageHash(`engineering/${id}`, { build: build.id })}><span class="type-name">{quests.shipName(id)}</span> <span class="planned">{build.name}</span></a></h4>
            {#if quest && left(quest)}<span class="type-label" {@attach tip(made(quest))}>{left(quest)} to do</span>{/if}
          </div>
          {#if quest}
            <Meter thin value={quest.total ? quest.done / quest.total : 0} />
            <Stale error={quests.engineersErr ?? (quests.tripError(id) && `Could not plan the engineer trip: ${quests.tripError(id)}`)} />
            <ul>
              {#each quest.steps as s (s.id)}
                <li>
                  {#if s.id === "craft" && next && following(id)}
                    {@render jump(next)}
                  {:else}
                  <span class="what">
                    <span>{#if s.id === "refused"}<b class="mark">!</b>&nbsp;{/if}{s.text}</span>{#if s.detail}<span class="type-label detail">{s.detail}</span>{/if}
                  </span>
                  {/if}
                  {#if s.go}
                    <a class="type-label link" href={s.go.href}>{s.go.label}</a>
                  {:else if following(id)}
                    <Button onclick={() => (follow.open = true)}>Open route</Button>
                  {:else if trip}
                    <Button {@attach tip(`${jumps(trip.total_jumps, trip.exact)} at ${trip.range.toFixed(1)} ly${trip.start ? ` from ${trip.start}` : ""}`)} onclick={() => void followTrip(id)}>Follow trip</Button>
                  {/if}
                </li>
              {/each}
            </ul>
            {#if note?.ship === id}<FollowNoteLine bind:note={note.note} onresume={() => (follow.open = true)} />{/if}
          {:else if quests.failed}
            <p class="type-label err" role="alert"><b>!</b> {quests.failed}</p>
          {:else}
            <p class="type-label">Working out what it needs…</p>
          {/if}
        </article>
      {/each}
    </div>
  </section>
{/if}

{#snippet jump(to: Waypoint)}
  <span class="what"><span>Jump to {to.system}</span><span class="type-label detail">{[to.label, follow.view && routeLeft(follow.view)].filter(Boolean).join(" · ")}</span></span>
{/snippet}

<style>
  p, h3, h4, ul { margin: 0; }
  section { display: flex; flex-direction: column; gap: var(--sp-4); }
  .quests { display: grid; grid-template-columns: repeat(auto-fill, minmax(min(100%, 40rem), 1fr)); gap: var(--sp-6); align-items: start; }
  .quest { display: flex; flex-direction: column; gap: var(--sp-3); min-width: 0; }
  .head { display: flex; flex-wrap: wrap; align-items: center; gap: var(--sp-1) var(--sp-3); }
  .icon { display: grid; place-items: center; min-height: var(--row); color: var(--label-grey); }
  /* The actions line up right after the longest line, never at the panel's far edge. */
  ul { display: grid; grid-template-columns: minmax(0, max-content) max-content; column-gap: var(--sp-6); padding: 0; list-style: none; }
  li { display: grid; grid-column: 1 / -1; grid-template-columns: subgrid; align-items: center; min-height: var(--row); }
  li > :global(.btn) { justify-self: start; margin-left: calc(-1 * var(--sp-2)); }
  /* A long list wraps under its line, whole: the card has the room. */
  .what { min-width: 0; padding-block: var(--sp-1); line-height: 1.45; text-wrap: pretty; }
  .detail { margin-left: var(--sp-2); }
  .mark { color: var(--accent); font-weight: 600; }
  .err { color: var(--alarm); }
  h4 { font-weight: inherit; }
  .name { color: inherit; text-decoration: underline 1px var(--orange-mid); text-underline-offset: 3px; }
  .name:hover { color: var(--orange-lit); }
  .name:focus-visible { outline: 1px solid var(--accent); outline-offset: 2px; }
  .err b { font-weight: 600; }
  .link { color: var(--accent); text-decoration: underline 1px var(--orange-mid); text-underline-offset: 3px; white-space: nowrap; }
  .link:hover { color: var(--orange-lit); }
  .link:focus-visible { outline: 1px solid var(--accent); outline-offset: 2px; }
</style>
