#!/usr/bin/env python3
"""Tests for scripts/check_classical_coverage.py.

Unit tests build tiny Polyglot books in memory with python-chess. The end to
end test builds `fixtures/najdorf_eval.jsonl` with the `tier-s` profile (the
fixed top-2 cap: 6. Bg5 is cut - the real WAVE 66 failure) and with the
`adaptive` profile (every PV line kept: the gate passes); it needs a built
binary (`cargo build` or POLYWDL_BIN).
"""

import os
import struct
import subprocess
import sys
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.dirname(HERE)
sys.path.insert(0, HERE)

import chess  # noqa: E402
import chess.polyglot  # noqa: E402

import check_classical_coverage as gate  # noqa: E402


def polyglot_raw(move):
    promo = {None: 0, chess.KNIGHT: 1, chess.BISHOP: 2, chess.ROOK: 3, chess.QUEEN: 4}[
        move.promotion]
    return move.to_square | (move.from_square << 6) | (promo << 12)


def book_bytes(entries):
    """entries: [(key, raw move, weight)] -> sorted .bin bytes."""
    entries = sorted(entries, key=lambda e: (e[0], -e[2]))
    return b"".join(struct.pack(">QHHI", k, mv, w, 0) for k, mv, w in entries)


def line_entries(sans, upto=None):
    board, out = chess.Board(), []
    for san in sans[:upto]:
        move = board.parse_san(san)
        out.append((chess.polyglot.zobrist_hash(board), polyglot_raw(move), 65000))
        board.push(move)
    return out


def find_binary():
    for cand in (os.environ.get("POLYWDL_BIN"),
                 os.path.join(REPO, "target", "release", "polywdl"),
                 os.path.join(REPO, "target", "debug", "polywdl")):
        if cand and os.path.exists(cand):
            return cand
    return None


class CoverageGateTests(unittest.TestCase):
    def check(self, entries, row, evals=None):
        with tempfile.NamedTemporaryFile(suffix=".bin", delete=False) as f:
            f.write(book_bytes(entries))
            path = f.name
        try:
            return gate.check_line(gate.read_book(path), row, evals)
        finally:
            os.unlink(path)

    def test_a_fully_covered_line_passes_and_its_focus_move_is_ok(self):
        sans = ["e4", "c5", "Nf3", "d6", "d4", "cxd4", "Nxd4", "Nf6", "Nc3", "a6", "Bg5"]
        row = {"family": "Najdorf", "sans": sans, "focus": "6.Bg5"}
        out = self.check(line_entries(sans), row)
        self.assertTrue(out["full"])
        self.assertEqual((out["covered"], out["plies"]), (11, 11))
        self.assertTrue(out["focus_ok"])

    def test_a_missing_move_reports_its_ply_and_focus(self):
        sans = ["e4", "c5", "Nf3", "d6", "d4", "cxd4", "Nxd4", "Nf6", "Nc3", "a6", "Bg5"]
        row = {"family": "Najdorf", "sans": sans, "focus": "6.Bg5"}
        # The fixed top-2 cut: only h3 and Nb3 at the 6th move, no Bg5.
        board = chess.Board()
        for san in sans[:10]:
            board.push_san(san)
        entries = line_entries(sans, upto=10)
        entries.append((chess.polyglot.zobrist_hash(board),
                        polyglot_raw(board.parse_san("h3")), 40000))
        out = self.check(entries, row)
        self.assertFalse(out["full"])
        self.assertEqual(out["covered"], 10)
        self.assertEqual(out["first_missing"]["ply"], 11)
        self.assertEqual(out["first_missing"]["kind"], "move_missing")
        self.assertEqual(out["first_missing"]["san"], "Bg5")
        self.assertFalse(out["focus_ok"])

    def test_an_absent_position_and_eval_classification(self):
        sans = ["e4", "c5", "Nf3"]
        row = {"family": "Short", "sans": sans, "focus": "-"}
        root_only = line_entries(sans, upto=1)
        out = self.check(root_only, row)
        self.assertEqual(out["covered"], 1)
        self.assertEqual(out["first_missing"]["kind"], "position_absent")
        board = chess.Board()
        board.push_san("e4")
        key = chess.polyglot.zobrist_hash(board)
        recover = self.check(root_only, row, {key: {"c7c5"}})
        self.assertEqual(recover["first_missing"]["kind"], "position_absent:rebuild_recoverable")
        needs = self.check(root_only, row, {key: {"e7e5"}})
        self.assertEqual(needs["first_missing"]["kind"], "position_absent:needs_eval")
        self.assertIsNone(out["focus_ok"])

    def test_focus_index_reads_white_and_black_moves(self):
        steps = gate.walk(["e4", "Nf6", "e5", "Nd5"])
        self.assertEqual(gate.focus_index("1...Nf6", steps), 1)
        self.assertEqual(gate.focus_index("2.e5", steps), 2)
        self.assertIsNone(gate.focus_index("2.d4", steps))

    def test_the_suite_is_legal_and_names_its_focus_moves(self):
        suite = gate.load_suite()
        self.assertGreaterEqual(len(suite), 25)
        families = {row["family"] for row in suite}
        self.assertIn("Najdorf 6.Bg5", families)
        for row in suite:
            steps = gate.walk(row["sans"])
            if row["focus"] != "-":
                self.assertIsNotNone(gate.focus_index(row["focus"], steps), row["family"])
        first_moves = {row["sans"][0] for row in suite}
        for opening in ("e4", "d4", "c4", "Nf3", "g3", "b3", "f4"):
            self.assertIn(opening, first_moves)


