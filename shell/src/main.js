/**
 * astromech's window: Electron's main process. The core (`astromech-core.exe`) starts this shell
 * when the window is asked for and it exits when the window is closed, so no Chromium process
 * outlives the window. It shows one thing, the page the core serves on 127.0.0.1, and talks to
 * the core in JSON lines on stdin and stdout (src/protocol.js, crates/astromech-core/src/window.rs).
 *
 * Only this file touches Electron. What it decides with is in the modules beside it, which the
 * unit tests run in Node; e2e/shell.test.js runs the whole shell, staged, against a stand-in
 * for the core.
 */
import { app, BrowserWindow, ipcMain, Menu, nativeTheme, screen } from "electron";
import fs from "node:fs";
import net from "node:net";
import path from "node:path";
import { Crashes } from "./crashes.js";
import { lineSplitter, readLineSync } from "./lines.js";
import { eventLine, onServer, pageOf, pageUrl, parseCommand, parseInit } from "./protocol.js";
import { sizesOn, START } from "./window-size.js";

/** The window's title: the smoke and cost scripts find the window by it. */
const TITLE = "astromech";
/** DESIGN.md's Void, behind the page until it has drawn. */
const VOID = "#0c0d0f";

/** When this process started, for the page-load time the core logs. */
const started = process.getCreationTime() ?? Date.now() - process.uptime() * 1000;

/**
 * A line for the window's log (stderr, which the core sends to astromech-window.log).
 * @param {string} message
 */
function log(message) {
  try {
    fs.writeSync(2, `astromech-window: ${message}\n`);
  } catch {
    // No log to write to.
  }
}

/**
 * Report to the core. Written at once, not queued, so nothing is lost when the shell exits
 * next. Never console.log: stdout carries only these lines.
 * @param {import("./protocol.js").ShellEvent} event
 */
function emit(event) {
  try {
    fs.writeSync(1, eventLine(event));
  } catch {
    // The core has gone, and the window goes with it (stdin's end, below).
  }
}

// The core's first line, read before Electron starts: Chromium takes its DevTools port and its
// profile folder only before the app is ready. The core sends it as soon as it has started this
// process, so the wait is short.
const first = readLineSync(0);
const parsed = first === null ? { error: "stdin ended before the core's init" } : parseInit(first);
if ("error" in parsed) {
  log(`${parsed.error}; this shell is started by astromech-core, not by hand`);
  app.exit(2);
  // app.exit ends the process once Electron's loop runs; nothing below may run meanwhile.
  await new Promise(() => {});
}
const init = /** @type {{ init: import("./protocol.js").Init }} */ (parsed).init;

if (init.userDataDir) app.setPath("userData", init.userDataDir);
if (init.debugPort) app.commandLine.appendSwitch("remote-debugging-port", String(init.debugPort));
// No menu bar and none of its shortcuts (reload, DevTools, zoom): the page has its own.
Menu.setApplicationMenu(null);
emit({ event: "ready", pid: process.pid });

/** @type {BrowserWindow | null} */
let win = null;
/** The page to open at, until the window is built: a `focus` that comes first changes it. */
let startRoute = init.route;
/** The shell is exiting because the page keeps dying: the window isn't reported closed. */
let dying = false;

// The token goes to the page on the core's server and to nothing else: the preload of the
// window's top frame asks for it here (src/preload.cjs).
ipcMain.on("astromech:shell", (event) => {
  const frame = event.senderFrame;
  const page = win !== null && frame !== null && frame === win.webContents.mainFrame && onServer(frame.url, init.httpPort);
  event.returnValue = page ? { token: init.token } : null;
});

// Whatever web contents there is shows the core's server and nothing else: no new windows, no
// embedded ones, and no navigation or redirect off the server's origin.
app.on("web-contents-created", (_event, contents) => {
  contents.setWindowOpenHandler(() => ({ action: "deny" }));
  contents.on("will-attach-webview", (event) => event.preventDefault());
  /** @param {Electron.Event<{ url: string }>} event */
  const stay = (event) => {
    if (onServer(event.url, init.httpPort)) return;
    event.preventDefault();
    log(`blocked navigation to ${event.url.slice(0, 200)}`);
  };
  contents.on("will-navigate", stay);
  contents.on("will-frame-navigate", stay);
  contents.on("will-redirect", stay);
});

/** The outer minimum the window has now, as last set. */
let outerMin = [0, 0];

/** The window's sizes on the display it is on now (src/window-size.js); null with no display or while minimized. */
function sizes() {
  const w = /** @type {BrowserWindow} */ (win);
  if (w.isMinimized()) return null;
  const display = screen.getDisplayMatching(w.getBounds());
  const [ow = 0, oh = 0] = w.getSize();
  const [cw = 0, ch = 0] = w.getContentSize();
  const fitted = sizesOn(display.workArea, [ow, oh], [cw, ch]);
  return fitted && { ...fitted, corner: display.workArea };
}

/**
 * Set the window's minimum for the room of the display it is on now, when that differs from the
 * one it has: when it is built, and after a move to another display or a change of scale. Only
 * the minimum: the window keeps its size and place.
 */
function refitMinimum() {
  const fitted = win && sizes();
  if (!win || !fitted) return;
  const { min, outerMin: next } = fitted;
  if (next[0] === outerMin[0] && next[1] === outerMin[1]) return;
  outerMin = next;
  win.setMinimumSize(next[0], next[1]);
  log(`minimum ${min[0]} x ${min[1]}`);
}

