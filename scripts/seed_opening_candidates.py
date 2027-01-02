#!/usr/bin/env python3
"""Candidate tree for the child-evaluation pipeline (no engine calls).

Each output row is one parent position (key, fen, ply) and its candidate moves.
A candidate is a move the book should consider; the child value is evaluated
later by eval_children_single_pv.py.

Sources, in order:
  1. THEORY: a curated seed table for the first plies, keyed by Polyglot key so
     two move orders that reach the same board share one entry.
  2. FREQ: a Lichess Masters / Human frequency cache (explorer format,
     one JSON per line: {"fen" or "key", "moves": [{"uci","white","draws","black"}]}).
     Moves below --min-games are dropped, the rest are taken by frequency.
  3. ALL: with --expand-all-legal-under-ply N, every legal move below ply N.

The search is a breadth-first walk over keys, so each position is expanded once.
Stdlib plus python-chess. Usage:
  seed_opening_candidates.py -o candidates.jsonl [--masters masters_cache.jsonl]
"""
import argparse
import json
from collections import deque

import chess
import chess.polyglot

# Curated seeds, keyed by SAN move sequence. The keys are converted to Polyglot
# keys at import time, so a transposition reaches the same entry.
THEORY_SEEDS = {
    "": ["e4", "d4", "c4", "Nf3", "g3", "b3", "f4"],
    "e4": ["c5", "e5", "c6", "e6", "d5", "d6", "g6", "Nf6", "Nc6"],
    "d4": ["Nf6", "d5", "e6", "f5", "d6", "g6"],
    "c4": ["e5", "c5", "Nf6", "e6"],
    "Nf3": ["d5", "Nf6", "c5", "g6", "d6"],
    "g3": ["d5", "e5", "Nf6", "c5"],
    "e4 e5 Nf3": ["Nc6", "Nf6", "d6"],
    "e4 e5 Nf3 Nc6": ["Bb5", "Bc4", "d4", "Nc3", "h3"],
    "e4 e5": ["Nf3", "Nc3", "Bc4", "f4"],
    "e4 e5 Nf3 Nc6 Bb5": ["a6"],
    "e4 e5 Nf3 Nc6 Bc4": ["Bc5", "Nf6"],
    "e4 e5 Nf3 Nc6 Bc4 Nf6": ["Ng5"],
    "e4 e5 Nf3 Nc6 d4": ["exd4"],
    "e4 e5 Nf3 Nc6 Nc3": ["Nf6"],
    "e4 e5 Nf3 Nf6": ["Bc4", "Nxe5", "d4"],
    "e4 e5 Nf3 Nf6 Bc4": ["Nc6", "Bc5", "d6"],
    "e4 c5": ["Nf3", "Nc3"],
    "e4 c5 Nf3": ["d6", "Nc6", "e6", "g6", "e5"],
    "e4 c5 Nf3 d6": ["d4", "Nc3", "Bb5", "c3"],
    "e4 c5 Nf3 d6 d4": ["cxd4", "Nf6", "Nc6", "e6"],
    "e4 c5 Nf3 d6 d4 cxd4": ["Nxd4"],
    "e4 c5 Nf3 d6 d4 cxd4 Nxd4": ["Nf6", "Nc6", "e6", "g6", "a6"],
    "e4 c5 Nf3 d6 d4 cxd4 Nxd4 Nf6": ["Nc3", "f3", "Be2", "Bd3", "e5"],
    "e4 c5 Nf3 d6 d4 cxd4 Nxd4 Nf6 Nc3": ["a6", "e6", "g6"],
    "e4 c5 Nf3 d6 d4 cxd4 Nxd4 Nf6 Nc3 a6": ["Bg5", "Be3", "Be2", "h3", "f4", "Bc4", "g3"],
    "e4 c5 Nf3 d6 d4 cxd4 Nxd4 Nf6 Nc3 a6 Bg5": ["e6", "Nbd7", "e5"],
    "e4 c5 Nf3 d6 d4 cxd4 Nxd4 Nf6 Nc3 a6 Bg5 e6": ["f4", "Be2", "Qd2"],
}


