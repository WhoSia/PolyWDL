#!/usr/bin/env python3
"""Single-move endgame book from the Lichess tablebase (at most 7 pieces).

For each position of at most 7 pieces (kings included) the tablebase gives one
optimal move (see seed_opening_candidates.tablebase_best). That move is written
as one entry with weight 65000 (100 %). Output: JSONL and/or a Polyglot .bin.
Answers are cached by FEN, and 429/5xx responses back off (fetch_lichess_cloud_eval).
"""

import argparse
import json
import os
import struct
import sys
import time

import chess
import chess.polyglot

from fetch_lichess_cloud_eval import get_with_retries, http_fetch
from seed_opening_candidates import TB_MAX_PIECES, TB_URL, board_fen, tablebase_best
from uci_records import board_from_fen

WEIGHT = 65000
PROMOTION = {chess.KNIGHT: 1, chess.BISHOP: 2, chess.ROOK: 3, chess.QUEEN: 4}


def polyglot_move(board, move):
    """Polyglot move code; castling is king-takes-own-rook (e1h1, not e1g1)."""
    to_sq = move.to_square
    if board.is_castling(move):
        rook_file = 7 if chess.square_file(move.to_square) > chess.square_file(move.from_square) else 0
        to_sq = chess.square(rook_file, chess.square_rank(move.from_square))
    promo = PROMOTION.get(move.promotion, 0) if move.promotion else 0
    return to_sq | (move.from_square << 6) | (promo << 12)


def json_fetch(url):
    """Parsed tablebase JSON with the cloud-eval backoff; None when not tabled."""
    return get_with_retries(url, http_fetch, time.sleep, 5)


def positions_from(path):
    """FENs from a text file (one per line) or from JSONL rows with a `fen` field."""
    out = []
    with open(path) as f:
        for line in f:
            text = line.strip()
            if not text:
                continue
            out.append(json.loads(text)["fen"] if text.startswith("{") else text)
    return out


def build(fens, cache, fetch):
    """`(entries, skipped)`; entries are dicts with key, fen, uci, move, weight."""
    entries, skipped, seen = [], 0, set()
    for fen in fens:
        board = board_from_fen(fen)
        if len(board.piece_map()) > TB_MAX_PIECES:
            skipped += 1
            continue
        key = chess.polyglot.zobrist_hash(board)
        if key in seen:
            continue
        seen.add(key)
        fen_key = board_fen(board)
        if fen_key not in cache:
            cache[fen_key] = tablebase_best(board, fetch)
        best = cache[fen_key]
        if not best:
            skipped += 1
            continue
        move = chess.Move.from_uci(best[0])
        if move not in board.legal_moves:
            raise ValueError(f"tablebase move {best[0]} is illegal in {fen_key}")
        entries.append({"key": key, "fen": fen_key, "uci": best[0],
                        "move": polyglot_move(board, move), "weight": WEIGHT})
    return sorted(entries, key=lambda e: e["key"]), skipped


def check_entries(entries):
    """Every key once, with one move and the full weight."""
    keys = [e["key"] for e in entries]
    if len(keys) != len(set(keys)) or any(e["weight"] != WEIGHT for e in entries):
        raise ValueError("each key must have one entry with weight 65000")
    return True


def write_bin(path, entries):
    with open(path, "wb") as f:
        for e in entries:
            f.write(struct.pack(">QHHI", e["key"], e["move"], e["weight"], 0))


def main(argv=None):
    p = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    p.add_argument("positions", help="FEN per line, or JSONL with a fen field")
    p.add_argument("--cache", default="data/tb7_cache.json")
    p.add_argument("--out-jsonl")
    p.add_argument("--out-bin")
    args = p.parse_args(argv)
    cache = {}
    if os.path.exists(args.cache):
        with open(args.cache) as f:
            cache = json.load(f)
    entries, skipped = build(positions_from(args.positions), cache, json_fetch)
    check_entries(entries)
    os.makedirs(os.path.dirname(os.path.abspath(args.cache)), exist_ok=True)
    with open(args.cache, "w") as f:
        json.dump(cache, f)
    if args.out_jsonl:
        with open(args.out_jsonl, "w") as f:
            for e in entries:
                f.write(json.dumps({"key": f"{e['key']:016x}", "fen": e["fen"],
                                    "moves": [{"uci": e["uci"], "weight": WEIGHT}]}) + "\n")
    if args.out_bin:
        write_bin(args.out_bin, entries)
    print(f"entries {len(entries)}, skipped {skipped}", file=sys.stderr)
    return 0


if __name__ == "__main__":
    sys.exit(main())
