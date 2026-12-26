import { describe, expect, it } from "vitest";
import { fireEvent, render, screen, waitFor } from "@testing-library/svelte";
import ProspectorThresholds from "../../modules/settings/ProspectorThresholds.svelte";
import { startPreview } from "../../test/transport";

// A screen reader reads an alert when it appears, and again only when it goes and comes back. This
// checks that the same mistake twice does that.
describe("a row's error", () => {
  it("is announced again when the same mistake is made twice", async () => {
    startPreview("/?core=ready");
    const { container } = render(ProspectorThresholds);
    const box = await screen.findByLabelText("Painite threshold, percent");
    const shown: string[] = [];
    new MutationObserver(() => {
      const t = container.querySelector("[role=alert]")?.textContent ?? "";
      if ((shown.at(-1) ?? "") !== t) shown.push(t);
    }).observe(container, { childList: true, subtree: true });
    const error = "Enter a percentage from 0 to 100, or leave it empty to turn it off.";
    await fireEvent.change(box, { target: { value: "lots" } });
    await waitFor(() => expect(shown).toEqual([error]));
    await fireEvent.change(box, { target: { value: "lots" } });
    await waitFor(() => expect(shown).toEqual([error, "", error]));
  });
});