def _board_from_san(seq):
    board = chess.Board()
    for san in seq.split():
        board.push_san(san)
    return board


def theory_by_key():
    """Polyglot key -> list of SAN seeds, built from THEORY_SEEDS."""
    table = {}
    for seq, moves in THEORY_SEEDS.items():
        key = chess.polyglot.zobrist_hash(_board_from_san(seq))
        bucket = table.setdefault(key, [])
        bucket.extend(m for m in moves if m not in bucket)
    return table


def fen4(board):
    return " ".join(board.fen().split()[:4])


def load_freq(path):
    """Polyglot key -> {uci: total_games} from the explorer-format cache."""
    table = {}
    with open(path, encoding="utf-8") as f:
        for line in f:
            if not line.strip():
                continue
            row = json.loads(line)
            if "key" in row:
                key = int(row["key"], 16)
            else:
                key = chess.polyglot.zobrist_hash(chess.Board(row["fen"] + " 0 1"))
            games = {}
            for m in row.get("moves", []):
                total = m.get("white", 0) + m.get("draws", 0) + m.get("black", 0)
                if total > 0:
                    games[m["uci"]] = total
            table[key] = games
    return table


def candidates_for(board, ply, theory, freq, args):
    """Ordered candidate list [(uci, source)] for one parent position."""
    key = chess.polyglot.zobrist_hash(board)
    out, seen = [], set()

    def add(uci, source):
        if uci not in seen and chess.Move.from_uci(uci) in board.legal_moves:
            seen.add(uci)
            out.append((uci, source))

    for san in theory.get(key, []):
        add(board.parse_san(san).uci(), "theory")
    if freq and key in freq:
        games = freq[key]
        taken = 0
        for uci, n in sorted(games.items(), key=lambda kv: (-kv[1], kv[0])):
            if taken >= args.top:
                break
            if n >= args.min_games and uci not in seen:
                add(uci, "freq")
                taken += 1
    if ply < args.expand_all_legal_under_ply:
        for move in board.legal_moves:
            add(move.uci(), "all")
    return out


def build_tree(args):
    theory = theory_by_key()
    freq = load_freq(args.masters) if args.masters else None
    start = chess.Board()
    queue = deque([(start, 0)])
    seen = {chess.polyglot.zobrist_hash(start)}
    rows = []
    while queue:
        board, ply = queue.popleft()
        if ply >= args.max_ply:
            continue
        cands = candidates_for(board, ply, theory, freq, args)
        if not cands:
            continue
        key = chess.polyglot.zobrist_hash(board)
        rows.append({
            "key": f"{key:016x}",
            "fen": fen4(board),
            "ply": ply,
            "candidates": [
                {"uci": uci, "san": board.san(chess.Move.from_uci(uci)), "source": src}
                for uci, src in cands
            ],
        })
        for uci, _ in cands:
            child = board.copy(stack=False)
            child.push_uci(uci)
            ckey = chess.polyglot.zobrist_hash(child)
            if ckey not in seen:
                seen.add(ckey)
                queue.append((child, ply + 1))
    return rows


def parse_args(argv):
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("-o", "--out", required=True)
    ap.add_argument("--masters", help="explorer-format frequency cache (JSONL)")
    ap.add_argument("--min-games", type=int, default=50)
    ap.add_argument("--top", type=int, default=8, help="frequency candidates per position")
    ap.add_argument("--max-ply", type=int, default=30)
    ap.add_argument("--expand-all-legal-under-ply", type=int, default=0,
                    help="add every legal move below this ply (0 = off)")
    return ap.parse_args(argv)


def main(argv=None):
    args = parse_args(argv)
    rows = build_tree(args)
    with open(args.out, "w", encoding="utf-8", newline="\n") as f:
        for row in rows:
            f.write(json.dumps(row, separators=(",", ":")) + "\n")
    print(f"candidates: parents={len(rows)} -> {args.out}")


if __name__ == "__main__":
    main()
