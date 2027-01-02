#!/usr/bin/env python3
"""Reach-phase policy of auto_frontier: pure helpers, safety and a mock E2E.

Unit tests need no binary. The end-to-end test runs three real cycles of
`auto_frontier.py --policy reach-phase` against `mock_uci_engine.py` (a fake
engine; Stockfish is not executed) and needs a built binary:
`cargo build --release` or `POLYWDL_BIN=/path/to/polywdl`.
"""

import json
import os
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


def local_tmpdir(prefix):
    """Isolated temp dir under target/ (repo-local, ignored) when the build exists."""
    base = os.path.join(REPO, "target")
    if os.path.isdir(base):
        return tempfile.TemporaryDirectory(prefix=prefix, dir=base)
    return tempfile.TemporaryDirectory(prefix=prefix)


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


class ArgsTest(unittest.TestCase):
    CFG = {"max_ply": 50, "endgame_pieces": 12, "endgame_max_ply": 120,
           "endgame_boost": 2.0, "multipv": 5, "max_tasks": 3000,
           "max_cycles": 0, "max_total_evals": 0, "freq": "gm.freq.jsonl",
           "gap_scale": 1.0, "tunnel_anchors": 8, "tunnel_beam": 2,
           "tunnel_min_depth": 0, "plan_max_tasks": 500}

    def test_lanes_argv_shares_the_ply_rule_with_build_book(self):
        lanes = af.lanes_argv("polywdl", "m.jsonl", "/w", self.CFG)
        build = af.build_argv("polywdl", "m.jsonl", "b.bin", self.CFG)
        self.assertEqual(lanes[1], "plan-lanes")
        for flag in ("--max-ply", "--endgame-pieces", "--endgame-max-ply"):
            self.assertEqual(lanes[lanes.index(flag) + 1], build[build.index(flag) + 1], flag)
        self.assertEqual(lanes[lanes.index("--mode") + 1], "freq-novelty")
        self.assertEqual(lanes[lanes.index("--freq") + 1], "gm.freq.jsonl")
        self.assertEqual(lanes[lanes.index("--out") + 1], os.path.join("/w", "lanes.json"))
        self.assertEqual(lanes[lanes.index("--summary") + 1], os.path.join("/w", "plan.summary.json"))

    def test_make_todo_carries_lane_multipv_and_depth(self):
        tasks = [{"key": "abc", "fen": "f", "ply": 3, "r": 0.5, "priority": 0.1, "score": -2.0}]
        rows = af.make_todo(tasks, 3, 10)
        self.assertEqual(rows, [{"key": "abc", "fen": "f", "ply": 3, "multipv": 3,
                                 "min_depth": 10, "r_dag": 0.5, "priority": 0.1}])

    def test_parse_args_defaults_both_policies(self):
        base = ["--master", "m", "--freq", "f", "--work", "w", "--book", "b"]
        legacy = af.parse_args(base)
        self.assertEqual(legacy.policy, "legacy")
        self.assertIsNone(legacy.build_every_new)
        reach = af.parse_args(base + ["--policy", "reach-phase"])
        self.assertEqual((reach.screen_depth, reach.deep_depth, reach.promote_ratio), (10, 16, 0.2))

    def test_brief_plan_reads_both_schemas(self):
        with tempfile.TemporaryDirectory() as tmp:
            lanes = os.path.join(tmp, "lanes.json")
            with open(lanes, "w") as f:
                json.dump({"summary": {}}, f)
            p = os.path.join(tmp, "plan.summary.json")
            with open(p, "w") as f:
                json.dump({"summary": {"phase_counts": {"opening": 48, "middlegame": 25, "endgame": 21},
                                       "lane_counts": {"opening": 23, "middlegame": 13, "endgame": 11},
                                       "min_pieces": 11, "tunnels": {"anchors": 3, "reached": 3, "tasks": 0}}}, f)
            text = af.brief_plan(p)
            self.assertIn("opening=23 middlegame=13 endgame=11", text)
            self.assertIn("phases: 48/25/21 min_pieces=11", text)
            with open(p, "w") as f:
                json.dump({"summary": {"evaluated": 44, "entries_emitted": 130, "unique_keys": 129,
                                       "no_record_leaves": 85}}, f)
            self.assertIn("plan-doe: evaluated=44", af.brief_plan(p))
            self.assertEqual(af.brief_plan(os.path.join(tmp, "missing.json")), "")


def run_loop(binary, master, freq, work, book, extra):
    """Run auto_frontier.py reach-phase against the mock engine."""
    argv = [sys.executable, os.path.join(HERE, "auto_frontier.py"), "--policy", "reach-phase",
            "--master", master, "--freq", freq, "--work", work, "--book", book,
            "--bin", binary, "--stockfish", sys.executable, MOCK, "ok",
            "--threads", "1", "--hash", "16"]
    return subprocess.run(argv + extra, capture_output=True, text=True)


