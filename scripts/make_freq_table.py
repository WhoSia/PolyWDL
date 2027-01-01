#!/usr/bin/env python3
"""Build a `polywdl.freq.v1` frequency table for `plan-doe --mode freq-novelty`.

Sources (standard library only; python-chess optional for `fen` rows):
  --book BOOK.bin   a frequency-scale Polyglot book such as Lucas Chess
                    GMopenings.bin: total = sum of the position's weights
  --explorer FILE   JSONL of Lichess Opening Explorer responses; each line
                    has "key" (hex) or "fen" and "moves": [{"uci", "white",
                    "draws", "black"}] (a plain {"key","total","moves":{...}}
                    row is passed through)

Output line: {"key":"463b96181691fc9c","total":12345,"moves":{"e2e4":5400}}.
Use only frequency-scale counts: a PolyWDL WDL book stores evaluation
probabilities, not game counts, and is not a frequency source.

Usage: python3 scripts/make_freq_table.py (--book BOOK.bin | --explorer E.jsonl) -o OUT.jsonl
"""

import argparse
import json
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import audit_book as audit  # noqa: E402


def rows_from_book(path):
    """One freq row per book key: total = sum of weights, moves = weight per UCI."""
    _, entries = audit.load_entries(path)
    by_key = {}
    for key, raw, weight, _learn in entries:
        if weight > 0:
            moves = by_key.setdefault(key, {})
            moves[audit.raw_to_uci(raw)] = moves.get(audit.raw_to_uci(raw), 0) + weight
    for key in sorted(by_key):
        moves = by_key[key]
        yield {"key": f"{key:016x}", "total": sum(moves.values()), "moves": moves}


def _hash_fen(fen):
    try:
        import chess
        import chess.polyglot
    except ImportError:  # pragma: no cover - depends on the host
        raise SystemExit("a 'fen' row needs python-chess: pip install chess, or give 'key'")
    return chess.polyglot.zobrist_hash(chess.Board(fen))


def _explorer_row(row):
    """Lichess explorer response (or our own row) -> freq row, or None."""
    key = row.get("key")
    if not key:
        if not row.get("fen"):
            return None
        key = f"{_hash_fen(row['fen']):016x}"
    if isinstance(row.get("moves"), dict):
        moves = {u: int(n) for u, n in row["moves"].items() if int(n) > 0}
    else:
        moves = {}
        for m in row.get("moves", []):
            n = m.get("total")
            if n is None:
                n = m.get("white", 0) + m.get("draws", 0) + m.get("black", 0)
            if m.get("uci") and n and n > 0:
                moves[m["uci"]] = moves.get(m["uci"], 0) + int(n)
    total = row.get("total")
    if total is None:
        total = sum(moves.values()) or (
            row.get("white", 0) + row.get("draws", 0) + row.get("black", 0)
        )
    if not total:
        return None
    return {"key": key, "total": int(total), "moves": moves}


def rows_from_explorer(path):
    with open(path, encoding="utf-8") as f:
        for line in f:
            line = line.strip()
            if not line:
                continue
            try:
                row = _explorer_row(json.loads(line))
            except json.JSONDecodeError:
                continue
            if row:
                yield row


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    src = ap.add_mutually_exclusive_group(required=True)
    src.add_argument("--book", help="frequency-scale Polyglot .bin book")
    src.add_argument("--explorer", help="Lichess Opening Explorer JSONL cache")
    ap.add_argument("-o", "--out", required=True, help="freq JSONL to write")
    args = ap.parse_args(argv)
    rows = rows_from_book(args.book) if args.book else rows_from_explorer(args.explorer)
    seen = set()
    n = 0
    with open(args.out, "w", encoding="utf-8") as out:
        for row in rows:
            key = row["key"].lower().removeprefix("0x").zfill(16)
            if key in seen:
                continue
            seen.add(key)
            moves = {u: int(v) for u, v in sorted(row.get("moves", {}).items()) if int(v) > 0}
            out.write(json.dumps({"key": key, "total": int(row["total"]), "moves": moves},
                                 separators=(",", ":")) + "\n")
            n += 1
    print(f"freq: {n} positions -> {args.out}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
