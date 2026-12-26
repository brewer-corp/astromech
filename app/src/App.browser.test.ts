// The design tokens, for the frame's real widths (the top bar's steps, the sidebar, the drawers).
import "./design/tokens.css";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { page } from "vitest/browser";
import { cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/svelte";
import App from "./App.svelte";
import { followRoute } from "./lib/route";
import { resetScale, setTextSize, STEPS } from "./lib/scale.svelte";
import { SIDEBAR, TOP_BAR } from "./lib/ui/layout/layout";
import { answer, idle, previewAnswer, startPreview, watch } from "./test/transport";

const stationsSpy = watch("stations_nearby");
const hotspotsSpy = watch("mining_hotspots");
answer("status", () => null);

describe("Find or plot in the window", () => {
  afterEach(() => (location.hash = ""));

  it("opens a material from the Powerplay page, with a link to its Faction states finder", async () => {
    location.hash = "#/powerplay";
    render(App);
    await screen.findByText("Next rank");

    await fireEvent.keyDown(window, { key: "k", ctrlKey: true });
    const input = await screen.findByRole("combobox", { name: "Find or plot" });
    await fireEvent.input(input, { target: { value: "proto heat" } });
    await screen.findByText("Proto Heat Radiators");
    await fireEvent.keyDown(input, { key: "Enter" });

    expect(location.hash).toBe("#/materials/protoheatradiators");
    expect(await screen.findByRole("heading", { name: "Proto Heat Radiators" })).toBeTruthy();
    expect(screen.getByRole("link", { name: "Find the nearest systems" }).getAttribute("href")).toBe("#/places/faction-states/proto");
  });

  it("switches material on the Materials page itself", async () => {
    location.hash = "#/materials/protoheatradiators";
    render(App);
    await screen.findByRole("heading", { name: "Proto Heat Radiators" });

    await fireEvent.keyDown(window, { key: "k", ctrlKey: true });
    const input = await screen.findByRole("combobox", { name: "Find or plot" });
    await fireEvent.input(input, { target: { value: "datamined wake" } });
    await screen.findByText("Datamined Wake Exceptions", { selector: ".l" });
    await fireEvent.keyDown(input, { key: "Enter" });

    expect(await screen.findByRole("heading", { name: "Datamined Wake Exceptions" })).toBeTruthy();
    expect(screen.getByRole("button", { name: "Encoded", pressed: true })).toBeTruthy();
  });

  it("opens finders filled in from phrases typed in the header's one box", async () => {
    location.hash = "#/powerplay";
    render(App);
    await screen.findByText("Next rank");
    for (const [phrase, to] of [
      ["raw trader", "#/places/material-traders/raw"],
      ["interstellar factors", "#/places/services/interstellar_factors"],
      ["outfitting fsd", "#/places/outfitting/Frame%20Shift%20Drive"],
      ["shipyard python", "#/places/shipyard/Python"],
      ["sell painite", "#/places/sell/painite"],
      ["raw sites brain trees", "#/places/raw-sites/brain_trees"],
    ]) {
      await fireEvent.keyDown(window, { key: "k", ctrlKey: true });
      const input = screen.getByRole("combobox", { name: "Find or plot" });
      expect(document.activeElement, phrase).toBe(input);
      await fireEvent.input(input, { target: { value: phrase } });
      await within(await screen.findByRole("listbox", { name: "Matches" })).findAllByRole("option");
      await fireEvent.keyDown(input, { key: "Enter" });
      expect(location.hash, phrase).toBe(to);
    }
  });

  it("finds a ship from the Shipyard finder's main input", async () => {
    location.hash = "#/places/shipyard/Krait%20MkII";
    render(App);
    const ship = await screen.findByRole("combobox", { name: "Ship" });
    await fireEvent.input(ship, { target: { value: "anaconda" } });
    await screen.findByRole("option", { name: "Anaconda" });
    await fireEvent.keyDown(ship, { key: "Enter" });
    expect(location.hash).toBe("#/places/shipyard/Anaconda");
    await waitFor(() =>
      expect(stationsSpy).toHaveBeenLastCalledWith(expect.objectContaining({ want: { kind: "ship", ship: "Anaconda" }, origin: null })),
    );
  });

  it("opens a module's nearby outfitting search", async () => {
    location.hash = "#/powerplay";
    render(App);
    await screen.findByText("Next rank");

    await fireEvent.keyDown(window, { key: "k", ctrlKey: true });
    const input = await screen.findByRole("combobox", { name: "Find or plot" });
    await fireEvent.input(input, { target: { value: "frame shift" } });
    await screen.findAllByText("Frame Shift Drive", { selector: ".l" });
    await fireEvent.keyDown(input, { key: "Enter" });

    expect(location.hash).toBe("#/places/outfitting/Frame%20Shift%20Drive");
    expect(await screen.findByText(/Titan City/)).toBeTruthy();
    expect(stationsSpy).toHaveBeenLastCalledWith(expect.objectContaining({ want: { kind: "module", name: "Frame Shift Drive", class: null, rating: null, mount: null }, origin: null }));
  });

  it("opens a fitted module's search at its size, and a ship's shipyard search", async () => {
    location.hash = "#/places/outfitting";
    render(App);
    await screen.findByText(/Titan City/);

    await fireEvent.keyDown(window, { key: "k", ctrlKey: true });
    let input = await screen.findByRole("combobox", { name: "Find or plot" });
    await fireEvent.input(input, { target: { value: "2f pulse laser" } });
    await screen.findByText(/^Outfitting · fitted on/);
    await fireEvent.keyDown(input, { key: "Enter" });
    expect(location.hash).toBe("#/places/outfitting/Pulse%20Laser?class=2&rating=F&mount=Gimballed");
    await waitFor(() => expect(stationsSpy).toHaveBeenLastCalledWith(expect.objectContaining({ want: { kind: "module", name: "Pulse Laser", class: 2, rating: "F", mount: "Gimballed" }, origin: null })));

    await fireEvent.keyDown(window, { key: "k", ctrlKey: true });
    input = await screen.findByRole("combobox", { name: "Find or plot" });
    await fireEvent.input(input, { target: { value: "anaconda" } });
    await screen.findByText("Shipyard", { selector: ".sub" });
    await fireEvent.keyDown(input, { key: "Enter" });
    expect(location.hash).toBe("#/places/shipyard/Anaconda");
    await waitFor(() => expect(stationsSpy).toHaveBeenLastCalledWith(expect.objectContaining({ want: { kind: "ship", ship: "Anaconda" }, origin: null })));
  });

  it("keeps the Outfitting pick in the address for back and reload", async () => {
    location.hash = "#/places/outfitting/Frame%20Shift%20Drive?class=5&rating=A";
    render(App);
    await screen.findByText(/Titan City/);

    await fireEvent.click(screen.getByRole("button", { name: "Class 6" }));
    await waitFor(() => expect(location.hash).toBe("#/places/outfitting/Frame%20Shift%20Drive?class=6&rating=A"));
    await waitFor(() => expect(stationsSpy).toHaveBeenLastCalledWith(expect.objectContaining({ want: expect.objectContaining({ class: 6, rating: "A" }), origin: null })));

    history.back();
    await waitFor(() => expect(location.hash).toBe("#/places/outfitting/Frame%20Shift%20Drive?class=5&rating=A"));
    await waitFor(() => expect(stationsSpy).toHaveBeenLastCalledWith(expect.objectContaining({ want: expect.objectContaining({ class: 5, rating: "A" }), origin: null })));

    cleanup(); // reload
    stationsSpy.mockClear();
    render(App);
    await waitFor(() => expect(stationsSpy).toHaveBeenLastCalledWith(expect.objectContaining({ want: expect.objectContaining({ name: "Frame Shift Drive", class: 5 }), origin: null })));
  });

  it("keeps a partial Outfitting pick when one part goes back to Any", async () => {
    location.hash = "#/places/outfitting/Frame%20Shift%20Drive?class=5&rating=A";
    render(App);
    await screen.findByText(/Titan City/);

    await fireEvent.click(screen.getByRole("button", { name: "Rating Any" }));
    await waitFor(() => expect(location.hash).toBe("#/places/outfitting/Frame%20Shift%20Drive?class=5"));
    await waitFor(() => expect(stationsSpy).toHaveBeenLastCalledWith(expect.objectContaining({ want: expect.objectContaining({ class: 5, rating: null }), origin: null })));
    expect(screen.getByRole("button", { name: "Class 5" }).getAttribute("aria-pressed")).toBe("true");
  });

  it("keeps the selected material through back and reload", async () => {
    location.hash = "#/materials/protoheatradiators";
    render(App);
    await screen.findByRole("heading", { name: "Proto Heat Radiators" });

    await fireEvent.click(screen.getByRole("button", { name: /Proto Light Alloys/ }));
    expect(await screen.findByRole("heading", { name: "Proto Light Alloys" })).toBeTruthy();
    expect(location.hash).toBe("#/materials/protolightalloys");

    history.back();
    await waitFor(() => expect(location.hash).toBe("#/materials/protoheatradiators"));
    expect(await screen.findByRole("heading", { name: "Proto Heat Radiators" })).toBeTruthy();

    cleanup(); // reload
    render(App);
    expect(await screen.findByRole("heading", { name: "Proto Heat Radiators" })).toBeTruthy();
  });

  it("opens the page with nothing selected on a mangled material link", async () => {
    location.hash = "#/materials/%E0%A4%A";
    render(App);
    expect(await screen.findByRole("button", { name: "Raw", pressed: true })).toBeTruthy();
    expect(screen.queryByRole("complementary", { name: "Details" })).toBeNull();
  });
});

describe("the route in the frame", () => {
  // DESIGN.md Route chip, Route drawer. The preview commander is in Sol.
  /** The preview under `query`, on the Materials page. */
  const preview = (query: string) => {
    startPreview(query);
    location.hash = "#/materials";
  };
  afterEach(async () => {
    cleanup();
    resetScale();
    await page.viewport(1200, 800);
    location.hash = "";
    history.replaceState(null, "", "/");
  });

  const drawer = () => screen.queryByRole("complementary", { name: "Route" });
  const scrim = () => document.querySelector(".scrim");
  /** The chip's own button, which opens and closes the drawer. */
  const chip = () => within(screen.getByRole("group", { name: "Route" })).getByRole("button", { name: /^(Show|Close) the route$/ });

  it("is a chip in the top bar on every page, with the drawer closed, and gone in onboarding", async () => {
    startPreview("/?core=ready&route=exact");
    for (const page of ["settings", "materials", "places", "places/services"]) {
      location.hash = `#/${page}`;
      render(App);
      expect(await within(await screen.findByRole("group", { name: "Route" })).findByText("Arietis Sector LD-H a11-1"), page).toBeTruthy();
      expect(drawer(), page).toBeNull();
      cleanup();
    }
    location.hash = "#/setup";
    render(App);
    await screen.findByRole("heading", { level: 1 });
    expect(screen.queryByRole("group", { name: "Route" })).toBeNull();
  });

  it("opens the drawer over the dimmed page, and closes it on Escape, the chip, × and a press outside", async () => {
    preview("/?core=ready&route=exact");
    render(App);
    await screen.findByText(/^Raw sites near you/);
    const open = async () => {
      chip().focus();
      await fireEvent.click(chip());
      expect(await screen.findByRole("complementary", { name: "Route" })).toBeTruthy();
      expect(scrim()).toBeTruthy();
      expect(chip().getAttribute("aria-expanded")).toBe("true");
    };

    await open();
    expect(await screen.findByText("Next stop · 1 jump away")).toBeTruthy();
    // A dropdown open inside it takes Escape first.
    await fireEvent.click(screen.getByRole("button", { name: /^Plotter/ }));
    await fireEvent.keyDown(screen.getByRole("listbox", { name: "Plotter" }), { key: "Escape" });
    expect(drawer(), "Escape closed the dropdown only").toBeTruthy();
    // Escape in the destination's own box is the box's: it has nothing to undo, so the drawer closes.
    const dest = screen.getByRole("combobox", { name: "Destination" });
    dest.focus();
    await fireEvent.keyDown(dest, { key: "Escape" });
    expect(drawer()).toBeNull();
    expect(scrim()).toBeNull();
    expect(document.activeElement, "the keyboard is back on the chip").toBe(chip());

    await open();
    await fireEvent.click(chip());
    expect(drawer()).toBeNull();

    await open();
    await fireEvent.click(within(drawer()!).getByRole("button", { name: "Close the route" }));
    expect(drawer()).toBeNull();

    await open();
    await fireEvent.pointerDown(scrim()!);
    expect(drawer()).toBeNull();
    expect(location.hash, "the page stayed").toBe("#/materials");
  });

  it("closes only the topmost open layer on each Escape: the route over the page, then the drawer under it", async () => {
    preview("/?core=ready&route=exact");
    location.hash = "#/materials/iron";
    render(App);
    const details = () => screen.queryByRole("complementary", { name: "Details" });
    await screen.findByRole("heading", { name: "Iron" });
    await fireEvent.click(chip());
    expect(drawer()).toBeTruthy();

    // A click on plain text leaves the keyboard on the body.
    (document.activeElement as HTMLElement | null)?.blur();
    await fireEvent.keyDown(document.body, { key: "Escape" });
    expect(drawer(), "the route closes").toBeNull();
    expect(details(), "the drawer under it stays").toBeTruthy();
    await fireEvent.keyDown(document.body, { key: "Escape" });
    await waitFor(() => expect(details()).toBeNull());

    // A drawer that opens while the route is over the page is still under it.
    await fireEvent.click(chip());
    location.hash = "#/materials/iron";
    await waitFor(() => expect(details()).toBeTruthy());
    await fireEvent.keyDown(document.body, { key: "Escape" });
    expect(drawer()).toBeNull();
    expect(details()).toBeTruthy();
  });

  it("imports a first route from the empty drawer", async () => {
    preview("/?core=ready");
    render(App);
    await screen.findByText(/^Raw sites near you/);
    await fireEvent.click(chip());
    const side = within(drawer()!);
    await side.findByText(/^No route\./);
    await fireEvent.click(side.getByRole("button", { name: "Import a route" }));
    const dialog = screen.getByRole("dialog", { name: "Import a route" });
    await fireEvent.input(within(dialog).getByPlaceholderText(/Paste a Spansh CSV/), { target: { value: '"System Name","Jumps"\n"Sol","0"\n"Shinrarta Dezhra","3"\n"Colonia","40"\n' } });
    await fireEvent.click(within(dialog).getByRole("button", { name: "Follow this route" }));
    expect(await within(screen.getByRole("group", { name: "Route" })).findByText("Shinrarta Dezhra")).toBeTruthy();
  });

  it("opens the drawer's ⋯ menu inside the window, for a neutron route", async () => {
    preview("/?core=ready&route=timeline");
    render(App);
    await screen.findByText(/^Raw sites near you/);
    await fireEvent.click(chip());
    const side = within(drawer()!);
    await side.findByText(/^Next stop/);
    await fireEvent.click(side.getByRole("button", { name: "More route actions" }));
    const menu = screen.getByRole("menu", { name: "More route actions" }).getBoundingClientRect();
    expect(menu.left).toBeGreaterThanOrEqual(0);
    expect(menu.right).toBeLessThanOrEqual(innerWidth);
  });

  it("opens the drawer for #/route, cold or in the window, and keeps the page", async () => {
    // Cold, from a bookmark: the default page, the drawer over it.
    startPreview("/?core=ready&route=exact");
    location.hash = "#/route";
    render(App);
    expect(await screen.findByRole("complementary", { name: "Route" })).toBeTruthy();
    expect(location.hash).toBe("#/now");
    cleanup();

    // An old link followed inside the window.
    location.hash = "#/trade";
    render(App);
    await within(await screen.findByRole("group", { name: "Route" })).findByText("Arietis Sector LD-H a11-1");
    expect(drawer()).toBeNull();
    location.hash = "#/route";
    expect(await screen.findByRole("complementary", { name: "Route" })).toBeTruthy();
    expect(location.hash).toBe("#/trade");
  });

  it("opens the drawer for Find or plot's Route entry, and keeps the page", async () => {
    preview("/?core=ready&route=exact");
    render(App);
    await screen.findByText(/^Raw sites near you/);
    await fireEvent.keyDown(window, { key: "k", ctrlKey: true });
    const box = screen.getByRole("combobox", { name: "Find or plot" });
    await fireEvent.input(box, { target: { value: "route" } });
    await screen.findByText("The route drawer");
    await fireEvent.keyDown(box, { key: "Enter" });
    expect(await screen.findByRole("complementary", { name: "Route" })).toBeTruthy();
    expect(location.hash).toBe("#/materials");
  });
});

describe("the top bar and the sidebar as the window narrows", () => {
  afterEach(async () => {
    cleanup();
    resetScale();
    await page.viewport(1200, 800);
    location.hash = "";
    history.replaceState(null, "", "/");
  });

  /** The frame has drawn at the window's new width: it measures itself with a ResizeObserver,
   * which runs before the paint after next. */
  const laidOut = () => new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done)));
  const areas = () => within(screen.getByRole("navigation", { name: "Areas" }));

  it("keeps the top bar on one row with nothing cut or covered, at each of its steps and every Text size", async () => {
    startPreview("/?core=ready");
    // The widest chip: a cut system name and three-figure counts.
    await followRoute("Trip", "test", Array.from({ length: 120 }, (_, i) => ({ system: `Arietis Sector LD-H a11-${i}` })));
    location.hash = "#/exploration";
    render(App);
    await within(await screen.findByRole("group", { name: "Route" })).findByText("1/120");
    await document.fonts.ready;
    // Each step at its narrowest and just under it, where the next one takes over; and an
    // 800 px window at 130 percent, narrower than the app allows itself.
    const widths = [...Object.values(TOP_BAR).flatMap((w) => [w, w - 1]), 800 / 1.3];
    for (const step of STEPS) {
      await setTextSize(step);
      for (const w of widths) {
        await page.viewport(Math.ceil((w * step) / 100), 700);
        await laidOut();
        const at = `${Math.ceil((w * step) / 100)} px at ${step} %`;
        const header = document.querySelector("header")!.getBoundingClientRect();
        const parts = [...document.querySelector("header")!.querySelectorAll(".brand, .domain, .find, .chip, .ibtn")].filter((e) => !e.parentElement?.closest(".chip, .find")).map((e) => e.getBoundingClientRect());
        for (const [i, r] of parts.entries()) {
          expect(r.left, `${at}: part ${i} clear of the one before`).toBeGreaterThanOrEqual((parts[i - 1]?.right ?? header.left) - 0.5);
          expect(r.right, `${at}: part ${i} inside the bar`).toBeLessThanOrEqual(header.right);
        }
      }
    }
  });

  it("opens an area at its first page from the top bar, named or an icon, and its pages from the sidebar", async () => {
    startPreview("/?core=ready");
    location.hash = "#/settings";
    render(App);
    for (const width of [1200, 875]) {
      await page.viewport(width, 971);
      await fireEvent.click(await areas().findByRole("button", { name: "Trade" }));
      expect(await screen.findByRole("heading", { level: 1, name: "Sell" })).toBeTruthy();
      const pages = within(await screen.findByRole("navigation", { name: "Trade" }));
      expect(pages.getByRole("button", { current: "page" }).textContent?.trim()).toBe("Sell Commodity");
      await fireEvent.click(pages.getByRole("button", { name: "Colonisation" }));
      expect(location.hash).toBe("#/colonisation");
    }
  });

  it("picks a ship in the sidebar, or in its dropdown in a narrow window, and keeps the Plan open", async () => {
    startPreview("/?core=ready");
    location.hash = "#/engineering/7/plan";
    await page.viewport(SIDEBAR, 800);
    render(App);
    const fleet = within(await screen.findByRole("navigation", { name: "Fleet" }));
    const flown = await fleet.findByRole("button", { name: /^Heavy Lifter/ });
    expect(fleet.getByRole("button", { current: "page" }).textContent).toContain("Long Way Round");
    await fireEvent.click(flown);
    expect(location.hash).toBe("#/engineering/3/plan");
    await waitFor(() => expect(flown.getAttribute("aria-current")).toBe("page"));

    await page.viewport(SIDEBAR - 1, 800);
    const ship = await screen.findByRole("combobox", { name: "Ship" });
    expect((ship as HTMLSelectElement).value).toBe("3");
    await fireEvent.change(ship, { target: { value: "7" } });
    expect(location.hash).toBe("#/engineering/7/plan");
  });

  it("opens Find or plot over a narrow top bar, and puts it away when it is left", async () => {
    startPreview("/?core=ready");
    location.hash = "#/materials";
    await page.viewport(875, 971);
    render(App);
    await screen.findByText(/^Raw sites near you/);
    const box = () => screen.queryByRole("combobox", { name: "Find or plot" });
    expect(box()).toBeNull();
    await fireEvent.click(screen.getByRole("button", { name: "Find or plot" }));
    expect(document.activeElement).toBe(box());
    await fireEvent.keyDown(box()!, { key: "Escape" });
    expect(box()).toBeNull();
  });

  // Focus that was in the panel is on the body once the panel closes, so nothing in the box hears
  // the next Escape (review 1-il1z).
  it.each([
    ["an inspector drawer", "materials/iron", "Details"],
    ["the route drawer", "materials", "Route"],
  ])("closes the plot panel, then the box over a narrow top bar, before %s under it on Escape", async (_, route, under) => {
    startPreview("/?core=ready&route=exact");
    location.hash = `#/${route}`;
    await page.viewport(875, 971);
    render(App);
    const box = () => screen.queryByRole("combobox", { name: "Find or plot" });
    const beneath = () => screen.queryByRole("complementary", { name: under });
    const plot = () => screen.queryByRole("dialog", { name: "Plot to Colonia" });
    await screen.findByText(/^Raw sites near you/);
    if (under === "Route") await fireEvent.click(await screen.findByRole("button", { name: "Show the route" }));
    await waitFor(() => expect(beneath()).toBeTruthy());
    const from = within(beneath()!).getAllByRole("button")[0]!;
    from.focus();
    await fireEvent.keyDown(from, { key: "k", ctrlKey: true });
    await fireEvent.input(box()!, { target: { value: "Colonia" } });
    await fireEvent.click(await screen.findByRole("button", { name: "Plot a route to Colonia" }));

    const plotter = within(plot()!).getByRole("button", { name: /^Plotter/ });
    plotter.focus();
    await fireEvent.click(plotter);
    await fireEvent.keyDown(document.activeElement!, { key: "Escape" });
    expect(plot(), "only the dropdown closed").toBeTruthy();
    await fireEvent.keyDown(document.activeElement!, { key: "Escape" });
    expect(plot(), "the panel closed").toBeNull();
    expect(box(), "the box stays").toBeTruthy();
    await fireEvent.keyDown(document.activeElement!, { key: "Escape" });
    expect(box(), "the box closed").toBeNull();
    expect(beneath(), `${under} stays`).toBeTruthy();
    expect(document.activeElement, "the keyboard is back where it was").toBe(from);
    await fireEvent.keyDown(document.activeElement!, { key: "Escape" });
    await waitFor(() => expect(beneath(), `${under} closes last`).toBeNull());
  });

  it("closes the box over a narrow top bar from its Clear button, and goes back to the search icon", async () => {
    startPreview("/?core=ready");
    location.hash = "#/materials";
    await page.viewport(875, 971);
    render(App);
    await screen.findByText(/^Raw sites near you/);
    const box = () => screen.queryByRole("combobox", { name: "Find or plot" });
    const icon = screen.getByRole("button", { name: "Find or plot" });
    icon.focus();
    await fireEvent.click(icon);
    await fireEvent.input(box()!, { target: { value: "sell" } });
    const clear = screen.getByRole("button", { name: "Clear the search" });
    clear.focus();
    await fireEvent.keyDown(clear, { key: "Escape" });
    expect(screen.queryByRole("listbox", { name: "Matches" }), "the list closed").toBeNull();
    expect(box(), "the box stays").toBeTruthy();
    await fireEvent.keyDown(clear, { key: "Escape" });
    expect(box()).toBeNull();
    expect(document.activeElement).toBe(icon);
  });

  it("keeps a plot panel in view when the window narrows under it", async () => {
    startPreview("/?core=ready");
    location.hash = "#/materials";
    await page.viewport(1400, 800);
    render(App);
    const box = await screen.findByRole("combobox", { name: "Find or plot" });
    await fireEvent.input(box, { target: { value: "Colonia" } });
    await fireEvent.click(await screen.findByRole("button", { name: "Plot a route to Colonia" }));
    await page.viewport(875, 971);
    await screen.findByRole("button", { name: "Find or plot" });
    expect(screen.getByRole("dialog", { name: "Plot to Colonia" })).toBeTruthy();
  });
});

