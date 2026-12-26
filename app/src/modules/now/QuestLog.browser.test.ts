// Now's Active Quests on the recorded loadouts of two ships (test/quests.ts).
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { cleanup, fireEvent, render, screen, within } from "@testing-library/svelte";
import { followRoute } from "../../lib/route";
import { answer, idle, previewAnswer, startPreview } from "../../test/transport";
import { combined, flyQuests, journalMoves } from "../../test/quests";
import Fleet from "../engineering/View.svelte";
import QuestLog from "./QuestLog.svelte";

const quest = (name: string) => within(screen.getByRole("article", { name }));

beforeEach(() => {
  startPreview("/?core=ready");
  flyQuests();
});
afterEach(cleanup);

it("follows a loadout's engineer trip, parks the route it replaces, and shows the next jump on the loadout's own line", async () => {
  await followRoute("Colonia run", "import", [{ system: "Colonia" }]);
  render(QuestLog);
  await idle();
  expect(quest("Colonia run").getByText("Jump to Colonia")).toBeTruthy();

  await fireEvent.click(quest("Long Way Round").getByRole("button", { name: "Follow trip" }));
  await idle();
  const { view } = await previewAnswer("route");
  expect(view.route).toMatchObject({ name: "Engineer trip, Long Way Round", source: "engineer trip" });
  expect(view.route.waypoints[0]).toEqual({ system: "Arque", label: "Professor Palin" });
  expect(view.parked.name).toBe("Colonia run");
  expect(quest("Long Way Round").getByText("Replaced Colonia run.")).toBeTruthy();
  expect(quest("Long Way Round").getByText("Jump to Arque")).toBeTruthy();
  expect(screen.queryByRole("article", { name: /^Engineer trip/ }), "one quest, not two").toBeNull();
});

it("counts the lines it lists, and Fleet gives the same loadout the same lines", async () => {
  // What the core says of the loadout alone, which has the other ship's trades in it here: Fleet must not count from it.
  answer("engineering_plan", () => ({ ...combined, ...combined.ships[0] }));
  const { unmount } = render(QuestLog);
  await idle();
  const lines = quest("Long Way Round").getAllByRole("listitem").map((li) => li.querySelector(".what > span")!.textContent!);
  expect(quest("Long Way Round").getByText(`${lines.length} to do`)).toBeTruthy();
  unmount();

  location.hash = "#/engineering/7?build=build-7";
  render(Fleet);
  await idle();
  const cost = lines.filter((l) => /^(Collect|Trade|Visit|Unlock)/.test(l));
  expect(cost).toHaveLength(4);
  expect(screen.getByText(cost.join(" · "))).toBeTruthy();
  location.hash = "";
});

it("keeps the quest and says so while engineer progress can't be read", async () => {
  vi.useFakeTimers({ toFake: ["setInterval", "clearInterval"] });
  let fail = false;
  answer("engineering_engineers", async () => (fail ? Promise.reject(new Error("the journal is locked")) : previewAnswer("engineering_engineers")));
  render(QuestLog);
  await idle();
  fail = true;
  journalMoves();
  await vi.advanceTimersByTimeAsync(1000);
  await idle();
  expect(quest("Long Way Round").getByText(/Could not refresh: .*the journal is locked/)).toBeTruthy();
  expect(quest("Long Way Round").getByRole("button", { name: "Follow trip" })).toBeTruthy();
  fail = false;
  await vi.advanceTimersByTimeAsync(1000);
  await idle();
  expect(screen.queryByText(/Could not refresh/)).toBeNull();
});

it("says why when the loadouts can't be worked out at all", async () => {
  answer("engineering_plans", () => Promise.reject(new Error("no journal")));
  render(QuestLog);
  await idle();
  expect(quest("Long Way Round").getByRole("alert").textContent).toMatch(/no journal/);
});
