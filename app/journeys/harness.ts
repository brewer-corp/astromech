/**
 * The journey harness (CONTRIBUTING.md, Tests: journeys). A journey is a user outcome that
 * crosses the page, the real core and a boundary, run by `node --test 'journeys/*.journey.ts'`
 * in app/. For each journey the harness starts:
 *
 * - one world core on a committed world (`startWorld`, app/dev/core.ts), whose own HTTP server
 *   (crates/astromech-core/src/http) serves the built page, app/dist, from `--assets-dir`, and
 *   answers the page's calls and its event streams: the page talks to the core as it does in the
 *   app's window, with no dev server and no proxy between them. `pnpm build` comes first
 *   ({@link builtPage} refuses a missing or stale build);
 * - a fresh Chromium context at the app window's 1200×800, with the run's token given to the
 *   page as the window's shell gives it (`window.__ASTROMECH_SHELL__`, {@link shell}), and its
 *   page's clock installed at the world header's `start` and paused there, so the page's timers
 *   (polls, debounces, a toast's dismissal) fire only when the journey calls `runFor`.
 *
 * It ends each journey by closing the page, then quitting the core, which must exit 0 with its
 * home empty and its temp world (`astromech-world-*`) gone. A page that loads a second time
 * fails the journey, and so does an error the page throws. On a failure the journey's Playwright
 * trace, a screenshot and the core's log are kept under journeys/results/<journey>/.
 *
 * Determinism: no sleeps, no wall-clock reads and no retries. A journey waits on the core's
 * observations (`wait`, `world_wait` with its own hang guard) or on the page (locator waits, or
 * `waitForFunction` with `polling: "mutation"`); timeouts only guard against a hang.
 */
import { closeSync, copyFileSync, existsSync, globSync, mkdirSync, mkdtempSync, openSync, readFileSync, rmdirSync, rmSync, statSync } from "node:fs";
import { createServer, type Server } from "node:net";
import { tmpdir } from "node:os";
import { basename, join, resolve } from "node:path";
import { after, test } from "node:test";
import { chromium, type Browser, type BrowserContext, type Page, type Request } from "playwright";
import { ROOT, startWorld, type WorldCore } from "../dev/core.ts";

/** app/. */
export const APP = join(ROOT, "app");
/** The built page (`pnpm build`), which the journey's core serves. */
const DIST = join(APP, "dist");
/** Where the page posts its calls (crates/astromech-core/src/http, app/src/lib/http.ts). */
const CALL_PATH = "/api/call";
/** Where the page reads the core's pushes, one stream per topic (`?topics=<topic>`). */
const EVENTS_PATH = "/api/events";
/** Where a failed journey's trace, screenshot and core log go (CI uploads it). */
export const RESULTS = join(APP, "journeys", "results");
/** The pattern the suite runs (`node --test 'journeys/*.journey.ts'` in app/). */
export const PATTERN = "journeys/*.journey.ts";

/** The app window's opening size (app/src-tauri/src/host.rs). */
const WINDOW = { width: 1200, height: 800 };
/** Hang guards, deciding nothing: a page wait, and a whole journey. */
const PAGE_GUARD_MS = 15_000;
const JOURNEY_GUARD_MS = 90_000;

/** What a journey gets. */
export interface Journey {
  /** The page, served by the journey's core, its clock paused at the world's start. */
  page: Page;
  /** The journey's world core: `step` (`world_step`), `wait` (`world_wait`), `observed`
   * (`world_observed`), the window's own calls (`callWindow`) and the tray's `open_window`
   * (`openWindow`). */
  core: Pick<WorldCore, "step" | "wait" | "observed" | "callWindow" | "openWindow">;
  /** The world's temp folder (`astromech-world-*`), which the core removes when it quits. */
  world: string;
  /** The core's current ephemeral HTTP port. */
  httpPort: number;
  /** Past onboarding (the window's `onboarding_done`, what Skip setup sends), then load the
   * page at `#/<route>`. Call it once: the page loads once per journey. */
  open(route: string): Promise<void>;
  /** Move the page's clock on by `ms`, firing the timers due. */
  runFor(ms: number): Promise<void>;
  /** The window's calls of `cmd` posted to the core so far, as the page sent them. */
  calls(cmd: string): Request[];
  /** Resolves once the core has answered the page's subscription to `topic` (its event stream
   * is open), so a push sent after it reaches the page. Call it before what subscribes. */
  subscribed(topic: string): Promise<void>;
  /** Resolves once every request the page made before it has reached the harness. */
  settled(): Promise<void>;
  /** Quit the core and close the browser context, start a fresh core on the same world folder
   * (guaranteed to bind a different ephemeral HTTP port) and open a brand-new browser context.
   * Requires `{ persist: true }` on {@link JourneyOptions}. */
  restart(): Promise<Journey>;
}

