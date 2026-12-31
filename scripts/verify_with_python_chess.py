#!/usr/bin/env python3
"""Cross-check PolyWDL against python-chess.

1. Zobrist vectors: every FEN in fixtures/zobrist_vectors.tsv is hashed with
   chess.polyglot.zobrist_hash and compared with `polywdl hash --fen`.
2. With --book: the book is opened with chess.polyglot.open_reader, every
   entry is compared with a direct struct read of the file, and the starting
   position entries are decoded through python-chess.

Requires: pip install chess

Usage:
    python3 scripts/verify_with_python_chess.py [--polywdl BIN] [--book BOOK.bin]
"""

import argparse
import os
import struct
import subprocess
import sys

try:
    import chess
    import chess.polyglot
except ImportError:
    sys.exit("python-chess is required: pip install chess")

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
VECTORS = os.path.join(ROOT, "fixtures", "zobrist_vectors.tsv")
START_KEY = 0x463B96181691FC9C
ENTRY = struct.Struct(">QHHI")


def polywdl_cmd(prefix, *args):
    if prefix:
        return list(prefix) + list(args)
    return [
        "cargo",
        "run",
        "--quiet",
        "--manifest-path",
        os.path.join(ROOT, "Cargo.toml"),
        "--",
    ] + list(args)


def check_vectors(prefix):
    total = ok = 0
    with open(VECTORS, encoding="utf-8") as f:
        for line in f:
            line = line.rstrip("\n")
            if not line or line.startswith("#"):
                continue
            fen, key_hex, label = line.split("\t")
            total += 1
            expected = chess.polyglot.zobrist_hash(chess.Board(fen))
            if expected != int(key_hex, 16):
                print(f"FIXTURE STALE: {label}: python-chess={expected:#018x} file={key_hex}")
                continue
            out = subprocess.run(
                polywdl_cmd(prefix, "hash", "--fen", fen),
                capture_output=True,
                text=True,
                check=True,
            )
            got = int(out.stdout.strip(), 16)
            if got == expected:
                ok += 1
            else:
                print(f"MISMATCH {label}: polywdl={got:#018x} python-chess={expected:#018x}")
    print(f"zobrist vectors: {ok}/{total} match")
    return ok == total and total >= 20


def check_book(book_path, prefix):
    with open(book_path, "rb") as f:
        data = f.read()
    if len(data) % ENTRY.size != 0:
        print(f"bad book length: {len(data)}")
        return False
    raw = list(ENTRY.iter_unpack(data))
    with chess.polyglot.open_reader(book_path) as reader:
        entries = list(reader)
        if len(entries) != len(raw):
            print(f"entry count mismatch: python-chess={len(entries)} file={len(raw)}")
            return False
        mismatches = 0
        for (key, move, weight, learn), py in zip(raw, entries):
            if (py.key, py.raw_move, py.weight, py.learn) != (key, move, weight, learn):
                mismatches += 1
        if mismatches:
            print(f"entry mismatches: {mismatches}")
            return False
        board = chess.Board()
        root = list(reader.find_all(board))
        root_raw = [(m, w) for k, m, w, _ in raw if k == START_KEY]
        if [(e.raw_move, e.weight) for e in root] != root_raw:
            print("starting position entries differ from python-chess reader")
            return False
        total = sum(w for _, w in root_raw)
        print(
            f"python-chess reader: {len(entries)} entries match; "
            f"root sum={total}, moves="
            + ", ".join(f"{board.san(e.move)}({e.weight})" for e in root)
        )
        # polywdl stats must agree on the entry count.
        out = subprocess.run(
            polywdl_cmd(prefix, "stats", book_path), capture_output=True, text=True, check=True
        )
        if f"entries: {len(raw)}" not in out.stdout:
            print("polywdl stats entry count differs")
            return False
    return True


def main(argv=None):
    ap = argparse.ArgumentParser(description="Cross-check PolyWDL against python-chess.")
    ap.add_argument("--polywdl", help="path to the polywdl binary (default: cargo run --quiet --)")
    ap.add_argument("--book", help="optional book.bin to verify via python-chess")
    args = ap.parse_args(argv)
    prefix = [args.polywdl] if args.polywdl else None

    ok = check_vectors(prefix)
    if args.book:
        ok = check_book(args.book, prefix) and ok
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