@unittest.skipUnless(find_binary(), "polywdl binary not built (cargo build --release or POLYWDL_BIN)")
class ReachPhaseEndToEndTest(unittest.TestCase):
    """Three mock-engine cycles: all lanes fill, screen -> promote, bak, book."""

    @classmethod
    def setUpClass(cls):
        cls._tmpdir = local_tmpdir("polywdl_reach_e2e_")
        cls.tmp = cls._tmpdir.name
        cls.master = os.path.join(cls.tmp, "master.jsonl")
        write_seed(cls.master)
        cls.seed_lines = af.count_lines(cls.master)
        cls.freq = os.path.join(cls.tmp, "gm.freq.jsonl")
        open(cls.freq, "w").close()
        cls.work = os.path.join(cls.tmp, "work")
        cls.book = os.path.join(cls.tmp, "book.bin")
        cls.limit = 12
        cls.proc = run_loop(find_binary(), cls.master, cls.freq, cls.work, cls.book,
                            ["--limit", str(cls.limit), "--max-cycles", "3",
                             "--tunnel-anchors", "3", "--tunnel-beam", "2"])
        with open(os.path.join(cls.work, "state.json")) as f:
            cls.state = json.load(f)

    @classmethod
    def tearDownClass(cls):
        cls._tmpdir.cleanup()

    def test_three_cycles_ran_and_every_lane_was_filled_each_cycle(self):
        self.assertEqual(self.proc.returncode, 0, self.proc.stderr[-2000:])
        self.assertEqual(self.state["cycles"], 3)
        self.assertEqual(len(self.state["cycle_history"]), 3)
        limit = self.limit
        for entry in self.state["cycle_history"]:
            alloc = entry["lane_allocs"]
            self.assertEqual(set(alloc), set(af.LANES))
            self.assertTrue(all(n > 0 for n in alloc.values()), alloc)
            self.assertLessEqual(sum(alloc.values()), limit)
            limit = entry["next_limit"]

    def test_cycle_allocations_follow_the_share_and_respect_the_limit(self):
        first = self.state["cycle_history"][0]
        self.assertEqual(first["lane_allocs"], {"opening": 7, "middlegame": 3, "endgame": 2})
        self.assertEqual([e["lane_allocs"] for e in self.state["cycle_history"]],
                         [{"opening": 7, "middlegame": 3, "endgame": 2},
                          {"opening": 12, "middlegame": 5, "endgame": 3},
                          {"opening": 16, "middlegame": 6, "endgame": 4}])
        for entry in self.state["cycle_history"]:
            self.assertGreater(entry["evaluated"], sum(entry["lane_allocs"].values()))  # + promotions

    def test_state_reports_the_layers_phase_statistics(self):
        self.assertEqual(set(self.state["phase_counts"]), set(af.LANES))
        self.assertTrue(all(v > 0 for v in self.state["phase_counts"].values()))
        self.assertEqual(self.state["min_pieces"], 11)
        self.assertEqual(self.state["max_ply_seen"], 47)
        self.assertEqual(self.state["lane_allocs"], {"opening": 16, "middlegame": 6, "endgame": 4})
        self.assertGreaterEqual(self.state["promoted"], 1)
        self.assertEqual(self.state["promoted"], sum(e["promoted"] for e in self.state["cycle_history"]))

    def test_screen_then_promote_uses_two_depths_and_the_deep_record_wins(self):
        c1 = os.path.join(self.work, "cycle0001")
        screen_wave = os.path.join(c1, "wave_middlegame_screen.jsonl")
        deep_wave = os.path.join(c1, "wave_middlegame_deep.jsonl")
        self.assertTrue(os.path.exists(screen_wave) and os.path.exists(deep_wave))
        with open(screen_wave + ".engine.json") as f:
            ident = json.load(f)["identity"]
        self.assertEqual((ident["depth"], ident["multipv"]), ([10], [3]))
        with open(deep_wave + ".engine.json") as f:
            ident = json.load(f)["identity"]
        self.assertEqual((ident["depth"], ident["multipv"]), ([16], [3]))
        mid_tasks = [json.loads(l) for l in open(os.path.join(c1, "todo_middlegame_screen.jsonl"))]
        deep_tasks = [json.loads(l) for l in open(os.path.join(c1, "todo_middlegame_deep.jsonl"))]
        self.assertEqual(len(mid_tasks), 3)
        self.assertEqual(len(deep_tasks), af.promote_count(len(mid_tasks), 0.2))
        self.assertTrue(all(row["min_depth"] == 10 and row["multipv"] == 3 for row in mid_tasks))
        self.assertTrue(all(row["min_depth"] == 16 and row["multipv"] == 3 for row in deep_tasks))
        promoted_fens = {row["fen"] for row in deep_tasks}
        self.assertTrue(promoted_fens <= {row["fen"] for row in mid_tasks})
        depths = records_by_fen(self.master)
        for fen in promoted_fens:
            self.assertEqual(depths[fen], 16, "the deep promotion replaces the screen record")

    def test_opening_and_endgame_lanes_use_their_multipv_at_the_deep_depth(self):
        c1 = os.path.join(self.work, "cycle0001")
        for lane, mpv in (("opening", 5), ("endgame", 2)):
            wave = os.path.join(c1, f"wave_{lane}.jsonl")
            self.assertTrue(os.path.exists(wave), lane)
            with open(wave + ".engine.json") as f:
                ident = json.load(f)["identity"]
            self.assertEqual(ident["multipv"], [mpv], lane)
            self.assertEqual(ident["depth"], [16], lane)

    def test_master_backup_exists_and_holds_the_previous_master(self):
        bak = self.master + ".bak"
        self.assertTrue(os.path.exists(bak))
        self.assertLess(af.count_lines(bak), af.count_lines(self.master))
        self.assertGreater(af.count_lines(bak), self.seed_lines)
        self.assertEqual([n for n in os.listdir(self.tmp) if n.endswith(".tmp")], [])

    def test_the_build_waits_for_exit_and_the_final_book_is_fresh(self):
        self.assertTrue(all(e["built"] is False for e in self.state["cycle_history"]))
        self.assertTrue(os.path.exists(self.book))
        self.assertGreater(os.path.getsize(self.book), 0)
        self.assertEqual(self.state["evals_since_build"], 0)
        self.assertEqual(self.state["last_build_evals"], af.count_lines(self.master))
        audit = os.path.join(HERE, "audit_book.py")
        done = subprocess.run([sys.executable, audit, self.book, "--strict"],
                              capture_output=True, text=True)
        self.assertEqual(done.returncode, 0, done.stdout + done.stderr)
        self.assertIn("final build:", self.proc.stdout)

    def test_console_stays_small_and_plan_rows_are_captured_to_files(self):
        lines = [l for l in self.proc.stdout.splitlines() if l.strip()]
        self.assertLess(len(lines), 120)
        self.assertTrue(any("alloc:" in l for l in lines))
        self.assertTrue(any("promote:" in l for l in lines))
        self.assertTrue(os.path.exists(os.path.join(self.work, "cycle0001", "lanes.json")))


