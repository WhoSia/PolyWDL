#!/usr/bin/env python3
"""The verifier accepts a clean submission and rejects each kind of damage."""

import os
import unittest

import grid_common as grid
import grid_testlib
import verify_shard


class VerifyTest(unittest.TestCase):
    def setUp(self):
        self.grid = grid_testlib.Grid(self)
        self.assertEqual(self.grid.work("--run"), 0)

    def problems(self, change=None, strict=True):
        if change:
            records = self.grid.records()
            change(records)
            self.grid.rewrite(records)
        return " ".join(verify_shard.verify(self.grid.root, self.grid.submission, strict)[2])

    def damaged(self, expected, **fields):
        self.assertIn(expected, self.problems(lambda r: r[0].update(fields)))

    def test_clean_submission_passes(self):
        self.assertEqual(self.problems(), "")

    def test_missing_field(self):
        self.assertIn("schema", self.problems(lambda r: r[0].pop("nodes")))

    def test_illegal_move(self):
        self.assertIn("illegal", self.problems(lambda r: r[0]["pvs"][0].update(move="e2e5")))

    def test_key_and_fen(self):
        self.damaged("key does not match", key="0" * 16)

    def test_duplicate_and_missing_positions(self):
        found = self.problems(lambda r: r.__setitem__(1, r[0]))
        self.assertIn("duplicate position", found)
        self.assertIn("1 task positions missing", found)

    def test_contributor_matches_the_file_name(self):
        self.damaged("contributor differs", contributor="other")

    def test_lichess_source_is_not_a_submission(self):
        self.damaged("must be pinned_sf", source="lichess_cloud")

    def test_engine_version_mix_is_refused_by_default(self):
        self.damaged("name or version", engine_version="2")
        self.assertNotIn("version", self.problems(strict=False))

    def test_unpinned_binary(self):
        self.damaged("not pinned", engine_sha256="a" * 64)

    def test_shallow_record(self):
        self.damaged("below the shard parameters", depth=13)

    def test_line_count_and_wdl(self):
        self.assertIn("number of lines", self.problems(lambda r: r[0]["pvs"].pop()))
        found = self.problems(lambda r: r[1]["pvs"][0].update(eval_wdl=[1, 1, 1]))
        self.assertIn("sum to 1000", found)

    def test_timestamp_needs_a_zone(self):
        self.damaged("time zone", timestamp="2026-12-31T00:00:00")

    def test_tampered_task_file(self):
        with open(grid.task_path(self.grid.root, self.grid.manifest["shards"][0]), "a") as f:
            f.write("\n")
        self.assertIn("manifest hash", self.problems())

    def test_receipt_only_on_success_and_void_after_edits(self):
        argv = [self.grid.submission, "--root", self.grid.root, "--receipt"]
        self.assertEqual(grid_testlib.quiet(verify_shard.main, argv), 0)
        self.assertEqual(grid.state(self.grid.root, "s0001", grid.now()), "verified")
        self.problems(lambda r: r.pop())
        self.assertEqual(grid.state(self.grid.root, "s0001", grid.now()), "submitted")
        os.remove(os.path.join(self.grid.root, "grid", "verified", "s0001.json"))
        self.assertEqual(grid_testlib.quiet(verify_shard.main, argv), 1)
        self.assertFalse(grid.verified(self.grid.root, "s0001"))


if __name__ == "__main__":
    unittest.main()
