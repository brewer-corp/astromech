// DESIGN.md The Two Levels Rule: the top bar's areas and the sidebar's pages, never a third. A third
// level is a choice (aria-pressed cells), a section or a page of its own. Every page is opened in
// the browser preview's data and searched for a tab row of its own; folded levels keep their links.
import { afterEach, describe, expect, it } from "vitest";
import { page } from "vitest/browser";
import { cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/svelte";
import App from "./App.svelte";
import { modules } from "./lib/modules";
import { FINDERS } from "./lib/places";
import { answer, idle } from "./test/transport";

answer("status", () => null);

/**
 * Rows that read as tabs: two or more sibling buttons or links, one marked current (class "on",
 * aria-selected or aria-current), that are not a choice (aria-pressed). Rows that are something
 * else are left out by their role, not their markup: a table's rows (Presets: a preset per row,
 * a cell per context) and a page's own named navigation landmark, which picks a thing rather than
 * a level (the Suits page's "Your loadouts").
 */
function tabRows(root: ParentNode): Element[] {
  const rows = new Set<Element>();
  for (const el of root.querySelectorAll("button, a")) {
    const row = el.parentElement;
    if (!row || rows.has(row)) continue;
    if (row.closest("table, [role=table], [role=grid], main nav[aria-label]")) continue;
    const items = [...row.children].filter((c) => c.matches("button, a"));
    if (items.length < 2) continue;
    if (items.some((i) => i.hasAttribute("aria-pressed"))) continue;
    const current = (i: Element) =>
      i.classList.contains("on") || i.getAttribute("aria-selected") === "true" || i.hasAttribute("aria-current");
    if (items.some(current)) rows.add(row);
  }
  return [...rows];
}

const describeRow = (r: Element) => [...r.children].map((c) => c.textContent?.trim()).join(" | ");

/** Every page, the Ships page's plan, every Places finder and the folded levels' own links. */
const ROUTES = [
  ...modules.map((m) => m.id),
  "engineering/7/plan",
  ...FINDERS.map((f) => `places/${f.id}`),
  "materials?kind=manufactured",
  "materials?kind=onfoot",
  "unlocks?kind=suit",
];

describe("The Two Levels Rule", () => {
  afterEach(() => {
    cleanup();
    location.hash = "";
  });

  it("knows a tab row when it sees one: the sidebar's band of pages", async () => {
    await page.viewport(875, 971);
    location.hash = "#/materials";
    render(App);
    expect(tabRows(await screen.findByRole("navigation", { name: "Engineering" })).map(describeRow)).toEqual([
      "Materials | Engineers | Material Traders | Raw Sites | Faction States",
    ]);
    await page.viewport(1200, 800);
  });

  it.each(ROUTES)("#/%s has no tab row of its own", async (route) => {
    location.hash = `#/${route}`;
    const { container } = render(App);
    const main = container.querySelector("main");
    // The page has drawn from the preview data once its loading lines are gone.
    await waitFor(() => expect(main?.children.length).toBeGreaterThan(0));
    await waitFor(() => expect(main?.textContent ?? "").not.toMatch(/Reading the|Loading/));
    await idle();
    expect(tabRows(main!).map(describeRow)).toEqual([]);
  });
});

describe("Old links land where their part moved (astromech-5a01)", () => {
  afterEach(() => {
    cleanup();
    location.hash = "";
  });

  it.each([
    ["odyssey", "materials?kind=onfoot", "Engineering", "Materials"],
    ["odyssey?view=inventory", "materials?kind=onfoot", "Engineering", "Materials"],
    ["odyssey?view=blueprints", "suits", "Fleet", "Suits & Weapons"],
    ["odyssey?view=engineers", "unlocks?kind=suit", "Engineering", "Engineers"],
    ["engineering", "engineering", "Fleet", "Heavy Lifter"],
    ["stored", "stored", "Fleet", "Stored Modules"],
  ])("#/%s opens #/%s, under %s > %s", async (from, to, area, entry) => {
    location.hash = `#/${from}`;
    render(App);
    await waitFor(() => expect(location.hash).toBe(`#/${to}`));
    const pages = within(await screen.findByRole("navigation", { name: area }));
    expect((await pages.findByRole("button", { current: "page" })).textContent).toContain(entry);
  });
});

describe("Folded levels keep their links", () => {
  afterEach(() => {
    cleanup();
    location.hash = "";
  });

  const pressed = (name: string | RegExp) => screen.getByRole("button", { name, pressed: true });

  it("#/engineering/<id>/plan opens what that ship's active loadout costs", async () => {
    location.hash = "#/engineering/7/plan";
    render(App);
    await waitFor(() => expect(pressed("Materials and trip")).toBeTruthy());
    expect(pressed("Upgrade Plan, active")).toBeTruthy();
    await fireEvent.click(screen.getByRole("button", { name: "Modules", pressed: false }));
    expect(location.hash).toBe("#/engineering/7?build=upgrade-plan");
    await waitFor(() => expect(pressed("Modules")).toBeTruthy());
    await fireEvent.click(screen.getByRole("button", { name: "Fitted", pressed: false }));
    expect(location.hash).toBe("#/engineering/7");
  });

  it("#/materials/<id> chooses the material's kind; #/materials?kind= chooses a kind", async () => {
    location.hash = "#/materials/dataminedwake";
    render(App);
    await screen.findByRole("heading", { name: "Datamined Wake Exceptions" });
    expect(pressed("Encoded")).toBeTruthy();
    await fireEvent.click(screen.getByRole("button", { name: "Manufactured", pressed: false }));
    expect(location.hash).toBe("#/materials?kind=manufactured");
    await waitFor(() => expect(pressed("Manufactured")).toBeTruthy());
    cleanup();

    location.hash = "#/materials?kind=encoded";
    render(App);
    await waitFor(() => expect(pressed("Encoded")).toBeTruthy());
  });

  it("#/materials?kind=onfoot opens the On foot kind, and an on-foot item opens in the panel", async () => {
    location.hash = "#/materials?kind=onfoot";
    render(App);
    await waitFor(() => expect(pressed("On foot")).toBeTruthy());
    await fireEvent.click(await screen.findByRole("button", { name: /^Graphene, / }));
    expect(location.hash).toBe("#/materials/onfoot/graphene");
    expect(await screen.findByRole("heading", { name: "Graphene" })).toBeTruthy();
    expect(pressed("On foot")).toBeTruthy();
  });

  it("#/unlocks?kind=suit opens the engineers, suit engineers among them", async () => {
    location.hash = "#/unlocks?kind=suit";
    render(App);
    expect(await screen.findByRole("region", { name: "Suit engineers" })).toBeTruthy();
  });
});
