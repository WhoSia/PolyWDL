#!/usr/bin/env python3
"""Head-to-head benchmark: a PolyWDL book against GMopenings.bin.

Structure, weight, branching and entropy metrics use only the standard
library. When ``python-chess`` is installed the script also walks the book
from the starting position over legal moves to measure reachability,
transposition convergence, ply depth and a fixed list of opening probes.

Usage:
    python3 scripts/bench_vs_gmopenings.py BOOK.bin [--baseline GM.bin]
        [--json OUT.json] [--md OUT.md] [--top N]

Exit status: 0 on success, 1 when a book cannot be read.
"""

import argparse
import collections
import hashlib
import json
import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import audit_book as audit  # noqa: E402

# Fixed opening probes: (label, UCI moves from the start position).
PROBES = [
    ("start", []),
    ("1.e4", ["e2e4"]),
    ("1.d4", ["d2d4"]),
    ("1.c4", ["c2c4"]),
    ("1.Nf3", ["g1f3"]),
    ("1.b3", ["b2b3"]),
    ("1.g3", ["g2g3"]),
    ("1.f4", ["f2f4"]),
    ("1.e4 e5", ["e2e4", "e7e5"]),
    ("Sicilian 1.e4 c5", ["e2e4", "c7c5"]),
    ("French 1.e4 e6", ["e2e4", "e7e6"]),
    ("Caro-Kann 1.e4 c6", ["e2e4", "c7c6"]),
    ("Scandinavian 1.e4 d5", ["e2e4", "d7d5"]),
    ("Pirc 1.e4 d6", ["e2e4", "d7d6"]),
    ("Modern 1.e4 g6", ["e2e4", "g7g6"]),
    ("Ruy Lopez", ["e2e4", "e7e5", "g1f3", "b8c6", "f1b5"]),
    ("Italian", ["e2e4", "e7e5", "g1f3", "b8c6", "f1c4"]),
    ("Petrov", ["e2e4", "e7e5", "g1f3", "g8f6"]),
    ("King's Gambit", ["e2e4", "e7e5", "f2f4"]),
    ("Open Sicilian 3.d4", ["e2e4", "c7c5", "g1f3", "d7d6", "d2d4"]),
    ("Sicilian Najdorf", ["e2e4", "c7c5", "g1f3", "d7d6", "d2d4", "c5d4",
                          "f3d4", "g8f6", "b1c3", "a7a6"]),
    ("Sicilian Dragon", ["e2e4", "c7c5", "g1f3", "d7d6", "d2d4", "c5d4",
                         "f3d4", "g8f6", "b1c3", "g7g6"]),
    ("French 3.Nc3", ["e2e4", "e7e6", "d2d4", "d7d5", "b1c3"]),
    ("French Advance 3.e5", ["e2e4", "e7e6", "d2d4", "d7d5", "e4e5"]),
    ("Caro-Kann 3.Nc3", ["e2e4", "c7c6", "d2d4", "d7d5", "b1c3"]),
    ("Caro-Kann Advance 3.e5", ["e2e4", "c7c6", "d2d4", "d7d5", "e4e5"]),
    ("Panov Attack", ["e2e4", "c7c6", "d2d4", "d7d5", "e4d5", "c6d5", "c2c4"]),
    ("QGD 2.c4", ["d2d4", "d7d5", "c2c4"]),
    ("QGD ...e6", ["d2d4", "d7d5", "c2c4", "e7e6"]),
    ("QGA ...dxc4", ["d2d4", "d7d5", "c2c4", "d5c4"]),
    ("Slav ...c6", ["d2d4", "d7d5", "c2c4", "c7c6"]),
    ("London 2.Bf4", ["d2d4", "g8f6", "c1f4"]),
    ("London 2.Nf3", ["d2d4", "g8f6", "g1f3"]),
    ("King's Indian", ["d2d4", "g8f6", "c2c4", "g7g6", "b1c3", "f8g7"]),
    ("Gruenfeld ...d5", ["d2d4", "g8f6", "c2c4", "g7g6", "b1c3", "d7d5"]),
    ("Nimzo-Indian", ["d2d4", "g8f6", "c2c4", "e7e6", "b1c3", "f8b4"]),
    ("Queen's Indian", ["d2d4", "g8f6", "c2c4", "e7e6", "g1f3", "b7b6"]),
    ("Semi-Slav", ["d2d4", "d7d5", "c2c4", "c7c6", "g1f3", "g8f6",
                   "b1c3", "e7e6"]),
    ("Dutch 1...f5", ["d2d4", "f7f5"]),
    ("Benoni", ["d2d4", "g8f6", "c2c4", "c7c5", "d4d5", "e7e6"]),
    ("Reti 1.Nf3 d5 2.c4", ["g1f3", "d7d5", "c2c4"]),
    ("English 1.c4 e5", ["c2c4", "e7e5"]),
    ("Scotch 3...exd4", ["e2e4", "e7e5", "g1f3", "b8c6", "d2d4", "e5d4"]),
    ("Vienna 2.Nc3", ["e2e4", "e7e5", "b1c3"]),
]


def entropy_bits(weights):
    """Shannon entropy (bits) of one position's weights."""
    total = sum(weights)
    if total <= 0:
        return 0.0
    h = 0.0
    for w in weights:
        if w > 0:
            p = w / total
            h -= p * math.log2(p)
    return h


def percentile(sorted_values, q):
    """Nearest-rank percentile of an ascending list (q in 0..1)."""
    if not sorted_values:
        return None
    idx = min(len(sorted_values) - 1, max(0, int(math.ceil(q * len(sorted_values))) - 1))
    return sorted_values[idx]


