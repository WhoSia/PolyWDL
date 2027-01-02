import json
import os
import sys

import chess
import chess.polyglot
import pytest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import eval_children_single_pv as ev  # noqa: E402
import uci_records  # noqa: E402


class Calls:
    def __init__(self):
        self.keys = []


def fake_evaluate(calls):
    """Stands in for a Stockfish search: cp depends only on the board."""
    def run(engine, board, row, limit):
        calls.keys.append(row["key"])
        cp = 10 * board.legal_moves.count()
        uci = next(iter(board.legal_moves)).uci()
        return {"fen": ev.fen4(board),
                "evals": [{"pvs": [{"cp": cp, "line": uci}], "knodes": 1, "depth": limit.depth}]}
    return run


@pytest.fixture
def calls(monkeypatch):
    c = Calls()
    monkeypatch.setattr(uci_records, "evaluate", fake_evaluate(c))
    return c


def parent(fen, moves):
    return {"key": "", "fen": fen, "ply": 0,
            "candidates": [{"uci": m, "san": m, "source": "test"} for m in moves]}


def start_fen():
    return ev.fen4(chess.Board())


def test_transposition_is_searched_once(tmp_path, calls):
    # Parent A: 1.e4 e5 2.Nf3, candidate Nc6. Parent B: 1.e4 Nc6 2.Nf3, candidate e5.
    # Both children are the same board, so the second one comes from the cache.
    a = ev.child_of(ev.child_of(ev.board_of(start_fen()), "e2e4"), "e7e5")
    a = ev.child_of(a, "g1f3")
    b = ev.child_of(ev.child_of(ev.board_of(start_fen()), "e2e4"), "b8c6")
    b = ev.child_of(b, "g1f3")
    pa = parent(ev.fen4(a), ["b8c6"])
    pb = parent(ev.fen4(b), ["e7e5"])
    cache = {}
    counts, _ = ev.evaluate_children([pa, pb], cache, str(tmp_path / "c.jsonl"), 14, 0,
                                     object(), lambda e: e)
    assert counts == {"searched": 1, "cached": 1, "failed": 0}
    assert len(calls.keys) == 1
    records, summary = ev.join([pa, pb], cache)
    assert summary["children_missing"] == 0
    assert len(records) == 2


def test_move_order_transposition_shares_one_key():
    a = ev.board_of(ev.fen4(chess.Board()))
    one = ev.child_of(ev.child_of(ev.child_of(ev.child_of(a, "e2e4"), "e7e5"), "g1f3"), "b8c6")
    two = ev.child_of(ev.child_of(ev.child_of(ev.child_of(a, "e2e4"), "b8c6"), "g1f3"), "e7e5")
    assert chess.polyglot.zobrist_hash(one) == chess.polyglot.zobrist_hash(two)


def test_checkmate_child_is_valued_without_the_engine(calls):
    # Fool's mate: 1.f3 e5 2.g4 Qh4#. The child after Qh4 is mate.
    board = chess.Board()
    for san in ["f3", "e5", "g4", "Qh4"]:
        board.push_san(san)
    rec, _ = ev.value_child(object(), board, 14, lambda e: e)
    assert rec["evals"][0]["pvs"][0]["mate"] == -1  # white is mated
    assert calls.keys == []


def test_join_keeps_every_candidate_with_the_move_in_front(tmp_path, calls):
    cache = {}
    p = parent(start_fen(), ["e2e4", "d2d4", "g1f3"])
    ev.evaluate_children([p], cache, str(tmp_path / "c.jsonl"), 14, 0, object(), lambda e: e)
    records, summary = ev.join([p], cache)
    assert summary == {"parents": 1, "max_pvs": 3, "children_missing": 0}
    pvs = records[0]["evals"][0]["pvs"]
    assert [pv["line"].split()[0] for pv in pvs] == ["e2e4", "d2d4", "g1f3"]
    assert records[0]["evals"][0]["depth"] == 14


def test_join_reports_missing_children_and_drops_empty_parents():
    p = parent(start_fen(), ["e2e4"])
    records, summary = ev.join([p], {})
    assert records == []
    assert summary["children_missing"] == 1


def test_cache_reload_keeps_the_deepest_record(tmp_path):
    path = tmp_path / "c.jsonl"
    shallow = {"fen": start_fen(), "evals": [{"pvs": [{"cp": 1, "line": "e2e4"}], "depth": 10}]}
    deep = {"fen": start_fen(), "evals": [{"pvs": [{"cp": 2, "line": "e2e4"}], "depth": 16}]}
    path.write_text(json.dumps(shallow) + "\n" + json.dumps(deep) + "\n")
    cache = ev.load_cache(str(path))
    (rec,) = cache.values()
    assert rec["evals"][0]["depth"] == 16


def test_restart_is_called_on_transient_failure(monkeypatch, calls):
    attempts = {"n": 0}

    def flaky(engine, board, row, limit):
        attempts["n"] += 1
        if attempts["n"] == 1:
            raise TimeoutError("engine hung")
        return fake_evaluate(calls)(engine, board, row, limit)

    monkeypatch.setattr(uci_records, "evaluate", flaky)
    monkeypatch.setattr(ev.time, "sleep", lambda s: None)
    restarts = []
    rec, _ = ev.value_child(object(), ev.board_of(start_fen()), 14,
                            lambda e: restarts.append(1) or object())
    assert rec is not None
    assert restarts == [1]
