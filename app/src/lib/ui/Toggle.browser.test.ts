import "../../design/tokens.css";
import { afterEach, expect, it, vi } from "vitest";
import { userEvent } from "vitest/browser";
import { cleanup, render, screen } from "@testing-library/svelte";
import Toggle from "./Toggle.svelte";

afterEach(cleanup);

it("asks for the other state on a click or the keyboard, and is as wide on as off", async () => {
  const onchange = vi.fn();
  const { rerender } = render(Toggle, { checked: false, label: "Start with Windows", onchange });
  const off = screen.getByRole("switch", { name: "Start with Windows", checked: false });
  const { width, height } = off.getBoundingClientRect();
  await userEvent.click(off);
  expect(onchange).toHaveBeenLastCalledWith(true);
  expect(off.getAttribute("aria-checked"), "it shows what it is told, not what was asked").toBe("false");

  await rerender({ checked: true, label: "Start with Windows", onchange });
  const on = screen.getByRole("switch", { checked: true });
  expect(on.getBoundingClientRect()).toMatchObject({ width, height });
  on.focus();
  await userEvent.keyboard(" ");
  expect(onchange).toHaveBeenLastCalledWith(false);
});
