#!/usr/bin/env python3
"""Check a Polyglot .bin against the classic openings checklist.

Role: the per-move classic openings checklist report (expected moves and
transposition pairs, exit 1 with --strict); the full-line gate over
`fixtures/classical_lines.tsv` is `check_classical_coverage.py`.

For every check, the side to move after `prefix` must have each `expect` move in
the book. The report gives present/missing and the move's weight share among
the entries of that position. Each transposition pair must reach the same
Polyglot key, and that key must be in the book.

Usage: check_opening_coverage.py BOOK.bin [--checklist FILE] [--json OUT] [--strict]
Exit code 1 with --strict when anything is missing.
"""
import argparse
import json
import os

import chess
import chess.polyglot

DEFAULT_CHECKLIST = os.path.join(
    os.path.dirname(os.path.dirname(os.path.abspath(__file__))),
    "tests", "fixtures", "classic_openings_checklist.json")


def play(seq):
    board = chess.Board()
    for san in seq.split():
        board.push_san(san)
    return board


def position_entries(reader, board):
    """(uci, weight) list for one position, plus the total weight."""
    rows = [(e.move.uci(), e.weight) for e in reader.find_all(board)]
    return rows, sum(w for _, w in rows)


def check_position(reader, check):
    board = play(check["prefix"])
    entries, total = position_entries(reader, board)
    weights = dict(entries)
    out = []
    for san in check["expect"]:
        uci = board.parse_san(san).uci()
        weight = weights.get(uci, 0)
        out.append({"check": check["id"], "prefix": check["prefix"], "move": san, "uci": uci,
                    "present": weight > 0, "weight": weight,
                    "share": round(weight / total, 4) if total else 0.0})
    return out


def reaches(reader, seq):
    """True if the book holds the last move of `seq` in the position before it."""
    moves = seq.split()
    parent = play(" ".join(moves[:-1]))
    uci = parent.parse_san(moves[-1]).uci()
    return any(e.move.uci() == uci for e in reader.find_all(parent))


def check_transposition(reader, pair):
    a, b = play(pair["a"]), play(pair["b"])
    same = chess.polyglot.zobrist_hash(a) == chess.polyglot.zobrist_hash(b)
    in_book = reaches(reader, pair["a"]) and reaches(reader, pair["b"])
    return {"id": pair["id"], "same_key": same, "in_book": in_book, "ok": same and in_book}


def run(book_path, checklist_path):
    with open(checklist_path, encoding="utf-8") as f:
        checklist = json.load(f)
    rows, transpositions = [], []
    with chess.polyglot.open_reader(book_path) as reader:
        for check in checklist["checks"]:
            rows.extend(check_position(reader, check))
        for pair in checklist.get("transpositions", []):
            transpositions.append(check_transposition(reader, pair))
    missing = [r for r in rows if not r["present"]]
    bad_tr = [t for t in transpositions if not t["ok"]]
    return {"book": book_path, "moves": rows, "transpositions": transpositions,
            "summary": {"expected": len(rows), "present": len(rows) - len(missing),
                        "missing": len(missing),
                        "transpositions_ok": len(transpositions) - len(bad_tr),
                        "transpositions_bad": len(bad_tr)}}


def print_table(report):
    print(f"{'check':<28}{'prefix':<34}{'move':<8}{'present':<9}{'weight%':>8}")
    for r in report["moves"]:
        print(f"{r['check']:<28}{r['prefix'][:32]:<34}{r['move']:<8}"
              f"{'yes' if r['present'] else 'MISSING':<9}{100 * r['share']:>7.2f}%")
    for t in report["transpositions"]:
        state = "ok" if t["ok"] else "FAIL"
        print(f"transposition {t['id']}: same_key={t['same_key']} in_book={t['in_book']} [{state}]")
    s = report["summary"]
    print(f"summary: present {s['present']}/{s['expected']}, missing {s['missing']}; "
          f"transpositions ok {s['transpositions_ok']}, bad {s['transpositions_bad']}")


def parse_args(argv):
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("book")
    ap.add_argument("--checklist", default=DEFAULT_CHECKLIST)
    ap.add_argument("--json", dest="json_out")
    ap.add_argument("--strict", action="store_true")
    return ap.parse_args(argv)


def main(argv=None):
    args = parse_args(argv)
    report = run(args.book, args.checklist)
    print_table(report)
    if args.json_out:
        with open(args.json_out, "w", encoding="utf-8", newline="\n") as f:
            json.dump(report, f, indent=2)
    bad = report["summary"]["missing"] or report["summary"]["transpositions_bad"]
    return 1 if (args.strict and bad) else 0


if __name__ == "__main__":
    raise SystemExit(main())
