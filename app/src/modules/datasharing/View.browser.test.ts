import { describe, expect, it } from "vitest";
import { render, screen, fireEvent, waitFor } from "@testing-library/svelte";
import View from "./View.svelte";
import Toasts from "../../lib/ui/Toasts.svelte";
import { answer, previewAnswer, startPreview } from "../../test/transport";

function on(hash = "") {
  startPreview(`/?core=ready${hash}`);
}

describe("Settings → Data sharing", () => {
  it("is off until switched on, and saves the switch", async () => {
    on();
    render(Toasts, { status: null });
    render(View);
    const share = await screen.findByRole("switch", { name: "Share with EDDN" });
    expect(share.getAttribute("aria-checked")).toBe("false");
    for (const [enabled, said] of [[true, /Sharing is on/], [false, /Sharing is off/]] as const) {
      await fireEvent.click(share);
      expect(await screen.findByText(said)).toBeTruthy();
      await waitFor(() => expect(share.getAttribute("aria-checked")).toBe(String(enabled)));
      expect((await previewAnswer("eddn_log")).enabled).toBe(enabled);
    }
  });

  it("stays off, with the reason under its row, when the change can't be saved", async () => {
    on();
    answer("set_eddn", () => ({ ok: false, error: "couldn't write astromech.toml" }));
    render(View);
    const share = await screen.findByRole("switch", { name: "Share with EDDN" });
    await fireEvent.click(share);
    expect((await screen.findByRole("alert")).textContent).toBe("Couldn't save: couldn't write astromech.toml");
    expect(share.getAttribute("aria-checked")).toBe("false");
  });

  it("shows the queue, the last send and the last error from a failed send", async () => {
    on();
    render(View);
    await fireEvent.click(await screen.findByRole("switch", { name: "Share with EDDN" }));
    expect(await screen.findByText(/journal\/1 · HTTP 503: Service Unavailable; retry in 60 s/)).toBeTruthy();
    expect(screen.getByText(/commodity\/3$/)).toBeTruthy();
    expect(await screen.findByText("1")).toBeTruthy();
  });

  it("EDSM: the name and key are saved, the key is never shown, and upload needs both", async () => {
    on();
    render(View);
    await fireEvent.click(await screen.findByRole("switch", { name: "Upload to EDSM" }));
    expect(await screen.findByText("Needs your commander name")).toBeTruthy();
    await fireEvent.input(screen.getByLabelText("Commander name"), { target: { value: "Jameson" } });
    await fireEvent.click(screen.getByRole("button", { name: "Save commander name" }));
    expect(await screen.findByText("Needs your API key")).toBeTruthy();
    expect((await previewAnswer("edsm_status")).commander).toBe("Jameson");
    const key = screen.getByLabelText("API key") as HTMLInputElement;
    expect(key.type).toBe("password");
    await fireEvent.input(key, { target: { value: "s3cret" } });
    await fireEvent.click(screen.getByRole("button", { name: "Save API key" }));
    await waitFor(() => expect(key.value).toBe(""));
    expect((await previewAnswer("edsm_status")).uploading).toBe(true);
    expect(document.body.textContent).not.toContain("s3cret");
    await fireEvent.click(screen.getByRole("button", { name: "Remove API key" }));
    expect(await screen.findByText("Needs your API key")).toBeTruthy();
  });

  it("EDSM: shows the flight log", async () => {
    on();
    render(View);
    await fireEvent.input(await screen.findByLabelText("Commander name"), { target: { value: "Jameson" } });
    await fireEvent.click(screen.getByRole("button", { name: "Save commander name" }));
    await fireEvent.input(screen.getByLabelText("API key"), { target: { value: "k" } });
    await fireEvent.click(screen.getByRole("button", { name: "Save API key" }));
    const show = screen.getByRole("button", { name: "Show flight log" }) as HTMLButtonElement;
    await waitFor(() => expect(show.disabled).toBe(false));
    await fireEvent.click(show);
    expect(await screen.findByText("2 systems in the last week")).toBeTruthy();
    expect(screen.getByText("Achenar")).toBeTruthy();
    expect(screen.getByText("First to report")).toBeTruthy();
  });
});
