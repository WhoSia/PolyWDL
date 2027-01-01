#!/usr/bin/env python3
"""Sharding, claims, progress and the worker's opt-in limits."""

import datetime
import os
import unittest
from unittest import mock

import chess.engine

import grid_common as grid
import grid_testlib
import plan_shards
import render_progress
import worker_loop


class GridToolsTest(unittest.TestCase):
    def setUp(self):
        self.grid = grid_testlib.Grid(self)

    def test_split_is_deterministic_bounded_and_complete(self):
        rows = [{"key": f"{i:016x}", "eco": "A00", "ply": i % 30} for i in range(7974)]
        chunks = plan_shards.split(rows)
        self.assertEqual(chunks, plan_shards.split(rows[::-1]))
        self.assertTrue(all(200 <= len(c) <= 500 for c in chunks))
        self.assertEqual(sorted(r["key"] for c in chunks for r in c), [r["key"] for r in rows])
        with self.assertRaises(SystemExit):
            plan_shards.split(rows[:2] + rows[:1])

    def test_dry_run_starts_and_writes_nothing(self):
        with mock.patch.object(chess.engine.SimpleEngine, "popen_uci", side_effect=AssertionError):
            self.assertEqual(self.grid.work(), 0)
        self.assertFalse(os.path.exists(os.path.join(self.grid.root, "grid")))

    def test_unpinned_engine_is_never_started(self):
        with open(self.grid.engine, "a") as f:
            f.write("# changed\n")
        with mock.patch.object(chess.engine.SimpleEngine, "popen_uci", side_effect=AssertionError):
            with self.assertRaisesRegex(SystemExit, "not pinned"):
                self.grid.work("--run")

    def test_stop_keeps_a_checkpoint_and_resume_finishes(self):
        real, calls = worker_loop.evaluate_task, []

        def stop_after_two(*args):
            calls.append(1)
            if len(calls) == 3:
                raise KeyboardInterrupt
            return real(*args)

        with mock.patch.object(worker_loop, "evaluate_task", stop_after_two):
            self.assertEqual(self.grid.work("--run"), 130)
        work = os.path.join(self.grid.root, "grid", "work", "s0001.tester.jsonl")
        first = grid.read_jsonl(work)
        self.assertEqual(len(first), 2)
        self.assertEqual(self.grid.work("--run"), 0)
        self.assertEqual(self.grid.records()[:2], first)
        self.assertEqual(len(self.grid.records()), 4)

    def test_claims_expire_after_48_hours(self):
        worker_loop.claim(self.grid.root, "s0001", "tester")
        now = grid.now()
        self.assertEqual(grid.state(self.grid.root, "s0001", now), "claimed")
        later = now + datetime.timedelta(hours=49)
        self.assertEqual(grid.state(self.grid.root, "s0001", later), "unclaimed")
        earlier = now - datetime.timedelta(hours=1)
        self.assertIsNone(grid.claimant(self.grid.root, "s0001", earlier))

    def test_progress_counts_states_and_priors(self):
        status = render_progress.collect(self.grid.root, grid.now())
        self.assertEqual(status["total"]["unclaimed"], 4)
        self.grid.work("--run")
        record = self.grid.records()[0]
        record.update(source="lichess_cloud", shard_id=None, contributor=None)
        priors = os.path.join(self.grid.root, "grid", "priors")
        os.makedirs(priors)
        self.grid.submission = os.path.join(priors, "a.jsonl")
        self.grid.rewrite([record])
        status = render_progress.collect(self.grid.root, grid.now())
        self.assertEqual((status["total"]["submitted"], status["total"]["lichess_prior"]), (4, 1))
        self.assertIn("| C | `++++++++++++++++++++`", render_progress.markdown(status))

    def test_progress_counts_frontier_tasks_without_eco(self):
        import tempfile
        with tempfile.TemporaryDirectory() as root:
            rows = [{"key": f"{i:016x}", "fen": "8/8/8/8/8/8/8/K6k w - -", "ply": 2 + i}
                    for i in range(4)]
            pin = {"name": "MockEngine", "version": "1", "sha256": ["0" * 64]}
            params = {"depth": 14, "multipv": 5, "lichess_min_depth": 14, "lichess_min_mpv": 5}
            manifest = plan_shards.write(root, rows, pin, params, keep_order=True)
            self.assertEqual(manifest["shards"][0]["eco"], ["", ""])
            status = render_progress.collect(root, grid.now())
            self.assertEqual(status["total"]["unclaimed"], 4)
            self.assertEqual(status["eco"]["-"]["unclaimed"], 4)
            self.assertIn("| - |", render_progress.markdown(status))


if __name__ == "__main__":
    unittest.main()