describe("the inspector drawer in the frame", () => {
  afterEach(async () => {
    cleanup();
    resetScale();
    await page.viewport(1200, 800);
    location.hash = "";
    history.replaceState(null, "", "/");
  });

  it("closes a finder's open filters before the drawer on Escape", async () => {
    startPreview("/?core=ready");
    location.hash = "#/places/sell/painite";
    render(App);
    const details = () => screen.queryByRole("complementary", { name: "Details" });
    await waitFor(() => expect(document.querySelector(".row.result .pick")).toBeTruthy());
    await fireEvent.click(document.querySelector(".row.result .pick")!);
    await waitFor(() => expect(details()).toBeTruthy());
    await fireEvent.click(screen.getByRole("button", { name: "Change filters" }));
    const done = screen.getByRole("button", { name: "Done" });
    done.focus();
    await fireEvent.keyDown(done, { key: "Escape" });
    expect(screen.queryByRole("button", { name: "Done" }), "the filters close").toBeNull();
    expect(details(), "the drawer stays").toBeTruthy();
    await fireEvent.keyDown(document.activeElement!, { key: "Escape" });
    await waitFor(() => expect(details()).toBeNull());
  });

  /** Every Places finder whose results a drawer describes, at an address with results in the preview. */
  const FINDERS = [
    "sell/painite", "buy/painite", "sell-cargo", "faction-states/proto", "material-traders/raw",
    "mining-hotspots/painite", "outfitting/Frame%20Shift%20Drive", "raw-sites/brain_trees",
    "services/interstellar_factors", "shipyard/Anaconda",
  ];
  /** `finder` at Text size `step` in a window `width` px wide, its first result selected: its drawer. */
  const selected = async (finder: string, step: number, width: number) => {
    startPreview("/?core=ready&route=exact");
    await setTextSize(step);
    await page.viewport(width, 1000);
    location.hash = `#/places/${finder}`;
    render(App);
    const table = await screen.findByRole("table", { name: "Results" });
    await fireEvent.click(within(table).getAllByRole("button", { pressed: false })[0]!);
    return { table, panel: await screen.findByRole("complementary", { name: "Details" }) };
  };

  it.each([100, 130])("shows every finder's rows whole beside its open drawer in a 1920 px window at 100 percent, and as wide a one at %i", async (step) => {
    // A finder whose row grows past this fails here (Mining hotspots is the widest).
    for (const finder of FINDERS) {
      const { table, panel } = await selected(finder, step, (1920 * step) / 100);
      expect(table.classList.contains("compact"), `${finder}: full rows`).toBe(false);
      expect(panel.getBoundingClientRect().left, `${finder}: clear of the drawer`).toBeGreaterThanOrEqual(table.getBoundingClientRect().right);
      cleanup();
    }
  });

  it("opens right beside the grid it describes on a 4K window, and moves nothing", async () => {
    startPreview("/?core=ready");
    await page.viewport(3840, 2160);
    location.hash = "#/materials";
    render(App);
    const iron = await screen.findByRole("button", { name: /^Iron\b/ });
    const grid = iron.parentElement!;
    const before = grid.getBoundingClientRect();
    await fireEvent.click(iron);
    const panel = (await screen.findByRole("complementary", { name: "Details" })).getBoundingClientRect();
    expect(panel.left - before.right, "a gap past the last column").toBeCloseTo(40, 0);
    expect(grid.getBoundingClientRect()).toEqual(before);
  });

  it("goes back to full rows when the window widens after they went compact, at 130 percent", async () => {
    // The rows' width once compact must not decide whether they stay compact (astromech-rhn3).
    const { table } = await selected("sell/painite", 130, 900);
    await waitFor(() => expect(table.classList.contains("compact"), "compact in a 900 px window").toBe(true));
    await page.viewport(1500, 1000);
    await waitFor(() => expect(table.classList.contains("compact"), "full rows again at 1,500 px").toBe(false));
  });
});

