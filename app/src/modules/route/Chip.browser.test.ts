import { afterEach, describe, expect, it } from "vitest";
import { cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/svelte";
import { fakeClipboard, fakeJump, fakePlotInGame } from "../../preview/fakecore";
import { addStop, followRoute, type Waypoint } from "../../lib/route";
import Chip from "./Chip.svelte";
import { startPreview } from "../../test/transport";

// The route chip in the top bar (DESIGN.md Route chip): the next stop, where it is in the route,
// and a word when the commander should act. The preview commander starts in Sol.
afterEach(() => cleanup());

function start(url = "/?core=ready") {
  startPreview(url);
}

const chip = () => within(screen.getByRole("group", { name: "Route" }));
const main = () => chip().getByRole("button", { name: "Show the route" });
/** The chip's text as it reads: each piece of text, in order, a space apart. */
function line(): string {
  const w = document.createTreeWalker(screen.getByRole("group", { name: "Route" }), NodeFilter.SHOW_TEXT);
  const parts: string[] = [];
  while (w.nextNode()) parts.push(w.currentNode.textContent ?? "");
  return parts.join(" ").replace(/\s+/g, " ").trim();
}
/** The chip's Tip, as a screen reader is told it. */
const says = () => (main().getAttribute("aria-describedby") ?? "").split(" ").map((id) => document.getElementById(id)?.textContent ?? "").join(" ");

/** An exact route: every stop one jump on from the one before. */
const exact = (systems: string[], labels: Record<string, string> = {}): Waypoint[] =>
  systems.map((system, i) => ({ system, jumps: i === 0 ? 0 : 1, ...(labels[system] ? { label: labels[system] } : {}) }));

describe("Route chip", () => {
  it("shows the next stop and where it is in the route, with its flags and the jumps left in the Tip", async () => {
    start();
    await followRoute("Sol to Maia", "exact plotter", exact(["Sol", "A", "B", "Maia"], { A: "neutron boost and fuel" }));
    render(Chip);
    await chip().findByText("A");
    expect(line()).toBe("A 2/4");
    expect(says()).toContain("neutron boost · fuel");
    expect(says()).toContain("2 of 4 · 3 jumps left");

    fakeJump("A");
    fakeJump("B");
    await waitFor(() => expect(line()).toBe("Maia 4/4"), { timeout: 3000 });
    expect(says()).toContain("1 jump left");
  });

  it("counts stops where the route doesn't know its jumps", async () => {
    start();
    await followRoute("Engineer trip", "engineer trip", [
      { system: "Deciat", label: "Felicity Farseer" },
      { system: "Kuk", label: "Ram Tah" },
    ]);
    render(Chip);
    await chip().findByText("Deciat");
    expect(says()).toContain("2 stops left");
    // Between the stops of a trip the commander is elsewhere: that is not off route.
    fakeJump("Deciat");
    fakeJump("Wolf 359");
    await waitFor(() => expect(line()).toBe("Kuk 2/2"), { timeout: 3000 });
    // A lookup's stop added to a plotted route makes the jumps unknown.
    start();
    await followRoute("Sol to Maia", "exact plotter", exact(["Sol", "A", "Maia"]));
    await addStop({ system: "Deciat", label: "Jameson Memorial" }, "services");
    await waitFor(() => expect(line()).toBe("Deciat 2/4"), { timeout: 3000 });
    expect(says()).toContain("3 stops left");
  });

  it("copies the next stop again, with a check", async () => {
    start();
    await followRoute("Trip", "test", [{ system: "Deciat" }, { system: "Kuk" }]);
    render(Chip);
    await fireEvent.click(await chip().findByRole("button", { name: "Copy Deciat" }));
    expect(await chip().findByRole("button", { name: "Copied Deciat" })).toBeTruthy();
  });

  it("says Off route when the commander isn't in the last stop or the next, a jump apart", async () => {
    start();
    await followRoute("Sol to Maia", "exact plotter", exact(["Sol", "A", "B", "Maia"]));
    render(Chip);
    await chip().findByText("A");
    fakeJump("Wolf 359");
    await chip().findByText("Off route", {}, { timeout: 3000 });
    expect(line()).toBe("! Off route 2/4");
    expect(says(), "the next stop is still named").toContain("Next: A");
    // Back on it: the warning goes.
    fakeJump("A");
    await waitFor(() => expect(line()).toBe("B 3/4"), { timeout: 3000 });
  });

  it("says to refuel at a fuel stop", async () => {
    start();
    await followRoute("Sol to Maia", "exact plotter", exact(["Sol", "A", "B", "Maia"], { A: "fuel" }));
    fakeJump("A");
    render(Chip);
    await chip().findByText("Refuel");
    expect(line()).toBe("! Refuel 3/4");
    expect(says()).toContain("Refuel before the next jump.");
  });

  it("says when the next stop could not be copied, and its copy mark copies again", async () => {
    start();
    fakeClipboard("another program has the clipboard open");
    await followRoute("Sol to Maia", "exact plotter", exact(["Sol", "A", "Maia"]));
    render(Chip);
    await chip().findByText("Not copied");
    expect(says()).toContain("Not on the clipboard: another program has the clipboard open");
    fakeClipboard(null);
    await fireEvent.click(chip().getByRole("button", { name: "Copy A" }));
    await waitFor(() => expect(line()).toBe("A 2/3"));
  });

  it("is the mark alone with no route and once one is finished, and says when one is paused", async () => {
    start();
    render(Chip);
    await waitFor(() => expect(says()).toContain("No route"));
    expect(line()).toBe("");
    cleanup();

    await followRoute("Sol to Colonia", "neutron plotter", [{ system: "Sol" }, { system: "N1" }, { system: "Colonia" }]);
    fakePlotInGame(["Sol", "Wolf 359", "Ross 128"]);
    render(Chip);
    await chip().findByText("Wolf 359");
    fakeJump("Wolf 359");
    fakeJump("Ross 128");
    await waitFor(() => expect(line()).toBe("Paused"), { timeout: 3000 });
    expect(says()).toContain("Sol to Colonia");
    cleanup();

    start();
    await followRoute("Trip", "test", [{ system: "Deciat" }]);
    fakeJump("Deciat");
    render(Chip);
    await waitFor(() => expect(says()).toContain("Route finished"));
    expect(line()).toBe("");
  });

  it("says plainly when the route can't be read, until it can", async () => {
    start("/?core=ready&fail=route");
    render(Chip);
    await chip().findByText("Not read");
    expect(says()).toMatch(/Could not read the route: preview: route failed on purpose/);
    start("/?core=ready&route=exact"); // the core answers again
    await chip().findByText("Arietis Sector LD-H a11-1", {}, { timeout: 3000 });
    expect(line()).toBe("Arietis Sector LD-H a11-1 4/10");
  });
});
