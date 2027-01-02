import os
import sys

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