export interface JourneyOptions {
  /** The world, under the repository's worlds/ (`journeys/lookup-retry`). */
  world: string;
  /** Keep the world's working folder across {@link Journey.restart} calls; removed when the
   * journey ends. */
  persist?: boolean;
}

let browser: Promise<Browser> | null = null;
after(async () => {
  if (browser) await (await browser).close();
});

/** The world header's `start` (world.jsonl's first line), where the page's clock starts. */
export function worldStart(world: string): number {
  const header = JSON.parse(readFileSync(join(world, "world.jsonl"), "utf8").split("\n")[0]!) as { start?: string };
  const start = header.start ? Date.parse(header.start) : NaN;
  if (Number.isNaN(start)) throw new Error(`${world}/world.jsonl's header has no start time for the page's clock`);
  return start;
}

/** The journeys `node --test` finds, other than the harness's own test. */
export function journeysFound(): string[] {
  return globSync(PATTERN, { cwd: APP }).filter((f) => basename(f) !== "harness.journey.ts");
}

/**
 * The built page's folder. A journey runs the page as built, so it fails here, before it could
 * pass or fail on an old page, when there is no build or a file of the page's source is newer
 * than it (app/index.html and everything under app/src/, by modification time).
 */
export function builtPage(): string {
  const index = join(DIST, "index.html");
  if (!existsSync(index)) throw new Error(`the journeys run the built page and ${index} is missing: run pnpm build in app/ first`);
  const built = statSync(index).mtimeMs;
  const sources = ["index.html", ...globSync("src/**", { cwd: APP })];
  const newer = sources.find((f) => statSync(join(APP, f)).mtimeMs > built);
  if (newer) throw new Error(`app/dist is older than app/${newer}: run pnpm build in app/ again, so the journeys run the page as it is now`);
  return DIST;
}

/**
 * Give the page the run's token as the app's window gets it: its shell's preload exposes
 * `window.__ASTROMECH_SHELL__`, a frozen `{token}` the page can't replace, before any of the
 * page's scripts run. lib/transport.ts then talks to the core that served the page.
 */
function shell(token: string): void {
  Object.defineProperty(window, "__ASTROMECH_SHELL__", { value: Object.freeze({ token }), enumerable: true });
}

/** A journey: one node:test test with its own world core and browser context. */
export function journey(name: string, opts: JourneyOptions, fn: (j: Journey) => Promise<void>): void {
  test(name, { timeout: JOURNEY_GUARD_MS }, () => run(name, opts, fn));
}

/** Briefly occupy `port` on 127.0.0.1 so a restarted core must take a different ephemeral port. */
async function holdPort(port: number): Promise<Server | null> {
  const srv = createServer();
  return new Promise((done) => {
    srv.once("error", () => done(null));
    srv.listen(port, "127.0.0.1", () => done(srv));
  });
}

async function run(name: string, opts: JourneyOptions, fn: (j: Journey) => Promise<void>): Promise<void> {
  const world = resolve(ROOT, "worlds", opts.world);
  const start = worldStart(world);
  const out = join(RESULTS, name.replace(/[^a-z0-9]+/gi, "-").toLowerCase());
  rmSync(out, { recursive: true, force: true });
  mkdirSync(out, { recursive: true });
  const stderr = openSync(join(out, "core-stderr.log"), "w");
  const keepDir = opts.persist ? mkdtempSync(join(tmpdir(), "astromech-journey-world-")) : undefined;
  const active: { core: WorldCore | null; context: BrowserContext | null; page: Page | null } = {
    core: null,
    context: null,
    page: null,
  };
  const problems: string[] = [];
  let failure: unknown = null;

  const boot = async (): Promise<Journey> => {
    const started = await startWorld(world, { stderr, assets: builtPage(), ...(keepDir ? { worldDir: keepDir } : {}) });
    active.core = started;
    const ctx = await (browser ??= chromium.launch()).then((b) => b.newContext({ viewport: WINDOW }));
    active.context = ctx;
    await ctx.addInitScript(shell, started.contact.token);
    await ctx.tracing.start({ screenshots: true, snapshots: true });
    const p = await ctx.newPage();
    active.page = p;
    return driver(started, p, `http://127.0.0.1:${started.contact.http_port}`, start, problems, restart);
  };

  const restart = async (): Promise<Journey> => {
    if (!keepDir || !active.core) throw new Error("restart() requires { persist: true } on the journey");
    const oldPort = active.core.contact.http_port;
    const prevCore = active.core;
    const prevCtx = active.context;
    active.core = null;
    active.context = null;
    active.page = null;
    await prevCtx?.tracing.stop();
    await prevCtx?.close();
    const ended = await endCore(prevCore, true);
    if (ended) throw new Error(ended);
    const held = await holdPort(oldPort);
    try {
      const next = await boot();
      if (next.httpPort === oldPort) throw new Error(`restarted core reused HTTP port ${oldPort}`);
      return next;
    } finally {
      await new Promise<void>((done) => (held ? held.close(() => done()) : done()));
    }
  };

  try {
    await fn(await boot());
  } catch (e) {
    failure = e;
  }
  if (problems.length) failure = new Error(problems.join("\n"), failure ? { cause: failure } : undefined);
  if (failure) {
    if (active.page && !active.page.isClosed()) await active.page.screenshot({ path: join(out, "page.png") }).catch(() => {});
    await active.context?.tracing.stop({ path: join(out, "trace.zip") }).catch(() => {});
    const log = active.core && join(active.core.appDir, "logs", "astromech-core.log");
    if (log && existsSync(log)) copyFileSync(log, join(out, "astromech-core.log"));
  } else {
    // Stopped with no path, the trace is dropped and its temp folder removed.
    await active.context?.tracing.stop();
  }
  await active.context?.close();
  closeSync(stderr);
  const ended = active.core && (await endCore(active.core, Boolean(keepDir)));
  if (keepDir) rmSync(keepDir, { recursive: true, force: true });
  if (failure) throw failure;
  if (ended) throw new Error(ended);
  rmSync(out, { recursive: true, force: true });
  try {
    rmdirSync(RESULTS);
  } catch {
    // another journey's results are there
  }
}

