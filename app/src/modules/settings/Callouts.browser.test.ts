import { describe, expect, it } from "vitest";
import { render, screen, fireEvent, waitFor, within } from "@testing-library/svelte";
import Callouts from "./Callouts.svelte";
import { previewAnswer, startPreview } from "../../test/transport";

const find = (r: Record<string, unknown>, id: string) =>
  (r.callouts as { id: string; enabled: boolean; cooldown_s: number }[]).find((c) => c.id === id)!;

describe("Settings → Callouts", () => {
  it("lists callouts, saves a switch and a cooldown, resets, and refuses a bad value", async () => {
    startPreview("/?core=ready");
    render(Callouts);
    expect(await screen.findByText("Scans")).toBeTruthy();
    const scans = await screen.findByRole("group", { name: "Scans on or off" });
    expect(within(scans).getByRole("button", { name: "On" }).getAttribute("aria-pressed")).toBe("true");
    const powerplay = await screen.findByRole("group", { name: "Powerplay arrival on or off" });
    expect(within(powerplay).getByRole("button", { name: "On" }).getAttribute("aria-pressed")).toBe("false");

    await fireEvent.click(within(scans).getByRole("button", { name: "Off" }));
    expect((await screen.findByText(/applies the next time Elite starts/)).getAttribute("aria-live"), "Saved is announced").toBe("polite");
    expect(find(await previewAnswer("callouts"), "scan").enabled).toBe(false);

    const cd = screen.getByLabelText("Scans cooldown, seconds") as HTMLInputElement;
    expect(cd.value).toBe("30");
    await fireEvent.change(cd, { target: { value: "90" } });
    await screen.findByRole("button", { name: "Reset to 30 s" });
    expect(find(await previewAnswer("callouts"), "scan").cooldown_s).toBe(90);

    await fireEvent.change(cd, { target: { value: "soon" } });
    const refused = await screen.findByText(/enter a number of seconds from 0 to 86400/);
    expect(refused.getAttribute("aria-live"), "the error is announced").toBe("polite");
    expect(find(await previewAnswer("callouts"), "scan").cooldown_s).toBe(90);
    expect(cd.value, "the box shows the saved value, not the refused text").toBe("90");

    await fireEvent.click(screen.getByRole("button", { name: "Reset to 30 s" }));
    await screen.findByText(/applies the next time/);
    expect(find(await previewAnswer("callouts"), "scan").cooldown_s).toBe(30);
  });

  it("turns the in-flight corner popups off and on again", async () => {
    startPreview("/?core=ready");
    render(Callouts);
    const popups = await screen.findByRole("group", { name: "In-flight corner popups on or off" });
    const pressed = (name: string) => within(popups).getByRole("button", { name }).getAttribute("aria-pressed");
    expect(pressed("On"), "on until turned off").toBe("true");

    await fireEvent.click(within(popups).getByRole("button", { name: "Off" }));
    await waitFor(() => expect(pressed("Off")).toBe("true"));
    expect((await previewAnswer("callouts")).corner_popups).toBe(false);

    await fireEvent.click(within(popups).getByRole("button", { name: "On" }));
    await waitFor(() => expect(pressed("On")).toBe("true"));
    expect((await previewAnswer("callouts")).corner_popups).toBe(true);
  });
});
