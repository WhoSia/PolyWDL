#!/usr/bin/env python3
"""Worker -> verifier -> `build-book --shards`, with the mock engine.

Needs a release build: cargo build --release.
"""

import json
import os
import subprocess
import sys
import unittest

import grid_testlib
import verify_shard

REPO = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
BINARY = os.path.join(REPO, "target", "release", "polywdl")


class ShardBuildTest(unittest.TestCase):
    def setUp(self):
        self.grid = grid_testlib.Grid(self)
        self.assertEqual(self.grid.work("--run"), 0)
        self.book = os.path.join(self.grid.root, "book.bin")

    def build(self, *extra):
        return subprocess.run(
            [BINARY, "build-book", "--shards", self.grid.root, "-o", self.book, *extra],
            capture_output=True, text=True,
        )

    def test_unverified_work_cannot_be_built(self):
        done = self.build()
        self.assertNotEqual(done.returncode, 0)
        self.assertIn("no verified record", done.stderr)
        self.assertFalse(os.path.exists(self.book))

    def test_python_receipt_is_accepted_and_the_book_audits(self):
        argv = [self.grid.submission, "--root", self.grid.root, "--receipt"]
        self.assertEqual(grid_testlib.quiet(verify_shard.main, argv), 0)
        done = self.build("--sidecar")
        self.assertEqual(done.returncode, 0, done.stderr)
        with open(self.book + ".polywdl.json") as f:
            self.assertEqual(json.load(f)["sources"]["pinned_sf"], 4)
        with open(self.book[:-4] + ".manifest.json") as f:
            sources = json.load(f)["sources"]
        self.assertEqual((sources["mode"], sources["engine_name"]), ("pinned-only", "MockEngine"))
        self.assertEqual((sources["pinned_sf"], sources["lichess_cloud"]), (4, 0))
        audit = os.path.join(REPO, "scripts", "audit_book.py")
        subprocess.run([sys.executable, audit, self.book, "--strict"], check=True,
                       capture_output=True)

    def test_shard_flags_are_checked(self):
        self.assertIn("either an input JSONL or --shards", self.build("x.jsonl").stderr)
        self.assertIn("unknown source mode", self.build("--source-mode", "any").stderr)
        done = subprocess.run(
            [BINARY, "build-book", "--source-mode", "pinned-only", "-o", self.book],
            capture_output=True, text=True, stdin=subprocess.DEVNULL,
        )
        self.assertIn("need --shards", done.stderr)
        self.assertFalse(os.path.exists(self.book))


if __name__ == "__main__":
    unittest.main()