describe("Places in the window", () => {
  beforeEach(async () => {
    (await import("./lib/places")).forgetAnswers();
    stationsSpy.mockClear();
    hotspotsSpy.mockClear();
  });
  afterEach(async () => {
    await page.viewport(1200, 800);
    cleanup();
    location.hash = "";
  });

  it("opens GALAXY on the finders' home: finder tiles by section, no request", async () => {
    location.hash = "#/settings";
    render(App);
    await fireEvent.click(await screen.findByRole("button", { name: "Galaxy" }));
    expect(location.hash).toBe("#/places");
    expect(await screen.findByRole("heading", { name: "Ship" })).toBeTruthy();
    expect(screen.getAllByRole("heading", { level: 2 }).map((h) => h.textContent)).toEqual(["Trade", "Ship", "Engineering", "Mining"]);
    const hrefs = (section: string) => within(screen.getByRole("region", { name: section })).getAllByRole("link").map((a) => a.getAttribute("href"));
    expect(hrefs("Trade")).toEqual(["#/places/sell", "#/places/buy", "#/places/sell-cargo"]);
    expect(hrefs("Ship")).toEqual(["#/places/services", "#/places/outfitting", "#/places/shipyard"]);
    expect(hrefs("Engineering")).toEqual(["#/places/material-traders", "#/places/raw-sites", "#/places/faction-states"]);
    expect(screen.getByRole("link", { name: /Mining hotspots/ }).getAttribute("href")).toBe("#/places/mining-hotspots");
    expect(document.querySelector(".home .v"), "no Lit figure without an answer").toBeNull();
    expect(stationsSpy).not.toHaveBeenCalled();
  });

  it("opens a finder from its tile with its title and main input", async () => {
    location.hash = "#/places";
    render(App);
    await fireEvent.click(await screen.findByRole("link", { name: /Material traders/ }));
    expect(await screen.findByRole("heading", { level: 1, name: "Material traders" })).toBeTruthy();
    await waitFor(() => expect(location.hash).toBe("#/places/material-traders/raw"));
    expect(screen.getByRole("button", { name: "Raw trader" }).getAttribute("aria-pressed")).toBe("true");
    await waitFor(() => expect(stationsSpy).toHaveBeenLastCalledWith(expect.objectContaining({ want: { kind: "service", service: "raw_trader" }, origin: null })));

    await fireEvent.click(screen.getByRole("button", { name: "Encoded trader" }));
    expect(location.hash).toBe("#/places/material-traders/encoded");
    await waitFor(() => expect(stationsSpy).toHaveBeenLastCalledWith(expect.objectContaining({ want: { kind: "service", service: "encoded_trader" }, origin: null })));
  });

  it("shows a finder's last answer this session on its tile, and opens that finder again from it", async () => {
    location.hash = "#/places/services/black_market";
    render(App);
    expect(await screen.findByRole("heading", { level: 1, name: "Services" })).toBeTruthy();
    expect((screen.getByRole("combobox", { name: "Service" }) as HTMLSelectElement).value).toBe("black_market");
    await screen.findByText(/^Nearest to Sol/);

    await fireEvent.click(screen.getByRole("button", { name: "Galaxy" }));
    const tile = await screen.findByRole("link", { name: /^Services/ });
    expect(tile.getAttribute("href")).toBe("#/places/services/black_market");
    expect(within(tile).getByText("Black market")).toBeTruthy();
    expect(within(tile).getByText(/jumps?$/)).toBeTruthy();
    expect(tile.querySelector(".type-value-l")?.textContent).toMatch(/^~?\d+$/);
    expect(within(screen.getByRole("link", { name: /^Shipyard/ })).queryByText(/jumps?$/)).toBeNull();
  });

  it("keeps old links working: Services, Outfitting and Shipyard open their finders", async () => {
    const cases: [string, string, Parameters<typeof stationsSpy>[0]][] = [
      ["#/services", "#/places/services/interstellar_factors", { kind: "service", service: "interstellar_factors" }],
      ["#/services/black_market", "#/places/services/black_market", { kind: "service", service: "black_market" }],
      ["#/outfitting/Frame%20Shift%20Drive/5A", "#/places/outfitting/Frame%20Shift%20Drive?class=5&rating=A", { kind: "module", name: "Frame Shift Drive", class: 5, rating: "A", mount: null }],
      ["#/outfitting/Pulse%20Laser?mount=Fixed", "#/places/outfitting/Pulse%20Laser?mount=Fixed", { kind: "module", name: "Pulse Laser", class: null, rating: null, mount: "Fixed" }],
      ["#/shipyard/Anaconda", "#/places/shipyard/Anaconda", { kind: "ship", ship: "Anaconda" }],
    ];
    for (const [old, now, want] of cases) {
      location.hash = old;
      render(App);
      await waitFor(() => expect(location.hash, old).toBe(now));
      await waitFor(() => expect(stationsSpy, old).toHaveBeenLastCalledWith(expect.objectContaining({ want, origin: null })));
      cleanup();
    }
  });

  it("links each page a lookup moved from into its finder with the input filled in", async () => {
    // [page, link name, finder address, finder title, main input name, its value]
    const cases: [string, string, string, string, string, string][] = [
      ["#/materials", "Crystalline shards", "#/places/raw-sites/crystalline_shards", "Raw sites", "Site", "crystalline_shards"],
      ["#/materials", "Known raw farms", "#/places/raw-sites/raw_farms", "Raw sites", "Site", "raw_farms"],
      ["#/materials/protoheatradiators", "Find the nearest systems", "#/places/faction-states/proto", "Faction states", "State", "proto"],
      ["#/materials/imperialshielding", "Find the nearest systems", "#/places/faction-states/empire_shielding", "Faction states", "State", "empire_shielding"],
      ["#/exploration", "Nearest Universal Cartographics", "#/places/services/universal_cartographics", "Services", "Service", "universal_cartographics"],
      ["#/exploration", "Nearest Vista Genomics", "#/places/services/vista_genomics", "Services", "Service", "vista_genomics"],
    ];
    for (const [page, name, to, title, input, value] of cases) {
      const at = `${page} → ${name}`;
      location.hash = page;
      render(App);
      const link = await screen.findByRole("link", { name });
      expect(link.getAttribute("href"), at).toBe(to);
      await fireEvent.click(link);
      expect(await screen.findByRole("heading", { level: 1, name: title }), at).toBeTruthy();
      await idle();
      expect(location.hash, at).toBe(to);
      if (input) expect((screen.getByRole("combobox", { name: input }) as HTMLInputElement).value, at).toBe(value);
      cleanup();
    }
  });

  it("keeps the source pages' old addresses: Trade, Materials and Exploration still open", async () => {
    for (const [page, sees] of [
      ["#/trade", /^Find route$/],
      ["#/materials", /^Raw sites near you/],
      ["#/materials/protoheatradiators", /^Find the nearest systems$/],
      ["#/exploration", /^Where to sell$/],
    ] as const) {
      location.hash = page;
      render(App);
      expect(await screen.findByText(sees), page).toBeTruthy();
      expect(location.hash, page).toBe(page);
      cleanup();
    }
  });

  it("rewrites an old link opened from outside in place, so Back doesn't return to it", async () => {
    location.hash = "#/settings";
    location.hash = "#/shipyard/Anaconda";
    const entries = history.length;
    render(App);
    await screen.findByRole("heading", { level: 1, name: "Shipyard" });
    expect(location.hash).toBe("#/places/shipyard/Anaconda");
    expect(history.length).toBe(entries);
  });

  it("rewrites an old link followed inside the window", async () => {
    location.hash = "#/places/services/refuel";
    render(App);
    await screen.findByRole("heading", { level: 1, name: "Services" });
    location.hash = "#/shipyard/Anaconda";
    await waitFor(() => expect(location.hash).toBe("#/places/shipyard/Anaconda"));
    expect(await screen.findByRole("heading", { level: 1, name: "Shipyard" })).toBeTruthy();
    await waitFor(() => expect(stationsSpy).toHaveBeenLastCalledWith(expect.objectContaining({ want: { kind: "ship", ship: "Anaconda" }, origin: null })));
  });

  it("picks a module in the Outfitting finder's main input", async () => {
    location.hash = "#/places/outfitting/Frame%20Shift%20Drive?class=5&rating=A";
    render(App);
    const box = await screen.findByRole("combobox", { name: "Module" });
    await fireEvent.input(box, { target: { value: "pulse laser" } });
    await screen.findByText("Pulse Laser");
    await fireEvent.keyDown(box, { key: "Enter" });
    expect(location.hash).toBe("#/places/outfitting/Pulse%20Laser");
    await waitFor(() => expect(stationsSpy).toHaveBeenLastCalledWith(expect.objectContaining({ want: { kind: "module", name: "Pulse Laser", class: null, rating: null, mount: null }, origin: null })));
  });

  it("finds Mining hotspots from its tile: rings most hotspots first, with Add stop and Set destination", async () => {
    await page.viewport(1920, 1080); // its full columns
    location.hash = "#/places";
    render(App);
    await fireEvent.click(await screen.findByRole("link", { name: /Mining hotspots/ }));
    expect(await screen.findByRole("heading", { level: 1, name: "Mining hotspots" })).toBeTruthy();
    await waitFor(() => expect(location.hash).toBe("#/places/mining-hotspots/painite"));
    expect((screen.getByRole("combobox", { name: "Mineral" }) as HTMLInputElement).value).toBe("Painite");
    await waitFor(() => expect(hotspotsSpy).toHaveBeenLastCalledWith(expect.objectContaining({ want: { ore: "painite", ring_type: null, reserve: null }, origin: null })));
    expect(await screen.findByText("Within 100 ly of Sol · top 10 of 1,101 bodies with Painite")).toBeTruthy();
    const heads = screen.getAllByRole("columnheader").map((h) => h.textContent);
    expect(heads).toEqual(["Hotspots", "Ring · arrival", "Type · reserve", "Trip", ""]);
    const rows = screen.getAllByRole("row").slice(1);
    expect(rows).toHaveLength(10);
    expect(within(rows[0]!).getByText("3 A Ring")).toBeTruthy();
    expect(within(rows[0]!).getByText("LHS 3602")).toBeTruthy();
    expect(rows[0]!.querySelector(".main .v")?.textContent).toBe("10");
    expect(within(rows[0]!).getByRole("button", { name: "Add LHS 3602 as a stop" })).toBeTruthy();
    expect(within(rows[0]!).getByRole("button", { name: "Set LHS 3602 as the destination" })).toBeTruthy();

    // the tile keeps the answer
    await fireEvent.click(screen.getByRole("button", { name: "Galaxy" }));
    const tile = await screen.findByRole("link", { name: /^Mining hotspots/ });
    expect(tile.getAttribute("href")).toBe("#/places/mining-hotspots/painite");
    expect(within(tile).getByText("Painite")).toBeTruthy();
    expect(within(tile).getByText("hotspots")).toBeTruthy();
    expect(tile.querySelector(".type-value-l")?.textContent).toBe("10");
  });

  it("keeps the Mining hotspots mineral, ring type and reserve in the address and searches again", async () => {
    location.hash = "#/places/mining-hotspots/painite";
    render(App);
    await screen.findByText(/^Within 100 ly of Sol/);
    // Ring type and reserve are filters: they rest in the summary until CHANGE opens them.
    expect(screen.queryByRole("button", { name: "Metallic" })).toBeNull();
    await fireEvent.click(screen.getByRole("button", { name: "Change filters" }));
    await fireEvent.click(screen.getByRole("button", { name: "Metallic" }));
    expect(location.hash).toBe("#/places/mining-hotspots/painite?ring=metallic");
    await waitFor(() => expect(hotspotsSpy).toHaveBeenLastCalledWith(expect.objectContaining({ want: { ore: "painite", ring_type: "Metallic", reserve: null }, origin: null })));
    await fireEvent.click(screen.getByRole("button", { name: "Pristine" }));
    expect(location.hash).toBe("#/places/mining-hotspots/painite?ring=metallic&reserve=pristine");
    await waitFor(() => expect(hotspotsSpy).toHaveBeenLastCalledWith(expect.objectContaining({ want: { ore: "painite", ring_type: "Metallic", reserve: "pristine" }, origin: null })));
    expect(await screen.findByText("Within 100 ly of Sol · metallic rings · pristine reserves")).toBeTruthy();
    expect(screen.getByRole("button", { name: "Pristine" }).getAttribute("aria-pressed")).toBe("true"); // still open

    const box = screen.getByRole("combobox", { name: "Mineral" });
    await fireEvent.input(box, { target: { value: "low temp" } });
    await screen.findByText("Low Temperature Diamonds");
    await fireEvent.keyDown(box, { key: "Enter" });
    expect(location.hash).toBe("#/places/mining-hotspots/lowtemperaturediamond?ring=metallic&reserve=pristine");
    await waitFor(() =>
      expect(hotspotsSpy).toHaveBeenLastCalledWith(expect.objectContaining({ want: { ore: "lowtemperaturediamond", ring_type: "Metallic", reserve: "pristine" }, origin: null })),
    );
    await fireEvent.click(screen.getByRole("button", { name: "Any ring type" }));
    await fireEvent.click(screen.getByRole("button", { name: "Any reserve" }));
    expect(location.hash).toBe("#/places/mining-hotspots/lowtemperaturediamond");
  });

  it("names a new radius while its search runs, not the reach of the answer before", async () => {
    // A fault the recording lacks: Spansh's requests ran out at 32 ly; the next search is held.
    let calls = 0;
    answer("mining_hotspots", async (args: unknown) => {
      if (++calls > 1) return new Promise(() => {});
      return { ...(await previewAnswer("mining_hotspots", args)), reach_ly: 32 };
    });
    location.hash = "#/places/mining-hotspots/painite";
    render(App);
    expect(await screen.findByText(/^Within 32 ly of Sol · /)).toBeTruthy();
    await fireEvent.click(screen.getByRole("button", { name: "Change filters" }));
    await fireEvent.change(screen.getByRole("combobox", { name: "Within" }), { target: { value: "200" } });
    await fireEvent.click(screen.getByRole("button", { name: "Done" }));
    expect(await screen.findByText("Asking Spansh…")).toBeTruthy();
    expect(screen.getByText("Within 200 ly of Sol")).toBeTruthy();
  });

  it("leaves every finder opened from its tile by the Places crumb without an error", async () => {
    const { FINDERS } = await import("./lib/places");
    const errors: string[] = [];
    let at = "";
    const onError = (e: ErrorEvent) => {
      // Chromium reports a layout that resized again within one frame; it is not the page's error.
      if (e.message.startsWith("ResizeObserver loop")) return;
      errors.push(`${at}: ${e.message}`);
      e.preventDefault();
    };
    window.addEventListener("error", onError);
    try {
      for (const f of FINDERS) {
        at = f.title;
        location.hash = "#/places";
        render(App);
        await fireEvent.click(await screen.findByRole("link", { name: new RegExp(`^${f.title} ${f.what}`) }));
        expect(await screen.findByRole("heading", { level: 1, name: f.title })).toBeTruthy();
        await fireEvent.click(screen.getByRole("button", { name: "Galaxy" }));
        expect(await screen.findByRole("heading", { level: 2, name: "Ship" }), f.title).toBeTruthy();
        await idle();
        cleanup();
      }
    } finally {
      window.removeEventListener("error", onError);
    }
    expect(errors).toEqual([]);
  });

  it("leaves a finder for another page without rewriting the address", async () => {
    location.hash = "#/places/shipyard/Anaconda";
    render(App);
    await screen.findByRole("heading", { level: 1, name: "Shipyard" });
    await fireEvent.click(screen.getByRole("button", { name: "Trade" }));
    await waitFor(() => expect(location.hash).toBe("#/places/sell/painite"));
    await idle();
    expect(location.hash).toBe("#/places/sell/painite");
  });
});

