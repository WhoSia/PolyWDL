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


class DepthStageTest(unittest.TestCase):
    def test_opening_and_endgame_go_deep_and_middlegame_screens_then_promotes(self):
        self.assertEqual(af.lane_depths("opening", 10, 16), (16, None))
        self.assertEqual(af.lane_depths("endgame", 10, 16), (16, None))
        self.assertEqual(af.lane_depths("middlegame", 10, 16), (10, 16))

    def test_screen_depth_zero_is_single_depth_mode(self):
        for lane in af.LANES:
            self.assertEqual(af.lane_depths(lane, 0, 16), (16, None))


class BuildPolicyTest(unittest.TestCase):
    def test_every_cycle_when_no_threshold_is_set(self):
        self.assertTrue(af.build_due(0, 1, 0, 0))
        self.assertTrue(af.build_due(0, 0, 0, 0))

    def test_builds_when_a_threshold_is_reached(self):
        self.assertFalse(af.build_due(199, 4, 200, 5))
        self.assertTrue(af.build_due(200, 1, 200, 5))
        self.assertTrue(af.build_due(10, 5, 200, 5))
        self.assertFalse(af.build_due(10, 2, 200, 0))
        self.assertTrue(af.build_due(1, 3, 0, 3))

    def test_rotate_backup_keeps_one_rolling_copy(self):
        with tempfile.TemporaryDirectory() as tmp:
            master = os.path.join(tmp, "master.jsonl")
            with open(master, "w") as f:
                f.write("one\ntwo\n")
            bak = af.rotate_backup(master)
            self.assertEqual(bak, master + ".bak")
            self.assertEqual(open(bak).read(), "one\ntwo\n")
            with open(master, "a") as f:
                f.write("three\n")
            af.rotate_backup(master)
            self.assertEqual(open(bak).read(), "one\ntwo\nthree\n")
            leftovers = [n for n in os.listdir(tmp) if n.endswith(".tmp")]
            self.assertEqual(leftovers, [])
            self.assertEqual(len([n for n in os.listdir(tmp) if n.startswith("master.jsonl.")]), 1)

    def test_replace_with_backup_replaces_and_keeps_the_previous_master(self):
        with tempfile.TemporaryDirectory() as tmp:
            master = os.path.join(tmp, "master.jsonl")
            staged = os.path.join(tmp, "master.next.jsonl")
            with open(master, "w") as f:
                f.write("a\nb\n")
            with open(staged, "w") as f:
                f.write("a\nb\nc\n")
            af.replace_with_backup(master, staged)
            self.assertEqual(open(master).read(), "a\nb\nc\n")
            self.assertEqual(open(master + ".bak").read(), "a\nb\n")
            self.assertFalse(os.path.exists(staged))

    def test_replace_with_backup_refuses_a_shorter_staged_file(self):
        with tempfile.TemporaryDirectory() as tmp:
            master = os.path.join(tmp, "master.jsonl")
            staged = os.path.join(tmp, "master.next.jsonl")
            with open(master, "w") as f:
                f.write("a\nb\nc\n")
            with open(staged, "w") as f:
                f.write("a\n")
            with self.assertRaises(RuntimeError):
                af.replace_with_backup(master, staged)
            self.assertEqual(open(master).read(), "a\nb\nc\n")

    def test_replace_with_backup_restores_the_master_when_the_replace_fails(self):
        with tempfile.TemporaryDirectory() as tmp:
            master = os.path.join(tmp, "master.jsonl")
            staged = os.path.join(tmp, "master.next.jsonl")
            with open(master, "w") as f:
                f.write("a\nb\n")
            with open(staged, "w") as f:
                f.write("a\nb\nc\n")
            real_replace = os.replace

            def flaky(src, dst):
                if os.path.abspath(dst) == os.path.abspath(master):
                    raise OSError("simulated replace failure")
                return real_replace(src, dst)

            with mock.patch.object(af.os, "replace", side_effect=flaky):
                with self.assertRaises(OSError):
                    af.replace_with_backup(master, staged)
            self.assertEqual(open(master).read(), "a\nb\n")
            self.assertEqual(open(master + ".bak").read(), "a\nb\n")


class StateResumeTest(unittest.TestCase):
    def test_ensure_state_fills_the_reach_keys_of_an_old_state(self):
        old = {"cycles": 2, "total_evals": 80, "limit": 50}
        state = af.ensure_state(dict(old))
        self.assertEqual((state["cycles"], state["total_evals"], state["limit"]), (2, 80, 50))
        for key in ("phase_counts", "lane_allocs", "promoted", "last_build_evals",
                    "evals_since_build", "cycles_since_build", "cycle_history"):
            self.assertIn(key, state)
        self.assertEqual(state["phase_counts"], {})
        self.assertEqual(state["cycle_history"], [])

    def test_record_cycle_keeps_only_the_recent_history(self):
        state = af.ensure_state({})
        for i in range(25):
            entry = af.record_cycle(state, {"cycle": i})
            self.assertIs(entry, state["cycle_history"][-1])
        self.assertEqual(len(state["cycle_history"]), af.CYCLE_HISTORY)
        self.assertEqual(state["cycle_history"][0]["cycle"], 5)
        self.assertEqual(state["cycle_history"][-1]["cycle"], 24)

    def test_state_round_trip_keeps_the_new_fields(self):
        with tempfile.TemporaryDirectory() as tmp:
            path = os.path.join(tmp, "state.json")
            state = af.ensure_state({"cycles": 1, "total_evals": 13, "limit": 20})
            state["phase_counts"] = {"opening": 48, "middlegame": 25, "endgame": 21}
            state["lane_allocs"] = {"opening": 7, "middlegame": 3, "endgame": 2}
            state["promoted"] = 1
            state["last_build_evals"] = 103
            state["cycle_history"] = [{"cycle": 1}]
            af.save_state(path, state)
            self.assertEqual(af.load_state(path), state)
            self.assertEqual(af.ensure_state(af.load_state(path))["cycles"], 1)


