#!/usr/bin/env python3
"""Unit tests for scripts/bench_vs_gmopenings.py."""

import os
import struct
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import bench_vs_gmopenings as bench  # noqa: E402

try:
    import chess
    import chess.polyglot

    HAVE_CHESS = True
except ImportError:
    HAVE_CHESS = False

START_KEY = 0x463B96181691FC9C


def mv(uci):
    """UCI square move -> Polyglot move code (no castling/promotion needed)."""
    a, b = uci[:2], uci[2:4]
    frm = (ord(a[0]) - 97) + 8 * (int(a[1]) - 1)
    to = (ord(b[0]) - 97) + 8 * (int(b[1]) - 1)
    return (frm << 6) | to


def write_book(path, rows):
    with open(path, "wb") as f:
        for key, uci, weight in rows:
            f.write(struct.pack(">QHHI", key, mv(uci), weight, 0))


class EntropyTest(unittest.TestCase):
    def test_entropy_bits(self):
        self.assertEqual(bench.entropy_bits([65000]), 0.0)
        self.assertAlmostEqual(bench.entropy_bits([1, 1]), 1.0)
        self.assertAlmostEqual(bench.entropy_bits([32500, 32500]), 1.0)
        self.assertAlmostEqual(bench.entropy_bits([4, 2, 1, 1]), 1.75)

    def test_percentile(self):
        self.assertEqual(bench.percentile([1, 2, 3, 4], 0.5), 2)
        self.assertEqual(bench.percentile([1, 2, 3, 4], 0.99), 4)
        self.assertIsNone(bench.percentile([], 0.5))


class DistributionTest(unittest.TestCase):
    def test_branching_weight_and_entropy(self):
        rows = [
            (1, "e2e4", 40000), (1, "d2d4", 25000),
            (2, "e7e5", 65000),
            (3, "g1f3", 32500), (3, "c2c4", 32500),
        ]
        d = bench.distribution(rows)
        self.assertEqual(d["positions"], 3)
        self.assertEqual(d["entries"], 5)
        self.assertEqual(d["single_move_positions"], 1)
        self.assertAlmostEqual(d["single_move_pct"], 33.33, places=2)
        self.assertEqual(d["branching_mean"], round(5 / 3, 4))
        self.assertEqual(d["branching_max"], 2)
        self.assertAlmostEqual(d["entropy_max"], 1.0)
        self.assertEqual(d["weight_median"], 32500)
        self.assertEqual(d["position_sum_max"], 65000)
        self.assertEqual(d["positions_sum_gt_65535"], 0)

    def test_overflow_is_counted(self):
        d = bench.distribution([(1, "e2e4", 40000), (1, "d2d4", 30000)])
        self.assertEqual(d["positions_sum_gt_65535"], 1)
        self.assertAlmostEqual(d["entropy_mean_branching"], 0.9852, places=4)


@unittest.skipUnless(HAVE_CHESS, "python-chess not installed")
class WalkTest(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        e4 = chess.Board()
        e4.push_uci("e2e4")
        k_e4 = chess.polyglot.zobrist_hash(e4)
        e4e5 = e4.copy()
        e4e5.push_uci("e7e5")
        k1 = chess.polyglot.zobrist_hash(e4e5)
        orphan = chess.Board()
        orphan.push_uci("a2a3")
        self.k2 = chess.polyglot.zobrist_hash(orphan)
        self.path = os.path.join(self.tmp.name, "t.bin")
        write_book(self.path, [
            (START_KEY, "e2e4", 60000), (START_KEY, "d2d4", 5000),
            (k_e4, "e7e5", 64000), (k_e4, "c7c5", 1000),
            (k1, "g1f3", 65000), (k1, "b1c3", 1000),
            (self.k2, "h2h3", 65000),
        ])

    def test_benchmark_reachability_and_probes(self):
        res = bench.benchmark(self.path)
        r = res["reachability"]
        self.assertEqual(res["entries"], 7)
        self.assertEqual(res["unique_keys"], 4)
        self.assertEqual(r["unreachable_key_groups"], 1)
        self.assertEqual(r["unreachable_entries"], 1)
        self.assertEqual(r["unreachable_bytes"], 16)
        self.assertEqual(r["reachable_positions_with_entries"], 3)
        probes = {p["probe"]: p for p in res["probes"]}
        self.assertTrue(probes["start"]["in_book"])
        self.assertEqual(probes["start"]["moves"], 2)
        self.assertEqual(probes["start"]["top_move"], "e2e4")
        self.assertEqual(probes["start"]["top_pct"], 92.31)
        self.assertTrue(probes["1.e4"]["in_book"])
        self.assertEqual(probes["1.e4"]["top_move"], "e7e5")
        self.assertTrue(probes["1.e4 e5"]["in_book"])
        self.assertFalse(probes["1.d4"]["in_book"])
        self.assertFalse(probes["Sicilian 1.e4 c5"]["in_book"])
        self.assertEqual(res["probe_summary"]["in_book"], 3)

    def test_compare_reports_wins_and_losses(self):
        res = bench.benchmark(self.path)
        other = bench.benchmark(self.path)
        verdict = bench.compare(res, other)
        self.assertEqual(verdict["wins"], 0)
        self.assertEqual(verdict["losses"], 0)
        self.assertGreater(verdict["ties"], 0)
        self.assertIn("| Metric |", bench.markdown(res, other, verdict))

    def test_probe_lines_are_legal(self):
        for label, ucis in bench.PROBES:
            board = chess.Board()
            for uci in ucis:
                self.assertIn(chess.Move.from_uci(uci), board.legal_moves, label)
                board.push_uci(uci)


if __name__ == "__main__":
    unittest.main()
