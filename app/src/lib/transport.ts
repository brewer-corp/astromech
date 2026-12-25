/**
 * The window's one way to its backend. `call` sends a command and `subscribe` takes what the
 * backend pushes: one of the core's topics ("input", "route"), or a command's progress, published
 * on the command's own name ("neutron_download"). Which backend answers is picked on each call,
 * the first of these that applies (`transport`):
 *
 * 1. a transport a test set (`setTransport`);
 * 2. the dev bridge, in `ASTROMECH_WORLD=<dir> pnpm dev` (app/dev/bridge.ts, a Vite plugin that
 *    defines `VITE_ASTROMECH_BRIDGE`): every call goes to the real core, headless on that world,
 *    through the dev server (lib/bridge.ts). The core's own pushes don't come through the bridge:
 *    a subscription to them never fires. Only the dev server has the bridge, so `pnpm build`
 *    drops it (scripts/check-dist.py);
 * 3. the core's own HTTP server, which also serves the page (lib/http.ts), when the page's shell
 *    gave it the run's token as `window.__ASTROMECH_SHELL__`: the Electron shell's preload, and
 *    the journeys' init script (app/journeys/harness.ts). Calls are `POST /api/call`, and the
 *    core's pushes a Server-Sent Events stream;
 * 4. the browser preview's fake answers (app/src/preview/), in `pnpm dev`, the tests and a
 *    preview build (scripts/preview-publish sets VITE_PREVIEW): main.ts and the tests' setup
 *    files load it, and it registers itself here (`usePreview`). This module never imports it:
 *    the preview imports the app's lib modules, so that would be an import cycle, and a module
 *    imported while the cycle loaded could be handed this one half-loaded. A plain `pnpm build`
 *    loads no preview, so the fake is dropped.
 *
 * A built page that nothing gave a token (the core's address typed into a browser) has no
 * backend: its calls fail saying so (`none`).
 */
import type { Commands } from "./api/commands";
import { httpTransport } from "./http";

/** The commands the window may send (exposure `window`); a `local` one (`quit`) doesn't typecheck. */
export type WindowCommand = { [K in keyof Commands]: Commands[K]["exposure"] extends "window" ? K : never }[keyof Commands];
/** Command `K`'s arguments (`null`: none). A string is the request's text (the voice tester's
 * phrase), which the core takes as such. */
export type Args<K extends keyof Commands> = Commands[K]["args"];
/** Command `K`'s reply (the envelope's `value`). */
export type Reply<K extends keyof Commands> = Commands[K]["reply"];
/** `call`'s arguments after the command: left out only for a command that takes none (args
 * `null`); a command whose args may be null (`set_ptt` clears with `null`) still needs them. */
export type ArgList<K extends keyof Commands> = [Args<K>] extends [null] ? [args?: null] : [args: Args<K>];

/** A reply as the window shows it: the browser preview labels its samples ("Sample journal
 * history"), which the page shows beside them; the core never sends `source` for these. */
export type Sampled<T> = T & { source?: string };

/** The wire as each transport carries it; `call` below gives it the command map's types. */
export interface Transport {
  call(cmd: string, args?: unknown): Promise<unknown>;
  /** Returns the unsubscribe. */
  subscribe(topic: string, handler: (payload: unknown) => void): () => void;
  /** A browser preview's page option (`?q=`, `?device=`) or default for a remembered choice;
   * always null in the app. */
  option(name: string): string | null;
}

/** What command `C` reports before its reply (the generated map's `progress`), published on the
 * topic named after the command: `subscribe<Progress<"neutron_download">>("neutron_download", …)`. */
export type Progress<C extends keyof Commands> = Commands[C] extends { progress: infer P } ? P : never;

const local = new Map<string, Set<(payload: unknown) => void>>();
const publish = (topic: string, payload: unknown) => {
  for (const h of local.get(topic) ?? []) h(payload);
};
/** Take what is published here on `topic`; returns the unsubscribe. */
const listen = (topic: string, handler: (payload: unknown) => void) => {
  const set = local.get(topic) ?? new Set();
  local.set(topic, set.add(handler));
  return () => void set.delete(handler);
};

/** No backend: every call fails, as a string like the core's own errors, and nothing is pushed. */
const none: Transport = {
  call: (cmd) => Promise.reject(`this page was not opened by astromech, so ${cmd} has no core to go to`),
  subscribe: listen,
  option: () => null,
};

/** The dev bridge, when the dev server has it on (the plugin defines the call's path). */
const bridge: Transport | null =
  import.meta.env.DEV && import.meta.env.VITE_ASTROMECH_BRIDGE
    ? {
        call(cmd, args) {
          const path = import.meta.env.VITE_ASTROMECH_BRIDGE!;
          return import("./bridge").then((b) => b.bridgeCall(path, cmd, args, (p) => publish(cmd, p)));
        },
        // A command's progress (published above); the core's own pushes never come.
        subscribe: listen,
        option: () => null,
      }
    : null;

/** The page talks to the real core through the dev bridge (`ASTROMECH_WORLD=<dir> pnpm dev`). */
export const bridged = (): boolean => bridge !== null;

/** The core's HTTP server, once the page's shell is seen to have given its token. Looked for on
 * each call until then, and kept: the shell sets it before any of the page's scripts run. */
let http: Transport | null = null;
const shell = (): Transport | null => {
  const token = typeof window === "undefined" ? undefined : window.__ASTROMECH_SHELL__?.token;
  return (http ??= token ? httpTransport(token, { publish, listen }) : null);
};

/** The page was loaded by a shell that gave it the core's token: it talks to the core's HTTP
 * server, which served it. */
export const shelled = (): boolean => shell() !== null;

let current: Transport | null = null;
let preview: Transport | null = null;
const transport = () => current ?? bridge ?? shell() ?? preview ?? none;

/** The browser preview's fake answers (app/src/preview/transport.ts, when it loads). */
export function usePreview(t: Transport): void {
  preview = t;
}

/** Answer the window's calls with `t` from now on (tests). */
export function setTransport(t: Transport): void {
  current = t;
}

/** Send `cmd` with its arguments; the reply is the core's, typed by the generated command map. */
export function call<K extends WindowCommand>(cmd: K, ...[args]: ArgList<K>): Promise<Reply<K>> {
  return transport().call(cmd, args) as Promise<Reply<K>>;
}

export function subscribe<T>(topic: string, handler: (payload: T) => void): () => void {
  return transport().subscribe(topic, handler as (payload: unknown) => void);
}

/** See {@link Transport.option}. */
export function previewOption(name: string): string | null {
  return transport().option(name);
}
