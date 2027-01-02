"""Enumerate the legal positions of one material signature, both sides to move."""

import itertools

import chess

from syz_plan import sig_pieces

PIECE = {"K": chess.KING, "Q": chess.QUEEN, "R": chess.ROOK,
         "B": chess.BISHOP, "N": chess.KNIGHT, "P": chess.PAWN}


def positions(sig):
    """Yield every legal board of `sig` with each side to move; duplicates are skipped."""
    white, black = sig_pieces(sig)
    pieces = [(PIECE[p], chess.WHITE) for p in white] + [(PIECE[p], chess.BLACK) for p in black]
    seen = set()
    for squares in itertools.permutations(range(64), len(pieces)):
        board = chess.Board(None)
        for square, (kind, color) in zip(squares, pieces):
            board.set_piece_at(square, chess.Piece(kind, color))
        if not board.is_valid():
            continue
        for turn in (chess.WHITE, chess.BLACK):
            board.turn = turn
            if board.is_valid():
                fen = board.fen()
                if fen not in seen:
                    seen.add(fen)
                    yield board.copy()
