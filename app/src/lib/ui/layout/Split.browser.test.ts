// The inspector drawer over a page's content (DESIGN.md Inspector drawer), with the design tokens
// loaded so the drawer has its real width.
import "../../../design/tokens.css";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { page, userEvent } from "vitest/browser";
import { cleanup, render, screen } from "@testing-library/svelte";
import { createRawSnippet } from "svelte";
import Dialog from "../Dialog.svelte";
import Split from "./Split.svelte";

const html = (markup: string) => createRawSnippet(() => ({ render: () => markup }));
const children = html(`<div class="list"><button>Iron</button><button>Zinc</button></div>`);
const panel = html(`<div><label>Grade <select><option>1</option><option>2</option></select></label></div>`);
const onclose = vi.fn();
const drawer = () => screen.queryByRole("complementary", { name: "Details" });

/** The page with nothing selected, then "Iron" clicked and its drawer open. */
async function open() {
  const { rerender } = render(Split, { children, panel: null, selected: null, onclose });
  const list = document.querySelector(".list")!;
  const before = list.getBoundingClientRect();
  expect(drawer()).toBeNull();
  onclose.mockImplementation(() => void rerender({ children, panel: null, selected: null, onclose }));
  await userEvent.click(screen.getByRole("button", { name: "Iron" }));
  await rerender({ children, panel, selected: "iron", onclose });
  return { list, before };
}

beforeEach(() => onclose.mockReset());
afterEach(cleanup);

it("opens over the content without moving or narrowing it, and leaves it in use", async () => {
  const { list, before } = await open();
  expect(drawer()!.getBoundingClientRect().right).toBe(document.documentElement.clientWidth);
  expect(list.getBoundingClientRect()).toEqual(before);
  expect(document.activeElement, "the keyboard stays in the list").toBe(screen.getByRole("button", { name: "Iron" }));
});

it("slides the content only as far as brings the selected item out from under it, and back on closing", async () => {
  const row = html(`<div style="display: flex; justify-content: space-between"><button>Iron</button><button class="sel">Zinc</button></div>`);
  const zinc = () => screen.getByRole("button", { name: "Zinc" }).getBoundingClientRect();
  const { rerender } = render(Split, { children: row, panel: null, selected: null, onclose });
  const before = zinc();
  await rerender({ children: row, panel, selected: "zinc", onclose });
  const edge = drawer()!.getBoundingClientRect().left;
  expect(before.right, "it would be covered").toBeGreaterThan(edge);
  expect(zinc().right).toBeLessThan(edge);
  expect(edge - zinc().right).toBeLessThan(20);
  await rerender({ children: row, panel: null, selected: null, onclose });
  expect(zinc()).toEqual(before);
});

it("slides the content back when the window widens until the drawer covers nothing", async () => {
  const row = html(`<div style="width: 600px; display: flex; justify-content: space-between"><button>Iron</button><button class="sel">Zinc</button></div>`);
  const left = () => screen.getByRole("button", { name: "Iron" }).getBoundingClientRect().left;
  await page.viewport(620, 800);
  try {
    const { rerender } = render(Split, { children: row, panel: null, selected: null, onclose });
    const rest = left();
    await rerender({ children: row, panel, selected: "zinc", onclose });
    expect(left(), "it slid").toBeLessThan(rest);
    await page.viewport(1400, 800);
    await vi.waitFor(() => expect(left()).toBe(rest));
  } finally {
    await page.viewport(1200, 800);
  }
});

it("closes on ×, and gives the keyboard back to the item it described", async () => {
  await open();
  await userEvent.click(screen.getByRole("button", { name: "Close details" }));
  await vi.waitFor(() => expect(drawer()).toBeNull());
  expect(onclose).toHaveBeenCalledOnce();
  expect(document.activeElement).toBe(screen.getByRole("button", { name: "Iron" }));
});

it("closes on Escape from the list, but not while a dropdown list or a dialog is open over it", async () => {
  await open();
  const select = screen.getByRole("combobox");
  await userEvent.click(select);
  expect(select.matches(":open")).toBe(true);
  await userEvent.keyboard("{Escape}");
  expect(onclose, "Escape closed the dropdown's list").not.toHaveBeenCalled();

  const shut = vi.fn(() => dialog.unmount());
  const dialog = render(Dialog, { title: "Import", onclose: shut, children: html("<p>Paste it</p>") });
  await userEvent.keyboard("{Escape}");
  expect(shut, "Escape closed the dialog").toHaveBeenCalledOnce();
  expect(onclose).not.toHaveBeenCalled();

  screen.getByRole("button", { name: "Iron" }).focus();
  await userEvent.keyboard("{Escape}");
  expect(onclose).toHaveBeenCalledOnce();
});
