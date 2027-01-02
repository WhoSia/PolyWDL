#!/usr/bin/env python3
"""Exhaustive BFS frontier: every plausible legal child becomes a stockfish_todo row.

Walks down from --fen breadth-first (shallow plies first). A position with an eval of
depth >= --min-depth is expanded; any other position is written out as a todo row and
not expanded, because its children are unknown until it is evaluated. Which children
of an expanded position are kept is decided by exhaustive_rules.decide (no top-k cut).
Rows are sorted by (ply, key). Standard library plus python-chess.
"""

import argparse
import json
import sys

import chess

from bfs_frontier import frontier
from exhaustive_rules import load_index
from uci_records import board_from_fen
from wdl_data import load_masters


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[1])
    ap.add_argument("eval", help="eval_history JSONL (Lichess evals or flat pvs rows)")
    ap.add_argument("-o", "--out", required=True, help="todo JSONL to write")
    ap.add_argument("--fen", default=chess.STARTING_FEN, help="start position")
    ap.add_argument("--masters", default=None, help="masters_cache.jsonl (optional)")
    ap.add_argument("--max-ply", type=int, default=24)
    ap.add_argument("--max-delta-u", type=float, default=5.0)
    ap.add_argument("--max-delta-cp", type=int, default=150)
    ap.add_argument("--min-depth", type=int, default=14)
    ap.add_argument("--multipv", type=int, default=5)
    ap.add_argument("--limit", type=int, default=0, help="first N rows; 0 = all")
    cfg = ap.parse_args(argv)
    if cfg.max_ply < 1 or cfg.min_depth < 0 or cfg.multipv < 1 or cfg.limit < 0:
        ap.error("max-ply and multipv must be >= 1; min-depth and limit must be >= 0")
    if cfg.max_delta_u < 0 or cfg.max_delta_cp < 0:
        ap.error("max-delta-u and max-delta-cp must be >= 0")
    root = board_from_fen(cfg.fen)
    if not root.is_valid():
        ap.error(f"invalid start position: {cfg.fen}")
    index = load_index(cfg.eval)
    masters = load_masters(cfg.masters) if cfg.masters else {}
    rows = frontier(root, index, masters, cfg)
    if cfg.limit:
        rows = rows[: cfg.limit]
    with open(cfg.out, "w", encoding="utf-8", newline="\n") as f:
        for row in rows:
            f.write(json.dumps(row, separators=(",", ":")) + "\n")
    print(f"plan_exhaustive_bfs: evaluated={len(index)} todo={len(rows)} "
          f"max_ply={cfg.max_ply} min_depth={cfg.min_depth} -> {cfg.out}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
