#!/usr/bin/env python3
"""Stream lichess_db_eval.jsonl(.zst) and keep only the target positions.

The dump is about 22.6 GB compressed. It is read as a stream and never written
out in full. Each target FEN (first four fields) is matched against the dump.
Of a position's `evals`, the entry with the greatest `depth` is kept, not the first.
Output lines are labelled `sf_ver: lichess_cloud_mixed`.
"""

import argparse
import contextlib
import io
import json
import sys

from uci_records import board_from_fen

SF_VER = "lichess_cloud_mixed"


def key_fen(fen):
    """First four FEN fields: the match key for board positions."""
    return " ".join(fen.split()[:4])


def target_key(fen):
    """Canonical FEN of a 4/6-field target (python-chess castling and en-passant order)."""
    return key_fen(board_from_fen(fen).fen())


def best_eval(evals):
    """Deepest entry that has PVs; ties go to the earlier entry."""
    usable = [e for e in evals if e.get("pvs")]
    if not usable:
        return None
    return max(usable, key=lambda e: e.get("depth", 0))


def open_dump(stack, path):
    """Text stream over the dump, closed when `stack` exits. .zst is decoded on the fly."""
    if path.endswith(".zst"):
        import zstandard  # only needed for the compressed dump

        raw = stack.enter_context(open(path, "rb"))
        reader = zstandard.ZstdDecompressor(max_window_size=2**31).stream_reader(raw)
        return stack.enter_context(io.TextIOWrapper(reader, encoding="utf-8"))
    return stack.enter_context(open(path, encoding="utf-8"))


def filter_lines(lines, targets):
    """Yield one record per target position found in `lines`."""
    seen = set()
    for line in lines:
        if not line.strip():
            continue
        row = json.loads(line)
        key = key_fen(row["fen"])
        if key not in targets or key in seen:
            continue
        block = best_eval(row.get("evals", []))
        if block is None:
            continue
        seen.add(key)
        yield {"fen": key, "evals": [block], "sf_ver": SF_VER, "source": "lichess_db_eval"}


def main(argv=None):
    p = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    p.add_argument("dump", help="lichess_db_eval.jsonl or .jsonl.zst")
    p.add_argument("--fen-file", required=True, help="target FENs, one per line")
    p.add_argument("-o", "--out", required=True)
    args = p.parse_args(argv)
    with open(args.fen_file) as f:
        targets = {target_key(line.strip()) for line in f if line.strip()}
    found = 0
    with contextlib.ExitStack() as stack:
        lines = open_dump(stack, args.dump)
        out = stack.enter_context(open(args.out, "w"))
        for record in filter_lines(lines, targets):
            out.write(json.dumps(record) + "\n")
            found += 1
    print(f"matched {found} of {len(targets)} positions -> {args.out}", file=sys.stderr)
    return 0


if __name__ == "__main__":
    sys.exit(main())
