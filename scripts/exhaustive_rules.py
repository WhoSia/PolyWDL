"""Which legal children of an evaluated position the exhaustive BFS keeps.

A legal move is kept when it is (a) in the Masters cache, (b) not scored at all
in the parent's eval (no top-k cut: an unscored move is never pruned), or (c) scored
and close to the best move: du <= max_delta_u or dcp <= max_delta_cp.
All scores are side-to-move, as in eval_rows.candidates.
"""

import json

from eval_rows import blocks_of, candidates
from tree_eval import key_fen
from uci_records import board_from_fen
from wdl_data import material_of
from wdl_model import u_linear


def load_index(path):
    """fen4 -> (depth, {uci: stm_cp}) from the deepest block that has candidate PVs."""
    index = {}
    with open(path, encoding="utf-8-sig") as f:
        for line in f:
            if not line.strip():
                continue
            row = json.loads(line)
            board = board_from_fen(row["fen"])
            fen4 = key_fen(board)
            for block in blocks_of(row):
                cands = dict(candidates(block, board))
                depth = block.get("depth") or 0
                if cands and (fen4 not in index or depth >= index[fen4][0]):
                    index[fen4] = (depth, cands)
    return index


def decide(cands, masters, uci, board, max_du, max_dcp):
    """(reason, delta_u, delta_cp) if the child stays in the frontier, else None.

    `cands` is {uci: stm_cp} of the parent's eval, or None; `masters` is {uci: games}.
    """
    if masters.get(uci, 0) > 0:
        return "masters", None, None
    if cands is None or uci not in cands:
        return "unscored", None, None
    material = material_of(board)
    best = max(cands.values())
    du = u_linear(best, material) - u_linear(cands[uci], material)
    dcp = best - cands[uci]
    if du <= max_du or dcp <= max_dcp:
        return "close", du, dcp
    return None
