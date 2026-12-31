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
