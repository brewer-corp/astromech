import { afterEach, beforeEach, expect, it } from "vitest";
import { cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/svelte";
import { FINDERS, traderRoute } from "../../lib/places";
import { idle } from "../../test/transport";
import { flyQuests } from "../../test/quests";
import Traders from "./Traders.svelte";

const finder = FINDERS.find((f) => f.id === "material-traders")!;
const lines = () => within(screen.getByRole("region", { name: "Swaps for active loadouts" })).getAllByRole("listitem").map((l) => l.textContent?.replace(/\s+/g, " ").trim());

beforeEach(() => flyQuests());
afterEach(() => {
  cleanup();
  location.hash = "";
});

it("has the loadouts' swaps of the trader chosen: those ready now, then those after collecting", async () => {
  location.hash = `#/${traderRoute("raw")}`;
  render(Traders, { finder });
  await idle();
  const raw = lines();
  expect(raw).toHaveLength(5);
  expect(raw[0]).toMatch(/^180 Sulphur → 5 Cadmium/);
  expect(raw.at(-1)).toMatch(/^Collect 1 Polonium, then 1 → 9 Arsenic/);

  await fireEvent.click(screen.getByRole("button", { name: /^Encoded/ }));
  await waitFor(() => expect(lines()).toHaveLength(2));
  expect(lines()[0]).toMatch(/^12 Anomalous FSD Telemetry → 2 Modified Consumer Firmware/);
});
