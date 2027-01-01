#!/usr/bin/env python3
"""Verify a frontier status JSON against its Polyglot `.bin`.

A status file (e.g. `data/server_deep50_status.json`) records what one wave
uploaded: `bin_bytes`, `bin_sha256`, `positions`, `entries` and `max_depth`.
This recomputes the first four straight from the book file and reports any
mismatch: bytes, SHA-256, distinct keys (positions), and 16-byte entries.
It also flags a file whose size is not a multiple of 16 or whose keys are not
ascending (a corrupt or unsorted book). Standard library only; it does not
walk reachability (use `scripts/audit_book.py --strict` for that).

Usage: python3 scripts/verify_status.py STATUS.json BOOK.bin [--json OUT.json]
"""

import argparse
import hashlib
import json
import sys

import struct

ENTRY = struct.Struct(">QHHI")
FIELDS = (("bin_bytes", "bytes"), ("bin_sha256", "sha256"),
          ("positions", "positions"), ("entries", "entries"))


def read_status(path):
    """Status JSON; a UTF-8 BOM (PowerShell `Set-Content -Encoding UTF8`) is fine."""
    with open(path, encoding="utf-8-sig") as f:
        return json.load(f)


def inspect_book(path):
    with open(path, "rb") as f:
        data = f.read()
    if len(data) % ENTRY.size:
        raise ValueError(f"size {len(data)} is not a multiple of 16")
    positions, prev, ordered = 0, None, True
    for key, _move, _weight, _learn in ENTRY.iter_unpack(data):
        if key != prev:
            positions += 1
            if prev is not None and key < prev:
                ordered = False
            prev = key
    return {"bytes": len(data), "entries": len(data) // ENTRY.size,
            "positions": positions, "key_order": ordered,
            "sha256": hashlib.sha256(data).hexdigest()}


def compare(status, book):
    problems = []
    for status_key, book_key in FIELDS:
        want, have = status.get(status_key), book[book_key]
        if want is None:
            problems.append(f"missing {status_key} in status")
        elif str(want).lower() != str(have).lower():
            problems.append(f"{status_key}: status={want} book={have}")
    if not book["key_order"]:
        problems.append("keys are not ascending")
    return problems


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("status", help="status JSON, e.g. data/server_deep50_status.json")
    ap.add_argument("book", help="Polyglot .bin the status describes")
    ap.add_argument("--json", dest="json_out", help="write the report as JSON")
    args = ap.parse_args(argv)
    status = read_status(args.status)
    book = inspect_book(args.book)
    problems = compare(status, book)
    report = {"status": args.status, "book": args.book, "ok": not problems,
              "problems": problems, "book_facts": book}
    if args.json_out:
        with open(args.json_out, "w", encoding="utf-8", newline="\n") as f:
            json.dump(report, f, indent=1)
            f.write("\n")
    if problems:
        for p in problems:
            print(f"problem: {p}")
        print(f"verify-status: FAIL ({len(problems)} problems) {args.book}")
        return 1
    print(f"verify-status: OK bytes={book['bytes']} entries={book['entries']} "
          f"positions={book['positions']} sha256={book['sha256']} {args.book}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
