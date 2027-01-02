"""Position input and the cached tablebase lookup for the endgame builder."""

import json
import time

import chess
import chess.polyglot

from fetch_lichess_cloud_eval import get_with_retries, http_fetch
from seed_opening_candidates import TB_MAX_PIECES, board_fen, tablebase_best
from tb7_encoding import WEIGHT, polyglot_move
from uci_records import board_from_fen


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


def build(fens, cache, fetch, min_pieces=2, max_positions=None):
    """`(entries, skipped)`; entries are dicts with key, fen, uci, move, weight.

    Positions outside [min_pieces, TB_MAX_PIECES] are skipped before any
    tablebase call. `max_positions` caps how many distinct positions are looked up.
    """
    entries, skipped, seen, looked_up = [], 0, set(), 0
    for fen in fens:
        board = board_from_fen(fen)
        pieces = len(board.piece_map())
        if pieces > TB_MAX_PIECES or pieces < min_pieces:
            skipped += 1
            continue
        key = chess.polyglot.zobrist_hash(board)
        if key in seen:
            continue
        seen.add(key)
        fen_key = board_fen(board)
        if fen_key not in cache:
            if max_positions is not None and looked_up >= max_positions:
                skipped += 1
                continue
            looked_up += 1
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
