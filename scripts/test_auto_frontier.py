import errno
import os
import sys
import tempfile
import unittest
from unittest import mock

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import auto_frontier as af  # noqa: E402

CFG = {"max_ply": 50, "endgame_pieces": 12, "endgame_max_ply": 120,
       "endgame_boost": 2.0, "multipv": 5, "max_tasks": 3000,
       "max_cycles": 0, "max_total_evals": 0}


def test_plan_and_build_share_the_ply_flags():
    plan = af.plan_argv("polywdl", "m.jsonl", "f.jsonl", "/w", CFG)
    build = af.build_argv("polywdl", "m.jsonl", "b.bin", CFG)
    for flag in ("--max-ply", "--endgame-pieces", "--endgame-max-ply"):
        assert plan[plan.index(flag) + 1] == build[build.index(flag) + 1], flag


def test_plan_argv_uses_freq_novelty_and_endgame_boost():
    plan = af.plan_argv("polywdl", "m", "f", "/w", CFG)
    assert plan[plan.index("--mode") + 1] == "freq-novelty"
    assert plan[plan.index("--endgame-boost") + 1] == "2.0"


def test_next_limit_grows_on_high_yield_and_shrinks_on_low():
    assert af.next_limit(40, 30, 40, 20, 400) > 40   # yield 0.75
    assert af.next_limit(40, 1, 40, 20, 400) < 40    # yield 0.025
    assert af.next_limit(40, 10, 40, 20, 400) == 40  # yield 0.25 holds


def test_next_limit_is_clamped():
    assert af.next_limit(400, 400, 400, 20, 400) == 400
    assert af.next_limit(20, 0, 20, 20, 400) == 20


def test_next_limit_with_no_evaluations_keeps_limit_in_range():
    assert af.next_limit(40, 0, 0, 20, 400) == 40
    assert af.next_limit(5, 0, 0, 20, 400) == 20


def test_budget_stops_on_cycles_or_evals():
    assert af.budget_exhausted({"cycles": 3, "total_evals": 0}, {**CFG, "max_cycles": 3}) == "max_cycles"
    assert af.budget_exhausted({"cycles": 1, "total_evals": 500}, {**CFG, "max_total_evals": 500}) == "max_total_evals"
    assert af.budget_exhausted({"cycles": 1, "total_evals": 1}, CFG) is None


def test_state_round_trips(tmp_path):
    p = tmp_path / "state.json"
    af.save_state(str(p), {"cycles": 2, "total_evals": 80, "limit": 50})
    assert af.load_state(str(p)) == {"cycles": 2, "total_evals": 80, "limit": 50}
    assert af.load_state(str(tmp_path / "missing.json"))["cycles"] == 0


def lock_error(winerror=5):
    """A Windows access-denied PermissionError as os.replace raises it."""
    err = PermissionError(13, "access denied")
    err.winerror = winerror
    return err


class ReplaceRetryTest(unittest.TestCase):
    def run_replace(self, failures, error=None):
        tmp = tempfile.mkdtemp()
        self.addCleanup(lambda: __import__("shutil").rmtree(tmp, ignore_errors=True))
        master, staged = os.path.join(tmp, "master.jsonl"), os.path.join(tmp, "master.next.jsonl")
        open(master, "w").write("a\nb\n")
        open(staged, "w").write("a\nb\nc\n")
        real_replace, state = os.replace, {"attempts": 0, "delays": []}

        def flaky(src, dst):
            if os.path.abspath(dst) == os.path.abspath(master):
                state["attempts"] += 1
                if state["attempts"] <= failures:
                    raise error or lock_error()
            return real_replace(src, dst)

        with mock.patch.object(af, "replace_delay", lambda a: state["delays"].append(a) or 0.0):
            with mock.patch.object(af.os, "replace", side_effect=flaky):
                result = {"master": master, "staged": staged, "state": state}
                try:
                    af.replace_with_backup(master, staged)
                    result["error"] = None
                except OSError as err:
                    result["error"] = err
        return result

    def test_a_locked_master_is_retried_then_replaced(self):
        out = self.run_replace(failures=3)
        self.assertIsNone(out["error"])
        self.assertEqual(out["state"]["attempts"], 4)
        self.assertEqual(out["state"]["delays"], [1, 2, 3])
        self.assertEqual(open(out["master"]).read(), "a\nb\nc\n")
        self.assertEqual(open(out["master"] + ".bak").read(), "a\nb\n")
        self.assertFalse(os.path.exists(out["staged"]))

    def test_exhausted_retries_keep_the_original_master_and_backup(self):
        out = self.run_replace(failures=99)
        self.assertIsInstance(out["error"], PermissionError)
        self.assertEqual(out["state"]["attempts"], af.REPLACE_ATTEMPTS)
        self.assertEqual(out["state"]["delays"], list(range(1, af.REPLACE_ATTEMPTS)))
        self.assertEqual(open(out["master"]).read(), "a\nb\n")
        self.assertEqual(open(out["master"] + ".bak").read(), "a\nb\n")
        self.assertTrue(os.path.exists(out["staged"]))

    def test_a_non_lock_oserror_is_raised_at_once(self):
        out = self.run_replace(failures=1, error=OSError("disk full"))
        self.assertIsInstance(out["error"], OSError)
        self.assertEqual(out["state"]["attempts"], 1)
        self.assertEqual(out["state"]["delays"], [])
        self.assertEqual(open(out["master"]).read(), "a\nb\n")

    def test_backoff_schedule_and_lock_error_codes(self):
        self.assertEqual([af.replace_delay(i) for i in range(1, 10)],
                         [0.25, 0.5, 1.0, 2.0, 4.0, 4.0, 4.0, 4.0, 4.0])
        self.assertTrue(af.is_lock_error(lock_error(5)))
        for code in (5, 32, 33):
            err = OSError("sharing")
            err.winerror = code
            self.assertTrue(af.is_lock_error(err), code)
        self.assertFalse(af.is_lock_error(OSError(errno.ENOENT, "missing")))
        self.assertTrue(af.is_lock_error(OSError(errno.EBUSY, "busy")))
        self.assertTrue(af.is_lock_error(OSError(errno.EPERM, "denied")))
        self.assertFalse(af.is_lock_error(ValueError("not an os error")))
