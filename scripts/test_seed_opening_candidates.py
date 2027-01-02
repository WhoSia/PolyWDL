import json
import os
import sys

import chess
import chess.polyglot

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import seed_opening_candidates as seed  # noqa: E402


def args(**kw):
    base = dict(masters=None, min_games=50, top=8, max_ply=30,
                expand_all_legal_under_ply=0, out=None)
    base.update(kw)
    return type("A", (), base)


def key(board):
    return chess.polyglot.zobrist_hash(board)


def test_theory_root_and_e4_replies_are_all_present():
    theory = seed.theory_by_key()
    root = [chess.Board()]
    got = [s for s in seed.THEORY_SEEDS[""]]
    assert got == ["e4", "d4", "c4", "Nf3", "g3", "b3", "f4"]
    e4 = seed._board_from_san("e4")
    replies = theory[key(e4)]
    for san in ["c5", "e5", "c6", "e6", "d5", "d6", "g6", "Nf6", "Nc6"]:
        assert san in replies, san
    assert root


def test_theory_is_keyed_by_position_so_move_orders_share_an_entry():
    a = seed._board_from_san("e4 e5 Nf3 Nc6")
    b = seed._board_from_san("e4 Nc6 Nf3 e5")
    assert key(a) == key(b)
    assert seed.theory_by_key()[key(a)] == seed.THEORY_SEEDS["e4 e5 Nf3 Nc6"]


def test_candidates_are_legal_and_unique():
    board = chess.Board()
    cands = seed.candidates_for(board, 0, seed.theory_by_key(), None,
                                args(expand_all_legal_under_ply=1))
    uci = [u for u, _ in cands]
    assert len(uci) == len(set(uci))
    assert all(chess.Move.from_uci(u) in board.legal_moves for u in uci)
    assert len(uci) == board.legal_moves.count()  # expand_all adds every legal move


def test_freq_candidates_respect_min_games_and_top(tmp_path):
    board = chess.Board()
    path = tmp_path / "masters.jsonl"
    moves = [{"uci": "e2e4", "white": 900, "draws": 0, "black": 0},
             {"uci": "d2d4", "white": 800, "draws": 0, "black": 0},
             {"uci": "g1f3", "white": 10, "draws": 0, "black": 0},
             {"uci": "c2c4", "white": 700, "draws": 0, "black": 0}]
    path.write_text(json.dumps({"fen": seed.fen4(board), "moves": moves}) + "\n")
    freq = seed.load_freq(str(path))
    cands = seed.candidates_for(board, 0, {}, freq, args(top=2, min_games=50))
    assert [u for u, _ in cands] == ["e2e4", "d2d4"]
    assert all(src == "freq" for _, src in cands)


def test_tree_expands_each_transposed_position_once():
    rows = seed.build_tree(args(max_ply=5))
    keys = [r["key"] for r in rows]
    assert len(keys) == len(set(keys))
    assert all(r["ply"] < 5 for r in rows)


def test_max_ply_zero_gives_no_rows():
    assert seed.build_tree(args(max_ply=0)) == []


def test_theory_covers_every_checklist_move():
    """Each checklist expectation is a theory seed at its position (no engine needed)."""
    import chess.polyglot as cp
    path = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))),
                        "tests", "fixtures", "classic_openings_checklist.json")
    with open(path, encoding="utf-8") as f:
        data = json.load(f)
    theory = seed.theory_by_key()
    for check in data["checks"]:
        board = seed._board_from_san(check["prefix"]) if check["prefix"] else chess.Board()
        seeds = theory.get(cp.zobrist_hash(board), [])
        for san in check["expect"]:
            assert san in seeds, (check["id"], san)


def test_transposition_pair_is_seeded_from_both_parents():
    import chess.polyglot as cp
    with open(os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))),
                           "tests", "fixtures", "classic_openings_checklist.json"),
              encoding="utf-8") as f:
        pair = json.load(f)["transpositions"][0]
    theory = seed.theory_by_key()
    for seq in (pair["a"], pair["b"]):
        moves = seq.split()
        parent = seed._board_from_san(" ".join(moves[:-1]))
        assert moves[-1] in theory.get(cp.zobrist_hash(parent), []), seq
