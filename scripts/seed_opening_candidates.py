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
import os
from collections import deque

import chess
import chess.polyglot

from uci_records import board_from_fen

DEFAULT_THEORY = os.path.join(
    os.path.dirname(os.path.dirname(os.path.abspath(__file__))),
    "profiles", "theory_seeds.json")
TB_URL = "https://tablebase.lichess.ovh/standard"
TB_MAX_PIECES = 7
DEFAULT_MASTERS = os.path.join(
    os.path.dirname(os.path.dirname(os.path.abspath(__file__))),
    "data", "masters_cache.jsonl")


def load_theory(path=DEFAULT_THEORY):
    """SAN-prefix -> list of SAN seeds, from the curated JSON file."""
    with open(path, encoding="utf-8") as f:
        data = json.load(f)
    if data.get("schema") != "polywdl.theory_seeds.v1":
        raise ValueError(f"unexpected theory schema in {path}")
    return data["seeds"]


THEORY_SEEDS = load_theory()


def _board_from_san(seq):
    board = chess.Board()
    for san in seq.split():
        board.push_san(san)
    return board


def theory_by_key(seeds=None):
    """Polyglot key -> list of SAN seeds, built from the SAN-prefix table."""
    table = {}
    for seq, moves in (THEORY_SEEDS if seeds is None else seeds).items():
        key = chess.polyglot.zobrist_hash(_board_from_san(seq))
        bucket = table.setdefault(key, [])
        bucket.extend(m for m in moves if m not in bucket)
    return table


def fen4(board):
    return " ".join(board.fen().split()[:4])


def board_fen(board):
    """Full FEN with a zero clock pair, as the tablebase and explorer expect."""
    return " ".join(board.fen().split()[:4]) + " 0 1"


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
                key = chess.polyglot.zobrist_hash(board_from_fen(row["fen"]))
            games = {}
            for m in row.get("moves", []):
                total = m.get("white", 0) + m.get("draws", 0) + m.get("black", 0)
                if total > 0:
                    games[m["uci"]] = total
            table[key] = games
    return table


def http_get_json(url, timeout=20.0):
    """Default fetcher for the tablebase: parsed JSON, or raises on failure."""
    import urllib.request
    with urllib.request.urlopen(url, timeout=timeout) as resp:
        return json.loads(resp.read().decode("utf-8"))


def tablebase_best(board, fetch):
    """Best moves (UCI) for a position of at most 7 pieces, or None.

    Contract (doc section 1): the tablebase reports the outcome for the side to
    move ("category"), and each move's category for the side that moves next.
    Always at most one move. Ties break on the lower UCI string.
    - win / cursed-win: a move that leaves the opponent lost (loss / blessed-loss),
      the one with the smallest |dtz|.
    - draw: a move that keeps the draw.
    - loss / blessed-loss: the move with the largest |dtz| (longest defence).
    Returns None when the position is not in the tablebase or is too large.
    """
    if len(board.piece_map()) > TB_MAX_PIECES:
        return None
    import urllib.parse
    data = fetch(f"{TB_URL}?{urllib.parse.urlencode({'fen': board_fen(board)})}")
    if not data or "moves" not in data:
        return None
    cat = data.get("category")
    moves = data["moves"]
    if cat in ("win", "cursed-win"):
        good = [m for m in moves if m.get("category") in ("loss", "blessed-loss")]
        best = sorted(good, key=lambda m: (abs(m.get("dtz", 0)) or 10**9, m["uci"]))[:1]
    elif cat == "draw":
        draws = [m for m in moves if m.get("category") == "draw"]
        best = sorted(draws, key=lambda m: m["uci"])[:1]
    elif cat in ("loss", "blessed-loss"):
        best = sorted(moves, key=lambda m: (-abs(m.get("dtz", 0)), m["uci"]))[:1]
    else:
        return None
    return [m["uci"] for m in best] or None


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
    if getattr(args, "tablebase", False):
        best = tablebase_best(board, args.fetch or http_get_json)
        if best:
            return [(uci, "tablebase") for uci in best]
    return out


def build_tree(args):
    theory = theory_by_key(load_theory(args.theory) if getattr(args, "theory", None) else None)
    path = args.masters
    if path is None and os.path.exists(DEFAULT_MASTERS):
        path = DEFAULT_MASTERS  # a fetched cache widens the tree automatically
    freq = load_freq(path) if path and not getattr(args, "no_masters", False) else None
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
    ap.add_argument("--masters", default=None,
                    help="explorer-format frequency cache (JSONL); default data/masters_cache.jsonl if present")
    ap.add_argument("--no-masters", action="store_true", help="ignore the frequency cache")
    ap.add_argument("--min-games", type=int, default=50)
    ap.add_argument("--top", type=int, default=8, help="frequency candidates per position")
    ap.add_argument("--max-ply", type=int, default=30)
    ap.add_argument("--theory", default=DEFAULT_THEORY, help="theory seed JSON")
    ap.add_argument("--tablebase", action="store_true",
                    help="use Lichess tablebase best moves at <= 7 pieces")
    ap.add_argument("--expand-all-legal-under-ply", type=int, default=0,
                    help="add every legal move below this ply (0 = off)")
    return ap.parse_args(argv)


def main(argv=None):
    args = parse_args(argv)
    args.fetch = None
    rows = build_tree(args)
    with open(args.out, "w", encoding="utf-8", newline="\n") as f:
        for row in rows:
            f.write(json.dumps(row, separators=(",", ":")) + "\n")
    print(f"candidates: parents={len(rows)} -> {args.out}")


if __name__ == "__main__":
    main()
