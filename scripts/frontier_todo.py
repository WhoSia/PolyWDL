#!/usr/bin/env python3
"""Turn `plan-doe --tasks` frontier rows into stockfish_todo rows.

`plan-doe --tasks` writes {key, fen, ply, r_dag, priority} in plan priority
order; run_stockfish_todo.py also needs `multipv` and `min_depth` on every
row. Rows keep that order. A task at `ply >= max_ply` can add no book entry,
so --max-ply drops it (the same boundary rule as v0.9.4). Standard library only.
"""

import argparse
import json
import sys


def convert(rows, multipv, min_depth, max_ply=None):
    todo = []
    for row in rows:
        if max_ply is not None and row["ply"] >= max_ply:
            continue
        todo.append({
            "key": row["key"], "fen": row["fen"], "ply": row["ply"],
            "multipv": multipv, "min_depth": min_depth,
            "r_dag": row.get("r_dag"), "priority": row.get("priority"),
        })
    return todo


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("tasks", help="task JSONL from plan-doe --tasks")
    ap.add_argument("-o", "--out", required=True, help="todo JSONL to write")
    ap.add_argument("--multipv", type=int, default=5)
    ap.add_argument("--min-depth", type=int, default=14)
    ap.add_argument("--max-ply", type=int, default=None, help="drop tasks at ply >= N")
    ap.add_argument("--limit", type=int, default=0, help="first N tasks; 0 = all")
    args = ap.parse_args(argv)
    if args.multipv < 1 or args.min_depth < 0 or args.limit < 0:
        ap.error("multipv must be >= 1; min_depth and limit must be >= 0")
    with open(args.tasks, encoding="utf-8") as f:
        rows = [json.loads(line) for line in f if line.strip()]
    todo = convert(rows, args.multipv, args.min_depth, args.max_ply)
    if args.limit:
        todo = todo[: args.limit]
    with open(args.out, "w", encoding="utf-8", newline="\n") as f:
        for row in todo:
            f.write(json.dumps(row, separators=(",", ":")) + "\n")
    print(f"frontier_todo: tasks={len(rows)} todo={len(todo)} multipv={args.multipv} "
          f"min_depth={args.min_depth} -> {args.out}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
