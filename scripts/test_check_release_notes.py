#!/usr/bin/env python3
"""Unit tests for scripts/check-release-notes.py."""
from importlib import util
from pathlib import Path
import tempfile
import unittest

ROOT = Path(__file__).resolve().parent.parent
SPEC = util.spec_from_file_location("check_release_notes", ROOT / "scripts" / "check-release-notes.py")
MOD = util.module_from_spec(SPEC)
SPEC.loader.exec_module(MOD)


def write_item(root: Path, item_id: str, status: str, labels: list[str]) -> None:
    d = root / ".atelier" / "items" / item_id
    d.mkdir(parents=True, exist_ok=True)
    if labels:
        lab = "labels:\n" + "".join(f"- {l}\n" for l in labels)
    else:
        lab = "labels: []\n"
    (d / "item.md").write_text(
        f"---\nschema: atelier.item\nschema_version: 3\nid: {item_id}\nstatus: {status}\n{lab}priority: medium\n---\n\n## Goal\n",
        encoding="utf-8",
    )


class CheckReleaseNotesTests(unittest.TestCase):
    def test_reads_atelier_v3_items_and_filters_closed(self):
        with tempfile.TemporaryDirectory() as td:
            root = Path(td)
            write_item(root, "astromech-aaaa", "ready", ["needs-human", "validation"])
            write_item(root, "astromech-bbbb", "open", ["needs-human"])
            write_item(root, "astromech-cccc", "done", ["needs-human"])
            write_item(root, "astromech-dddd", "dropped", ["needs-human"])
            write_item(root, "astromech-eeee", "open", [])
            known, wanted = MOD.read_items(root)
            self.assertEqual(known, {"astromech-aaaa", "astromech-bbbb", "astromech-cccc", "astromech-dddd", "astromech-eeee"})
            self.assertEqual(wanted, {"astromech-aaaa", "astromech-bbbb"})

    def test_flags_missing_duplicate_closed_and_unknown_ids(self):
        with tempfile.TemporaryDirectory() as td:
            root = Path(td)
            write_item(root, "astromech-aaaa", "ready", ["needs-human"])
            write_item(root, "astromech-bbbb", "ready", ["needs-human"])
            write_item(root, "astromech-cccc", "done", ["needs-human"])
            notes = root / "notes.md"
            notes.write_text(
                "# Release\n\n## What has not been checked in the game\n"
                "- First (astromech-aaaa) and again (astromech-aaaa)\n"
                "- Closed (astromech-cccc) and bogus (astromech-zzzz)\n\n"
                "## Known limits\n- None\n",
                encoding="utf-8",
            )
            problems, wanted = MOD.check_file(notes, root)
            self.assertEqual(wanted, {"astromech-aaaa", "astromech-bbbb"})
            self.assertIn("astromech-aaaa appears 2 times (want 1)", problems)
            self.assertIn("astromech-bbbb appears 0 times (want 1)", problems)
            self.assertIn("astromech-cccc is in the notes but is not an open needs-human issue", problems)
            self.assertIn("astromech-zzzz is not an issue", problems)


if __name__ == "__main__":
    unittest.main()
