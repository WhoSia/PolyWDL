import json
import os
import struct
import sys

import chess
import chess.polyglot
import pytest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import check_opening_coverage as cov  # noqa: E402


def encode(move):
    """Polyglot 16-bit move: to-file, to-rank, from-file, from-rank, promotion."""
    to_sq, from_sq = move.to_square, move.from_square
    return (chess.square_file(to_sq) | (chess.square_rank(to_sq) << 3)
            | (chess.square_file(from_sq) << 6) | (chess.square_rank(from_sq) << 9))


def write_book(path, rows):
    """rows: list of (board, [(uci, weight), ...]). Writes a sorted Polyglot .bin."""
    entries = []
    for board, moves in rows:
        key = chess.polyglot.zobrist_hash(board)
        for uci, weight in moves:
            entries.append((key, encode(chess.Move.from_uci(uci)), weight))
    entries.sort()
    with open(path, "wb") as f:
        for key, move, weight in entries:
            f.write(struct.pack(">QHHI", key, move, weight, 0))


def checklist(path, checks, transpositions=()):
    path.write_text(json.dumps({"checks": checks, "transpositions": list(transpositions)}))
    return str(path)


def test_present_missing_and_share(tmp_path):
    start = chess.Board()
    book = tmp_path / "b.bin"
    write_book(book, [(start, [("e2e4", 600), ("d2d4", 300), ("g1f3", 100)])])
    cl = checklist(tmp_path / "c.json", [{"id": "root", "prefix": "", "expect": ["e4", "c4"]}])
    report = cov.run(str(book), cl)
    e4, c4 = report["moves"]
    assert e4["present"] and e4["weight"] == 600
    assert e4["share"] == pytest.approx(0.6)
    assert not c4["present"] and c4["share"] == 0.0
    assert report["summary"] == {"expected": 2, "present": 1, "missing": 1,
                                 "transpositions_ok": 0, "transpositions_bad": 0}


def test_transposition_needs_same_key_and_book_entries(tmp_path):
    a = chess.Board()
    for san in ["e4", "e5", "Nf3", "Nc6", "Bc4", "Nf6"]:
        a.push_san(san)
    b = chess.Board()
    for san in ["e4", "e5", "Nf3", "Nf6", "Bc4", "Nc6"]:
        b.push_san(san)
    a_parent = chess.Board()
    for san in ["e4", "e5", "Nf3", "Nc6", "Bc4"]:
        a_parent.push_san(san)
    b_parent = chess.Board()
    for san in ["e4", "e5", "Nf3", "Nf6", "Bc4"]:
        b_parent.push_san(san)
    book = tmp_path / "b.bin"
    write_book(book, [(a_parent, [("g8f6", 10)]), (b_parent, [("b8c6", 10)])])
    cl = checklist(tmp_path / "c.json", [],
                   [{"id": "two-knights", "a": "e4 e5 Nf3 Nc6 Bc4 Nf6",
                     "b": "e4 e5 Nf3 Nf6 Bc4 Nc6"}])
    report = cov.run(str(book), cl)
    (t,) = report["transpositions"]
    assert t["same_key"] and t["in_book"] and t["ok"]


def test_transposition_fails_when_the_position_is_absent(tmp_path):
    book = tmp_path / "b.bin"
    write_book(book, [(chess.Board(), [("e2e4", 1)])])
    cl = checklist(tmp_path / "c.json", [],
                   [{"id": "x", "a": "e4 e5 Nf3 Nc6 Bc4 Nf6", "b": "e4 e5 Nf3 Nf6 Bc4 Nc6"}])
    (t,) = cov.run(str(book), cl)["transpositions"]
    assert t["same_key"] and not t["in_book"] and not t["ok"]


def test_strict_exit_code(tmp_path):
    book = tmp_path / "b.bin"
    write_book(book, [(chess.Board(), [("e2e4", 1)])])
    cl = checklist(tmp_path / "c.json", [{"id": "root", "prefix": "", "expect": ["d4"]}])
    assert cov.main([str(book), "--checklist", cl]) == 0
    assert cov.main([str(book), "--checklist", cl, "--strict"]) == 1


def test_default_checklist_is_valid_and_all_moves_are_legal():
    with open(cov.DEFAULT_CHECKLIST, encoding="utf-8") as f:
        data = json.load(f)
    for check in data["checks"]:
        board = cov.play(check["prefix"])
        for san in check["expect"]:
            board.parse_san(san)  # raises if illegal
    for pair in data["transpositions"]:
        a, b = cov.play(pair["a"]), cov.play(pair["b"])
        assert chess.polyglot.zobrist_hash(a) == chess.polyglot.zobrist_hash(b)
