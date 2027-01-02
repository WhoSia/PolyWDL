"""Syzygy -> Polyglot converter: probe protocol, legal root moves, sorted/unique/weight 65000 books."""

import os
import sys
import tempfile
import unittest
from itertools import islice

import chess
import chess.polyglot

import audit_book
import syz_plan
from syz_bin import entries_from, shards, write_shards
from syz_enumerate import positions
from syz_probe import ProbeError, UciProbe

# A stand-in UCI engine: answers with the smallest legal move and reports a tablebase hit.
FAKE_ENGINE = (
    "import sys, chess\n"
    "fen = None\n"
    "for line in sys.stdin:\n"
    "    if line.startswith('uci'): print('id name fake'); print('uciok')\n"
    "    elif line.startswith('isready'): print('readyok')\n"
    "    elif line.startswith('position fen '): fen = line[len('position fen '):].strip()\n"
    "    elif line.startswith('go'):\n"
    "        moves = sorted(m.uci() for m in chess.Board(fen).legal_moves)\n"
    "        print('info depth 1 tbhits 1 nodes 1')\n"
    "        print('bestmove ' + (moves[0] if moves else '(none)'))\n"
    "    elif line.startswith('quit'): break\n"
)


def fake_probe(hits=1):
    cmd = [sys.executable, "-c", FAKE_ENGINE.replace("tbhits 1", f"tbhits {hits}")]
    return UciProbe(cmd, tempfile.gettempdir())


class Probe(unittest.TestCase):
    def test_root_move_is_read_and_a_missing_tablebase_hit_is_an_error(self):
        probe = fake_probe()
        fen = chess.STARTING_FEN
        self.assertEqual(probe.best(fen), "a2a3")
        probe.close()
        silent = fake_probe(hits=0)
        with self.assertRaises(ProbeError):
            silent.best(chess.STARTING_FEN)
        silent.close()


class Book(unittest.TestCase):
    def setUp(self):
        self.probe = fake_probe()
        self.boards = list(islice(positions("KPvK"), 60))

    def tearDown(self):
        self.probe.close()

    def test_entries_are_legal_sorted_unique_weight_65000(self):
        entries = entries_from(self.boards, self.probe)
        keys = [e["key"] for e in entries]
        self.assertEqual(keys, sorted(keys))
        self.assertEqual(len(keys), len(set(keys)))
        self.assertTrue(entries)
        for e in entries:
            self.assertEqual(e["weight"], 65000)
            board = chess.Board(e["fen"])
            self.assertIn(chess.Move.from_uci(e["uci"]), board.legal_moves)
            self.assertEqual(e["key"], chess.polyglot.zobrist_hash(board))

    def test_written_book_passes_the_structural_audit(self):
        entries = entries_from(self.boards, self.probe)
        with tempfile.TemporaryDirectory() as d:
            (path, nbytes), = write_shards(d, "KPvK", [entries])
            size, rows = audit_book.load_entries(path)
            report, _ = audit_book.analyze(rows, size)
            self.assertEqual(nbytes, size)
            self.assertTrue(audit_book.structural_ok(report))

    def test_sharding_keeps_every_entry_and_each_shard_sorted(self):
        entries = entries_from(self.boards, self.probe)
        groups = shards(entries, 16 * 5)
        self.assertEqual(sum(len(g) for g in groups), len(entries))
        for g in groups:
            self.assertLessEqual(len(g), 5)
            self.assertEqual([e["key"] for e in g], sorted(e["key"] for e in g))


class Plan(unittest.TestCase):
    def test_a_five_piece_set_is_refused_without_allow_huge(self):
        with self.assertRaises(ValueError):
            syz_plan.plan(["KRPvKB"])
        self.assertEqual(syz_plan.plan(["KRPvKB"], allow_huge=True)[0]["sig"], "KRPvKB")

    def test_size_bound_is_entries_times_16(self):
        (row,) = syz_plan.plan(["KPvK"])
        self.assertEqual(row["bytes_bound"], row["entries_bound"] * 16)
        self.assertEqual(row["shards"], 1)
        self.assertEqual(syz_plan.sig_pieces("KPvK"), (["K", "P"], ["K"]))
