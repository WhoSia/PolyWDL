#!/usr/bin/env python3
"""Generate fixtures/lichess_v02_sample.jsonl (synthetic Lichess eval JSONL).

The fixture is a small, realistic slice of the Lichess eval-database schema
covering everything the v0.2 `build-book` pipeline must handle:

* an opening tree from the start position (Ruy Lopez, Queen's Indian/English,
  Sicilian, Scandinavian, Fool's-mate and Scholar's-mate attempts);
* transpositions: 1.d4 Nf6 2.c4 and 1.c4 Nf6 2.d4 reach the same position;
* castling for both sides (5.O-O and 8...O-O in the Ruy Lopez);
* en passant (1.e4 c5 2.e5 d5 3.exd6);
* promotions, including underpromotions (4...Bd7 5.bxa8=Q/R/N);
* a blunder over the 150 cp cutoff (1.e4 g8h6), a mate PV (Fool's mate,
  `mate: -1`), and a move that walks into mate (2.g4, dropped by the cutoff);
* orphan deep lines (records whose parent book move is not kept);
* a duplicate start-position record (the first occurrence must win).

Every PV first move is checked for legality with python-chess before the
file is written.

Requires: pip install chess

Usage:
    python3 scripts/make_build_fixture.py [OUT.jsonl]
"""

import json
import os
import sys

import chess

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
DEFAULT_OUT = os.path.join(ROOT, "fixtures", "lichess_v02_sample.jsonl")

