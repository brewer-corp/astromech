#!/usr/bin/env python3
"""What scripts/pack-update.py puts in each update zip and in latest.json.

    python3 scripts/test_pack_update.py
"""
from __future__ import annotations

import hashlib
import importlib.util
import json
import tempfile
import unittest
import zipfile
from pathlib import Path

spec = importlib.util.spec_from_file_location("pack_update", Path(__file__).with_name("pack-update.py"))
pack_update = importlib.util.module_from_spec(spec)
spec.loader.exec_module(pack_update)

# An install tree's shape (scripts/stage-install.py, scripts/build-installer.py), with a byte or
# two in each file.
TREE = {
    "astromech-core.exe": b"core",
    "astromech-hud.exe": b"hud",
    "astromech-shell.exe": b"forwarder",
    "astromech-voice-worker.exe": b"worker",
    "starmap.db": b"db",
    "NOTICE.md": b"notice",
    "uninstall.exe": b"uninstaller",
    "shell/astromech-window.exe": b"electron",
    "shell/version": b"45.8.2",
    "shell/ffmpeg.dll": b"ffmpeg",
    "shell/locales/en-US.pak": b"pak",
    "shell/resources/app/package.json": b"{}",
    "shell/resources/app/src/main.js": b"main",
}


def tree(root: Path, files: dict[str, bytes]) -> Path:
    for name, data in files.items():
        (root / name).parent.mkdir(parents=True, exist_ok=True)
        (root / name).write_bytes(data)
    return root


class Pack(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.root = Path(self.tmp.name)

    def packed(self, files: dict[str, bytes] = TREE) -> tuple[dict, Path]:
        out = self.root / "out"
        return pack_update.pack(tree(self.root / "tree", files), out, "1.2.3", "notes"), out

    def test_the_full_zip_is_the_whole_tree_and_the_small_one_leaves_electron_out(self):
        m, out = self.packed()
        with zipfile.ZipFile(out / m["zip"]) as z:
            self.assertEqual(sorted(z.namelist()), sorted(TREE))
            self.assertEqual(z.read("shell/locales/en-US.pak"), b"pak")
        with zipfile.ZipFile(out / m["core_zip"]) as z:
            self.assertEqual(sorted(z.namelist()), sorted(n for n in TREE if not n.startswith("shell/")
                                                          or n.startswith("shell/resources/app/")))

    def test_the_manifest_keeps_what_an_old_release_reads_and_adds_the_small_zip(self):
        m, out = self.packed()
        self.assertEqual(json.loads((out / "latest.json").read_text()), m)
        # version, zip, sha256 and url are all a release before the Electron window reads.
        self.assertEqual(list(m)[:5], ["version", "notes", "zip", "sha256", "url"])
        self.assertEqual(m["zip"], "astromech-1.2.3-windows-x64.zip")
        self.assertEqual(m["sha256"], hashlib.sha256((out / m["zip"]).read_bytes()).hexdigest())
        self.assertTrue(m["url"].endswith("/v1.2.3/astromech-1.2.3-windows-x64.zip"))
        self.assertEqual(m["core_sha256"], hashlib.sha256((out / m["core_zip"]).read_bytes()).hexdigest())
        self.assertTrue(m["core_url"].endswith("/v1.2.3/astromech-1.2.3-windows-x64-core.zip"))
        self.assertEqual(m["shell_version"], "45.8.2")

    def test_the_same_tree_packs_to_the_same_zips(self):
        m, out = self.packed()
        again = pack_update.pack(self.root / "tree", self.root / "again", "1.2.3", "notes")
        self.assertEqual((m["sha256"], m["core_sha256"]), (again["sha256"], again["core_sha256"]))

    def test_a_tree_with_the_players_data_is_refused(self):
        with self.assertRaises(SystemExit):
            self.packed({**TREE, "data/settings.toml": b"x"})

    def test_a_tree_without_its_uninstaller_or_its_shell_is_refused(self):
        for missing in ("astromech-hud.exe", "uninstall.exe", "shell/astromech-window.exe", "shell/version"):
            with self.subTest(missing), self.assertRaises(SystemExit):
                self.root = Path(self.tmp.name) / missing.replace("/", "-")
                self.packed({n: d for n, d in TREE.items() if n != missing})


if __name__ == "__main__":
    unittest.main()
