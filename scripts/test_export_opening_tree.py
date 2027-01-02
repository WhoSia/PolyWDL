"""Opening-tree tests on a 3-line eval fixture: dotted unexplored edges, FEN/PGN search, WDL, keys."""

import contextlib
import io
import json
import os
import tempfile
import unittest

import chess
import chess.polyglot

import export_opening_tree as cli
from tree_eval import load_eval_index, wdl_percent
from tree_model import add_line, find_fen, find_pgn, sans_of, start_node
from tree_render import mermaid

START = chess.STARTING_FEN
AFTER_E4 = "rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq e3"
AFTER_C5 = "rnbqkbnr/pp1ppppp/8/2p5/4P3/8/PPPP1PPP/RNBQKBNR w KQkq c6"
FIXTURE = [
    {"fen": START, "evals": [{"pvs": [{"cp": 20, "line": "e2e4"}], "depth": 14}]},
    {"fen": AFTER_E4, "evals": [{"pvs": [{"cp": 30, "line": "c7c5"}], "depth": 14}]},
    {"fen": AFTER_C5, "evals": [{"pvs": [{"cp": -10, "line": "g1f3"}], "depth": 14}]},
]


def fixture_tree():
    fd, path = tempfile.mkstemp(suffix=".jsonl")
    with os.fdopen(fd, "w", encoding="utf-8") as f:
        for row in FIXTURE:
            f.write(json.dumps(row) + "\n")
    evals = load_eval_index(path)
    root = start_node(evals)
    add_line(root, sans_of("1. e4 c5 2. Nf3"), evals)
    return root, path


class Tree(unittest.TestCase):
    def test_unexplored_child_sits_behind_a_dotted_edge(self):
        root, _ = fixture_tree()
        text = mermaid(root)
        self.assertTrue(text.startswith("graph TD"))
        self.assertIn("-.->|Nf3|", text)  # no eval after 2. Nf3
        self.assertIn("-->|e4|", text)  # explored
        self.assertIn("미탐색", text)

    def test_fen_and_pgn_search_give_the_same_subtree(self):
        root, _ = fixture_tree()
        by_fen = find_fen(root, AFTER_C5)
        by_pgn = find_pgn(root, "1. e4 c5")
        self.assertIs(by_fen, by_pgn)
        self.assertEqual(mermaid(by_fen), mermaid(by_pgn))
        self.assertIsNone(find_pgn(root, "1. d4"))

    def test_wdl_sums_to_100_and_key_is_polyglot(self):
        for cp in (-300, -10, 0, 20, 300):
            self.assertEqual(sum(wdl_percent(cp, 78)), 100)
        root, _ = fixture_tree()
        self.assertIn(f"{chess.polyglot.zobrist_hash(chess.Board()):016x}", mermaid(root))
        self.assertEqual(root.key, chess.polyglot.zobrist_hash(chess.Board()))

    def test_cli_subtree_by_pgn_prints_mermaid_and_misses_exit_1(self):
        _, path = fixture_tree()
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            self.assertEqual(cli.main(["--evals", path, "--pgn", "1. e4 c5"]), 0)
        self.assertIn("graph TD", out.getvalue())
        err = io.StringIO()
        with contextlib.redirect_stderr(err):
            self.assertEqual(cli.main(["--evals", path, "--fen", "8/8/8/8/8/8/8/K6k w - - 0 1"]), 1)
        self.assertIn("not in the tree", err.getvalue())
