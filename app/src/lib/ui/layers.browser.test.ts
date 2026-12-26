import { afterEach, expect, it, vi } from "vitest";
import { cleanup, fireEvent, render, screen } from "@testing-library/svelte";
import { layer } from "./layers";
import Menu from "./Menu.svelte";

afterEach(cleanup);

it("closes an open menu before the page under it, wherever the keyboard is, and leaves both to a control that took the key", async () => {
  const page = vi.fn();
  render(Menu, { label: "More", items: [{ label: "Clear route", onselect: () => {} }] });
  await fireEvent.click(screen.getByRole("button", { name: "More" }));
  const leave = layer("page", page); // opens later, but under the menu

  const took = (e: Event) => e.preventDefault();
  document.body.addEventListener("keydown", took, { once: true });
  await fireEvent.keyDown(document.body, { key: "Escape" });
  expect(screen.getByRole("menu"), "a control took the key").toBeTruthy();

  await fireEvent.keyDown(document.body, { key: "Escape" });
  expect(screen.queryByRole("menu")).toBeNull();
  expect(page).not.toHaveBeenCalled();
  await fireEvent.keyDown(document.body, { key: "Escape" });
  expect(page).toHaveBeenCalledOnce();
  leave();
});
