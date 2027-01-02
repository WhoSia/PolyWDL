#!/usr/bin/env python3
"""Classical opening coverage gate for a Polyglot .bin book.

Role: the full-line gate over `fixtures/classical_lines.tsv` (exit status 0
only when lines are covered); the per-move classic openings checklist report is
`check_opening_coverage.py`.

Walks a smoke suite of classical opening lines (`fixtures/classical_lines.tsv`)
through the book and reports, for every line, how many plies are covered and
which move is the first one missing. A line passes only when every ply of it is
in the book; the focus move (`6.Bg5`, `7.f4`, ...) is reported on its own.

    python3 scripts/check_classical_coverage.py BOOK.bin
    python3 scripts/check_classical_coverage.py BOOK.bin --evals master.jsonl --json OUT.json

With `--evals` (the eval JSONL the book was built from) every first missing
move is classified: `rebuild_recoverable` when the eval record of its position
already holds that move (a rebuild with wider top-k / cutoff brings it back)
and `needs_eval` when the engine never returned it (a new MultiPV evaluation
of that position is needed).

Exit status: 0 when every line of the suite is covered (or no more than
`--max-missing` lines are missing), 1 otherwise. Needs python-chess.
"""

import argparse
import json
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)

try:
    import chess
    import chess.polyglot
except ImportError:  # pragma: no cover - environment check
    sys.exit("check_classical_coverage: needs python-chess (pip install chess)")

import audit_book as audit  # noqa: E402

SUITE = os.path.join(os.path.dirname(HERE), "fixtures", "classical_lines.tsv")
SCHEMA = "polywdl.classical_coverage.v1"
ENTRY = struct.Struct(">QHHI")


def load_suite(path=SUITE):
    """Suite rows: {family, moves (SAN list), focus}."""
    rows = []
    with open(path, encoding="utf-8") as f:
        for line in f:
            if not line.strip() or line.startswith("#"):
                continue
            parts = line.rstrip("\n").split("\t")
            if len(parts) < 2:
                continue
            sans = [t for t in parts[1].replace(".", " ").split() if not t.isdigit()]
            rows.append({"family": parts[0], "sans": sans,
                         "focus": parts[2].strip() if len(parts) > 2 else "-"})
    return rows


def read_book(path):
    """{Polyglot key: [(raw move, weight), ...]} from a .bin book."""
    with open(path, "rb") as f:
        data = f.read()
    by_key = {}
    for key, mv, weight, learn in ENTRY.iter_unpack(data[: len(data) - len(data) % 16]):
        by_key.setdefault(key, []).append((mv, weight))
    return by_key


def walk(sans):
    """[(board before the move, SAN, uci)] for every move of the line."""
    out, board = [], chess.Board()
    for san in sans:
        move = board.parse_san(san)
        out.append((board.copy(stack=False), san, move.uci()))
        board.push(move)
    return out


def focus_index(focus, steps):
    """Index of the focus move in `steps`, or None when it is not that move."""
    if "..." in focus:
        number, san = focus.split("...", 1)
        index = 2 * (int(number) - 1) + 1
    else:
        number, san = focus.split(".", 1)
        index = 2 * (int(number) - 1)
    if index >= len(steps) or steps[index][1] != san:
        return None
    return index


def check_line(by_key, row, evals=None):
    """Coverage of one suite line plus its focus move."""
    steps = walk(row["sans"])
    covered, first_missing = 0, None
    for index, (board, san, uci) in enumerate(steps):
        group = by_key.get(chess.polyglot.zobrist_hash(board), [])
        available = {audit.raw_to_uci(raw) for raw, _ in group}
        if uci in available:
            covered += 1
            continue
        kind = "position_absent" if not group else "move_missing"
        if evals is not None:
            key = chess.polyglot.zobrist_hash(board)
            kind += ":rebuild_recoverable" if uci in evals.get(key, set()) else ":needs_eval"
        first_missing = {"ply": index + 1, "san": san, "uci": uci, "kind": kind,
                         "book_moves": len(group)}
        break
    focus_ok, focus_move = None, None
    if row["focus"] != "-":
        index = focus_index(row["focus"], steps)
        if index is None:
            raise ValueError(f"{row['family']}: focus {row['focus']} is not that move")
        board, san, uci = steps[index]
        group = by_key.get(chess.polyglot.zobrist_hash(board), [])
        focus_ok = uci in {audit.raw_to_uci(raw) for raw, _ in group}
        focus_move = {"ply": index + 1, "san": san, "uci": uci}
    return {
        "family": row["family"], "line": " ".join(row["sans"]), "plies": len(steps),
        "covered": covered, "full": covered == len(steps),
        "focus": row["focus"], "focus_ok": focus_ok, "focus_move": focus_move,
        "first_missing": first_missing,
    }


