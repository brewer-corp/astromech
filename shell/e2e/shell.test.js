/**
 * The whole shell, staged as it ships (scripts/stage.js) and run as the core runs it: started
 * with no arguments, given `init` on stdin, read on stdout. A stand-in for the core serves a
 * small page under the core's own Content-Security-Policy and records what reaches it; a second
 * server stands for everywhere else, and must never be reached. What the page itself can see and
 * do is asked over Chromium's DevTools port, which the shell opens when `init` names one.
 *
 * It needs a display: `xvfb-run -a pnpm e2e` on a Linux machine without one. ASTROMECH_SHELL_ARGS
 * adds Chromium switches for the machine, such as `--no-sandbox` where Chromium's sandbox can't
 * start (GitHub's Ubuntu runners) or `--ozone-platform=headless`; the core never passes any.
 * ASTROMECH_SHELL names a tree already staged, instead of staging one here.
 */
import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import fs from "node:fs";
import http from "node:http";
import net from "node:net";
import os from "node:os";
import path from "node:path";
import test from "node:test";
import { LICENCES, stage } from "../scripts/stage.js";

const TOKEN = "e2e-token-5f0c1d";
/** The core's own policy for its page (crates/astromech-core/src/http/mod.rs `CSP`). */
const CSP = "default-src 'self'; connect-src 'self'; style-src 'self' 'unsafe-inline'";
const EXE = process.platform === "win32" ? "astromech-window.exe" : "astromech-window";
const ARGS = (process.env.ASTROMECH_SHELL_ARGS ?? "").split(" ").filter(Boolean);
/** Ends a run that would hang; no test waits on it. */
const LIMIT = { timeout: 120_000 };

// Staged under node_modules, which nothing else keeps or prunes. Not under target/: CI's Rust
// cache saves that folder and prunes what it doesn't know there, and a tree it had half removed
// is one the stage script won't replace.
const staged = process.env.ASTROMECH_SHELL ?? stage(path.join(import.meta.dirname, "..", "node_modules", ".cache", "astromech-window-e2e")).out;

/** Things as they arrive, for a test to wait on: each is handed out once, in order. */
class Feed {
  /** @type {unknown[]} */
  #items = [];
  /** @type {{ wanted: (item: any) => boolean, resolve: (item: any) => void, reject: (e: Error) => void, what: string }[]} */
  #waiting = [];
  /** @type {string | null} */
  #ended = null;

  /** @param {unknown} item */
  push(item) {
    const i = this.#waiting.findIndex((w) => w.wanted(item));
    if (i < 0) this.#items.push(item);
    else this.#waiting.splice(i, 1)[0]?.resolve(item);
  }

