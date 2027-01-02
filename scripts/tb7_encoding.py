"""Polyglot encoding and output checks for the single-move endgame book."""

import struct

import chess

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
