/**
 * The core's HTTP server, faked at `fetch`, for the few tests of what the app makes of the real
 * core's answers: a failed call, a command that panicked, a core that is gone. Everywhere else
 * tests fake the transport itself (./transport.ts), which never fails the way the wire does.
 *
 * Importing this gives the page the token a shell gives it, so lib/transport.ts picks the HTTP
 * transport (lib/http.ts) over the browser preview the tests' setup registered, and what a test
 * sees went through the same code as in the app's window. `fakeCore` then answers each
 * `POST /api/call` the way the server does: the command's progress lines, then its envelope.
 */
import { afterEach, vi } from "vitest";

Object.defineProperty(window, "__ASTROMECH_SHELL__", { value: Object.freeze({ token: "0123456789abcdef" }), configurable: true });

export type Call = { cmd: string; args: unknown };
/**
 * What the core does with a call: its return is the reply's value, and a thrown string its error
 * (a command's own, or the line the registry answers when a handler panics). `progress` sends a
 * progress value before either.
 */
export type Answer = (call: Call, progress: (p: unknown) => void) => unknown;

export interface FakeCore {
  /** Every call the page sent, in order. */
  readonly sent: Call[];
  /** The core is gone: every request fails to connect. */
  down: boolean;
}

const real = globalThis.fetch;

/** Answer the page's calls with `answer` until the test ends. The core's own pushes
 * (`GET /api/events`) stay open and carry nothing. */
export function fakeCore(answer: Answer): FakeCore {
  const core: FakeCore = { sent: [], down: false };
  const line = (v: unknown) => new TextEncoder().encode(`${JSON.stringify(v)}\n`);
  vi.stubGlobal("fetch", (input: RequestInfo | URL, init?: RequestInit): Promise<Response> => {
    const url = typeof input === "string" ? input : input instanceof URL ? input.href : input.url;
    if (!url.startsWith("/api/")) return real(input, init);
    if (core.down) return Promise.reject(new TypeError("Failed to fetch"));
    if (url.startsWith("/api/events")) {
      const body = new ReadableStream<Uint8Array>({
        start: (c) => init?.signal?.addEventListener("abort", () => c.error(new DOMException("aborted", "AbortError"))),
      });
      return Promise.resolve(new Response(body, { status: 200, headers: { "content-type": "text/event-stream" } }));
    }
    const call = JSON.parse(String(init?.body)) as Call;
    core.sent.push(call);
    const body = new ReadableStream<Uint8Array>({
      async start(c) {
        try {
          const value = await answer(call, (p) => c.enqueue(line({ progress: p })));
          c.enqueue(line({ ok: true, value: value ?? null }));
        } catch (e) {
          c.enqueue(line({ ok: false, error: String(e) }));
        }
        c.close();
      },
    });
    return Promise.resolve(new Response(body, { status: 200, headers: { "content-type": "application/x-ndjson" } }));
  });
  return core;
}

afterEach(() => vi.unstubAllGlobals());