@unittest.skipUnless(find_binary(), "polywdl binary not built (cargo build --release or POLYWDL_BIN)")
class ResumeAndLegacySmokeTest(unittest.TestCase):
    def test_reach_phase_resumes_from_state_and_runs_one_more_cycle(self):
        with local_tmpdir("polywdl_reach_resume_") as tmp:
            master = os.path.join(tmp, "master.jsonl")
            write_seed(master)
            freq = os.path.join(tmp, "gm.freq.jsonl")
            open(freq, "w").close()
            work = os.path.join(tmp, "work")
            book = os.path.join(tmp, "book.bin")
            first = run_loop(find_binary(), master, freq, work, book,
                             ["--limit", "10", "--max-cycles", "1", "--tunnel-anchors", "2"])
            self.assertEqual(first.returncode, 0, first.stderr[-2000:])
            state = json.load(open(os.path.join(work, "state.json")))
            self.assertEqual(state["cycles"], 1)
            limit_before = state["limit"]
            second = run_loop(find_binary(), master, freq, work, book,
                              ["--limit", "10", "--max-cycles", "2", "--tunnel-anchors", "2"])
            self.assertEqual(second.returncode, 0, second.stderr[-2000:])
            state = json.load(open(os.path.join(work, "state.json")))
            self.assertEqual(state["cycles"], 2)
            self.assertEqual(len(state["cycle_history"]), 2)
            self.assertEqual(state["cycle_history"][0]["cycle"], 1)
            self.assertEqual(state["cycle_history"][1]["cycle"], 2)
            self.assertNotEqual(state["limit"], limit_before)

    def test_legacy_policy_still_builds_every_cycle(self):
        with local_tmpdir("polywdl_reach_legacy_") as tmp:
            master = os.path.join(tmp, "master.jsonl")
            write_seed(master)
            freq = os.path.join(tmp, "gm.freq.jsonl")
            open(freq, "w").close()
            work = os.path.join(tmp, "work")
            book = os.path.join(tmp, "book.bin")
            argv = [sys.executable, os.path.join(HERE, "auto_frontier.py"),
                    "--master", master, "--freq", freq, "--work", work, "--book", book,
                    "--bin", find_binary(), "--stockfish", sys.executable, MOCK, "ok",
                    "--threads", "1", "--hash", "16", "--limit", "6", "--max-cycles", "1"]
            proc = subprocess.run(argv, capture_output=True, text=True)
            self.assertEqual(proc.returncode, 0, proc.stderr[-2000:])
            self.assertTrue(os.path.exists(book))
            self.assertGreater(os.path.getsize(book), 0)
            self.assertFalse(os.path.exists(os.path.join(work, "cycle0001", "lanes.json")))
            state = json.load(open(os.path.join(work, "state.json")))
            self.assertEqual(state["cycles"], 1)
            self.assertGreater(state["total_evals"], 0)
            self.assertTrue(os.path.exists(master + ".bak"))


if __name__ == "__main__":
    unittest.main()
