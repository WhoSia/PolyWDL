#!/usr/bin/env python3
"""Runner tests against the mock engine. Requires: pip install chess."""

import contextlib
import io
import json
import os
import sys
import tempfile
import unittest
from unittest import mock

import chess
import chess.engine
import chess.polyglot

import run_stockfish_todo as runner

MOCK = os.path.join(os.path.dirname(os.path.abspath(__file__)), "mock_uci_engine.py")


def row(fen=chess.STARTING_FEN, multipv=5, min_depth=14):
    board = chess.Board(fen)
    return {
        "fen": " ".join(board.fen().split()[:4]),
        "key": f"{chess.polyglot.zobrist_hash(board):016x}",
        "multipv": multipv,
        "min_depth": min_depth,
    }


BLACK = row("rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq e3 0 1")


class RunnerTest(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.todo = os.path.join(tmp.name, "todo.jsonl")
        self.out = os.path.join(tmp.name, "out.jsonl")

    def run_rows(self, rows, mode="ok", *extra):
        with open(self.todo, "w") as f:
            f.writelines(json.dumps(r) + "\n" for r in rows)
        argv = [self.todo, "-o", self.out, *extra, "--engine", sys.executable, MOCK, mode]
        with contextlib.redirect_stdout(io.StringIO()), contextlib.redirect_stderr(io.StringIO()):
            return runner.main(argv)

    def records(self):
        if not os.path.exists(self.out):
            return []
        with open(self.out) as f:
            return [json.loads(line) for line in f]

    def test_scores_are_written_from_whites_side(self):
        self.assertEqual(self.run_rows([row(), BLACK]), 0)
        white, black = (r["evals"][0] for r in self.records())
        self.assertEqual([p["cp"] for p in white["pvs"]], [90, 80, 70, 60, 50])
        self.assertEqual([p["cp"] for p in black["pvs"]], [-90, -80, -70, -60, -50])
        self.assertEqual((white["depth"], white["knodes"]), (14, 14))

    def test_mate_sign_follows_white(self):
        self.run_rows([BLACK], "mate")
        self.assertEqual(self.records()[0]["evals"][0]["pvs"][0]["mate"], -2)

    def test_bound_scores_are_ignored(self):
        self.assertEqual(self.run_rows([row()], "bounds"), 0)
        block = self.records()[0]["evals"][0]
        self.assertEqual((block["depth"], block["pvs"][0]["cp"]), (14, 90))

    def test_negative_controls_write_nothing(self):
        for mode in ("short", "illegal", "shallow"):
            self.assertEqual(self.run_rows([row()], mode), 1, mode)
            self.assertEqual(self.records(), [], mode)
        self.assertEqual(self.run_rows([dict(row(), key="0" * 16)]), 1)
        self.assertEqual(self.records(), [])

    def test_resume_skips_done_and_repairs_a_torn_line(self):
        rows = [row(), BLACK]
        self.run_rows(rows, "ok", "--limit", "1")
        with open(self.out, "a") as f:
            f.write('{"fen":"torn')
        first = self.records_bytes().split(b"\n")[0]
        self.assertEqual(self.run_rows(rows), 0)
        self.assertEqual(len(self.records()), 2)
        self.assertEqual(self.records_bytes().split(b"\n")[0], first)
        before = self.records_bytes()
        with mock.patch.object(chess.engine.SimpleEngine, "popen_uci", side_effect=AssertionError):
            self.assertEqual(self.run_rows(rows), 0)  # nothing left: no engine
        self.assertEqual(self.records_bytes(), before)

    def records_bytes(self):
        with open(self.out, "rb") as f:
            return f.read()

    def test_resume_refuses_weaker_old_results(self):
        self.run_rows([row()])
        with self.assertRaisesRegex(SystemExit, "weaker"):
            runner.finished_keys(self.out, [row(min_depth=30)])

    def test_engine_crash_after_retries_is_a_failed_row(self):
        with mock.patch.object(runner, "retry_delay", return_value=0):
            self.assertEqual(self.run_rows([row()], "crash"), 1)
        self.assertEqual(self.records(), [])

    def test_a_row_depth_and_multipv_override_the_cli_default(self):
        # plan-adaptive rows carry their own width and depth per position.
        near = row()
        near["depth"] = 16
        near["multipv"] = 2
        self.assertEqual(self.run_rows([near]), 0)
        block = self.records()[0]["evals"][0]
        self.assertEqual((block["depth"], len(block["pvs"])), (16, 2))
        # Without a depth field the row keeps its min_depth (legacy behaviour),
        # which the other tests of this class already pin at depth 14.

    def test_forced_move_needs_only_one_line(self):
        only = row("k7/8/8/8/8/8/1r6/K7 w - - 0 1")
        self.assertEqual(self.run_rows([only]), 0)
        self.assertEqual(len(self.records()[0]["evals"][0]["pvs"]), 1)


class FakeEngine:
    def __init__(self):
        self.id = {"name": "FakeEngine 1"}
        self.options = {"Threads": None, "Hash": None, "MultiPV": None}
        self.configured, self.closed = [], 0

    def configure(self, options):
        self.configured.append(dict(options))

    def close(self):
        self.closed += 1


class RetryTest(unittest.TestCase):
    setUp = RunnerTest.setUp
    records = RunnerTest.records

    def run_fake(self, rows, outcomes, *extra):
        """Run against FakeEngines; `outcomes` is one exception or None per evaluate call."""
        self.engines, self.seen = [], []

        def popen_uci(*args, **kwargs):
            self.engines.append(FakeEngine())
            return self.engines[-1]

        def fake_evaluate(engine, board, todo_row, limit):
            self.seen.append(engine)
            outcome = outcomes.pop(0)
            if isinstance(outcome, BaseException):
                raise outcome
            block = {"pvs": [{"cp": 1, "line": "e2e4"}], "knodes": 1, "depth": 14}
            return {"fen": todo_row["fen"], "evals": [block]}

        with open(self.todo, "w") as f:
            f.writelines(json.dumps(r) + "\n" for r in rows)
        argv = [self.todo, "-o", self.out, *extra, "--engine", "fake-engine"]
        stderr = io.StringIO()
        with mock.patch.object(chess.engine.SimpleEngine, "popen_uci", side_effect=popen_uci), \
                mock.patch.object(runner, "evaluate", side_effect=fake_evaluate), \
                mock.patch.object(runner, "retry_delay", return_value=0), \
                contextlib.redirect_stdout(io.StringIO()), contextlib.redirect_stderr(stderr):
            code = runner.main(argv)
        self.stderr = stderr.getvalue()
        return code

    def test_timeout_restarts_the_engine_and_retries_the_row(self):
        code = self.run_fake([row()], [TimeoutError("readyok"), None], "--threads", "4", "--hash", "256")
        self.assertEqual(code, 0)
        self.assertEqual(len(self.engines), 2)
        self.assertEqual(self.engines[0].closed, 1)
        self.assertEqual([e.configured for e in self.engines], [[{"Threads": 4, "Hash": 256}]] * 2)
        self.assertIs(self.seen[-1], self.engines[1])
        self.assertEqual(len(self.records()), 1)

    def test_terminated_engine_is_restarted_and_the_row_retried(self):
        died = chess.engine.EngineTerminatedError("engine process died")
        code = self.run_fake([row()], [died, None])
        self.assertEqual(code, 0)
        self.assertEqual(len(self.engines), 2)
        self.assertEqual(self.engines[0].closed, 1)
        self.assertIs(self.seen[-1], self.engines[1])
        self.assertEqual(len(self.records()), 1)

    def test_exhausted_retries_skip_the_row_and_keep_going(self):
        timeouts = [TimeoutError(f"t{i}") for i in range(3)]
        code = self.run_fake([row(), BLACK], timeouts + [None], "--max-retries", "2")
        self.assertEqual(code, 1)
        self.assertEqual([r["fen"] for r in self.records()], [BLACK["fen"]])
        self.assertEqual(len(self.engines), 4)  # initial + 2 retries + fresh engine
        self.assertIs(self.seen[-1], self.engines[3])
        self.assertIn(f"failed {row()['key']} after 2 retries: t2", self.stderr)
        with open(self.out + ".engine.json") as f:
            run = json.load(f)["runs"][-1]
        self.assertEqual((run["written"], run["failed"]), (1, 1))

    def test_zero_max_retries_does_not_retry(self):
        code = self.run_fake([row()], [TimeoutError("boom")], "--max-retries", "0")
        self.assertEqual(code, 1)
        self.assertEqual(len(self.seen), 1)
        self.assertEqual(self.engines[0].closed, 1)
        self.assertIn("after 0 retries: boom", self.stderr)

    def test_value_error_does_not_restart_the_engine(self):
        code = self.run_fake([row(), BLACK], [ValueError("key does not match FEN"), None])
        self.assertEqual(code, 1)
        self.assertEqual(len(self.engines), 1)
        self.assertEqual({id(e) for e in self.seen}, {id(self.engines[0])})
        self.assertEqual(len(self.records()), 1)
        self.assertIn(f"failed {row()['key']}: key does not match FEN", self.stderr)

    def test_backoff_doubles_and_negative_retries_are_rejected(self):
        self.assertEqual([runner.retry_delay(n) for n in (1, 2, 3)], [1.0, 2.0, 4.0])
        with self.assertRaises(SystemExit), contextlib.redirect_stderr(io.StringIO()):
            runner.parse_args([self.todo, "-o", self.out, "--max-retries", "-1"])


if __name__ == "__main__":
    unittest.main()
