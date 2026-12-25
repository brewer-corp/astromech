import { beforeEach, describe, expect, it, vi } from "vitest";
import { fakeCore } from "../test/core";
import { coreCall, coreStatus } from "./core";
import { downloadNeutron, resetNeutronDownload, type NeutronProgress } from "./neutron";
import { loadTargets } from "./powerplay";

// In the app every call is a `POST /api/call` to the core's HTTP server
// (crates/astromech-core/src/http): what the window sends it, and what it makes of the answers.
beforeEach(() => resetNeutronDownload());

describe("the window's calls, over the core's HTTP server", () => {
  it("sends a command's args under the names the core takes", async () => {
    const core = fakeCore(() => ({ hits: [] }));
    await loadTargets("acquire", null, null, 30);
    expect(core.sent).toEqual([{ cmd: "powerplay_targets", args: { target: "acquire", origin: null, filters: null, within_ly: 30 } }]);
  });

  it("sends a string as it is (the core makes it the request's text) and no args as null", async () => {
    const core = fakeCore(() => ({ ok: true }));
    await coreCall("voice_test", "gear down");
    await coreCall("find_elite");
    expect(core.sent).toEqual([
      { cmd: "voice_test", args: "gear down" },
      { cmd: "find_elite", args: null },
    ]);
  });

  it("gives a core command's failed call as its reply's error, and a failed status as no core", async () => {
    const core = fakeCore(() => {
      throw "no journal folder is set";
    });
    expect(await coreCall("eddn_log")).toEqual({ ok: false, error: "no journal folder is set" });
    expect(await coreStatus()).toBeNull();
    expect(core.sent.map((s) => s.cmd)).toEqual(["eddn_log", "status"]);
    // The core is gone (it quit while the page was up): the same two shapes, naming the command.
    core.down = true;
    expect(await coreCall("eddn_log")).toEqual({ ok: false, error: "the core didn't answer eddn_log: Failed to fetch" });
    expect(await coreStatus()).toBeNull();
  });

  it("publishes a command's progress on the command's topic", async () => {
    let answer!: (v: unknown) => void;
    let progress!: (p: unknown) => void;
    const core = fakeCore((_call, p) => ((progress = p), new Promise((r) => (answer = r))));
    const seen: NeutronProgress[] = [];
    const w = downloadNeutron((p) => seen.push(p));
    await vi.waitFor(() => expect(core.sent).toHaveLength(1));
    expect(core.sent[0]!.cmd).toBe("neutron_download");
    progress({ done: 1, total: 4 });
    progress({ done: 4, total: 4 });
    answer({ file: null, error: null });
    await w.promise;
    expect(seen).toEqual([
      { done: 1, total: 4 },
      { done: 4, total: 4 },
    ]);
  });
});
