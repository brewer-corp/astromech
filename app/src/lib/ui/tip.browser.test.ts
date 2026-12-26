import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { userEvent } from "vitest/browser";
import { cleanup, fireEvent, render, screen } from "@testing-library/svelte";
import IconButton from "./IconButton.svelte";
import Button from "./Button.svelte";
import { DELAY_MS, tip } from "./tip";
import { createRawSnippet } from "svelte";
import { createAttachmentKey } from "svelte/attachments";
import "../../design/tokens.css";

// What is drawn, with the window's stylesheet: a rule that overrides `hidden` would leave it up.
const shown = () => [...document.querySelectorAll<HTMLElement>(".tip")].filter((t) => t.checkVisibility());
const words = (s: string) => createRawSnippet(() => ({ render: () => `<span>${s}</span>` }));

describe("Tip", () => {
  beforeEach(() => void vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout"] }));
  afterEach(() => {
    cleanup();
    vi.useRealTimers();
  });
  /** The pointer or focus stays where it is until the tip is due. */
  const rest = () => vi.advanceTimersByTime(DELAY_MS);

  it("shows once the pointer has rested on a target, and goes when it leaves", async () => {
    render(IconButton, { icon: "add-stop", label: "Add Sol as a stop" });
    render(IconButton, { icon: "destination", label: "Set Sol as the destination", tip: "Set Sol as the destination (replaces the route)" });
    const [add, dest] = screen.getAllByRole("button");

    // Sweeping over the first on the way to the second shows neither.
    await fireEvent.pointerEnter(add!);
    vi.advanceTimersByTime(DELAY_MS - 1);
    await fireEvent.pointerLeave(add!);
    await fireEvent.pointerEnter(dest!);
    vi.advanceTimersByTime(DELAY_MS - 1);
    expect(shown()).toEqual([]);

    vi.advanceTimersByTime(1);
    expect(shown().map((t) => t.textContent)).toEqual(["Set Sol as the destination (replaces the route)"]);
    await fireEvent.pointerLeave(dest!);
    expect(shown()).toEqual([]);
  });

  it("goes on a press, and answers at once when the press changes its words", async () => {
    const { rerender } = render(IconButton, { icon: "copy", label: "Copy Sol" });
    const copy = screen.getByRole("button");
    await userEvent.hover(copy);
    rest();
    expect(shown().map((t) => t.textContent)).toEqual(["Copy Sol"]);

    await fireEvent.pointerDown(copy);
    expect(shown()).toEqual([]);
    await rerender({ icon: "copied", label: "Copy Sol", tip: "Copied" });
    expect(shown().map((t) => t.textContent)).toEqual(["Copied"]);
    await userEvent.unhover(copy);
  });

  it("goes on Escape and on scroll, plain or rich", async () => {
    render(IconButton, { icon: "copy", label: "Copy Sol" });
    const copy = screen.getByRole("button");
    const mark = document.createElement("span");
    document.body.append(mark);
    const off = tip({ title: "Coriolis Starport", note: "Large pads", stop: false })(mark);

    await fireEvent.pointerEnter(copy);
    rest();
    expect(shown()).toHaveLength(1);
    await fireEvent.keyDown(document, { key: "Escape" });
    expect(shown()).toEqual([]);

    await fireEvent.pointerEnter(mark);
    rest();
    expect(shown().map((t) => t.textContent)).toEqual(["Coriolis StarportLarge pads"]);
    await fireEvent.keyDown(document, { key: "Escape" });
    expect(shown()).toEqual([]);

    await fireEvent.pointerEnter(copy);
    rest();
    expect(shown()).toHaveLength(1);
    await fireEvent.scroll(window);
    expect(shown()).toEqual([]);
    if (off) off();
    mark.remove();
  });

  it("keeps showing on keyboard focus when its words change", async () => {
    const { rerender } = render(IconButton, { icon: "copy", label: "Copy Sol" });
    await userEvent.tab();
    rest();
    await rerender({ icon: "copy", label: "Copy Sol", tip: "Copied" });
    expect(shown().map((t) => t.textContent)).toEqual(["Copied"]);
  });

  it("shows on keyboard focus, and screen readers get the same words", async () => {
    render(Button, { children: words("Spansh"), [createAttachmentKey()]: tip("Open Sol on Spansh") });
    render(IconButton, { icon: "copy", label: "Copy Sol" });

    await userEvent.tab();
    const spansh = screen.getByRole("button", { name: "Spansh", description: "Open Sol on Spansh" });
    expect(document.activeElement).toBe(spansh);
    rest();
    expect(shown().map((t) => t.textContent)).toEqual(["Open Sol on Spansh"]);

    await userEvent.tab();
    rest();
    expect(shown().map((t) => t.textContent)).toEqual(["Copy Sol"]);
    // Its tip is its name: it isn't read twice.
    expect(screen.getByRole("button", { name: "Copy Sol" }).hasAttribute("aria-describedby")).toBe(false);
  });

  it("gives a plain element a tab stop, and a repeated mark none", async () => {
    const host = document.createElement("div");
    host.innerHTML = `<span id="fact">12.4</span><span id="mark" role="img" aria-label="Coriolis Starport"></span>`;
    document.body.append(host);
    const offFact = tip("Full tank and full cargo")(host.querySelector("#fact")!);
    const offMark = tip({ title: "Coriolis Starport", stop: false })(host.querySelector("#mark")!);

    expect(host.querySelector<HTMLElement>("#fact")!.tabIndex).toBe(0);
    expect(host.querySelector("#mark")!.hasAttribute("tabindex")).toBe(false);

    if (offFact) offFact();
    if (offMark) offMark();
    host.remove();
  });
  it("sits beside its target and inside the window at the largest Text size", async () => {
    const root = document.documentElement;
    root.style.fontSize = "130%";
    const host = document.createElement("div");
    host.innerHTML = `<button style="position:fixed;top:4px;right:4px">Help</button><span style="position:fixed;top:300px;left:200px">12.4</span>`;
    document.body.append(host);
    const [help, value] = [host.querySelector("button")!, host.querySelector("span")!];
    const offs = [tip("Open this page's guide in your browser")(help), tip("Full tank and full cargo")(value)];
    try {
      for (const [target, side] of [[help, "below"], [value, "above"]] as const) {
        await fireEvent.pointerEnter(target);
        rest();
        const t = target.getBoundingClientRect();
        const b = shown()[0]!.getBoundingClientRect();
        expect(b.left).toBeGreaterThanOrEqual(0);
        expect(b.right).toBeLessThanOrEqual(window.innerWidth);
        // The gap is 0.5rem, 10.4 px at 130 percent: within a few px of its edge.
        const gap = side === "below" ? b.top - t.bottom : t.top - b.bottom;
        expect(gap).toBeGreaterThan(0);
        expect(gap).toBeLessThan(20);
        expect(b.left).toBeLessThan(t.right);
        expect(b.right).toBeGreaterThan(t.left);
        await fireEvent.pointerLeave(target);
      }
    } finally {
      for (const off of offs) if (off) off();
      host.remove();
      root.style.fontSize = "";
    }
  });
});
