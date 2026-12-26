// What a loadout costs (#/engineering/<id>/plan): its shopping list, trades and engineer trip. The
// sample journal's Krait (ship 7) has the recorded plan (preview/fixtures/engineering.json).
import { afterEach, describe, expect, it, vi } from "vitest";
import { cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/svelte";
import View from "./View.svelte";
import { previewAnswer, startPreview } from "../../test/transport";

afterEach(cleanup);

describe("Materials and trip", () => {
  it("still shows the shopping list, trades or farming, the engineer trip and material details", async () => {
    location.hash = "#/engineering/7/plan";
    render(View);
    await screen.findByRole("region", { name: "Shopping list" });
    expect(screen.getByRole("region", { name: "Trades" })).toBeTruthy();
    expect(screen.getByRole("region", { name: "Still to collect" })).toBeTruthy();
    await screen.findByRole("region", { name: "Engineer trip" });
    const first = document.querySelector<HTMLButtonElement>("button.mrow")!;
    const name = first.querySelector(".mn")!.textContent!.replace(/^G\d /, "").replace(" ⚠", "");
    await fireEvent.click(first);
    const panel = await screen.findByRole("complementary", { name: "Details" });
    expect(within(panel).getByRole("heading", { level: 3, name })).toBeTruthy();
    expect(within(panel).getByText(/^Used by:/)).toBeTruthy();
    // A SearchKit rendered inside the drawer (Nearby) must not pick up the page's ListDetail
    // context, so its rows stay non-selectable with no detail chevron.
    const results = await within(panel).findByRole("table", { name: "Results" });
    expect(results.querySelectorAll("button.pick, .go").length).toBe(0);
    await fireEvent.click(first);
    expect(screen.queryByRole("complementary", { name: "Details" })).toBeNull();
  });

  it("hands the engineer trip to the route follower, parking the route it replaces", async () => {
    startPreview("/?core=ready");
    const { followRoute } = await import("../../lib/route");
    await followRoute("Colonia run", "import", [{ system: "Colonia" }]);
    const { planTrip, savedPlan } = await import("../../lib/engineering");
    location.hash = "#/engineering/7/plan";
    render(View);
    await screen.findByRole("region", { name: "Engineer trip" });
    await fireEvent.click(screen.getByRole("button", { name: "Follow" }));
    const trip = (await planTrip(savedPlan(7)))!;
    const first = trip.stops[0]!;
    expect(await screen.findByText("Replaced Colonia run.")).toBeTruthy();
    expect(screen.getByText(`Following. ${first.system} is on your clipboard.`, { exact: false })).toBeTruthy();
    const { view } = await previewAnswer("route");
    expect(view.route.source).toBe("engineer trip");
    expect(view.route.waypoints[0]).toEqual({ system: first.system, label: first.engineer });
    expect(view.parked.name).toBe("Colonia run");
    expect(screen.getByRole("button", { name: "Resume" })).toBeTruthy();
    history.replaceState(null, "", "/");
  });
});

describe("engineer progress poll (astromech-cvxf)", () => {
  it("says beside the trip when engineer progress could not be refreshed, and clears it on the next good read", async () => {
    history.replaceState(null, "", "/");
    location.hash = "#/engineering/7/plan";
    vi.useFakeTimers({ toFake: ["setInterval", "clearInterval"] }); // the engineer poll; the test moves its clock
    render(View);
    await screen.findByRole("region", { name: "Engineer trip" });
    history.replaceState(null, "", "/?fail=engineering_engineers#/engineering/7/plan");
    await vi.advanceTimersByTimeAsync(1000);
    expect(await screen.findByText("Could not refresh: preview: engineering_engineers failed on purpose (?fail=).")).toBeTruthy();
    expect(screen.getByRole("region", { name: "Engineer trip" })).toBeTruthy();
    history.replaceState(null, "", "/#/engineering/7/plan");
    await vi.advanceTimersByTimeAsync(1000);
    await waitFor(() => expect(screen.queryByText(/Could not refresh/)).toBeNull());
  });

  it("says so when it could not read engineer progress at all", async () => {
    history.replaceState(null, "", "/?fail=engineering_engineers#/engineering/7/plan");
    render(View);
    await screen.findByRole("region", { name: "Engineer trip" });
    expect(await screen.findByText("Could not read engineer progress: preview: engineering_engineers failed on purpose (?fail=).")).toBeTruthy();
    history.replaceState(null, "", "/");
  });
});
