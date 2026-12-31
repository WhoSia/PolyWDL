#!/usr/bin/env python3
"""Engine sidecar and mixed-run refusal, against the mock engine."""

import json
import os
import subprocess
import sys
import unittest
from unittest import mock

import engine_meta
import test_run_stockfish_todo as base

RUNNER = os.path.join(os.path.dirname(os.path.abspath(__file__)), "run_stockfish_todo.py")


class EngineMetaTest(unittest.TestCase):
    setUp = base.RunnerTest.setUp
    run_rows = base.RunnerTest.run_rows
    records_bytes = base.RunnerTest.records_bytes
    rows = [base.row(), base.BLACK]

    def meta(self):
        with open(engine_meta.meta_path(self.out)) as f:
            return json.load(f)

    def first_run(self):
        self.assertEqual(self.run_rows(self.rows, "ok", "--limit", "1"), 0)

    def assert_refused(self, what, rows=None, mode="ok", *extra):
        before = self.records_bytes(), self.meta()
        with self.assertRaisesRegex(SystemExit, what):
            self.run_rows(rows or self.rows, mode, *extra)
        self.assertEqual((self.records_bytes(), self.meta()), before)

    def test_sidecar_records_engine_options_and_time(self):
        self.first_run()
        self.assertEqual(self.run_rows(self.rows), 0)
        meta = self.meta()
        self.assertEqual(meta["engine"], {"name": "MockEngine", "version": None})
        have = meta["identity"]
        self.assertEqual((have["threads"], have["hash_mb"]), (1, 128))
        self.assertEqual((have["depth"], have["multipv"]), ([14], [5]))
        self.assertEqual(have["script_version"], engine_meta.SCRIPT_VERSION)
        self.assertEqual([r["written"] for r in meta["runs"]], [1, 1])
        self.assertTrue(all(r["seconds"] >= 0 and r["started_utc"] for r in meta["runs"]))
        self.assertNotIn(os.path.dirname(base.MOCK), json.dumps(meta))

    def test_changed_settings_are_refused(self):
        self.first_run()
        self.assert_refused("threads", None, "ok", "--threads", "2")
        self.assert_refused("hash_mb", None, "ok", "--hash", "16")
        self.assert_refused("depth", None, "ok", "--depth", "20")
        self.assert_refused("multipv", [base.row(multipv=8), dict(base.BLACK, multipv=8)])
        self.assert_refused("command", None, "mate")
        with mock.patch.object(engine_meta, "SCRIPT_VERSION", "other"):
            self.assert_refused("script_version")

    def test_same_command_with_another_engine_name_is_refused(self):
        self.first_run()
        meta = self.meta()
        meta["engine"]["name"] = "Stockfish 99"
        engine_meta.save(self.out, meta)
        self.assert_refused("engine is now")

    def test_results_without_a_sidecar_are_refused(self):
        self.first_run()
        os.remove(engine_meta.meta_path(self.out))
        with self.assertRaisesRegex(SystemExit, "no .*engine.json"):
            self.run_rows(self.rows)

    def test_empty_output_replaces_a_stale_sidecar(self):
        self.first_run()
        os.remove(self.out)
        self.assertEqual(self.run_rows(self.rows, "mate"), 0)
        self.assertEqual(len(self.meta()["runs"]), 1)

    def test_refusal_exits_non_zero_from_the_command_line(self):
        self.first_run()
        done = subprocess.run(
            [sys.executable, RUNNER, self.todo, "-o", self.out, "--threads", "2",
             "--engine", sys.executable, base.MOCK, "ok"],
            capture_output=True, text=True,
        )
        self.assertEqual(done.returncode, 1)
        self.assertIn("refusing to mix runs", done.stderr)


if __name__ == "__main__":
    unittest.main()
