import { afterEach, beforeEach, expect, it } from "vitest";
import { cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/svelte";
import { FINDERS } from "../../lib/places";
import { idle, watch } from "../../test/transport";
import { flyQuests } from "../../test/quests";
import Outfitting from "./Outfitting.svelte";

const finder = FINDERS.find((f) => f.id === "outfitting")!;
const asked = watch("stations_nearby");

beforeEach(() => flyQuests());
afterEach(() => {
  cleanup();
  location.hash = "";
});

it("searches a module an active loadout still has to buy, whole, in one press", async () => {
  location.hash = "#/places/outfitting";
  render(Outfitting, { finder });
  await idle();
  const buys = within(screen.getByRole("group", { name: "To buy for loadouts" }));
  // Neither the stored drive, the emptied slot nor the swap the core refuses is to buy.
  expect(buys.getAllByRole("button").map((b) => b.textContent?.trim())).toEqual(["6A Power Plant", "2D Beam Laser (gimballed)"]);
  await fireEvent.click(buys.getByRole("button", { name: /Beam Laser/ }));
  await waitFor(() => expect(location.hash).toBe("#/places/outfitting/Beam%20Laser?class=2&rating=D&mount=Gimballed"));
  await idle();
  expect(asked.mock.lastCall![0]).toMatchObject({ want: { kind: "module", name: "Beam Laser", class: 2, rating: "D", mount: "Gimballed" } });
});