  /**
   * Nothing more will come: whoever still waits fails, with `why`.
   * @param {string} why
   */
  end(why) {
    this.#ended = why;
    for (const w of this.#waiting.splice(0)) w.reject(new Error(`${why}, waiting for ${w.what}`));
  }

  /**
   * The next thing `wanted`, which may have arrived already.
   * @param {string} what
   * @param {(item: any) => boolean} wanted
   * @returns {Promise<any>}
   */
  next(what, wanted = () => true) {
    const i = this.#items.findIndex(wanted);
    if (i >= 0) return Promise.resolve(this.#items.splice(i, 1)[0]);
    if (this.#ended !== null) return Promise.reject(new Error(`${this.#ended}, waiting for ${what}`));
    return new Promise((resolve, reject) => this.#waiting.push({ wanted, resolve, reject, what }));
  }

  /** What arrived and nobody took. */
  get left() {
    return this.#items;
  }
}

/** @param {http.Server | net.Server} server */
const listening = (server) =>
  new Promise((resolve) => server.listen(0, "127.0.0.1", () => resolve(/** @type {net.AddressInfo} */ (server.address()).port)));

/** A port nothing listens on now, for Chromium's DevTools. */
async function freePort() {
  const probe = net.createServer();
  const port = await listening(probe);
  await new Promise((resolve) => probe.close(resolve));
  return /** @type {number} */ (port);
}

/**
 * The stand-in for the core's HTTP server, and the server that stands for everywhere else.
 * `reports` is what the page posted, each with the Authorization header it came with.
 */
async function servers() {
  const reports = new Feed();
  const loads = { page: 0, elsewhere: 0 };
  const page = `<!doctype html><title>the page</title><script src="/page.js"></script>`;
  const script = `
    const shell = window.__ASTROMECH_SHELL__;
    const report = (what) => fetch("/report", {
      method: "POST",
      headers: { authorization: "Bearer " + (shell && shell.token) },
      body: JSON.stringify({ what, hash: location.hash }),
    });
    addEventListener("hashchange", () => report("hash"));
    report("loaded");`;
  const core = http.createServer((req, res) => {
    res.setHeader("content-security-policy", CSP);
    if (req.method === "GET" && req.url === "/") {
      loads.page += 1;
      res.setHeader("content-type", "text/html").end(page);
    } else if (req.method === "GET" && req.url === "/page.js") {
      res.setHeader("content-type", "text/javascript").end(script);
    } else if (req.method === "POST" && req.url === "/report") {
      let body = "";
      req.setEncoding("utf8").on("data", (chunk) => (body += chunk));
      req.on("end", () => {
        reports.push({ ...JSON.parse(body), authorization: req.headers.authorization });
        res.end("ok");
      });
    } else res.writeHead(404).end();
  });
  const elsewhere = http.createServer((_req, res) => {
    loads.elsewhere += 1;
    res.end("elsewhere");
  });
  const [port, outside] = await Promise.all([listening(core), listening(elsewhere)]);
  return {
    port: /** @type {number} */ (port),
    outside: `http://127.0.0.1:${outside}`,
    reports,
    loads,
    close: () => Promise.all([core, elsewhere].map((s) => new Promise((resolve) => (s.closeAllConnections(), s.close(resolve))))),
  };
}

/**
 * Start the staged shell as the core does and give it `first` as its first line. Once it has
 * exited, a wait on one of `feeds` fails like a wait on its own events, with its log.
 * @param {object | string} first
 * @param {Feed[]} feeds
 */
function start(first, ...feeds) {
  const env = { ...process.env };
  delete env.ELECTRON_RUN_AS_NODE;
  const child = spawn(path.join(staged, EXE), ARGS, { cwd: staged, env, stdio: ["pipe", "pipe", "pipe"] });
  const events = new Feed();
  const log = new Feed();
  /** @type {string[]} */
  const logged = [];
  /** @param {import("node:stream").Readable} stream @param {(line: string) => void} onLine */
  const lines = (stream, onLine) => {
    let rest = "";
    stream.setEncoding("utf8").on("data", (chunk) => {
      const parts = (rest + chunk).split("\n");
      rest = parts.pop() ?? "";
      parts.forEach(onLine);
    });
  };
  // On Windows Electron writes a line of its own to stdout as it starts. The core's supervisor
  // passes over whatever isn't an event, and so does this.
  lines(child.stdout, (line) => {
    if (line.includes("{")) events.push(JSON.parse(line.slice(line.indexOf("{"))));
  });
  lines(child.stderr, (line) => {
    logged.push(line);
    log.push(line);
  });
  /** @type {Promise<number | null>} */
  const exited = new Promise((resolve) => child.on("exit", (code) => resolve(code)));
  // Every process that had the shell's output has gone: the shell and all of Chromium's.
  const closed = new Promise((resolve) => child.on("close", resolve));
  void closed.then(() => {
    const why = `the shell exited; its log:\n${logged.join("\n")}\n`;
    for (const feed of [events, log, ...feeds]) feed.end(why);
  });
  child.stdin.write(typeof first === "string" ? `${first}\n` : `${JSON.stringify(first)}\n`);
  return {
    child,
    events,
    log,
    exited,
    closed,
    /** @param {object} command */
    send: (command) => child.stdin.write(`${JSON.stringify(command)}\n`),
  };
}

/**
 * The page over Chromium's DevTools port: `evaluate` runs an expression in it and returns its
 * value, and `crash` kills its process.
 * @param {number} port
 */
async function devtools(port) {
  const targets = /** @type {{ type: string, webSocketDebuggerUrl: string }[]} */ (await (await fetch(`http://127.0.0.1:${port}/json/list`)).json());
  const target = targets.find((t) => t.type === "page");
  assert.ok(target, `no page among the DevTools targets: ${JSON.stringify(targets)}`);
  const socket = new WebSocket(target.webSocketDebuggerUrl);
  await new Promise((resolve, reject) => {
    socket.addEventListener("open", resolve);
    socket.addEventListener("error", () => reject(new Error("the DevTools port refused the connection")));
  });
  const replies = new Feed();
  socket.addEventListener("message", (message) => replies.push(JSON.parse(String(message.data))));
  let id = 0;
  return {
    /** @param {string} expression */
    async evaluate(expression) {
      const mine = ++id;
      socket.send(JSON.stringify({ id: mine, method: "Runtime.evaluate", params: { expression, returnByValue: true } }));
      const reply = await replies.next(`the page's answer to ${expression}`, (r) => r.id === mine);
      assert.equal(reply.result?.exceptionDetails, undefined, `${expression} threw: ${JSON.stringify(reply)}`);
      return reply.result.result.value;
    },
    /** The page's process dies; no answer comes. */
    crash: () => socket.send(JSON.stringify({ id: ++id, method: "Page.crash" })),
    close: () => socket.close(),
  };
}

/** The command lines of every running process started from the staged tree (Linux). */
function shellProcesses() {
  return fs
    .readdirSync("/proc")
    .filter((name) => /^\d+$/.test(name))
    .map((pid) => {
      try {
        return fs.readFileSync(`/proc/${pid}/cmdline`, "utf8").split("\0").join(" ");
      } catch {
        return "";
      }
    })
    .filter((line) => line.includes(staged));
}

/** A fresh folder for a window's Chromium profile, removed after the test. */
function profile(/** @type {import("node:test").TestContext} */ t) {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), "astromech-shell-e2e-"));
  t.after(() => fs.rmSync(dir, { recursive: true, force: true, maxRetries: 5 }));
  return dir;
}

test("the staged shell carries Electron's and Chromium's licences and its version", () => {
  for (const file of LICENCES) assert.ok(fs.statSync(path.join(staged, file)).size > 1000, file);
  const pinned = JSON.parse(fs.readFileSync(path.join(import.meta.dirname, "..", "package.json"), "utf8")).devDependencies.electron;
  assert.equal(fs.readFileSync(path.join(staged, "version"), "utf8").trim(), pinned);
  assert.equal(fs.existsSync(path.join(staged, "resources", "default_app.asar")), false);
});

test("a window's life: the page gets the token and nothing else, stays on the core's server, and goes when told", LIMIT, async (t) => {
  const core = await servers();
  t.after(core.close);
  const debugPort = await freePort();
  const shell = start({ cmd: "init", http_port: core.port, token: TOKEN, route: "settings", debug_port: debugPort, user_data_dir: profile(t) }, core.reports);
  t.after(() => shell.child.kill());

  // What the core's supervisor reads, in order.
  assert.deepEqual(await shell.events.next("ready"), { event: "ready", pid: shell.child.pid });
  assert.deepEqual(await shell.events.next("the first page"), { event: "route", page: "settings" });
  const loaded = await shell.events.next("the page to load");
  assert.deepEqual({ ...loaded, ms: 0 }, { event: "page_loaded", route: "settings", ms: 0 });
  assert.ok(Number.isInteger(loaded.ms) && loaded.ms > 0, `ms is ${loaded.ms}`);

  // The page has the run's token, and sent it as the core's server asks.
  assert.deepEqual(await core.reports.next("the page's first report"), { what: "loaded", hash: "#/settings", authorization: `Bearer ${TOKEN}` });

  // What the page can see: the token, frozen, on a name it can't take over; nothing of Node.
  const page = await devtools(debugPort);
  t.after(page.close);
  assert.deepEqual(
    await page.evaluate(`(() => {
      const shell = window.__ASTROMECH_SHELL__;
      try { shell.token = "another"; shell.more = 1; window.__ASTROMECH_SHELL__ = { token: "another" }; } catch {}
      return {
        keys: Object.keys(window.__ASTROMECH_SHELL__),
        token: window.__ASTROMECH_SHELL__.token,
        frozen: Object.isFrozen(window.__ASTROMECH_SHELL__),
        node: [typeof require, typeof process, typeof module, typeof Buffer, typeof global],
      };
    })()`),
    { keys: ["token"], token: TOKEN, frozen: true, node: ["undefined", "undefined", "undefined", "undefined", "undefined"] },
  );

  // No new windows, and no leaving the core's server: the page stays, and nothing is fetched.
  assert.equal(await page.evaluate(`window.open(${JSON.stringify(`${core.outside}/popup`)}) === null`), true);
  await page.evaluate(`void (location.href = ${JSON.stringify(`${core.outside}/away`)})`);
  await shell.log.next("the blocked navigation", (line) => line.includes(`blocked navigation to ${core.outside}/away`));

  // Asked for again at another page: the page moves there without loading again.
  shell.send({ cmd: "focus", route: "engineering" });
  assert.deepEqual(await shell.events.next("the page to change"), { event: "route", page: "engineering" });
  assert.deepEqual(await core.reports.next("the page's own word of it"), { what: "hash", hash: "#/engineering", authorization: `Bearer ${TOKEN}` });
  // Asked for at the page it shows, and at no page: nothing moves, so nothing is reported.
  shell.send({ cmd: "focus", route: "engineering" });
  shell.send({ cmd: "focus" });
  assert.equal(await page.evaluate("location.href"), `http://127.0.0.1:${core.port}/#/engineering`);
  assert.deepEqual(core.loads, { page: 1, elsewhere: 0 });

  // The token is in no process's command line.
  if (process.platform === "linux") {
    const commandLines = shellProcesses();
    assert.ok(commandLines.length > 1, "the shell and Chromium's processes run from the staged tree");
    assert.equal(commandLines.some((line) => line.includes(TOKEN)), false, commandLines.join("\n"));
  }

  page.close();
  shell.send({ cmd: "quit" });
  assert.deepEqual(await shell.events.next("closed"), { event: "closed" });
  assert.equal(await shell.exited, 0);
  await shell.closed;
  assert.deepEqual(shell.events.left, [], "nothing else was reported");
  assert.deepEqual(core.reports.left, []);
  if (process.platform === "linux") assert.deepEqual(shellProcesses(), [], "no Electron or Chromium process is left");
});

test("when the core goes, the window goes with it", LIMIT, async (t) => {
  const core = await servers();
  t.after(core.close);
  const shell = start({ cmd: "init", http_port: core.port, token: TOKEN, user_data_dir: profile(t) }, core.reports);
  t.after(() => shell.child.kill());
  await shell.events.next("the page to load", (e) => e.event === "page_loaded");

  shell.child.stdin.end();
  assert.deepEqual(await shell.events.next("closed", (e) => e.event === "closed"), { event: "closed" });
  assert.equal(await shell.exited, 0);
});

test("a page whose process dies is reloaded, and a shell whose page keeps dying exits unclosed", LIMIT, async (t) => {
  const core = await servers();
  t.after(core.close);
  const debugPort = await freePort();
  const shell = start({ cmd: "init", http_port: core.port, token: TOKEN, debug_port: debugPort, user_data_dir: profile(t) }, core.reports);
  t.after(() => shell.child.kill());

  // Three deaths, each answered with a reload: the page loads again and has its token again.
  for (let death = 1; death <= 3; death++) {
    await core.reports.next(`load ${death}`, (r) => r.what === "loaded");
    const page = await devtools(debugPort);
    page.crash();
    await shell.log.next(`death ${death} in the log`, (line) => line.includes("the page's process is gone"));
    page.close();
  }
  assert.deepEqual(await core.reports.next("the load after the third death"), { what: "loaded", hash: "", authorization: `Bearer ${TOKEN}` });
  assert.equal(core.loads.page, 4);

  // The fourth in a minute: the shell gives up, and the core sees it gone without a `closed`.
  const page = await devtools(debugPort);
  page.crash();
  assert.equal(await shell.exited, 1);
  await shell.closed;
  assert.equal(shell.events.left.some((/** @type {any} */ e) => e.event === "closed"), false);
});

test("started by hand, with no init on stdin, the shell says why and exits", LIMIT, async () => {
  const shell = start("hello");
  assert.equal(await shell.exited, 2);
  await shell.closed.catch(() => {});
  assert.deepEqual(shell.events.left, []);
});
