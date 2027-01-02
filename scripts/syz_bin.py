"""Polyglot entries from the engine's root move per position: deduplicated, sorted, sharded."""

import os

import chess
import chess.polyglot

from tb7_encoding import WEIGHT, check_entries, polyglot_move, write_bin


def entries_from(boards, probe):
    """One entry per distinct key: the engine's move, checked legal; positions without a move are skipped."""
    seen, out = set(), []
    for board in boards:
        key = chess.polyglot.zobrist_hash(board)
        if key in seen:
            continue
        seen.add(key)
        uci = probe.best(board.fen())
        if uci is None:
            continue
        move = chess.Move.from_uci(uci)
        if move not in board.legal_moves:
            raise ValueError(f"engine move {uci} is illegal in {board.fen()}")
        out.append({"key": key, "move": polyglot_move(board, move), "weight": WEIGHT,
                    "fen": board.fen(), "uci": uci})
    return sorted(out, key=lambda e: e["key"])


def shards(entries, max_bytes):
    """Consecutive key-sorted groups, each at most `max_bytes` (16 B per entry)."""
    per = max(1, max_bytes // 16)
    return [entries[i:i + per] for i in range(0, len(entries), per)]


def write_shards(out_dir, sig, groups):
    """Write one .bin per group (`sig.bin`, or `sig.01.bin`... when split). Returns (path, bytes)."""
    written = []
    for i, group in enumerate(groups, 1):
        check_entries(group)
        name = f"{sig}.bin" if len(groups) == 1 else f"{sig}.{i:02d}.bin"
        path = os.path.join(out_dir, name)
        write_bin(path, group)
        written.append((path, 16 * len(group)))
    return written
