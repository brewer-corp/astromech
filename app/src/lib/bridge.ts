/**
 * The dev bridge's page side: a call posted to the dev server's `/__astromech/call`, which the
 * Vite plugin (app/dev/bridge.ts) sends to the headless core of `ASTROMECH_WORLD=<dir> pnpm dev`
 * and answers with the core's reply lines as they come (NDJSON): progress, then the envelope.
 * lib/transport.ts loads this only in the dev server with the plugin on, so `pnpm build` drops it
 * (scripts/check-dist.py).
 */
import { reply } from "./http";

/** Post `cmd` with `args` to `path`; resolves the core's value, rejects with its error (a string,
 * as Tauri's invoke rejects with the shell's), and gives each progress value to `progress`. The
 * reply's lines are the ones the core's own HTTP server sends (lib/http.ts). */
export async function bridgeCall(path: string, cmd: string, args: unknown, progress: (p: unknown) => void): Promise<unknown> {
  const res = await fetch(path, { method: "POST", headers: { "content-type": "application/json" }, body: JSON.stringify({ cmd, args: args ?? null }) });
  return reply(res, cmd, progress, "the dev bridge");
}
