import { afterEach, describe, expect, it } from "vitest";
import { cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/svelte";
import { FINDERS } from "../../lib/places";
import { DEFAULT_FILTERS } from "../../lib/search";
import { answer, idle, previewAnswer, startPreview, watch } from "../../test/transport";
import { flyQuests } from "../../test/quests";
import FactionStates from "./FactionStates.svelte";

const asked = watch("galaxy_nearby");
const loaded = watch("search_filters");
answer("search_filters", () => DEFAULT_FILTERS);
answer("set_search_filters", () => {});

const finder = FINDERS.find((f) => f.id === "faction-states")!;
/** Each result row's cells, as text. */
const cells = () =>
  screen
    .getAllByRole("row")
    .slice(1)
    .map((r) => [...r.querySelectorAll('[role="cell"]')].map((c) => c.textContent?.replace(/\s+/g, " ").trim()));
const heads = () => screen.getAllByRole("columnheader").map((h) => h.textContent);

afterEach(() => {
  cleanup();
  location.hash = "";
});

describe("Faction states finder", () => {
  it("opens on Boom, ranked by the HGE score, and switches to Famine, ranked by jumps", async () => {
    location.hash = "#/places/faction-states";
    render(FactionStates, { finder });
    expect(await screen.findByText("Tau Ceti")).toBeTruthy();
    expect(location.hash).toBe("#/places/faction-states/proto");
    expect(asked).toHaveBeenLastCalledWith({ query: "proto", origin: null, filters: DEFAULT_FILTERS });
    // The filters Materials remembered for the lookup, which its voice query uses too.
    expect(loaded).toHaveBeenLastCalledWith({ lookup: "faction.proto" });
    expect(heads()).toEqual(["Score · population", "System · faction", "Trip", ""]);
    expect(screen.getByText("High Grade Emissions for Proto materials.")).toBeTruthy();

    const pick = screen.getByRole("combobox", { name: "State" }) as HTMLSelectElement;
    expect([...pick.options].map((o) => o.value)).toEqual(["fed_composites", "empire_shielding", "proto", "military", "improvised", "pharma", "famine"]);
    await fireEvent.change(pick, { target: { value: "famine" } });
    await waitFor(() => expect(location.hash).toBe("#/places/faction-states/famine"));
    expect(await screen.findByText("WISE 0855-0714")).toBeTruthy();
    expect(asked).toHaveBeenLastCalledWith({ query: "famine", origin: null, filters: DEFAULT_FILTERS });
    expect(loaded).toHaveBeenLastCalledWith({ lookup: "faction.famine" });
    await waitFor(() => expect(heads()).toEqual(["Trip", "System · faction", ""]));
  });

  it("opens on the lookup in the address, and an unknown one as Boom", async () => {
    location.hash = "#/places/faction-states/military";
    render(FactionStates, { finder });
    await waitFor(() => expect(asked).toHaveBeenLastCalledWith({ query: "military", origin: null, filters: DEFAULT_FILTERS }));
    cleanup();
    location.hash = "#/places/faction-states/nope";
    render(FactionStates, { finder });
    await waitFor(() => expect(location.hash).toBe("#/places/faction-states/proto"));
  });

  it("leads an HGE lookup with the score it is ranked by, then the population it weighs", async () => {
    location.hash = "#/places/faction-states/fed_composites";
    render(FactionStates, { finder });
    expect(await screen.findByText("Duamta")).toBeTruthy();
    expect(cells()[0]?.[0]).toBe("150 18.3B");
    expect(cells()[0]?.[1]).toMatch(/^Sol /);
    // Under the score's population floor: ranked last, with no score.
    expect(cells().at(-1)?.[0]).toBe("0 1M");
    expect(cells().at(-1)?.[1]).toMatch(/^Barnard's Star /);
  });

  it("says when a system's states come from the commander's own visit", async () => {
    location.hash = "#/places/faction-states/famine";
    render(FactionStates, { finder });
    expect(await screen.findByText("Ross 154")).toBeTruthy();
    const visited = screen.getAllByText(/seen on your visit/);
    expect(visited).toHaveLength(1);
    expect(visited[0]?.textContent).toMatch(/Ross 154 Boys \(Independent, Famine, Civil Unrest\) · seen on your visit/);
  });

  it("Set destination puts a system on the route follower, labelled with its state", async () => {
    startPreview("/?core=ready");
    location.hash = "#/places/faction-states/famine";
    render(FactionStates, { finder });
    await fireEvent.click(await screen.findByRole("button", { name: "Set Ross 154 as the destination" }));
    expect(await screen.findByText("Following. Ross 154 is on your clipboard.")).toBeTruthy();
    const { view } = await previewAnswer("route");
    expect(view.route.waypoints).toEqual([{ system: "Ross 154", label: "Famine (distribution centres)" }]);
  });

  it("searches a state the active loadouts need in one press", async () => {
    flyQuests();
    location.hash = "#/places/faction-states/proto";
    render(FactionStates, { finder });
    await idle();
    const needed = within(screen.getByRole("group", { name: "Needed by loadouts" }));
    expect(needed.getAllByRole("button")).toHaveLength(2);
    await fireEvent.click(needed.getByRole("button", { name: /for 10 Datamined Wake Exceptions, 3 / }));
    await waitFor(() => expect(asked).toHaveBeenLastCalledWith({ query: "famine", origin: null, filters: DEFAULT_FILTERS }));
  });
});
