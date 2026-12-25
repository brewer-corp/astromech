import { describe, expect, it } from "vitest";
import { flushWindowState, getWindowState, hydrateWindowState, resetWindowState, setWindowState } from "./windowState.svelte";
import { answer, watch } from "../test/transport";

describe("windowState", () => {
  it("hydrates from the core without overwriting keys edited while hydration is in flight", async () => {
    let finish!: (reply: { ok: true; entries: Record<string, string> }) => void;
    answer("window_state", () => new Promise((r) => (finish = r)));

    const hydrating = hydrateWindowState();
    setWindowState("astromech.activity", "mining");
    finish({ ok: true, entries: { "astromech.activity": "trading", "astromech.preset": "/binds/Alt.4.2.binds" } });

    expect(await hydrating).toBe(true);
    expect(getWindowState("astromech.activity")).toBe("mining");
    expect(getWindowState("astromech.preset")).toBe("/binds/Alt.4.2.binds");
  });

  it("retries hydration after a failed read and persists writes in order", async () => {
    let attempts = 0;
    answer("window_state", () =>
      ++attempts === 1 ? { ok: false, error: "core not ready" } : { ok: true, entries: { "astromech.routeCollapsed": "1" } },
    );
    const writes = watch("set_window_state");

    expect(await hydrateWindowState()).toBe(false);
    expect(getWindowState("astromech.routeCollapsed")).toBeNull();
    expect(await hydrateWindowState()).toBe(true);
    expect(getWindowState("astromech.routeCollapsed")).toBe("1");

    setWindowState("astromech.activity", "trading");
    setWindowState("astromech.activity", "mining");
    setWindowState("astromech.activity", null);
    await flushWindowState();

    expect(writes.mock.calls.map(([a]) => a)).toEqual([
      { key: "astromech.activity", value: "trading" },
      { key: "astromech.activity", value: "mining" },
      { key: "astromech.activity", value: null },
    ]);
    expect(getWindowState("astromech.activity")).toBeNull();

    resetWindowState();
    expect(getWindowState("astromech.routeCollapsed")).toBeNull();
  });
});