def load_evals(path):
    """{Polyglot key: {first move uci of every PV line of every block}}."""
    evals = {}
    with open(path, encoding="utf-8") as f:
        for line in f:
            if not line.strip():
                continue
            try:
                rec = json.loads(line)
                key = chess.polyglot.zobrist_hash(chess.Board(rec["fen"]))
            except (ValueError, KeyError):
                continue
            moves = evals.setdefault(key, set())
            for block in rec.get("evals", []):
                for pv in block.get("pvs", []):
                    first = pv.get("line", "").split(" ")[0]
                    if first:
                        moves.add(first)
    return evals


def summarize(rows, evals_used):
    missing = [r for r in rows if not r["full"]]
    kinds = [r["first_missing"]["kind"] for r in missing if r["first_missing"]]
    focus = [r for r in rows if r["focus_ok"] is not None]
    summary = {
        "schema": SCHEMA, "lines": len(rows), "full": len(rows) - len(missing),
        "partial": sum(1 for r in rows if 0 < r["covered"] < r["plies"]),
        "empty": sum(1 for r in rows if r["covered"] == 0),
        "focus_checked": len(focus),
        "focus_ok": sum(1 for r in focus if r["focus_ok"]),
        "evals_used": evals_used,
        "first_missing_kinds": {
            "position_absent": sum(1 for k in kinds if k.startswith("position_absent")),
            "move_missing": sum(1 for k in kinds if k.startswith("move_missing")),
            "rebuild_recoverable": sum(1 for k in kinds if k.endswith("rebuild_recoverable")),
            "needs_eval": sum(1 for k in kinds if k.endswith("needs_eval")),
        },
        "missing": [
            {"family": r["family"], "covered": r["covered"], "plies": r["plies"],
             "focus": r["focus"], "focus_ok": r["focus_ok"],
             "first_missing": r["first_missing"]}
            for r in missing
        ],
    }
    return summary


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("book", help="Polyglot .bin to check")
    ap.add_argument("--suite", default=SUITE, help="coverage suite TSV")
    ap.add_argument("--evals", default=None,
                    help="eval JSONL the book came from: classify each miss as rebuild or new eval")
    ap.add_argument("--max-missing", type=int, default=0,
                    help="missing lines allowed before exit 1 (default 0)")
    ap.add_argument("--json", default=None, help="write the JSON report here")
    args = ap.parse_args(argv)
    if args.max_missing < 0:
        ap.error("--max-missing must be >= 0")
    by_key = read_book(args.book)
    evals = load_evals(args.evals) if args.evals else None
    suite = load_suite(args.suite)
    rows = [check_line(by_key, row, evals) for row in suite]
    for r in rows:
        miss = r["first_missing"]
        focus = "-" if r["focus_ok"] is None else ("ok" if r["focus_ok"] else "MISSING")
        tail = "" if miss is None else f"  first missing ply {miss['ply']} {miss['san']} ({miss['kind']})"
        print(f"{r['family']:<22} {r['covered']:>2}/{r['plies']:<2} focus {r['focus']:<8} {focus:<7}{tail}")
    summary = summarize(rows, bool(evals))
    print(f"coverage: lines={summary['lines']} full={summary['full']} partial={summary['partial']} "
          f"empty={summary['empty']} focus_ok={summary['focus_ok']}/{summary['focus_checked']} "
          f"missing={len(summary['missing'])} kinds={json.dumps(summary['first_missing_kinds'])}")
    if args.json:
        with open(args.json, "w", encoding="utf-8") as f:
            json.dump({"book": args.book, **summary}, f, indent=1)
            f.write("\n")
    return 0 if len(summary["missing"]) <= args.max_missing else 1


if __name__ == "__main__":
    sys.exit(main())
