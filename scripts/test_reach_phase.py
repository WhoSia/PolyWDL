#!/usr/bin/env python3
"""Reach-phase policy of auto_frontier: pure helpers, safety and a mock E2E.

Unit tests need no binary. The end-to-end test runs three real cycles of
`auto_frontier.py --policy reach-phase` against `mock_uci_engine.py` (a fake
engine; Stockfish is not executed) and needs a built binary:
`cargo build --release` or `POLYWDL_BIN=/path/to/polywdl`.
"""

import json
import os
import shutil
import subprocess
import sys
import tempfile
import unittest
from unittest import mock

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.dirname(HERE)
sys.path.insert(0, HERE)

import auto_frontier as af  # noqa: E402

LINE_TSV = os.path.join(REPO, "fixtures", "capture_line.tsv")
MOCK = os.path.join(HERE, "mock_uci_engine.py")


def find_binary():
    for cand in (
        os.environ.get("POLYWDL_BIN"),
        os.path.join(REPO, "target", "release", "polywdl"),
        os.path.join(REPO, "target", "x86_64-unknown-linux-musl", "release", "polywdl"),
        os.path.join(REPO, "target", "debug", "polywdl"),
    ):
        if cand and os.path.exists(cand):
            return cand
    return None


def line_rows(last_ply=46):
    rows = []
    with open(LINE_TSV, encoding="utf-8") as f:
        for line in f:
            if line.startswith("#") or not line.strip():
                continue
            ply, fen, move, alt = line.rstrip("\n").split("\t")
            if int(ply) <= last_ply:
                rows.append((int(ply), fen, move, alt))
    return rows


def write_seed(path, last_ply=46):
    """Eval JSONL of the capture line: line move cp 0, quiet alt cp -20."""
    with open(path, "w", encoding="utf-8", newline="\n") as f:
        for ply, fen, move, alt in line_rows(last_ply):
            white = fen.split()[1] == "w"
            pvs = [{"line": move, "cp": 0}]
            if alt != "-":
                pvs.append({"line": alt, "cp": -20 if white else 20})
            rec = {"fen": fen + " 0 1", "evals": [{"pvs": pvs, "knodes": 100, "depth": 14}]}
            f.write(json.dumps(rec, separators=(",", ":")) + "\n")


def records_by_fen(path):
    out = {}
    with open(path, encoding="utf-8") as f:
        for line in f:
            if line.strip():
                rec = json.loads(line)
                out[rec["fen"]] = rec["evals"][0]["depth"]
    return out


class AllocateBudgetTest(unittest.TestCase):
    def test_splits_60_25_15_when_every_lane_has_tasks(self):
        alloc = af.allocate_budget(40, {"opening": 100, "middlegame": 100, "endgame": 100})
        self.assertEqual(alloc, {"opening": 24, "middlegame": 10, "endgame": 6})

    def test_an_empty_lane_hands_its_budget_to_the_others(self):
        # middlegame empty: the remaining lanes split by their own shares 0.60:0.15
        alloc = af.allocate_budget(40, {"opening": 100, "middlegame": 0, "endgame": 100})
        self.assertEqual(alloc, {"opening": 32, "middlegame": 0, "endgame": 8})

    def test_a_short_lane_overflows_to_the_lanes_that_still_have_tasks(self):
        alloc = af.allocate_budget(40, {"opening": 2, "middlegame": 100, "endgame": 100})
        self.assertEqual(alloc["opening"], 2)
        self.assertEqual(sum(alloc.values()), 40)
        self.assertGreater(alloc["middlegame"], 10)
        self.assertGreater(alloc["endgame"], 6)

    def test_no_budget_is_wasted_while_any_task_remains(self):
        for budget in (1, 2, 3, 7, 12, 40, 133):
            for avail in (
                {"opening": 5, "middlegame": 5, "endgame": 5},
                {"opening": 1, "middlegame": 0, "endgame": 2},
                {"opening": 0, "middlegame": 9, "endgame": 0},
                {"opening": 100, "middlegame": 3, "endgame": 4},
            ):
                alloc = af.allocate_budget(budget, avail)
                self.assertEqual(sum(alloc.values()), min(budget, sum(avail.values())), avail)
                for lane, n in alloc.items():
                    self.assertLessEqual(n, avail[lane])

    def test_zero_budget_or_no_tasks_gives_zero(self):
        self.assertEqual(
            af.allocate_budget(0, {"opening": 10, "middlegame": 10, "endgame": 10}),
            {"opening": 0, "middlegame": 0, "endgame": 0},
        )
        self.assertEqual(
            af.allocate_budget(10, {"opening": 0, "middlegame": 0, "endgame": 0}),
            {"opening": 0, "middlegame": 0, "endgame": 0},
        )

    def test_shares_keep_lane_order_on_ties(self):
        alloc = af.allocate_budget(3, {"opening": 9, "middlegame": 9, "endgame": 9})
        self.assertEqual(sum(alloc.values()), 3)
        self.assertEqual(alloc["opening"], 2)
        self.assertEqual(alloc["middlegame"], 1)
        self.assertEqual(alloc["endgame"], 0)


class PromoteTest(unittest.TestCase):
    def test_promote_count_is_the_ceiling_of_the_share(self):
        self.assertEqual(af.promote_count(10, 0.2), 2)
        self.assertEqual(af.promote_count(5, 0.2), 1)
        self.assertEqual(af.promote_count(3, 0.2), 1)
        self.assertEqual(af.promote_count(11, 0.2), 3)
        self.assertEqual(af.promote_count(30, 0.1), 3)
        self.assertEqual(af.promote_count(1, 0.2), 1)
        self.assertEqual(af.promote_count(5, 1.0), 5)
        self.assertEqual(af.promote_count(0, 0.2), 0)
        self.assertEqual(af.promote_count(5, 0.0), 0)

    def test_select_promoted_takes_the_top_scores_and_keeps_task_order(self):
        tasks = [{"key": f"k{i}", "score": s} for i, s in enumerate([-3.0, -1.0, -2.0, -0.5, -4.0])]
        chosen = af.select_promoted(tasks, 0.4)  # ceil(2.0) = 2: k3 (-0.5) and k1 (-1.0)
        self.assertEqual([t["key"] for t in chosen], ["k1", "k3"])
        self.assertEqual(af.select_promoted(tasks, 0.0), [])
        self.assertEqual(len(af.select_promoted(tasks, 1.0)), 5)

    def test_ties_keep_the_earlier_task(self):
        tasks = [{"key": "a", "score": -1.0}, {"key": "b", "score": -1.0}, {"key": "c", "score": -1.0}]
        self.assertEqual([t["key"] for t in af.select_promoted(tasks, 0.4)], ["a", "b"])


