/**
 * The JSON lines the shell and the core's window supervisor speak over the shell's stdin and
 * stdout (crates/astromech-core/src/window.rs), and the addresses of the page the core serves.
 * No Electron here: test/protocol.test.js runs it in Node.
 */

/**
 * The core's first line.
 * @typedef {object} Init
 * @property {number} httpPort The core's HTTP server, on 127.0.0.1: the page and its API.
 * @property {string} token The run's token, which the page sends with each request.
 * @property {string | null} route The page to open at; null is the start page.
 * @property {number | null} debugPort Chromium's DevTools port, for the smoke tests.
 * @property {string | null} userDataDir Where Chromium keeps the window's profile.
 */

/**
 * A line after the first.
 * @typedef {{ cmd: "focus", route: string | null } | { cmd: "quit" }} Command
 */

/**
 * What the shell reports.
 * @typedef {{ event: "ready", pid: number }
 *   | { event: "page_loaded", route: string | null, ms: number }
 *   | { event: "route", page: string | null }
 *   | { event: "closed" }} ShellEvent
 */

/**
 * Whether `route` is a page's name as the core takes one from outside: letters, digits and
 * dashes (`is_page_name` in the core).
 * @param {unknown} route
 * @returns {route is string}
 */
export const isPageName = (route) => typeof route === "string" && /^[A-Za-z0-9-]+$/.test(route);

/** @param {unknown} port */
const isPort = (port) => typeof port === "number" && Number.isInteger(port) && port > 0 && port < 65536;

/**
 * @param {string} line
 * @returns {Record<string, unknown> | null}
 */
function object(line) {
  try {
    const value = JSON.parse(line);
    return value !== null && typeof value === "object" && !Array.isArray(value) ? value : null;
  } catch {
    return null;
  }
}

/**
 * The core's `init`, or why the line isn't one. The reason never quotes the line: it holds the
 * token, and the reason goes to a log.
 * @param {string} line
 * @returns {{ init: Init } | { error: string }}
 */
export function parseInit(line) {
  const v = object(line);
  if (!v || v.cmd !== "init") return { error: "the first line isn't an init command" };
  if (!isPort(v.http_port)) return { error: "init has no http_port" };
  if (typeof v.token !== "string" || v.token === "") return { error: "init has no token" };
  if (v.debug_port != null && !isPort(v.debug_port)) return { error: "init's debug_port isn't a port" };
  if (v.user_data_dir != null && typeof v.user_data_dir !== "string") return { error: "init's user_data_dir isn't a path" };
  return {
    init: {
      httpPort: /** @type {number} */ (v.http_port),
      token: v.token,
      route: isPageName(v.route) ? v.route : null,
      debugPort: /** @type {number | null} */ (v.debug_port ?? null),
      userDataDir: /** @type {string | null} */ (v.user_data_dir ?? null),
    },
  };
}

/**
 * A command after `init`; null for a line that isn't one, which the shell passes over.
 * @param {string} line
 * @returns {Command | null}
 */
export function parseCommand(line) {
  const v = object(line);
  if (v?.cmd === "quit") return { cmd: "quit" };
  if (v?.cmd === "focus") return { cmd: "focus", route: isPageName(v.route) ? v.route : null };
  return null;
}

/**
 * An event as the line the supervisor reads.
 * @param {ShellEvent} event
 */
export const eventLine = (event) => `${JSON.stringify(event)}\n`;

/**
 * The origin of the core's HTTP server, the only one the window ever shows.
 * @param {number} port
 */
export const origin = (port) => `http://127.0.0.1:${port}`;

/**
 * The page's address at `route`.
 * @param {number} port
 * @param {string | null} route
 */
export const pageUrl = (port, route) => `${origin(port)}/${route ? `#/${route}` : ""}`;

/**
 * Whether `url` is on the core's HTTP server.
 * @param {string} url
 * @param {number} port
 */
export function onServer(url, port) {
  try {
    return new URL(url).origin === origin(port);
  } catch {
    return false;
  }
}

/**
 * The page an address shows (`page_of` in the core): `…/#/settings` is `settings`, a page's
 * own query (`#/materials?kind=encoded`) is left off, and the start page is null.
 * @param {string} url
 * @returns {string | null}
 */
export function pageOf(url) {
  const hash = url.indexOf("#");
  if (hash < 0) return null;
  const page = url.slice(hash + 1).replace(/^\/+/, "").split("?")[0] ?? "";
  return page === "" ? null : page;
}
