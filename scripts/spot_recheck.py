#!/usr/bin/env python3
"""Re-evaluate the positions drawn by `polywdl spot-check plan`.

Uses the submission's hash size, one thread and a fresh game per position, so
the same binary must reproduce the submitted values exactly.
"""

import argparse
import json
import os
import sys

import chess.engine

import grid_common as grid
from shard_record import evaluate_task


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("tasks", help="file written by spot-check plan -o")
    ap.add_argument("--root", default=".")
    ap.add_argument("--shard", required=True)
    ap.add_argument("--engine", required=True)
    ap.add_argument("--contributor", required=True, help="your own handle")
    ap.add_argument("--run", action="store_true", help="start the engine")
    args = ap.parse_args(argv)
    manifest = grid.read_json(grid.manifest_path(args.root))
    checks = os.path.join(args.root, "grid", "spot_checks")
    header = grid.read_json(os.path.join(checks, args.shard + ".json"))
    submitted = grid.read_jsonl(
        os.path.join(args.root, "grid", "submissions", os.path.basename(header["submission"])))
    tasks = grid.read_jsonl(args.tasks)
    path = os.path.abspath(args.engine)
    sha = grid.sha256_file(path)
    pin, params = manifest["engine"], manifest["params"]
    if sha not in grid.pins(pin):
        raise SystemExit("engine binary is not pinned")
    if sha != submitted[0]["engine_sha256"]:
        print("warning: another binary than the submitter's: inconclusive", file=sys.stderr)
    if not args.run:
        print(f"dry run: {len(tasks)} positions; add --run")
        return 0
    engine = chess.engine.SimpleEngine.popen_uci([path], setpgrp=True)
    try:
        if engine.id.get("name") != pin["name"]:
            raise SystemExit("engine name differs from the pin")
        hash_mb = submitted[0]["hash_mb"]
        wanted = {"Threads": 1, "Hash": hash_mb, "UCI_ShowWDL": True}
        engine.configure({k: v for k, v in wanted.items() if k in engine.options})
        identity = {"engine_name": pin["name"], "engine_version": pin["version"],
                    "engine_sha256": sha, "threads": 1, "hash_mb": hash_mb,
                    "contributor": args.contributor}
        limit = chess.engine.Limit(depth=params["depth"])
        records = [evaluate_task(engine, t, args.shard, params, identity, limit)
                   for t in tasks]
    finally:
        engine.close()
    target = os.path.join(checks, args.shard + ".jsonl")
    with open(target, "x", encoding="utf-8", newline="\n") as out:
        out.writelines(json.dumps(r, separators=(",", ":")) + "\n" for r in records)
    print(f"re-evaluated {len(records)} positions: {target}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
