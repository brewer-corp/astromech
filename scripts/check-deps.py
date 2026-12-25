#!/usr/bin/env python3
"""Dependency-rule check (docs/ARCHITECTURE.md §4).

Fails if a workspace crate has a forbidden *direct* dependency on another workspace crate.
Only astromech-policy may drive the input executor; voice and tools go through policy. The
command layer (astromech-api) sits below the core, so it never reaches the core, input or policy.
The executable's package (astromech-app, crates/astromech-app: `astromech-core.exe`) is the top
of the graph: nothing depends on it.

Also fails if Tauri or a webview it drove is back anywhere in the dependency graph, on any
platform and with any feature, or in app/package.json: the window is Electron's
(mission astromech-p6lu), and the daemon stays free of a GUI toolkit.
"""
import json
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

# crate -> workspace crates it must never depend on directly
FORBIDDEN = {
    "astromech-voice": {"astromech-input"},
    "astromech-tools": {"astromech-input"},
    "astromech-overlay": {"astromech-input"},
    "astromech-intent": {"astromech-input", "astromech-policy"},
    "astromech-data": {"astromech-input", "astromech-policy"},
    "astromech-api": {"astromech-input", "astromech-policy", "astromech-core"},
    "astromech-hud": {"astromech-input", "astromech-policy", "astromech-core"},
}
# crates that must not depend on any workspace crate
LEAVES = {"astromech-proto", "astromech-intent", "astromech-log"}
# the executable's package, which no workspace crate may depend on
TOP = "astromech-app"
# Tauri, its window and webview layers, and the webviews themselves.
GONE = re.compile(r"^(tauri(-.*)?|wry|tao(-.*)?|webview2-com(-.*)?|webkit2gtk(-.*)?|@tauri-apps/.*)$")
# Named like Tauri's but not part of it: the Windows toast notifications of notify-rust, which
# only gpui pulls in (astromech-hud's and astromech-gpui-probe's optional `gpui` feature).
NOT_TAURI = {"tauri-winrt-notification"}


def gone(names) -> list[str]:
    return sorted(n for n in set(names) if GONE.match(n) and n not in NOT_TAURI)


def main() -> int:
    meta = json.loads(subprocess.check_output(
        ["cargo", "metadata", "--format-version", "1", "--no-deps"], text=True))
    members = {p["name"]: p for p in meta["packages"]}
    errors = []
    for name, pkg in sorted(members.items()):
        deps = {d["name"] for d in pkg["dependencies"] if d["name"] in members}
        for bad in sorted(deps & FORBIDDEN.get(name, set())):
            errors.append(f"{name} must not depend on {bad} directly (docs/ARCHITECTURE.md §4)")
        if TOP in deps:
            errors.append(f"{name} must not depend on {TOP}, the executable's package (docs/ARCHITECTURE.md §4)")
        if name in LEAVES and deps:
            errors.append(f"{name} must not depend on workspace crates, found: {', '.join(sorted(deps))}")
    if TOP not in members:
        errors.append(f"{TOP} (crates/astromech-app) is not a workspace member")
    # The whole graph: every platform, every feature.
    graph = json.loads(subprocess.check_output(["cargo", "metadata", "--format-version", "1", "--locked", "--all-features"], text=True))
    for bad in gone(p["name"] for p in graph["packages"]):
        errors.append(f"{bad} is in the dependency graph (Cargo.lock): Tauri and its webviews were removed")
    page = json.loads((ROOT / "app" / "package.json").read_text(encoding="utf-8"))
    for bad in gone(n for k in ("dependencies", "devDependencies", "optionalDependencies") for n in page.get(k, {})):
        errors.append(f"{bad} is in app/package.json: Tauri was removed")
    for e in errors:
        print(f"::error::{e}")
    if not errors:
        print(f"dependency rules OK ({len(members)} workspace crates, {len(graph['packages'])} packages, no Tauri)")
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())
