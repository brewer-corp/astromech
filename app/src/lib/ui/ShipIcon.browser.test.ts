import { afterEach, describe, expect, it } from "vitest";
import { cleanup, fireEvent, render } from "@testing-library/svelte";
import ships from "../../../../data/catalog/ships.json";
import { shipIcon, shipSilhouette } from "../shipIcon";
import ShipIcon from "./ShipIcon.svelte";

describe("ShipIcon", () => {
  afterEach(cleanup);
  const drawn = (type: string) => render(ShipIcon, { type }).container.querySelector("img, svg.drawn, .fallback")!;

  it("has art or a drawing for every ship in the catalog", () => {
    expect(Object.keys(ships.ships).filter((id) => !shipIcon(id) && !shipSilhouette(id))).toEqual([]);
  });

  it("reads the journal's type in any case", () => {
    expect(drawn("Krait_MkII").getAttribute("src")).toBe(shipIcon("krait_mkii"));
    cleanup();
    expect(drawn("Python_NX").classList).toContain("drawn");
  });

  it("shows the plain ship when it knows no such type or the art fails to load, and tries the next ship's", async () => {
    expect(drawn("nosuchship").classList).toContain("fallback");
    cleanup();
    const { container, rerender } = render(ShipIcon, { type: "anaconda" });
    await fireEvent.error(container.querySelector("img")!);
    expect(container.querySelector(".fallback")).toBeTruthy();
    await rerender({ type: "adder" });
    expect(container.querySelector("img")!.getAttribute("src")).toBe(shipIcon("adder"));
  });
});
