// Fleet > a ship: its head and headline figures, and its modules as fitted.
// Stats come from preview/fixtures/ships.json (the real core's, in the world worlds/preview/krait).
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { cleanup, fireEvent, render, screen, within } from "@testing-library/svelte";
import ships from "../../preview/fixtures/ships.json";
import type { Compared, Fleet, Headline } from "../../lib/engineering";
import { answer } from "../../test/transport";
import View from "./View.svelte";

let headlines: Record<string, Headline> = {};
let fleet: Fleet;
let headlinesFail: string | null = null;
let compared: Compared | null = null;
let fleetFail: string | null = null;

answer("engineering_fleet", () => {
  if (fleetFail) throw new Error(fleetFail);
  return fleet;
});
answer("engineering_headlines", () => {
  if (headlinesFail) throw new Error(headlinesFail);
  return headlines;
});
answer("engineering_stats", () => compared);

function emptyStats(): Compared {
  return structuredClone(ships.cases[0]!.stats) as unknown as Compared;
}

/** The hero value under a label, as shown with its unit. */
async function hero(label: string): Promise<string> {
  const l = await screen.findByText(label, { selector: ".gauge > span" });
  return l.parentElement!.textContent!.replace(label, "").replace(/\s+/g, " ").trim();
}

beforeEach(() => {
  location.hash = "#/engineering";
  headlines = structuredClone(ships.headlines) as unknown as Record<string, Headline>;
  fleet = structuredClone(ships.fleet) as unknown as Fleet;
  headlinesFail = null;
  fleetFail = null;
  compared = emptyStats();
});
afterEach(cleanup);

it("shows jump range, shields, top speed and power used in the head", async () => {
  render(View);
  expect(await screen.findByRole("button", { name: "Fitted", pressed: true })).toBeTruthy();
  await screen.findByText("1428");
  expect(await hero("Jump range")).toBe("24.9ly");
  expect(await hero("Shields")).toBe("1428MJ");
  expect(await hero("Top speed")).toBe("376m/s");
  expect(await hero("Power used")).toBe("28.2of 44.1 MW");
});

it("lists the fitted modules in the game's outfitting groups, leaving out the fixed ones, with nothing to press", async () => {
  render(View);
  const groups = await screen.findAllByRole("heading", { level: 3 });
  expect(groups.map((h) => h.textContent)).toEqual(["Hardpoints", "Utility", "Core", "Optional"]);
  const core = screen.getByRole("region", { name: "Core" });
  expect(within(core).getByRole("listitem", { name: "Frame shift drive: 5A Frame Shift Drive" }).textContent).toContain("90%");
  for (const h of groups) expect(within(h.closest("section")!).queryAllByRole("button")).toEqual([]);
  expect(screen.queryByRole("listitem", { name: /Planetary/ })).toBeNull();
});

it("shows a slot that lost its module as an empty one", async () => {
  fleet.ships[0]!.modules = fleet.ships[0]!.modules.filter((m) => m.slot !== "Slot09_Size1");
  render(View);
  expect(await screen.findByRole("listitem", { name: "Optional 9 (size 1): Empty" })).toBeTruthy();
});

it("says when the hull is not in the ship data", async () => {
  compared = { unknown_hull: "mediumtransport01" };
  render(View);
  const warn = await screen.findByText(/Incomplete: this hull is not in the ship data/);
  expect(document.getElementById(warn.getAttribute("aria-describedby")!)?.textContent).toBe("Hull: mediumtransport01");
});

it("names what the calculations leave out", async () => {
  const c = emptyStats();
  if ("current" in c) c.current.unresolved = ["MainEngines: int_engine_size9_class9"];
  compared = c;
  render(View);
  expect((await screen.findByText(/^Incomplete|Incomplete, left out/)).textContent).toContain("Thrusters: int_engine_size9_class9");
});

it("shows a stored ship's system as a chip that copies its name", async () => {
  const krait = fleet.ships[0]!;
  Object.assign(krait, { current: false, system: "Shinrarta Dezhra" });
  const writeText = vi.fn(async () => {});
  Object.defineProperty(navigator, "clipboard", { value: { writeText }, configurable: true });
  render(View);
  const head = (await screen.findByRole("heading", { name: "Synthetic_Krait" })).closest(".head") as HTMLElement;
  const copy = within(head).getByRole("button", { name: "Copy Shinrarta Dezhra" });
  expect(copy.closest(".chip")!.textContent).toContain("Shinrarta Dezhra");
  expect(copy.closest(".where")!.textContent).toMatch(/stored at\s+Shinrarta Dezhra/);
  await fireEvent.click(copy);
  expect(writeText).toHaveBeenCalledWith("Shinrarta Dezhra");
});

