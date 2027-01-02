"""Breadth-first walk of the exhaustive frontier; see plan_exhaustive_bfs.py."""

import collections

import chess
import chess.polyglot

from exhaustive_rules import decide
from tree_eval import key_fen


def ply_of(board):
    return 2 * (board.fullmove_number - 1) + (board.turn == chess.BLACK)


def _row(board, meta, cfg):
    delta = lambda x: None if x is None else round(x, 3)
    return {
        "key": f"{chess.polyglot.zobrist_hash(board):016x}",
        "fen": board.fen(en_passant="fen"), "ply": ply_of(board),
        "multipv": cfg.multipv, "min_depth": cfg.min_depth,
        "parent_key": meta["parent"], "move": meta["move"], "reason": meta["reason"],
        "delta_u": delta(meta["delta_u"]), "delta_cp": delta(meta["delta_cp"]),
    }


def frontier(root, index, masters, cfg):
    """Unexpanded positions reachable from `root` under the rules, sorted by (ply, key)."""
    if ply_of(root) >= cfg.max_ply:
        return []
    root_meta = {"parent": None, "move": None, "reason": "root", "delta_u": None, "delta_cp": None}
    seen = {chess.polyglot.zobrist_hash(root)}
    queue = collections.deque([(root, root_meta)])
    out = []
    while queue:
        board, meta = queue.popleft()
        fen4 = key_fen(board)
        hit = index.get(fen4)
        if not (hit and hit[0] >= cfg.min_depth):
            out.append(_row(board, meta, cfg))
            continue
        parent = f"{chess.polyglot.zobrist_hash(board):016x}"
        for move in list(board.legal_moves):
            child = board.copy(stack=False)
            child.push(move)
            ckey = chess.polyglot.zobrist_hash(child)
            if ckey in seen or ply_of(child) >= cfg.max_ply:
                continue
            verdict = decide(hit[1], masters.get(fen4, {}), move.uci(), board,
                             cfg.max_delta_u, cfg.max_delta_cp)
            if verdict is None:
                continue
            seen.add(ckey)
            reason, du, dcp = verdict
            queue.append((child, {"parent": parent, "move": move.uci(), "reason": reason,
                                  "delta_u": du, "delta_cp": dcp}))
    return sorted(out, key=lambda r: (r["ply"], r["key"]))
