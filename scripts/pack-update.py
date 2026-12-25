#!/usr/bin/env python3
"""Build the in-app update zips and latest.json for a GitHub Release.

    python scripts/pack-update.py --tree dist-release/tree --out dist-release

`--tree` is the install tree (scripts/stage-install.py), with the uninstaller that
scripts/build-installer.py adds to it: an install that updates itself gets its uninstall.exe
from these zips, like every other file. Two zips are made from it
(mission astromech-p6lu, decisions Fork 5; the reader is crates/astromech-core/src/update.rs):

- `astromech-<version>-windows-x64.zip`, the whole tree with its folders. latest.json names it
  as `zip`, `sha256` and `url`, the only fields a release before the Electron window reads, so
  such an install gets its `shell/` folder from it.
- `astromech-<version>-windows-x64-core.zip`, the tree without Electron's runtime: everything
  outside `shell/`, and the window's own few files in `shell/resources/app/`. latest.json names
  it as `core_zip`, `core_sha256` and `core_url`, with `shell_version`, the Electron version it
  runs on (the tree's `shell/version`). An install whose Electron is that version downloads
  this one.

Does not sign: release.yml runs the built `sign-update` (an astromech-core bin) when
ASTROMECH_UPDATE_KEY is set. The one signature covers every field.
"""
from __future__ import annotations

import argparse
import hashlib
import json
import os
import sys
import zipfile
from pathlib import Path, PurePosixPath

# The window's own files, which change with every release; the rest of shell/ is Electron.
SHELL_APP = PurePosixPath("shell/resources/app")
# What an update must never carry: the player's data.
REFUSED = {"data"}


def sha256(path: Path) -> str:
    h = hashlib.sha256()
    with path.open("rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def workspace_version() -> str:
    for line in Path("Cargo.toml").read_text(encoding="utf-8").splitlines():
        if line.startswith("version = "):
            return line.split("=", 1)[1].strip().strip('"')
    raise SystemExit("could not read version from Cargo.toml")


def tree_files(tree: Path) -> list[PurePosixPath]:
    """Every file of the tree, as its path in a zip, sorted."""
    return sorted(PurePosixPath(p.relative_to(tree).as_posix()) for p in tree.rglob("*") if p.is_file())


def in_core(name: PurePosixPath) -> bool:
    """The file is in the small zip: not Electron's runtime."""
    return name.parts[0] != "shell" or name.is_relative_to(SHELL_APP)


def write_zip(path: Path, tree: Path, names: list[PurePosixPath]) -> None:
    """`names` of `tree`, with their folders. Entries carry no time, so the same tree gives the
    same zip."""
    if path.exists():
        path.unlink()
    with zipfile.ZipFile(path, "w", zipfile.ZIP_DEFLATED) as z:
        for name in names:
            info = zipfile.ZipInfo(filename=str(name))
            info.compress_type = zipfile.ZIP_DEFLATED
            z.writestr(info, (tree / name).read_bytes())


def pack(tree: Path, out: Path, version: str, notes: str) -> dict:
    """Write both zips and latest.json into `out`; the manifest."""
    names = tree_files(tree)
    refused = sorted({n.parts[0] for n in names if n.parts[0].lower() in REFUSED})
    if refused:
        raise SystemExit(f"refusing to pack {', '.join(refused)} from {tree}")
    for need in ("astromech-core.exe", "astromech-hud.exe", "shell/astromech-window.exe", "shell/version",
                 str(SHELL_APP / "package.json")):
        if PurePosixPath(need) not in names:
            raise SystemExit(f"{tree} is not an install tree: no {need} (scripts/stage-install.py makes one)")
    if PurePosixPath("uninstall.exe") not in names:
        raise SystemExit(f"{tree} has no uninstall.exe: run scripts/build-installer.py on it first")
    shell_version = (tree / "shell" / "version").read_text(encoding="utf-8").strip().removeprefix("v")
    if not shell_version:
        raise SystemExit(f"{tree}/shell/version is empty")
    out.mkdir(parents=True, exist_ok=True)
    base = "https://github.com/brewer-corp/astromech/releases/download"
    full, core = f"astromech-{version}-windows-x64.zip", f"astromech-{version}-windows-x64-core.zip"
    write_zip(out / full, tree, names)
    write_zip(out / core, tree, [n for n in names if in_core(n)])
    manifest = {
        "version": version,
        "notes": notes,
        "zip": full,
        "sha256": sha256(out / full),
        "url": f"{base}/v{version}/{full}",
        "core_zip": core,
        "core_sha256": sha256(out / core),
        "core_url": f"{base}/v{version}/{core}",
        "shell_version": shell_version,
    }
    (out / "latest.json").write_text(json.dumps(manifest, indent=2) + "\n", encoding="utf-8")
    sums = out / "SHA256SUMS.txt"
    existing = sums.read_text(encoding="utf-8") if sums.exists() else ""
    with sums.open("a", encoding="utf-8") as f:
        for name, digest in ((full, manifest["sha256"]), (core, manifest["core_sha256"])):
            if name not in existing:
                f.write(f"{digest}  {name}\n")
    return manifest


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--version", default="")
    ap.add_argument("--tree", type=Path, required=True, help="the install tree (scripts/stage-install.py)")
    ap.add_argument("--out", type=Path, required=True)
    ap.add_argument("--notes", default="")
    args = ap.parse_args()
    version = (args.version or workspace_version()).lstrip("v")
    if os.environ.get("GITHUB_REF", "").startswith("refs/tags/v"):
        tagged = os.environ.get("GITHUB_REF_NAME", "").lstrip("v")
        if tagged and tagged != version:
            print(f"tag v{tagged} != Cargo.toml version {version}", file=sys.stderr)
            return 1
    if not args.tree.is_dir():
        print(f"missing {args.tree}", file=sys.stderr)
        return 1
    m = pack(args.tree, args.out, version, args.notes)
    for key in ("zip", "core_zip"):
        size = (args.out / m[key]).stat().st_size / 2**20
        print(f"wrote {args.out / m[key]} ({size:.1f} MB) sha256={m[key.replace('zip', 'sha256')]}")
    print(f"wrote {args.out / 'latest.json'} (Electron {m['shell_version']})")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