it("says where a ship in transit is going, as a chip", async () => {
  Object.assign(fleet.ships[0]!, { current: false, in_transit: true, system: "Sol" });
  render(View);
  const head = (await screen.findByRole("heading", { name: "Synthetic_Krait" })).closest(".head") as HTMLElement;
  expect(head.querySelector(".where")!.textContent!.replace(/\s+/g, " ")).toMatch(/^in transit to Sol /);
  expect(within(head).getByRole("button", { name: "Copy Sol" })).toBeTruthy();
});

it("says when the row stats can't be worked out", async () => {
  headlinesFail = "journal folder not found: C:\\nowhere";
  render(View);
  const note = await screen.findByText(
    (_, el) => el?.tagName === "P" && /^! Could not work out shield, DPS and jump range: .*journal folder not found/.test(el.textContent?.trim() ?? ""),
  );
  expect(note).toBeTruthy();
});

it("says a ship never flown while a journal was kept has unknown modules, and shows no loadout", async () => {
  Object.assign(fleet.ships[0]!, { loadout_ts: null });
  render(View);
  expect(await screen.findByText(/its modules are unknown/)).toBeTruthy();
  expect(screen.queryByRole("region", { name: "Core" })).toBeNull();
});

it("keeps an empty fleet and says when a later read of it fails", async () => {
  fleet = { ...fleet, ships: [] };
  vi.useFakeTimers({ toFake: ["setInterval", "clearInterval"] }); // the fleet poll; the test moves its clock
  render(View);
  expect(await screen.findByText("No ships in the journal yet.")).toBeTruthy();
  fleetFail = "journal folder not found: C:\\nowhere";
  await vi.advanceTimersByTimeAsync(1000);
  expect(await screen.findByText(/^Could not refresh: .*journal folder not found/)).toBeTruthy();
  expect(screen.getByText("No ships in the journal yet.")).toBeTruthy();
});

it("opens the loadout in Coriolis and EDSY, and the system on Spansh and Inara", async () => {
  const opened = vi.spyOn(window, "open").mockImplementation(() => null);
  Object.assign(fleet.ships[0]!, { current: false, system: "Shinrarta Dezhra" });
  const links = fleet.ships[0]!.links!;
  render(View);
  await fireEvent.click(await screen.findByRole("button", { name: "Coriolis" }));
  await fireEvent.click(screen.getByRole("button", { name: "EDSY" }));
  await fireEvent.click(screen.getByRole("button", { name: "Spansh" }));
  await fireEvent.click(screen.getByRole("button", { name: "Inara" }));
  expect(opened.mock.calls.map((c) => c[0])).toEqual([
    links.coriolis,
    links.edsy,
    "https://spansh.co.uk/search/Shinrarta%20Dezhra",
    "https://inara.cz/elite/starsystem/?search=Shinrarta%20Dezhra",
  ]);
  expect(links.coriolis).toMatch(/^https:\/\/coriolis\.io\//);
  opened.mockRestore();
});

it("names a stored ship's station with its links, and has no station link without a name", async () => {
  const opened = vi.spyOn(window, "open").mockImplementation(() => null);
  Object.assign(fleet.ships[0]!, { current: false, system: "Sol", market_id: 128016640, station: "Galileo" });
  const { unmount } = render(View);
  await fireEvent.click(await screen.findByRole("button", { description: "Open Galileo on Spansh" }));
  expect(opened.mock.calls.map((c) => c[0])).toEqual(["https://spansh.co.uk/station/128016640"]);
  opened.mockRestore();
  unmount();
  fleet.ships[0]!.station = null;
  render(View);
  await screen.findByRole("button", { description: "Open Sol on Spansh" });
  expect(screen.getAllByRole("button", { name: "Spansh" })).toHaveLength(1);
});

it("gives the game's own jump range while its last loadout stands, as the status bar does, and the worked out one after", async () => {
  fleet.ships[0]!.max_jump_range = 25.3;
  const { unmount } = render(View);
  await vi.waitFor(async () => expect(await hero("Jump range")).toBe("25.3ly"));
  unmount();
  delete fleet.ships[0]!.links; // engineered since
  render(View);
  await vi.waitFor(async () => expect(await hero("Jump range")).toBe("24.9ly"));
});

it("says to refresh the loadout when the saved one is stale", async () => {
  delete fleet.ships[0]!.links;
  render(View);
  expect(await screen.findByText("Re-dock or relog to refresh the Coriolis / EDSY link")).toBeTruthy();
  expect(screen.queryByRole("button", { name: "Coriolis" })).toBeNull();
});