/** The journey's view of its page and core. Fills `problems` with what fails the journey
 * whatever it waits on: an error the page throws, and a second load. */
function driver(core: WorldCore, page: Page, base: string, start: number, problems: string[], restart: () => Promise<Journey>): Journey {
  page.setDefaultTimeout(PAGE_GUARD_MS);
  page.on("pageerror", (e) => problems.push(`the page threw: ${e.stack ?? e.message}`));
  let loads = 0;
  page.on("load", () => {
    if (++loads === 1) return;
    problems.push("the page loaded again mid-journey");
    void page.close();
  });
  const called: Request[] = [];
  page.on("request", (r) => {
    if (new URL(r.url()).pathname === CALL_PATH) called.push(r);
  });
  const BARRIER = "/__journeys/settled/";
  let barriers = 0;
  let opened = false;
  return {
    page,
    core,
    world: tempWorld(core),
    httpPort: core.contact.http_port,
    async open(route) {
      if (opened) throw new Error("open() once per journey: the page loads once");
      opened = true;
      await core.callWindow("onboarding_done");
      // Installed, the page's clock runs on with real time; paused at once, it moves only on runFor.
      await page.clock.install({ time: start });
      await page.clock.pauseAt(start);
      // The barrier requests of `settled` end here, not at the core.
      await page.route(`**${BARRIER}*`, (r) => r.fulfill({ status: 204 }));
      await page.goto(`${base}/#/${route}`);
    },
    runFor: (ms) => page.clock.runFor(ms),
    calls: (cmd) => called.filter((r) => isCall(r, cmd)),
    async subscribed(topic) {
      const stream = (url: URL) => url.pathname === EVENTS_PATH && url.searchParams.get("topics") === topic;
      const res = await page.waitForResponse((r) => stream(new URL(r.url())));
      if (res.status() !== 200) throw new Error(`the core refused the page's ${topic} stream: ${res.status()}`);
    },
    async settled() {
      // Requests reach the harness in the order the page makes them: once one made now has
      // arrived, every earlier one has.
      const path = `${BARRIER}${++barriers}`;
      await Promise.all([page.waitForRequest((r) => new URL(r.url()).pathname === path), page.evaluate((p) => void fetch(p).catch(() => {}), path)]);
    },
    restart,
  };
}

/** `r` is the page's call of `cmd` to the core. */
export function isCall(r: Request, cmd: string): boolean {
  return new URL(r.url()).pathname === CALL_PATH && (r.postDataJSON() as { cmd?: string } | null)?.cmd === cmd;
}

/** The core's temp world folder (`astromech-world-*`): appDir is <temp world>/local/astromech/data. */
function tempWorld(core: WorldCore): string {
  return resolve(core.appDir, "..", "..", "..");
}

/** Quit the core; why that fails the journey, or null. */
async function endCore(core: WorldCore, keepDir = false): Promise<string | null> {
  const temp = tempWorld(core);
  let code: number | null;
  try {
    code = await core.quit();
  } catch (e) {
    core.kill();
    return `quitting the world core: ${e instanceof Error ? e.message : String(e)}`;
  }
  if (code !== 0) return `the world core exited ${code}, not 0`;
  if (!keepDir && existsSync(temp)) return `the world core left its temp world ${temp}`;
  return null;
}
