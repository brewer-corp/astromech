/**
 * The page's one gift from its shell: the run's token for the core's HTTP server, as
 * `window.__ASTROMECH_SHELL__` (app/src/lib/transport.ts reads it). Sandboxed, so this file
 * has Electron's `contextBridge` and `ipcRenderer` and nothing else of Node. The token is asked
 * of the main process, which had it from the core on stdin and gives it only to the page on the
 * core's server; it is in no process's command line.
 */
const { contextBridge, ipcRenderer } = require("electron");

const shell = ipcRenderer.sendSync("astromech:shell");
if (shell && typeof shell.token === "string") {
  contextBridge.exposeInMainWorld("__ASTROMECH_SHELL__", Object.freeze({ token: shell.token }));
}
