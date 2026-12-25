/**
 * The page's transport to the core's localhost HTTP server (crates/astromech-core/src/http), which
 * also serves the page: the app's window in its Electron shell, and the journeys' browser.
 * lib/transport.ts picks it when the page's shell gave it the run's token
 * (`window.__ASTROMECH_SHELL__`).
 *
 * - A call is `POST /api/call` with `{cmd, args}`, answered as NDJSON while the command runs: its
 *   progress lines, published on the command's name, then the envelope ({@link reply}).
 * - A subscription to one of the core's own topics ({@link PUSHED}) is `GET /api/events`, a
 *   Server-Sent Events stream read with `fetch`, open while the topic has a subscriber. `input` is
 *   every press on the PC, so its stream is open only while a page that needs presses is mounted
 *   (press-to-bind, the key tester), and the core listens for presses only meanwhile.
 *
 * The token goes in each request's `Authorization` header, never in a URL: a URL ends up in
 * history, logs and referrers. `EventSource` can't send a header, which is why the stream is read
 * with `fetch`. Both paths are the page's own origin, as the server requires.
 */
import type { Transport } from "./transport";

type Handler = (payload: unknown) => void;

/** lib/transport.ts's own topics: a command's progress is published on its name. */
export interface Topics {
  publish(topic: string, payload: unknown): void;
  /** Returns the unsubscribe. */
  listen(topic: string, handler: Handler): () => void;
}

/** The topics the core pushes (http/events.rs `Topic`); any other is a command's progress. */
export const PUSHED: ReadonlySet<string> = new Set(["route", "status", "callout", "input"]);

/** How long after a stream drops the page asks for it again, as an `EventSource` would. */
const RETRY_MS = 2000;

type Line = { progress: unknown } | { ok: true; value: unknown } | { ok: false; error: string };

/**
 * A call's reply, read as it arrives: each progress value goes to `progress`, and the envelope
 * settles it, resolving the core's value or rejecting with its error (a string, as the window's
 * pages expect). `from` names who answered, for a reply that ends without its envelope.
 */
export async function reply(res: Response, cmd: string, progress: Handler, from: string): Promise<unknown> {
  if (!res.body) return Promise.reject(`${from} answered ${cmd} with ${res.status} and no body`);
  const reader = res.body.pipeThrough(new TextDecoderStream()).getReader();
  let buffered = "";
  for (;;) {
    const { done, value } = await reader.read();
    buffered += value ?? "";
    let end: number;
    while ((end = buffered.indexOf("\n")) >= 0) {
      const line = JSON.parse(buffered.slice(0, end)) as Line;
      buffered = buffered.slice(end + 1);
      if ("progress" in line) progress(line.progress);
      else {
        void reader.cancel();
        return line.ok ? line.value : Promise.reject(line.error);
      }
    }
    if (done) return Promise.reject(`${from} closed before the core answered ${cmd} (${res.status})`);
  }
}

/** Give `on` each event of a Server-Sent Events body (`event: <topic>\ndata: <json>\n\n`) until
 * it ends. Comment frames, which the server opens the stream with, are skipped. */
async function events(body: NonNullable<Response["body"]>, on: (topic: string, payload: unknown) => void): Promise<void> {
  const reader = body.pipeThrough(new TextDecoderStream()).getReader();
  let buffered = "";
  for (;;) {
    const { done, value } = await reader.read();
    if (done) return;
    buffered += value;
    let end: number;
    while ((end = buffered.indexOf("\n\n")) >= 0) {
      const frame = buffered.slice(0, end).split("\n");
      buffered = buffered.slice(end + 2);
      const field = (name: string) => frame.find((l) => l.startsWith(`${name}: `))?.slice(name.length + 2);
      const [topic, data] = [field("event"), field("data")];
      if (topic !== undefined && data !== undefined) on(topic, JSON.parse(data));
    }
  }
}

/** Keep `topic`'s stream open, publishing what it carries, until the returned stop is called. A
 * stream that drops is asked for again; one the server refuses is not. */
function follow(topic: string, authorization: string, publish: Topics["publish"]): () => void {
  const stopped = new AbortController();
  let retry: ReturnType<typeof setTimeout> | undefined;
  const run = async (): Promise<void> => {
    try {
      const res = await fetch(`/api/events?topics=${topic}`, { headers: { authorization, accept: "text/event-stream" }, signal: stopped.signal });
      if (!res.ok || !res.body) {
        console.error(`astromech: the core refused the ${topic} stream (${res.status}): ${await res.text()}`);
        return;
      }
      await events(res.body, publish);
    } catch {
      // Stopped, or the connection dropped: the next lines tell them apart.
    }
    if (!stopped.signal.aborted) retry = setTimeout(() => void run(), RETRY_MS);
  };
  void run();
  return () => {
    stopped.abort();
    clearTimeout(retry);
  };
}

/** The transport for a page whose shell gave it `token`. */
export function httpTransport(token: string, topics: Topics): Transport {
  const authorization = `Bearer ${token}`;
  /** The open streams, one a topic, with how many subscribers each has. */
  const streams = new Map<string, { subscribers: number; stop: () => void }>();
  return {
    async call(cmd, args) {
      let res: Response;
      try {
        res = await fetch("/api/call", { method: "POST", headers: { authorization, "content-type": "application/json" }, body: JSON.stringify({ cmd, args: args ?? null }) });
      } catch (e) {
        return Promise.reject(`the core didn't answer ${cmd}: ${e instanceof Error ? e.message : String(e)}`);
      }
      if (!res.ok) return Promise.reject(`the core refused ${cmd} (${res.status}): ${await res.text()}`);
      return reply(res, cmd, (p) => topics.publish(cmd, p), "the core");
    },
    subscribe(topic, handler) {
      const unlisten = topics.listen(topic, handler);
      if (!PUSHED.has(topic)) return unlisten;
      const stream = streams.get(topic) ?? { subscribers: 0, stop: follow(topic, authorization, topics.publish) };
      streams.set(topic, stream);
      stream.subscribers++;
      let subscribed = true;
      return () => {
        if (!subscribed) return;
        subscribed = false;
        unlisten();
        if (--stream.subscribers > 0) return;
        streams.delete(topic);
        stream.stop();
      };
    },
    option: () => null,
  };
}
