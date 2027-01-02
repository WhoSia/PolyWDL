#!/usr/bin/env python3
"""adaptive-v2 depth policy: deeper on contested positions, cheaper on forced ones.

Pure policy with no engine calls. Inputs per position: centipawn scores of the
legal candidate moves, best first, and optionally the Masters game counts per move.
Reference policy only. Scheduling uses the Rust `plan-adaptive` command (adaptive-v1,
VOI depth ladder, `profiles/adaptive_profiles.json`); this file is not called by it.
"""

import argparse
import json
import sys

GAP_CP = 25          # candidates this close to the best count as contested
FORCED_CP = 150      # a best move this far ahead is a forced (one-way) position
CONTESTED = (18, 22)  # depth range for contested positions


def plan_depth(cps, masters=None, base=16, lower_forced=False):
    """`(depth, reason)` for one position. `cps` are best-first candidate scores."""
    if len(cps) == 1:
        return (base - 4, "forced") if lower_forced else (base, "forced-base")
    close = sum(1 for cp in cps if cps[0] - cp <= GAP_CP)
    popular = 0
    if masters:
        total = sum(masters.values())
        popular = sum(1 for n in masters.values() if total and n * 4 >= total)
    if close >= 2 or popular >= 2:
        n = max(close, popular)
        return (CONTESTED[0] if n == 2 else CONTESTED[1]), "contested"
    if cps[0] - cps[1] >= FORCED_CP:
        return (base - 4, "forced") if lower_forced else (base, "forced-base")
    return base, "base"


def main(argv=None):
    p = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    p.add_argument("positions", help="JSONL with key, cps (best first), optional masters")
    p.add_argument("-o", "--out", required=True)
    p.add_argument("--base", type=int, default=16)
    p.add_argument("--lower-forced", action="store_true")
    args = p.parse_args(argv)
    with open(args.positions) as src, open(args.out, "w") as out:
        for line in src:
            if not line.strip():
                continue
            row = json.loads(line)
            depth, reason = plan_depth(row["cps"], row.get("masters"), args.base, args.lower_forced)
            out.write(json.dumps({"key": row["key"], "depth": depth, "reason": reason}) + "\n")
    return 0


if __name__ == "__main__":
    sys.exit(main())