# (path from the start position, depth, knodes, [(uci, cp, mate), ...])
# `path` is a space-separated UCI move list; the record's FEN is the position
# after those moves. `cp` is White-POV centipawns; `mate` is White-POV.
RECORDS = [
    (
        "",
        65,
        3_000_000,
        [
            ("e2e4", 19, None),
            ("d2d4", 15, None),
            ("g1f3", 14, None),
            ("c2c4", 12, None),
            ("f2f3", -28, None),
        ],
    ),
    # --- Ruy Lopez: both sides castle -------------------------------------
    (
        "e2e4",
        62,
        2_400_000,
        [
            ("c7c5", 22, None),
            ("e7e5", 25, None),
            ("c7c6", 28, None),
            ("d7d5", 35, None),
            ("g8h6", 250, None),  # blunder: delta cp 228 -> dropped
        ],
    ),
    (
        "e2e4 e7e5",
        60,
        1_900_000,
        [
            ("g1f3", 20, None),
            ("f1c4", 26, None),
            ("b1c3", 28, None),
            ("f2f4", 40, None),
        ],
    ),
    (
        "e2e4 e7e5 g1f3",
        58,
        1_500_000,
        [("b8c6", 22, None), ("g8f6", 30, None), ("d7d6", 34, None)],
    ),
    (
        "e2e4 e7e5 g1f3 b8c6",
        57,
        1_300_000,
        [
            ("f1b5", 25, None),
            ("b1c3", 30, None),
            ("f1c4", 32, None),
            ("d2d4", 38, None),
        ],
    ),
    (
        "e2e4 e7e5 g1f3 b8c6 f1b5",
        56,
        1_200_000,
        [("a7a6", 25, None), ("g8f6", 30, None), ("f8c5", 33, None)],
    ),
    (
        "e2e4 e7e5 g1f3 b8c6 f1b5 a7a6",
        55,
        1_100_000,
        [("b5a4", 30, None), ("b5c6", 36, None)],
    ),
    (
        "e2e4 e7e5 g1f3 b8c6 f1b5 a7a6 b5a4",
        54,
        1_000_000,
        [("g8f6", 28, None), ("b7b5", 35, None)],
    ),
    (
        "e2e4 e7e5 g1f3 b8c6 f1b5 a7a6 b5a4 g8f6",
        53,
        950_000,
        [("e1g1", 30, None), ("d2d3", 35, None), ("b1c3", 33, None)],
    ),
    (
        "e2e4 e7e5 g1f3 b8c6 f1b5 a7a6 b5a4 g8f6 e1g1",
        52,
        900_000,
        [("f8e7", 28, None), ("b7b5", 30, None), ("f6e4", 40, None)],
    ),
    (
        "e2e4 e7e5 g1f3 b8c6 f1b5 a7a6 b5a4 g8f6 e1g1 f8e7",
        51,
        850_000,
        [("f1e1", 25, None), ("d2d4", 30, None)],
    ),
    (
        "e2e4 e7e5 g1f3 b8c6 f1b5 a7a6 b5a4 g8f6 e1g1 f8e7 f1e1",
        50,
        800_000,
        [("b7b5", 27, None), ("d7d6", 30, None)],
    ),
    (
        "e2e4 e7e5 g1f3 b8c6 f1b5 a7a6 b5a4 g8f6 e1g1 f8e7 f1e1 b7b5",
        49,
        750_000,
        [("a4b3", 28, None), ("d2d4", 35, None)],
    ),
    (
        "e2e4 e7e5 g1f3 b8c6 f1b5 a7a6 b5a4 g8f6 e1g1 f8e7 f1e1 b7b5 a4b3",
        48,
        700_000,
        [("d7d6", 26, None), ("e8g8", 28, None)],
    ),
    (
        "e2e4 e7e5 g1f3 b8c6 f1b5 a7a6 b5a4 g8f6 e1g1 f8e7 f1e1 b7b5 a4b3 d7d6",
        47,
        650_000,
        [("c2c3", 27, None), ("d2d4", 32, None), ("b1c3", 30, None)],
    ),
    (
        "e2e4 e7e5 g1f3 b8c6 f1b5 a7a6 b5a4 g8f6 e1g1 f8e7 f1e1 b7b5 a4b3 d7d6 c2c3",
        46,
        600_000,
        [("e8g8", 29, None), ("c8g4", 35, None)],
    ),
    (
        "e2e4 e7e5 g1f3 b8c6 f1b5 a7a6 b5a4 g8f6 e1g1 f8e7 f1e1 b7b5 a4b3 d7d6 c2c3 e8g8",
        45,
        550_000,
        [("h2h3", 30, None), ("d2d4", 32, None)],
    ),
    # --- 1.d4 Nf6 2.c4  ==  1.c4 Nf6 2.d4 (transposition) -------------------
    (
        "d2d4",
        60,
        1_800_000,
        [
            ("g8f6", 15, None),
            ("d7d5", 20, None),
            ("e7e6", 25, None),
            ("f7f5", 45, None),
        ],
    ),
    (
        "d2d4 g8f6",
        58,
        1_400_000,
        [("c2c4", 18, None), ("g1f3", 20, None), ("g2g3", 30, None)],
    ),
    (
        "c2c4",
        59,
        1_500_000,
        [("g8f6", 15, None), ("c7c5", 20, None), ("e7e5", 30, None)],
    ),
    (
        "c2c4 g8f6",
        57,
        1_250_000,
        [("d2d4", 18, None), ("g1f3", 20, None), ("b1c3", 25, None)],
    ),
    # single record for the transposed position (after 1.d4 Nf6 2.c4 / 1.c4 Nf6 2.d4)
    (
        "d2d4 g8f6 c2c4",
        57,
        1_300_000,
        [
            ("e7e6", 20, None),
            ("g7g6", 25, None),
            ("c7c5", 30, None),
            ("d7d5", 35, None),
        ],
    ),
    (
        "d2d4 g8f6 c2c4 e7e6",
        55,
        1_100_000,
        [("b1c3", 20, None), ("g1f3", 18, None), ("e2e3", 30, None)],
    ),
    (
        "d2d4 g8f6 c2c4 e7e6 b1c3",
        53,
        900_000,
        [("f8b4", 22, None), ("d7d5", 28, None), ("c7c5", 35, None)],
    ),
    (
        "d2d4 g8f6 c2c4 g7g6",
        54,
        1_000_000,
        [("b1c3", 22, None), ("g1f3", 24, None), ("e2e3", 30, None)],
    ),
    (
        "d2d4 g8f6 c2c4 g7g6 b1c3",
        52,
        800_000,
        [("f8g7", 25, None), ("d7d5", 30, None), ("c7c5", 32, None)],
    ),
    # --- Sicilian: en passant ---------------------------------------------
    (
        "e2e4 c7c5",
        58,
        1_350_000,
        [("g1f3", 22, None), ("b1c3", 28, None), ("e4e5", 30, None), ("c2c3", 35, None)],
    ),
    (
        "e2e4 c7c5 e4e5",
        56,
        1_000_000,
        [("d7d5", 30, None), ("b8c6", 35, None), ("e7e6", 40, None)],
    ),
    (
        "e2e4 c7c5 e4e5 d7d5",
        55,
        950_000,
        [("e5d6", 30, None), ("b1c3", 35, None), ("c2c3", 40, None)],
    ),
    (
        "e2e4 c7c5 e4e5 d7d5 e5d6",
        54,
        900_000,
        [("g8f6", 30, None), ("e7e6", 35, None), ("b8c6", 38, None)],
    ),
    (
        "e2e4 c7c5 e4e5 d7d5 e5d6 g8f6",
        52,
        700_000,
        [("g1f3", 30, None), ("d2d4", 32, None), ("c2c3", 36, None)],
    ),
    # --- Scandinavian: promotion (and underpromotion) ---------------------
    (
        "e2e4 d7d5",
        60,
        1_700_000,
        [("e4d5", 30, None), ("e4e5", 40, None), ("b1c3", 35, None)],
    ),
    (
        "e2e4 d7d5 e4d5",
        58,
        1_300_000,
        [("g8f6", 30, None), ("c7c6", 28, None), ("d8d5", 40, None)],
    ),
    (
        "e2e4 d7d5 e4d5 c7c6",
        57,
        1_200_000,
        [("d5c6", 30, None), ("b1c3", 35, None)],
    ),
    (
        "e2e4 d7d5 e4d5 c7c6 d5c6",
        55,
        1_000_000,
        [("g8f6", 30, None), ("e7e6", 40, None), ("d8d5", 35, None)],
    ),
    (
        "e2e4 d7d5 e4d5 c7c6 d5c6 g8f6",
        53,
        900_000,
        [("c6b7", 30, None), ("d2d4", 40, None), ("g1f3", 35, None)],
    ),
    (
        "e2e4 d7d5 e4d5 c7c6 d5c6 g8f6 c6b7",
        50,
        800_000,
        [("c8d7", 30, None), ("e7e5", 40, None), ("b8c6", 35, None)],
    ),
    (
        "e2e4 d7d5 e4d5 c7c6 d5c6 g8f6 c6b7 c8d7",
        48,
        700_000,
        [("b7a8q", 45, None), ("b7a8r", 30, None), ("b7a8b", 28, None), ("b7a8n", 25, None)],
    ),
    (
        "e2e4 d7d5 e4d5 c7c6 d5c6 g8f6 c6b7 c8d7 b7a8q",
        45,
        600_000,
        [("e7e6", 30, None), ("b8c6", 35, None), ("e7e5", 40, None)],
    ),
    # --- Fool's mate attempt: 2.g4 walks into mate -> dropped ---------------
    ("f2f3", 50, 700_000, [("e7e5", 30, None), ("e7e6", 35, None), ("d7d5", 45, None)]),
    (
        "f2f3 e7e5",
        48,
        600_000,
        [("d2d4", 30, None), ("e2e4", 35, None), ("g2g4", None, -1)],
    ),
    # --- Scholar's mate attempt: 3...Nf6 allows mate -> dropped -------------
    (
        "e2e4 e7e5 f1c4",
        50,
        650_000,
        [("b8c6", 22, None), ("g8f6", 30, None), ("d7d6", 35, None)],
    ),
    (
        "e2e4 e7e5 f1c4 b8c6",
        48,
        600_000,
        [("d1h5", 25, None), ("g1f3", 30, None), ("c2c3", 32, None)],
    ),
    (
        "e2e4 e7e5 f1c4 b8c6 d1h5",
        46,
        550_000,
        [("g7g6", 22, None), ("d7d6", 26, None), ("g8f6", None, 1)],
    ),
    # --- orphan records (never reached by kept book moves) ------------------
    # 2.d4 after 1.e4 e5 is not a book move -> this subtree is unreachable.
    (
        "e2e4 e7e5 d2d4",
        40,
        300_000,
        [("e5d4", 35, None), ("d7d5", 30, None), ("b8c6", 28, None)],
    ),
    (
        "e2e4 e7e5 d2d4 e5d4",
        39,
        290_000,
        [("g1f3", 30, None), ("d1d4", 32, None), ("c2c3", 35, None)],
    ),
    (
        "a2a3 h7h5 b2b3 a7a6",
        30,
        120_000,
        [("c1b2", 10, None), ("g1f3", 15, None)],
    ),
    # Fool's mate position itself: unreachable because 2.g4 was dropped;
    # here the mate PV is the best move and gets the full weight.
    (
        "f2f3 e7e5 g2g4",
        46,
        520_000,
        [("d8h4", None, -1), ("b8c6", -150, None)],
    ),
    # --- duplicate start-position record (first occurrence wins) ------------
    (
        "",
        65,
        3_000_000,
        [("e2e4", 999, None)],
    ),
]


