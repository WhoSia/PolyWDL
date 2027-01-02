#!/usr/bin/env python3
"""Local Syzygy tables -> Polyglot .bin: the engine's exact root move per position, weight 65000.

The size plan prints first. A full 5-piece (or larger) set is refused unless
--allow-huge. Output above --max-shard-mb is split into several sorted .bin files.
The probe is an external UCI engine (Stockfish with SyzygyPath), called as a process.
"""

import argparse
import os
import sys
from itertools import islice

from syz_bin import entries_from, shards, write_shards
from syz_enumerate import positions
from syz_plan import GUARD_BYTES, SHARD_DEFAULT_MB, missing_files, plan, signatures_in
from syz_probe import UciProbe


def main(argv=None):
    p = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    p.add_argument("--syzygy", required=True, help="directory with .rtbw/.rtbz files")
    p.add_argument("--pieces", type=int, help="every signature in --syzygy with this piece count")
    p.add_argument("--material", help="comma list of signatures, e.g. KPvK,KRvK")
    p.add_argument("--max-shard-mb", type=int, default=SHARD_DEFAULT_MB)
    p.add_argument("--allow-huge", action="store_true", help="permit 5+ piece enumeration")
    p.add_argument("--max-positions", type=int, help="stop after this many positions per signature")
    p.add_argument("--engine", default="stockfish", help="UCI engine with SyzygyPath support")
    p.add_argument("--out-dir", default=os.path.join("data", "syzygy_book"))
    p.add_argument("--estimate-only", action="store_true", help="print the size plan and exit")
    args = p.parse_args(argv)
    if args.max_shard_mb < 1:
        p.error("--max-shard-mb must be at least 1")
    if args.material:
        sigs = [s.strip() for s in args.material.split(",") if s.strip()]
    elif args.pieces:
        sigs = signatures_in(args.syzygy, args.pieces)
    else:
        p.error("give --material or --pieces")
    if not sigs:
        p.error("no signatures selected")
    missing = [m for s in sigs for m in missing_files(args.syzygy, s)]
    if missing:
        print("missing tables: " + ", ".join(missing), file=sys.stderr)
        return 1
    try:
        sizes = plan(sigs, args.max_shard_mb, args.allow_huge)
    except ValueError as e:
        print(f"refused: {e}", file=sys.stderr)
        return 1
    for s in sizes:
        print(f"{s['sig']}: entries <= {s['entries_bound']}, bytes <= {s['bytes_bound']}, "
              f"shards {s['shards']}")
    total = sum(s["bytes_bound"] for s in sizes)
    print(f"total bytes <= {total}")
    if total > GUARD_BYTES:
        print(f"warning: over 2 GiB; writing shards of <= {args.max_shard_mb} MB", file=sys.stderr)
    if args.estimate_only:
        return 0
    os.makedirs(args.out_dir, exist_ok=True)
    probe = UciProbe([args.engine], args.syzygy)
    try:
        for s in sizes:
            boards = positions(s["sig"])
            if args.max_positions:
                boards = islice(boards, args.max_positions)
            groups = shards(entries_from(boards, probe), args.max_shard_mb * 1024 * 1024)
            for path, nbytes in write_shards(args.out_dir, s["sig"], groups):
                print(f"{path} {nbytes} bytes")
    finally:
        probe.close()
    return 0


if __name__ == "__main__":
    sys.exit(main())
