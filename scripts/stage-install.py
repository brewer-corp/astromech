#!/usr/bin/env python3
"""Stage the install tree: the folder a player has after installing, without their data.

    python scripts/stage-install.py --bin target/release --starmap starmap.db --out dist-release/tree

The installer (installer/astromech.nsi) and both update zips (scripts/pack-update.py) are made
from this one folder, so an install, a full update and a core update can't disagree about what
ships:

    astromech-core.exe          the app: core, tray, the page it serves (built with embed-assets)
    astromech-hud.exe           GPUI 0.3 native HUD helper (tray popover, isolated from core)
    astromech-voice-worker.exe  speech, its own process (GPL-3.0, NOTICE.md)
    astromech-shell.exe         the forwarder old shortcuts and pins start (decision astromech-nade)
    starmap.db                  the star map preload
    NOTICE.md THIRD_PARTY.md LICENSE.txt COPYING-GPL-3.0.txt
    shell/                      the window: Electron as shell/scripts/stage.js stages it, with
                                Electron's LICENSE, Chromium's LICENSES.chromium.html and `version`

`--shell <dir>` takes a shell already staged instead of staging one (needs Node and shell/'s
packages installed). Exits 1 naming what is missing; never ships a tree short of a file above.
"""
from __future__ import annotations

import argparse
import shutil
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
EXES = ["astromech-core.exe", "astromech-hud.exe", "astromech-voice-worker.exe", "astromech-shell.exe"]
# In the repository, and as installed: LICENSE has been LICENSE.txt in every install so far.
NOTICES = {"NOTICE.md": "NOTICE.md", "THIRD_PARTY.md": "THIRD_PARTY.md", "LICENSE": "LICENSE.txt",
           "COPYING-GPL-3.0.txt": "COPYING-GPL-3.0.txt"}  # fmt: skip
# What a staged shell must have (shell/scripts/stage.js): the window, its licences, its version
# (which the updater compares, crates/astromech-core/src/update.rs) and the app's own files.
SHELL = ["astromech-window.exe", "LICENSE", "LICENSES.chromium.html", "version", "resources/app/package.json",
         "resources/app/src/main.js"]  # fmt: skip


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--bin", type=Path, required=True, help="where the executables were built (target/release)")
    ap.add_argument("--starmap", type=Path, required=True, help="the star map preload to ship as starmap.db")
    ap.add_argument("--shell", type=Path, help="a staged shell to copy, instead of staging one")
    ap.add_argument("--out", type=Path, required=True, help="the tree's folder; replaced if it is an earlier tree")
    a = ap.parse_args()

    need = [a.bin / e for e in EXES] + [a.starmap] + [ROOT / n for n in NOTICES]
    missing = [str(p) for p in need if not p.is_file()]
    if missing:
        print("stage-install: missing " + ", ".join(missing), file=sys.stderr)
        return 1
    if a.out.exists() and any(a.out.iterdir()) and not (a.out / "astromech-core.exe").is_file():
        print(f"stage-install: {a.out} exists and isn't an install tree; remove it or name another folder", file=sys.stderr)
        return 1
    shutil.rmtree(a.out, ignore_errors=True)
    a.out.mkdir(parents=True)

    for e in EXES:
        shutil.copy2(a.bin / e, a.out / e)
    shutil.copy2(a.starmap, a.out / "starmap.db")
    for src, name in NOTICES.items():
        shutil.copy2(ROOT / src, a.out / name)
    shell = a.out / "shell"
    if a.shell:
        shutil.copytree(a.shell, shell)
    else:
        node = shutil.which("node")
        if not node:
            print("stage-install: node isn't on PATH (it stages the window's shell)", file=sys.stderr)
            return 1
        subprocess.run([node, str(ROOT / "shell" / "scripts" / "stage.js"), str(shell.resolve())], check=True)
    missing = [f"shell/{f}" for f in SHELL if not (shell / f).is_file()]
    if missing:
        print("stage-install: the staged shell lacks " + ", ".join(missing), file=sys.stderr)
        return 1

    files = [p for p in a.out.rglob("*") if p.is_file()]
    size = sum(p.stat().st_size for p in files)
    version = (shell / "version").read_text(encoding="utf-8").strip()
    print(f"staged {a.out}: {len(files)} files, {size / 2**20:.1f} MB, Electron {version}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
