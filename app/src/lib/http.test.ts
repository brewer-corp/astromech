import { afterEach, expect, it, vi } from "vitest";

// A page its shell gave the core's token (the Electron shell's preload, the journeys' init script)
// talks to the core's own HTTP server (lib/http.ts): calls as POST /api/call, read as NDJSON, and
// the core's pushes as one Server-Sent Events stream a topic. The server is faked at fetch, with
// lines and frames split across chunks as a stream may deliver them; the journeys run the same
// transport against the real core.
const TOKEN = "0123456789abcdef";

function streamed(type: string, ...chunks: string[]): Response {
  const body = new ReadableStream<Uint8Array>({
    start(c) {
      for (const s of chunks) c.enqueue(new TextEncoder().encode(s));
      c.close();
    },
  });
  return new Response(body, { status: 200, headers: { "content-type": type } });
}

/** An event stream the test feeds and the page reads; it ends when the page aborts it. */
function live(init: RequestInit | undefined) {
  let feed!: ReadableStreamDefaultController<Uint8Array>;
  const body = new ReadableStream<Uint8Array>({ start: (c) => void (feed = c) });
  init?.signal?.addEventListener("abort", () => feed.error(new DOMException("aborted", "AbortError")));
  return { response: new Response(body, { status: 200, headers: { "content-type": "text/event-stream" } }), send: (s: string) => feed.enqueue(new TextEncoder().encode(s)) };
}

type Fetch = (url: string, init?: RequestInit) => Promise<Response>;

/** lib/transport, loaded fresh in a page whose shell gave it the token, with `fetch` answering. */
async function shelled(fetch: Fetch) {
  vi.stubGlobal("window", { __ASTROMECH_SHELL__: Object.freeze({ token: TOKEN }) });
  vi.stubGlobal("fetch", fetch);
  vi.resetModules();
  return await import("./transport");
}

afterEach(() => {
  vi.unstubAllEnvs();
  vi.unstubAllGlobals();
  vi.resetModules();
});

it("posts a call with the token as a bearer header and publishes its progress on the command's name", async () => {
  const fetch = vi.fn<Fetch>(() => Promise.resolve(streamed("application/x-ndjson", '{"progress":{"done":1,"tot', 'al":4}}\n{"progress":{"done":4,"total":4}}\n{"ok":true,', '"value":{"file":null,"error":null}}\n')));
  const t = await shelled(fetch);
  // The browser preview is registered too, as a preview build's main.ts registers it: the shell's
  // token still picks the core.
  t.usePreview({ call: () => Promise.reject("the preview answered"), subscribe: () => () => {}, option: () => "preview" });
  expect(t.shelled()).toBe(true);
  const seen: unknown[] = [];
  const off = t.subscribe("neutron_download", (p) => seen.push(p));
  await expect(t.call("neutron_download")).resolves.toEqual({ file: null, error: null });
  off();
  expect(seen).toEqual([
    { done: 1, total: 4 },
    { done: 4, total: 4 },
  ]);
  // A command's progress is no topic of the core's: only the call went out.
  expect(fetch).toHaveBeenCalledTimes(1);
  const [url, init] = fetch.mock.calls[0]!;
  expect(url).toBe("/api/call");
  expect(init).toMatchObject({ method: "POST", headers: { authorization: `Bearer ${TOKEN}`, "content-type": "application/json" }, body: JSON.stringify({ cmd: "neutron_download", args: null }) });
  expect(t.previewOption("q")).toBeNull();
});

it("rejects with the core's error, and with the server's reason when it refuses the call", async () => {
  const answers = [streamed("application/x-ndjson", '{"ok":false,"error":"no position in the journal yet"}\n'), new Response("astromech-core refused the request: the request needs this run's token as a bearer token", { status: 401 })];
  const t = await shelled(() => Promise.resolve(answers.shift()!));
  await expect(t.call("galaxy_nearby", { query: "famine", origin: null, filters: null })).rejects.toBe("no position in the journal yet");
  await expect(t.call("status")).rejects.toMatch(/^the core refused status \(401\): astromech-core refused the request/);
});

it("a test's transport and the dev bridge come before the shell's", async () => {
  vi.stubEnv("VITE_ASTROMECH_BRIDGE", "/__astromech/call");
  const fetch = vi.fn<Fetch>(() => Promise.resolve(streamed("application/x-ndjson", '{"ok":true,"value":"from the bridge"}\n')));
  const t = await shelled(fetch);
  await expect(t.call("status")).resolves.toBe("from the bridge");
  expect(fetch.mock.calls[0]![0]).toBe("/__astromech/call");
  t.setTransport({ call: () => Promise.resolve("from the test"), subscribe: () => () => {}, option: () => null });
  await expect(t.call("status")).resolves.toBe("from the test");
  expect(fetch).toHaveBeenCalledTimes(1);
});

it("opens one event stream a topic while it has subscribers, with the token in a header and never in the URL", async () => {
  const streams: { url: string; init: RequestInit | undefined; send: (s: string) => void }[] = [];
  const t = await shelled((url, init) => {
    const { response, send } = live(init);
    streams.push({ url, init, send });
    return Promise.resolve(response);
  });
  const presses: unknown[] = [];
  const more: unknown[] = [];
  const routes: unknown[] = [];
  // Each resolves when its topic's last subscriber has had an event.
  let pressed!: () => void, routed!: () => void;
  const arrived = Promise.all([new Promise<void>((r) => (pressed = r)), new Promise<void>((r) => (routed = r))]);
  const offPresses = t.subscribe("input", (p) => presses.push(p));
  const offMore = t.subscribe("input", (p) => (more.push(p), pressed()));
  const offRoutes = t.subscribe("route", (p) => (routes.push(p), routed()));
  expect(streams.map((s) => s.url)).toEqual(["/api/events?topics=input", "/api/events?topics=route"]);
  for (const s of streams) {
    expect(s.url).not.toContain(TOKEN);
    expect(s.init?.headers).toMatchObject({ authorization: `Bearer ${TOKEN}` });
  }

  const press = { device: "Keyboard", key: "Key_L", kind: "key", down: true };
  streams[0]!.send(`: subscribed\n\nevent: input\ndata: ${JSON.stringify(press).slice(0, 20)}`);
  streams[0]!.send(`${JSON.stringify(press).slice(20)}\n\n`);
  streams[1]!.send('event: route\ndata: "settings"\n\n');
  await arrived;
  expect(routes).toEqual(["settings"]);
  expect(presses).toEqual([press]);
  expect(more).toEqual([press]);

  // The press stream stays open for its second subscriber, and closes with the last one.
  offPresses();
  expect(streams[0]!.init?.signal?.aborted).toBe(false);
  offMore();
  expect(streams[0]!.init?.signal?.aborted).toBe(true);
  expect(streams[1]!.init?.signal?.aborted).toBe(false);
  offRoutes();
  expect(streams[1]!.init?.signal?.aborted).toBe(true);
  expect(streams).toHaveLength(2);
});
