"""Load eval records and Masters frequencies; per-candidate side-to-move scores."""

import json
import math
from collections import defaultdict

import chess

from uci_records import board_from_fen


def material_of(board):
    """P + 3N + 3B + 5R + 9Q for both sides (the model's input)."""
    weights = {chess.PAWN: 1, chess.KNIGHT: 3, chess.BISHOP: 3, chess.ROOK: 5, chess.QUEEN: 9}
    return sum(w * len(board.pieces(p, c)) for p, w in weights.items() for c in (True, False))


def stm_cp(cp_white, board):
    """Side-to-move centipawns from a White-POV value (eval.rs convention)."""
    return cp_white if board.turn == chess.WHITE else -cp_white


def load_evals(path):
    """Yield (fen4, board, block) per JSONL line: the first eval block of each row."""
    with open(path) as f:
        for line in f:
            if not line.strip():
                continue
            row = json.loads(line)
            board = board_from_fen(row["fen"])
            for block in row.get("evals", []):
                yield " ".join(row["fen"].split()[:4]), board, block


def candidates(block, board):
    """(uci, side-to-move cp) for each PV, first move only, skipping mates."""
    out, seen = [], set()
    for pv in block.get("pvs", []):
        if "cp" not in pv:
            continue
        uci = pv["line"].split()[0]
        if uci in seen:
            continue
        seen.add(uci)
        out.append((uci, stm_cp(pv["cp"], board)))
    return out


def load_masters(path):
    """fen4 -> {uci: games} from a masters_cache.jsonl (first line per key wins)."""
    table = {}
    with open(path) as f:
        for line in f:
            row = json.loads(line)
            fen4 = " ".join(row["fen"].split()[:4])
            if fen4 in table:
                continue
            table[fen4] = {m["uci"]: m["white"] + m["draws"] + m["black"] for m in row["moves"]}
    return table


def sigma_by_bin(rows, bin_width=10):
    """Pooled within-position sd of u_linear per (material bin, depth).

    `rows` is an iterable of (fen4, material, depth, cp_stm) passes; positions
    with at least two passes at the same depth contribute.
    Returns {(bin, depth): (sigma_u, dof)}.
    """
    from wdl_model import u_linear
    groups = defaultdict(list)
    for fen4, material, depth, cp in rows:
        groups[(fen4, depth)].append((material, u_linear(cp, material)))
    ss, dof = defaultdict(float), defaultdict(int)
    for (fen4, depth), passes in groups.items():
        if len(passes) < 2:
            continue
        material = passes[0][0]
        us = [u for _, u in passes]
        mean = sum(us) / len(us)
        key = (material // bin_width * bin_width, depth)
        ss[key] += sum((u - mean) ** 2 for u in us)
        dof[key] += len(us) - 1
    return {k: (math.sqrt(ss[k] / dof[k]), dof[k]) for k in ss if dof[k] > 0}
