#!/usr/bin/env python3
"""4-field, 6-field and the malformed 8-field FEN must give the same position."""

import json
import os
import tempfile
import unittest

import chess
import chess.polyglot

import run_stockfish_todo as runner
from uci_records import board_for, board_from_fen

START4 = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq -"
START6 = START4 + " 0 1"
START8 = START6 + " 0 1"


def key_of(board):
    return f"{chess.polyglot.zobrist_hash(board):016x}"


class BoardFromFen(unittest.TestCase):
    def test_four_and_six_fields_give_the_same_board(self):
        self.assertEqual(board_from_fen(START4).fen(), board_from_fen(START6).fen())

    def test_malformed_eight_fields_are_cut_back_to_six(self):
        self.assertEqual(board_from_fen(START8).fen(), board_from_fen(START6).fen())

    def test_same_zobrist_key_for_every_accepted_shape(self):
        keys = {key_of(board_from_fen(f)) for f in (START4, START6, START8)}
        self.assertEqual(len(keys), 1)

    def test_other_field_counts_are_rejected(self):
        for bad in (START4 + " 0", START6 + " 0 1 2 3", START4 + " 0 2 0 1 7", ""):
            with self.subTest(fen=bad), self.assertRaises(ValueError):
                board_from_fen(bad)

    def test_eight_fields_without_duplicate_clock_pair_are_rejected(self):
        with self.assertRaises(ValueError):
            board_from_fen(START4 + " 0 1 5 9")


class RowChecks(unittest.TestCase):
    def row(self, fen):
        return {"fen": fen, "key": key_of(chess.Board(START6)), "multipv": 5, "min_depth": 14}

    def test_board_for_accepts_four_and_six_field_rows(self):
        a = board_for(self.row(START4))
        b = board_for(self.row(START6))
        self.assertEqual(a.fen(), b.fen())
        self.assertEqual(key_of(a), key_of(b))

    def test_finished_keys_resumes_from_six_field_records(self):
        rows = [self.row(START4)]
        record = {"fen": START6, "evals": [{"pvs": [{"cp": 0, "line": "e2e4"}] * 5, "depth": 14}]}
        with tempfile.TemporaryDirectory() as tmp:
            path = os.path.join(tmp, "out.jsonl")
            with open(path, "w") as f:
                f.write(json.dumps(record) + "\n")
            done = runner.finished_keys(path, rows)
        self.assertEqual(done, {int(rows[0]["key"], 16)})


if __name__ == "__main__":
    unittest.main()


class NoBareClockSuffix(unittest.TestCase):
    """The parsing sites use board_from_fen, not a bare ' 0 1' suffix."""

    FILES = (
        "shard_checks.py",
        "seed_opening_candidates.py",
        "eval_children_single_pv.py",
        "run_stockfish_todo.py",
        "uci_records.py",
    )

    def test_no_file_appends_a_bare_clock_pair(self):
        here = os.path.dirname(os.path.abspath(__file__))
        for name in self.FILES:
            with open(os.path.join(here, name)) as f:
                text = f.read()
            with self.subTest(file=name):
                self.assertNotIn('["fen"] + " 0 1"', text)
                self.assertNotIn('fen + " 0 1"', text)
