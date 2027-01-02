#!/usr/bin/env python3
"""Single-move endgame book from the Lichess tablebase (at most 7 pieces).

For each position of at most 7 pieces (kings included) the tablebase gives one
optimal move (see seed_opening_candidates.tablebase_best). That move is written
as one entry with weight 65000 (100 %). Output: JSONL and/or a Polyglot .bin.
Answers are cached by FEN, and 429/5xx responses back off (fetch_lichess_cloud_eval).
Encoding lives in tb7_encoding.py, the lookup in tb7_source.py.
"""

import argparse
import json
import os
import sys

from seed_opening_candidates import TB_MAX_PIECES
from tb7_encoding import WEIGHT, check_entries, polyglot_move, write_bin  # noqa: F401
from tb7_source import build, json_fetch, positions_from  # noqa: F401


def main(argv=None):
    p = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    p.add_argument("positions", help="FEN per line, or JSONL with a fen field")
    p.add_argument("--cache", default="data/tb7_cache.json")
    p.add_argument("--out-jsonl")
    p.add_argument("--out-bin")
    p.add_argument("--min-pieces", type=int, default=2,
                   help=f"skip positions with fewer pieces (default 2, at most {TB_MAX_PIECES})")
    p.add_argument("--max-positions", type=int, default=None,
                   help="stop after this many new tablebase lookups (cache hits are free)")
    args = p.parse_args(argv)
    if not 2 <= args.min_pieces <= TB_MAX_PIECES:
        p.error(f"--min-pieces must be between 2 and {TB_MAX_PIECES}")
    if args.max_positions is not None and args.max_positions < 0:
        p.error("--max-positions must be 0 or more")
    cache = {}
    if os.path.exists(args.cache):
        with open(args.cache) as f:
            cache = json.load(f)
    entries, skipped = build(positions_from(args.positions), cache, json_fetch,
                             min_pieces=args.min_pieces, max_positions=args.max_positions)
    check_entries(entries)
    os.makedirs(os.path.dirname(os.path.abspath(args.cache)), exist_ok=True)
    with open(args.cache, "w") as f:
        json.dump(cache, f)
    if args.out_jsonl:
        with open(args.out_jsonl, "w") as f:
            for e in entries:
                f.write(json.dumps({"key": f"{e['key']:016x}", "fen": e["fen"],
                                    "moves": [{"uci": e["uci"], "weight": WEIGHT}]}) + "\n")
    if args.out_bin:
        write_bin(args.out_bin, entries)
    print(f"entries {len(entries)}, skipped {skipped}", file=sys.stderr)
    return 0


if __name__ == "__main__":
    sys.exit(main())
