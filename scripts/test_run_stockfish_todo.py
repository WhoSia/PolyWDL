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

    def test_engine_crash_is_an_error(self):
        with self.assertRaises(chess.engine.EngineTerminatedError):
            self.run_rows([row()], "crash")

    def test_forced_move_needs_only_one_line(self):
        only = row("k7/8/8/8/8/8/1r6/K7 w - - 0 1")
        self.assertEqual(self.run_rows([only]), 0)
        self.assertEqual(len(self.records()[0]["evals"][0]["pvs"]), 1)


if __name__ == "__main__":
    unittest.main()
