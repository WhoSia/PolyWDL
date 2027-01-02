#!/usr/bin/env python3
"""Endgame builder tests. The tablebase is a local fake; the live API is never called."""

import os
import tempfile
import unittest

import chess
import chess.polyglot

import build_endgame_tb7 as tb

KQK = "8/8/8/4k3/8/8/8/4K2Q w - - 0 1"
BIG = chess.STARTING_FEN  # 32 pieces


class Fake:
    """Answers every FEN as a draw with every legal move (lowest UCI wins)."""

    def __init__(self, category="draw", bad_move=None, missing=False):
        self.calls, self.category, self.bad_move, self.missing = [], category, bad_move, missing

    def __call__(self, url):
        self.calls.append(url)
        if self.missing:
            return None
        from urllib.parse import parse_qs, urlsplit
        fen = parse_qs(urlsplit(url).query)["fen"][0]
        board = chess.Board(fen)
        moves = [{"uci": m.uci(), "category": self.category, "dtz": 1} for m in board.legal_moves]
        if self.bad_move:
            moves = [{"uci": self.bad_move, "category": "draw", "dtz": 0}]
        return {"category": self.category, "moves": moves}


class Encoding(unittest.TestCase):
    def test_e2e4_matches_the_polyglot_value(self):
        board = chess.Board()
        self.assertEqual(tb.polyglot_move(board, chess.Move.from_uci("e2e4")), 796)

    def test_castling_is_king_takes_rook(self):
        board = chess.Board("r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1")
        mv = chess.Move.from_uci("e1g1")
        self.assertEqual(tb.polyglot_move(board, mv), 7 | (4 << 6))  # e1h1

    def test_promotion_bits(self):
        board = chess.Board("4k3/4P3/8/8/8/8/8/4K3 w - - 0 1")
        mv = chess.Move.from_uci("e7e8q")
        self.assertEqual(tb.polyglot_move(board, mv), 60 | (52 << 6) | (4 << 12))


class Building(unittest.TestCase):
    def test_one_optimal_move_per_position_at_full_weight(self):
        fake = Fake()
        entries, skipped = tb.build([KQK], {}, fake)
        self.assertEqual((len(entries), skipped), (1, 0))
        legal = sorted(m.uci() for m in chess.Board(KQK).legal_moves)
        self.assertEqual(entries[0]["uci"], legal[0])
        self.assertEqual(entries[0]["weight"], 65000)
        self.assertTrue(tb.check_entries(entries))

    def test_more_than_seven_pieces_never_reach_the_tablebase(self):
        fake = Fake()
        entries, skipped = tb.build([BIG], {}, fake)
        self.assertEqual((entries, skipped, fake.calls), ([], 1, []))

    def test_untabled_position_is_skipped(self):
        entries, skipped = tb.build([KQK], {}, Fake(missing=True))
        self.assertEqual((entries, skipped), ([], 1))

    def test_the_same_position_with_other_clocks_is_one_entry(self):
        fake = Fake()
        entries, _ = tb.build([KQK, KQK.replace(" 0 1", " 7 30")], {}, fake)
        self.assertEqual(len(entries), 1)
        self.assertEqual(len(fake.calls), 1)

    def test_an_illegal_tablebase_move_is_an_error(self):
        with self.assertRaises(ValueError):
            tb.build([KQK], {}, Fake(bad_move="a1a8"))

    def test_duplicate_keys_fail_the_check(self):
        e = {"key": 1, "weight": 65000}
        with self.assertRaises(ValueError):
            tb.check_entries([e, dict(e)])
        with self.assertRaises(ValueError):
            tb.check_entries([{"key": 2, "weight": 64999}])


class Files(unittest.TestCase):
    def test_bin_reads_back_with_python_chess(self):
        entries, _ = tb.build([KQK], {}, Fake())
        with tempfile.TemporaryDirectory() as tmp:
            path = os.path.join(tmp, "tb7.bin")
            tb.write_bin(path, entries)
            with chess.polyglot.open_reader(path) as reader:
                found = list(reader.find_all(chess.Board(KQK)))
        self.assertEqual(len(found), 1)
        self.assertEqual(found[0].weight, 65000)
        self.assertEqual(found[0].key, chess.polyglot.zobrist_hash(chess.Board(KQK)))

    def test_positions_file_accepts_fens_and_jsonl(self):
        with tempfile.TemporaryDirectory() as tmp:
            path = os.path.join(tmp, "p.jsonl")
            with open(path, "w") as f:
                f.write(f'{{"fen": "{KQK}"}}\n')
            self.assertEqual(tb.positions_from(path), [KQK])


if __name__ == "__main__":
    unittest.main()


class SafetyLimits(unittest.TestCase):
    KK = "8/8/8/8/8/8/8/K6k w - - 0 1"
    KQK2 = "8/8/8/4k3/8/8/8/4K2Q b - - 0 1"

    def test_min_pieces_skips_before_any_tablebase_call(self):
        fake = Fake()
        entries, skipped = tb.build([self.KK], {}, fake, min_pieces=3)
        self.assertEqual((entries, skipped), ([], 1))
        self.assertEqual(fake.calls, [])

    def test_max_positions_caps_new_lookups_and_keeps_cache_hits(self):
        fake = Fake()
        cache = {}
        entries, skipped = tb.build([KQK, self.KQK2], cache, fake, max_positions=1)
        self.assertEqual(len(fake.calls), 1)
        self.assertEqual((len(entries), skipped), (1, 1))
        again, skipped2 = tb.build([KQK, self.KQK2], cache, fake, max_positions=0)
        self.assertEqual(len(again), 1)
        self.assertEqual(len(fake.calls), 1)
        self.assertEqual(skipped2, 1)

    def test_cli_rejects_out_of_range_limits(self):
        with self.assertRaises(SystemExit):
            tb.main(["/dev/null", "--min-pieces", "1"])
        with self.assertRaises(SystemExit):
            tb.main(["/dev/null", "--max-positions", "-1"])
