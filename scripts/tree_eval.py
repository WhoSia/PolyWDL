"""Eval side of the opening tree: WDL percentages and the per-FEN eval index."""

import json
import math

from uci_records import board_from_fen
from wdl_model import ab


def key_fen(board):
    """First four FEN fields with the en-passant square always written (as Lichess does)."""
    return " ".join(board.fen(en_passant="fen").split()[:4])


def wdl_percent(cp_white, material):
    """(W, D, L) in whole percent from White's view, from the SF19 fit (sums to 100)."""
    a, b = ab("sf19", material)
    v = cp_white * a / 100.0
    w = 1.0 / (1.0 + math.exp((a - v) / b))
    l = 1.0 / (1.0 + math.exp((a + v) / b))
    wp, lp = round(100 * w), round(100 * l)
    return wp, 100 - wp - lp, lp


def load_eval_index(path):
    """fen4 -> (cp_white, depth) from the deepest eval block that has a cp PV."""
    best = {}
    with open(path, encoding="utf-8-sig") as f:
        for line in f:
            if not line.strip():
                continue
            row = json.loads(line)
            fen4 = key_fen(board_from_fen(row["fen"]))
            for block in row.get("evals", []):
                cps = [pv["cp"] for pv in block.get("pvs", []) if "cp" in pv]
                depth = block.get("depth", 0)
                if cps and (fen4 not in best or depth > best[fen4][1]):
                    best[fen4] = (cps[0], depth)
    return best
