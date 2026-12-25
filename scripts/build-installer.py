#!/usr/bin/env python3
"""Build the Windows installer from the install tree.

    python scripts/build-installer.py --tree dist-release/tree --out dist-release

Runs NSIS's `makensis` on installer/astromech.nsi with the tree (scripts/stage-install.py) and
writes `<out>/astromech_<version>_x64-setup.exe`: per-user, unsigned (docs/V1-DESIGN.md §7.4).
`makensis` is taken from PATH, else from NSIS's own folder under Program Files (where its
installer and `choco install nsis` put it).

It first writes `<tree>/uninstall.exe`, so run it before scripts/pack-update.py: the uninstaller
is a file of the release, which an install that updates itself gets with the rest (the script
says why). NSIS can only write an uninstaller from a running installer, so that takes a build of
the script with /DINNER and a run of the result, which needs Windows.
"""
from __future__ import annotations

import argparse
import os
import re
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def workspace_version() -> str:
    for line in (ROOT / "Cargo.toml").read_text(encoding="utf-8").splitlines():
        if line.startswith("version = "):
            return line.split("=", 1)[1].strip().strip('"')
    raise SystemExit("could not read version from Cargo.toml")


def makensis() -> str | None:
    found = shutil.which("makensis")
    if found:
        return found
    for var in ("ProgramFiles(x86)", "ProgramFiles"):
        exe = Path(os.environ.get(var, "")) / "NSIS" / "makensis.exe"
        if exe.is_file():
            return str(exe)
    return None


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--tree", type=Path, required=True, help="the install tree (scripts/stage-install.py)")
    ap.add_argument("--out", type=Path, required=True)
    ap.add_argument("--version", default="")
    a = ap.parse_args()
    version = (a.version or workspace_version()).removeprefix("v")
    numbers = re.match(r"(\d+)\.(\d+)\.(\d+)", version)
    if not numbers:
        print(f"not a version: {version!r}", file=sys.stderr)
        return 1
    tree = a.tree.resolve()
    if not (tree / "astromech-core.exe").is_file() or not (tree / "shell" / "astromech-window.exe").is_file():
        print(f"{tree} is not an install tree (scripts/stage-install.py makes one)", file=sys.stderr)
        return 1
    exe = makensis()
    if not exe:
        print("makensis not found: install NSIS (https://nsis.sourceforge.io), or `choco install nsis`", file=sys.stderr)
        return 1
    a.out.mkdir(parents=True, exist_ok=True)
    setup = a.out.resolve() / f"astromech_{version}_x64-setup.exe"
    size_kb = sum(p.stat().st_size for p in tree.rglob("*") if p.is_file()) // 1024
    defines = {
        "VERSION": version,
        "VERSION_NUM": ".".join(numbers.groups()) + ".0",
        "TREE": str(tree),
        "OUTFILE": str(setup),
        "ICON": str(ROOT / "crates" / "astromech-app" / "icons" / "icon.ico"),
        "LICENSE": str(ROOT / "LICENSE"),
        "SIZE_KB": str(size_kb),
    }
    flag = "/" if os.name == "nt" else "-"

    def compile_script(extra: dict[str, str]) -> int:
        cmd = [exe, f"{flag}V2", *(f"{flag}D{k}={v}" for k, v in {**defines, **extra}.items()),
               str(ROOT / "installer" / "astromech.nsi")]
        print(" ".join(cmd), flush=True)
        return subprocess.run(cmd).returncode

    uninstaller = tree / "uninstall.exe"
    uninstaller.unlink(missing_ok=True)
    with tempfile.TemporaryDirectory(prefix="astromech-uninstaller-") as tmp:
        inner = Path(tmp) / "write-uninstaller.exe"
        code = compile_script({"INNER": "1", "OUTFILE": str(inner)})
        if code != 0 or not inner.is_file():
            print(f"makensis failed on the uninstaller's build ({code})", file=sys.stderr)
            return 1
        # It writes uninstall.exe beside itself and quits before showing anything.
        ran = subprocess.run([str(inner), "/S"], timeout=120)
        written = Path(tmp) / "uninstall.exe"
        if not written.is_file():
            print(f"{inner.name} wrote no uninstall.exe (exit {ran.returncode})", file=sys.stderr)
            return 1
        shutil.copyfile(written, uninstaller)
    print(f"wrote {uninstaller} ({uninstaller.stat().st_size / 1024:.0f} KB)")
    code = compile_script({})
    if code != 0 or not setup.is_file():
        print(f"makensis failed ({code})", file=sys.stderr)
        return 1
    print(f"wrote {setup} ({setup.stat().st_size / 2**20:.1f} MB)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