describe("the frame in the smallest windows", () => {
  // The window's minimum is the design's 1100 x 700, but a display with less room gets a smaller
  // window (shell/src/window-size.js), so 800 x 500 is checked too.
  afterEach(async () => {
    cleanup();
    resetScale();
    await page.viewport(1200, 800);
    location.hash = "";
    history.replaceState(null, "", "/");
  });

  it.each([
    [800, 500, "places/sell-cargo"],
    [875, 971, "places/sell-cargo"],
    [1100, 700, "engineering"],
  ])("keeps every control of the frame whole in a %i x %i window, at every Text size, with Finish setup", async (width, height, route) => {
    answer("status", async () => ({ ...(await previewAnswer("status")), setup_needed: ["push-to-talk not set"] }));
    startPreview("/?core=ready&route=exact");
    location.hash = `#/${route}`;
    await page.viewport(width, height);
    render(App);
    await screen.findByRole("button", { name: "Finish setup" });
    await idle();
    await document.fonts.ready;
    for (const step of STEPS) {
      await setTextSize(step);
      await idle();
      const doc = document.documentElement;
      expect(doc.scrollWidth, `${step} %: the document scrolls sideways`).toBeLessThanOrEqual(doc.clientWidth);
      for (const el of document.querySelectorAll<HTMLElement>("header button, .body nav.across :is(button, select), footer button")) {
        const r = el.getBoundingClientRect();
        const name = `${el.textContent?.trim() || el.ariaLabel} at ${step} %`;
        expect(r.width, `${name}: drawn`).toBeGreaterThan(0);
        expect([r.left >= 0, r.top >= 0, r.right <= innerWidth, r.bottom <= innerHeight], `${name}: inside the window`).toEqual([true, true, true, true]);
      }
      // A page name in the sidebar, or the band it becomes, is never cut.
      for (const el of document.querySelectorAll<HTMLElement>(".body > nav .item:not(.ship) .name, nav.across .name")) {
        expect(el.scrollWidth, `${el.textContent} at ${step} %: whole`).toBeLessThanOrEqual(el.clientWidth + 1);
      }
    }
  });

  // The widest things the window shows: five grades of tiles beside their categories, and a suit
  // loadout's row. The sidebar takes its room from them at 1100 x 700.
  it.each(["materials?kind=manufactured", "materials?kind=raw", "suits"])("never scrolls %s sideways, at every Text size", async (route) => {
    startPreview("/?core=ready");
    location.hash = `#/${route}`;
    render(App);
    await screen.findAllByRole("button", { name: route === "suits" ? /Maverick Suit/ : /Carbon|Heat Vanes/ });
    await document.fonts.ready;
    for (const [width, height] of [[875, 971], [1060, 700], [1100, 700], [1240, 800]] as const) {
      await page.viewport(width, height);
      for (const step of STEPS) {
        await setTextSize(step);
        await idle();
        const main = document.querySelector("main")!;
        expect(main.scrollWidth, `${width} px wide at ${step} %`).toBeLessThanOrEqual(main.clientWidth);
      }
    }
  });
});
