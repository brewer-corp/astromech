import { expect, it } from "vitest";
import { modules } from "./modules";
import { locate } from "./nav";
import { FINDERS } from "./places";

it("gives every page and every finder a place in the sidebar", () => {
  const routes = [...modules.map((m) => m.id), ...FINDERS.map((f) => `places/${f.id}`)];
  const lost = routes.filter((r) => r !== "engineering" && locate(r)?.item?.route !== r);
  expect(lost).toEqual([]);
  expect(locate("engineering")?.domain.id, "the ships are the ship selector's").toBe("fleet");
});

it.each([
  ["places/sell/painite", "trade", "Sell Commodity"],
  ["places/sell-cargo", "trade", "Sell My Cargo"],
  ["places/outfitting/Pulse%20Laser?class=2", "galaxy", "Outfitting"],
  ["places", "galaxy", "All Finders"],
  ["materials/onfoot/graphene", "engineering", "Materials"],
  ["unlocks?kind=suit", "engineering", "Engineers"],
  ["engineering/7/plan", "fleet", undefined],
])("puts #/%s in %s, at %s", (route, domain, label) => {
  const at = locate(route);
  expect([at?.domain.id, at?.item?.label]).toEqual([domain, label]);
});