/**
 * Bring a new window's size down to the room its display's work area leaves, where that is less
 * than the 1200 x 800 it opens at, and move it to the work area's corner so none of it is off
 * screen. On a display with the room, only the minimum is set.
 */
function fitDisplay() {
  refitMinimum();
  const fitted = win && sizes();
  if (!win || !fitted) return;
  const { room, start, corner } = fitted;
  if (room[0] >= START[0] && room[1] >= START[1]) return;
  log(`the display leaves ${room[0]} x ${room[1]}, below the design's size`);
  win.setContentSize(start[0], start[1]);
  win.setPosition(corner.x, corner.y);
}

/** The page the window was last reported at; undefined before the first report. */
let reported = /** @type {string | null | undefined} */ (undefined);

/** @param {string} url */
function reportRoute(url) {
  if (!onServer(url, init.httpPort)) return;
  const page = pageOf(url);
  if (page === reported) return;
  reported = page;
  emit({ event: "route", page });
}

function open() {
  // Dark, whatever Windows' own setting: the title bar matches the page.
  nativeTheme.themeSource = "dark";
  const icon = path.join(import.meta.dirname, "..", process.platform === "win32" ? "icon.ico" : "icon.png");
  win = new BrowserWindow({
    title: TITLE,
    width: START[0],
    height: START[1],
    useContentSize: true,
    backgroundColor: VOID,
    icon: fs.existsSync(icon) ? icon : undefined,
    webPreferences: {
      preload: path.join(import.meta.dirname, "preload.cjs"),
      contextIsolation: true,
      nodeIntegration: false,
      sandbox: true,
      // Chromium's spell checker fetches its dictionaries from a Google server.
      spellcheck: false,
    },
  });
  fitDisplay();
  win.on("move", refitMinimum);
  win.on("restore", refitMinimum);
  screen.on("display-metrics-changed", refitMinimum);
  win.on("page-title-updated", (event) => event.preventDefault());
  // Closed by the commander (X, Alt+F4) or by the core's quit: the shell exits, and every
  // Chromium process with it.
  win.on("closed", () => {
    win = null;
    if (!dying) emit({ event: "closed" });
    app.quit();
  });

  const contents = win.webContents;
  contents.on("did-navigate", (_event, url) => reportRoute(url));
  contents.on("did-navigate-in-page", (_event, url, isMainFrame) => {
    if (isMainFrame) reportRoute(url);
  });
  // The first page load of the window ends its open (scripts/app_cost.py times it).
  contents.once("did-finish-load", () => {
    emit({ event: "page_loaded", route: pageOf(contents.getURL()), ms: Math.round(Date.now() - started) });
  });
  contents.on("did-fail-load", (_event, code, description, url, isMainFrame) => {
    // -3 is a load another one replaced.
    if (isMainFrame && code !== -3) log(`the page didn't load: ${description} (${code}) at ${url.slice(0, 200)}`);
  });
  const crashes = new Crashes();
  contents.on("render-process-gone", (_event, details) => {
    if (details.reason === "clean-exit") return;
    log(`the page's process is gone: ${details.reason} (exit code ${details.exitCode})`);
    if (crashes.died(Date.now()) === "reload") {
      log("reloading the page");
      contents.reload();
      return;
    }
    log("it keeps dying: exiting, so the next open starts a new shell");
    dying = true;
    app.exit(1);
  });
  contents.on("unresponsive", () => log("the page stopped responding"));
  void contents.loadURL(pageUrl(init.httpPort, startRoute)).catch(() => {});
}

/**
 * The core asks for the window again: to the front, and to `route` if it names a page.
 * @param {string | null} route
 */
function focus(route) {
  if (!win) {
    startRoute = route ?? startRoute;
    return;
  }
  // Only out of the taskbar: restoring a maximised window would shrink it.
  if (win.isMinimized()) win.restore();
  win.show();
  win.focus();
  if (route === null || pageOf(win.webContents.getURL()) === route) return;
  // The address differs from the page's only after the #, so this moves the page (its
  // hashchange) without loading it again.
  void win.webContents.loadURL(pageUrl(init.httpPort, route)).catch(() => {});
}

/** Close the window, and with it the shell. */
function quit() {
  if (win) win.destroy();
  else app.quit();
}

// The core's later lines, from the pipe itself: in this process Electron makes `process.stdin`
// a stream that has already ended on Windows, where a windowed program usually has no input.
try {
  const stdin = new net.Socket({ fd: 0, readable: true, writable: false });
  stdin.setEncoding("utf8");
  stdin.on(
    "data",
    lineSplitter((line) => {
      const command = parseCommand(line);
      if (command?.cmd === "focus") focus(command.route);
      else if (command?.cmd === "quit") quit();
    }),
  );
  // The core has gone (quit, or died): a window with no core behind it shows nothing true.
  stdin.on("end", () => {
    log("stdin ended: the core has gone, and the window goes with it");
    quit();
  });
  stdin.on("error", (e) => {
    log(`stdin failed (${e.message}); closing the window`);
    quit();
  });
} catch (e) {
  // Not a pipe: nothing can ask this window to the front or to quit, so it isn't opened.
  log(`stdin isn't the core's pipe (${/** @type {Error} */ (e).message})`);
  app.exit(2);
}

// The window's `closed` quits; with no listener here Electron would quit on its own first.
app.on("window-all-closed", () => {});
void app.whenReady().then(open);