def board_after(path):
    board = chess.Board()
    for token in path.split():
        mv = chess.Move.from_uci(token)
        if mv not in board.legal_moves:
            raise SystemExit(f"illegal path move {token} after '{path[:40]}'")
        board.push(mv)
    return board


def main(argv=None):
    argv = sys.argv[1:] if argv is None else argv
    out_path = argv[0] if argv else DEFAULT_OUT
    lines = []
    for path, depth, knodes, pvs in RECORDS:
        board = board_after(path)
        pv_objs = []
        for uci, cp, mate in pvs:
            mv = chess.Move.from_uci(uci)
            if mv not in board.legal_moves:
                raise SystemExit(f"illegal PV move {uci} for '{path}'")
            obj = {"line": uci}
            if cp is not None:
                obj["cp"] = cp
            if mate is not None:
                obj["mate"] = mate
            pv_objs.append(obj)
        record = {
            "fen": board.fen(en_passant="fen"),
            "evals": [{"pvs": pv_objs, "knodes": knodes, "depth": depth}],
        }
        lines.append(json.dumps(record, separators=(",", ":")))
    with open(out_path, "w", encoding="utf-8", newline="\n") as f:
        f.write("\n".join(lines) + "\n")
    print(f"wrote {len(lines)} records to {out_path}")


if __name__ == "__main__":
    main()
