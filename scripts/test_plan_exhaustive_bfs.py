#!/usr/bin/env python3
"""Exhaustive BFS frontier: no top-k cut, masters kept, pruning, depth gate, ordering."""

import contextlib
import io
import json
import os
import tempfile
import unittest

import chess
import chess.polyglot

import plan_exhaustive_bfs as bfs

MOVES = ["e2e4", "e7e5", "g1f3", "b8c6", "f1b5"]  # 1.e4 e5 2.Nf3 Nc6 3.Bb5
FAR = {"cp": 900, "line": "f7f5"}


def ruy_lopez():
    board = chess.Board()
    for uci in MOVES:
        board.push_uci(uci)
    return board


def write_lines(path, rows):
    with open(path, "w", encoding="utf-8") as f:
        f.writelines(json.dumps(r) + "\n" for r in rows)


def run(eval_rows, masters_rows=None, **extra):
    with tempfile.TemporaryDirectory() as d:
        ev, out = os.path.join(d, "eval.jsonl"), os.path.join(d, "todo.jsonl")
        write_lines(ev, eval_rows)
        argv = [ev, "-o", out, "--fen", ruy_lopez().fen()]
        if masters_rows is not None:
            mp = os.path.join(d, "masters.jsonl")
            write_lines(mp, masters_rows)
            argv += ["--masters", mp]
        argv += [x for k, v in extra.items() for x in (f"--{k.replace('_', '-')}", str(v))]
        with contextlib.redirect_stdout(io.StringIO()):
            assert bfs.main(argv) == 0
        with open(out, encoding="utf-8") as f:
            return [json.loads(line) for line in f if line.strip()]


def root_eval(depth=16, extra=()):
    """Black to move; White-POV cps. a6 is best, Nf6 close, f5 far when given."""
    pvs = [{"cp": 30, "line": "a7a6"}, {"cp": 40, "line": "g8f6"}, *extra]
    return {"fen": ruy_lopez().fen(), "evals": [{"depth": depth, "pvs": pvs}]}


class ExhaustiveBfsTest(unittest.TestCase):
    def setUp(self):
        self.root = ruy_lopez()
        self.root_key = f"{chess.polyglot.zobrist_hash(self.root):016x}"
        self.legal = {m.uci() for m in self.root.legal_moves}

    def children(self, rows):
        return {r["move"]: r for r in rows if r["parent_key"] == self.root_key}

    def test_every_legal_move_without_top_k_cut(self):
        kids = self.children(run([root_eval()]))
        for uci in ("a7a6", "g8f6", "f8c5", "d7d6", "d8e7", "b7b6"):
            self.assertIn(uci, kids)
        self.assertEqual(set(kids), self.legal)  # nothing scored far, so nothing pruned

    def test_far_move_is_kept_by_masters(self):
        masters = [{"fen": self.root.fen(), "moves": [
            {"uci": "f7f5", "white": 1, "draws": 0, "black": 0}]}]
        kids = self.children(run([root_eval(extra=[FAR])], masters))
        self.assertEqual(kids["f7f5"]["reason"], "masters")
        self.assertEqual(set(kids), self.legal)

    def test_far_scored_move_is_pruned(self):
        kids = self.children(run([root_eval(extra=[FAR])]))
        self.assertNotIn("f7f5", kids)
        self.assertEqual(kids["a7a6"]["reason"], "close")

    def test_shallow_root_is_the_only_row(self):
        rows = run([root_eval(depth=10)], min_depth=14)
        self.assertEqual([(r["reason"], r["key"]) for r in rows], [("root", self.root_key)])

    def test_rows_sorted_unique_and_well_formed(self):
        rows = run([root_eval()])
        self.assertEqual(len({r["key"] for r in rows}), len(rows))
        self.assertEqual([r["ply"] for r in rows], sorted(r["ply"] for r in rows))
        for r in rows:
            board = chess.Board(r["fen"])
            self.assertEqual(f"{chess.polyglot.zobrist_hash(board):016x}", r["key"])
            self.assertEqual((r["min_depth"], r["multipv"]), (14, 5))
            self.assertEqual(len(r["fen"].split()), 6)

    def test_max_ply_stops_children(self):
        self.assertEqual(run([root_eval()], max_ply=5), [])  # root ply is 5


if __name__ == "__main__":
    unittest.main()
