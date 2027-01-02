"""Eval-row readers for calibration: Lichess `evals` blocks, or flat `pvs` / `candidates` / `moves` rows.

Flat rows carry candidates at the top level (PolyWDL eval_history / master_from_history).
Their cp is taken as the White POV value, like the Lichess schema.
"""

import json

from uci_records import board_from_fen
from wdl_data import candidates, material_of, stm_cp


def blocks_of(row):
    """Eval blocks of one row, normalised to {"pvs": [{"cp", "line"}], "depth"}."""
    if row.get("evals"):
        return list(row["evals"])
    if row.get("pvs"):
        return [{"pvs": row["pvs"], "depth": row.get("depth")}]
    pvs = []
    for entry in row.get("candidates") or row.get("moves") or []:
        uci = entry.get("uci", entry.get("move"))
        if uci is not None and "cp" in entry:
            pvs.append({"cp": entry["cp"], "line": uci})
    return [{"pvs": pvs, "depth": row.get("depth")}] if pvs else []


def _rows(path):
    with open(path, encoding="utf-8-sig") as f:
        for line in f:
            if line.strip():
                yield json.loads(line)


def load_evals(path):
    """Yield (fen4, board, block) for every eval block of every row."""
    for row in _rows(path):
        board = board_from_fen(row["fen"])
        fen4 = " ".join(row["fen"].split()[:4])
        for block in blocks_of(row):
            yield fen4, board, block


def passes_from(path):
    """Yield (fen4, material, depth, cp_stm) for each block with a depth and a top candidate."""
    for row in _rows(path):
        board = board_from_fen(row["fen"])
        fen4 = " ".join(row["fen"].split()[:4])
        for block in blocks_of(row):
            cands = candidates(block, board)
            if block.get("depth") is not None and cands:
                yield fen4, material_of(board), block["depth"], cands[0][1]
