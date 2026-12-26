import { describe, expect, it } from "vitest";
import { render, screen, fireEvent, waitFor } from "@testing-library/svelte";
import Callouts from "./Callouts.svelte";
import Toasts from "../../lib/ui/Toasts.svelte";
import { previewAnswer, startPreview } from "../../test/transport";

const find = (r: Record<string, unknown>, id: string) =>
  (r.callouts as { id: string; enabled: boolean; cooldown_s: number }[]).find((c) => c.id === id)!;

describe("Settings → Callouts", () => {
  it("lists callouts, saves a switch and a cooldown, resets, and refuses a bad value", async () => {
    startPreview("/?core=ready");
    render(Toasts, { status: null });
    render(Callouts);
    const scans = await screen.findByRole("switch", { name: "Scans" });
    expect(scans.getAttribute("aria-checked")).toBe("true");
    expect(screen.getByRole("switch", { name: "Powerplay arrival" }).getAttribute("aria-checked")).toBe("false");

    await fireEvent.click(scans);
    expect(await screen.findByText("Saved. It applies the next time Elite starts.")).toBeTruthy();
    expect(scans.getAttribute("aria-checked")).toBe("false");
    expect(find(await previewAnswer("callouts"), "scan").enabled).toBe(false);

    const cd = screen.getByLabelText("Scans cooldown, seconds") as HTMLInputElement;
    expect(cd.value).toBe("30");
    await fireEvent.change(cd, { target: { value: "90" } });
    await screen.findByRole("button", { name: "Reset Scans to 30 s" });
    expect(find(await previewAnswer("callouts"), "scan").cooldown_s).toBe(90);

    await fireEvent.change(cd, { target: { value: "soon" } });
    const refused = await screen.findByRole("alert");
    expect(refused.textContent).toMatch(/number of seconds from 0 to 86400/);
    expect(scans.closest("[role=row]")!.contains(refused), "beside the callout it is about").toBe(true);
    expect(find(await previewAnswer("callouts"), "scan").cooldown_s).toBe(90);
    expect(cd.value, "the box shows the saved value, not the refused text").toBe("90");

    await fireEvent.click(screen.getByRole("button", { name: "Reset Scans to 30 s" }));
    await waitFor(() => expect(cd.value).toBe("30"));
    expect(screen.queryByRole("alert"), "the next change clears the error").toBeNull();
    expect(find(await previewAnswer("callouts"), "scan").cooldown_s).toBe(30);
  });

  it("turns the in-flight corner popups off and on again", async () => {
    startPreview("/?core=ready");
    render(Callouts);
    const popups = await screen.findByRole("switch", { name: "In-flight corner popups" });
    expect(popups.getAttribute("aria-checked"), "on until turned off").toBe("true");
    for (const on of [false, true]) {
      await fireEvent.click(popups);
      await waitFor(() => expect(popups.getAttribute("aria-checked")).toBe(String(on)));
      expect((await previewAnswer("callouts")).corner_popups).toBe(on);
    }
  });
});
