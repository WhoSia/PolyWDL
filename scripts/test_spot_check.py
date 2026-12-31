#!/usr/bin/env python3
"""Worker -> commit -> plan -> recheck -> verify -> build, with the mock engine.

Needs a release build: cargo build --release.
"""

import json
import os
import subprocess
import unittest

import commit_submission
import grid_testlib
import spot_recheck
import verify_shard

REPO = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
BINARY = os.path.join(REPO, "target", "release", "polywdl")
SEED = "ab" * 32


class SpotCheckTest(unittest.TestCase):
    def setUp(self):
        self.grid = grid_testlib.Grid(self)
        self.assertEqual(self.grid.work("--run"), 0)
        self.root, self.sub = self.grid.root, self.grid.submission
        self.tasks = os.path.join(self.root, "tasks.jsonl")

    def polywdl(self, *argv):
        return subprocess.run([BINARY, *argv], capture_output=True, text=True)

    def seal(self):
        for action in ("commit", "reveal"):
            argv = [action, self.sub, "--root", self.root]
            self.assertEqual(grid_testlib.quiet(commit_submission.main, argv), 0)

    def plan(self):
        return self.polywdl("spot-check", "plan", "--root", self.root, "--shard", "s0001",
                            "--submission", "s0001.tester.jsonl", "--seed", SEED,
                            "-o", self.tasks)

    def audit(self):
        self.assertEqual(self.plan().returncode, 0)
        argv = [self.tasks, "--root", self.root, "--shard", "s0001", "--run",
                "--engine", self.grid.engine, "--contributor", "maintainer"]
        self.assertEqual(grid_testlib.quiet(spot_recheck.main, argv), 0)
        return self.polywdl("spot-check", "verify", "--root", self.root, "--shard", "s0001")

    def build(self):
        argv = [self.sub, "--root", self.root, "--receipt"]
        self.assertEqual(grid_testlib.quiet(verify_shard.main, argv), 0)
        book = os.path.join(self.root, "book.bin")
        done = self.polywdl("build-book", "--shards", self.root, "-o", book,
                            "--require-spot-check")
        manifest = None
        if done.returncode == 0:
            with open(book[:-4] + ".manifest.json") as f:
                manifest = json.load(f)["sources"]
        return done, manifest

    def test_honest_submission_passes_end_to_end(self):
        self.seal()
        self.assertEqual(self.audit().returncode, 0)
        done, sources = self.build()
        self.assertEqual(done.returncode, 0, done.stderr)
        self.assertEqual(sources["spot_check"]["passed"], 1)
        self.assertEqual(sources["quarantined"], [])

    def test_forged_score_is_caught_and_quarantined(self):
        records = self.grid.records()
        records[0]["pvs"][0]["cp"] += 400
        self.grid.rewrite(records)
        self.seal()
        done = self.audit()
        self.assertNotEqual(done.returncode, 0)
        self.assertIn("mismatch " + records[0]["key"], done.stdout)
        with open(os.path.join(self.root, "grid", "failed", "s0001.tester.json")) as f:
            self.assertEqual(json.load(f), {"contributor": "tester", "mismatches": 1})
        done, _ = self.build()
        self.assertIn("s0001: spot-check failed on 1 positions", done.stderr)
        self.assertNotIn(self.root, done.stderr)

    def test_no_plan_without_a_commitment_and_no_second_seed(self):
        self.assertIn("commits", self.plan().stderr)
        self.seal()
        self.assertEqual(self.plan().returncode, 0)
        with open(self.tasks) as f:
            first = f.read()
        self.assertNotEqual(self.plan().returncode, 0)
        with open(self.tasks) as f:
            self.assertEqual(f.read(), first)


if __name__ == "__main__":
    unittest.main()
