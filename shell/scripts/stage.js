#!/usr/bin/env node
/**
 * Stage the window's shell as it ships: `node scripts/stage.js <out>` makes `<out>` the `shell/`
 * folder that goes beside `astromech-core.exe`, where the core looks for
 * `shell/astromech-window.exe` (crates/astromech-core/src/window.rs).
 *
 * `<out>` is the pinned Electron (package.json's exact `electron` version, whose download the
 * package checks against its own checksums), with its executable renamed, its default app
 * removed and this package's few files as `resources/app/`. Electron's `LICENSE` and Chromium's
 * `LICENSES.chromium.html` come with it at the top of `<out>`, and so does `version`, the
 * Electron version; staging fails if any of the three is missing, so a tree without its licences
 * never ships.
 *
 * The platform is the one Electron was installed for: this machine's, or
 * `ELECTRON_INSTALL_PLATFORM` (and `ELECTRON_INSTALL_ARCH`) at install time, as in
 * `ELECTRON_INSTALL_PLATFORM=win32 node scripts/stage.js <out>` on a fresh checkout.
 */
import { spawnSync } from "node:child_process";
import fs from "node:fs";
import { createRequire } from "node:module";
import path from "node:path";
import process from "node:process";

const require = createRequire(import.meta.url);
const shell = path.join(import.meta.dirname, "..");
const repo = path.join(shell, "..");

/** The files that must travel with the shell: Electron's and Chromium's licences. */
export const LICENCES = ["LICENSE", "LICENSES.chromium.html"];
/** The app's icons, which the core's executable carries too (crates/astromech-app/build.rs). */
const ICONS = path.join(repo, "crates", "astromech-app", "icons");

/** @param {string} message */
function fail(message) {
  console.error(`stage: ${message}`);
  process.exit(1);
}

/**
 * The installed Electron: its folder, its executable's name there, and its version. Downloads
 * it first when the package is installed without it (Electron fetches its binary on first use).
 */
function electron() {
  const pkg = path.dirname(require.resolve("electron/package.json"));
  const pinned = JSON.parse(fs.readFileSync(path.join(shell, "package.json"), "utf8")).devDependencies.electron;
  const { version } = JSON.parse(fs.readFileSync(path.join(pkg, "package.json"), "utf8"));
  if (version !== pinned) fail(`node_modules has electron ${version}, package.json pins ${pinned}: run pnpm install`);
  const done = spawnSync(process.execPath, [path.join(pkg, "install.js")], { stdio: "inherit" });
  if (done.status !== 0) fail("electron's binary couldn't be installed");
  const dist = path.join(pkg, "dist");
  const exe = fs.readFileSync(path.join(pkg, "path.txt"), "utf8");
  const staged = fs.readFileSync(path.join(dist, "version"), "utf8").trim().replace(/^v/, "");
  if (staged !== pinned) fail(`electron's binary is ${staged}, package.json pins ${pinned}`);
  if (path.dirname(exe) !== ".") fail(`staging a ${exe} layout (macOS) isn't supported`);
  return { dist, exe, version };
}

/**
 * Stage the shell into `out`, replacing an earlier stage there.
 * @param {string} out
 */
export function stage(out) {
  const { dist, exe, version } = electron();
  const windowExe = `astromech-window${path.extname(exe)}`;
  // Only ever replace a folder this script made, or fill an empty one.
  if (fs.existsSync(out) && fs.readdirSync(out).length > 0 && !fs.existsSync(path.join(out, "resources", "app", "package.json"))) {
    fail(`${out} exists and isn't a staged shell; remove it or name another folder`);
  }
  fs.rmSync(out, { recursive: true, force: true });
  fs.cpSync(dist, out, { recursive: true, verbatimSymlinks: true });
  fs.renameSync(path.join(out, exe), path.join(out, windowExe));
  fs.rmSync(path.join(out, "resources", "default_app.asar"));

  const app = path.join(out, "resources", "app");
  fs.mkdirSync(path.join(app, "src"), { recursive: true });
  const own = JSON.parse(fs.readFileSync(path.join(shell, "package.json"), "utf8"));
  const manifest = { name: own.name, productName: own.productName, version: own.version, license: own.license, type: own.type, main: own.main };
  fs.writeFileSync(path.join(app, "package.json"), `${JSON.stringify(manifest, null, 2)}\n`);
  for (const file of fs.readdirSync(path.join(shell, "src"))) {
    fs.copyFileSync(path.join(shell, "src", file), path.join(app, "src", file));
  }
  for (const icon of ["icon.ico", "icon.png"]) {
    fs.copyFileSync(path.join(ICONS, icon), path.join(app, icon));
  }

  for (const file of [...LICENCES, "version", windowExe]) {
    const at = path.join(out, file);
    if (!fs.existsSync(at) || fs.statSync(at).size === 0) fail(`${at} is missing from the staged shell`);
  }
  return { out, windowExe: path.join(out, windowExe), version };
}

if (process.argv[1] && path.resolve(process.argv[1]) === import.meta.filename) {
  const out = process.argv[2];
  if (!out || process.argv.length > 3) fail("usage: node scripts/stage.js <out>");
  else {
    const staged = stage(path.resolve(out));
    console.log(`staged Electron ${staged.version} as ${staged.windowExe}, with ${LICENCES.join(" and ")}`);
  }
}