class BuildGateEndToEndTest(unittest.TestCase):
    """tier-s cuts 6. Bg5; the adaptive profile keeps it and passes the gate."""

    def setUp(self):
        self.binary = find_binary()
        if not self.binary:
            self.skipTest("no polywdl binary (cargo build first or set POLYWDL_BIN)")
        self.tmp = tempfile.mkdtemp()
        self.addCleanup(lambda: __import__("shutil").rmtree(self.tmp, ignore_errors=True))
        self.suite = os.path.join(self.tmp, "suite.tsv")
        with open(self.suite, "w", encoding="utf-8") as f:
            f.write("Najdorf 6.Bg5\t1. e4 c5 2. Nf3 d6 3. d4 cxd4 4. Nxd4 Nf6 5. Nc3 a6 "
                    "6. Bg5 e6 7. f4\t6.Bg5\n")
            f.write("French\t1. e4 e6\t-\nCaro-Kann\t1. e4 c6\t-\n")

    def build(self, profile):
        book = os.path.join(self.tmp, f"{profile}.bin")
        done = subprocess.run(
            [self.binary, "build-book", os.path.join(REPO, "fixtures", "najdorf_eval.jsonl"),
             "-o", book, "--profile", profile, "--max-ply", "50"],
            capture_output=True, text=True)
        self.assertEqual(done.returncode, 0, done.stderr)
        return book

    def gate(self, book, *extra):
        return subprocess.run(
            [sys.executable, os.path.join(HERE, "check_classical_coverage.py"), book,
             "--suite", self.suite, *extra], capture_output=True, text=True)

    def test_tier_s_fails_on_bg5_and_adaptive_passes(self):
        narrow = self.gate(self.build("tier-s"))
        self.assertEqual(narrow.returncode, 1)
        self.assertIn("focus 6.Bg5    MISSING", narrow.stdout)
        self.assertIn("first missing ply 11 Bg5", narrow.stdout)
        self.assertIn("coverage: lines=3 full=0", narrow.stdout)
        wide = self.gate(self.build("adaptive"), "--evals",
                         os.path.join(REPO, "fixtures", "najdorf_eval.jsonl"))
        self.assertEqual(wide.returncode, 0, wide.stdout)
        self.assertIn("focus 6.Bg5    ok", wide.stdout)
        self.assertIn("coverage: lines=3 full=3", wide.stdout)
        self.assertIn('"needs_eval": 0', wide.stdout)


if __name__ == "__main__":
    unittest.main()
