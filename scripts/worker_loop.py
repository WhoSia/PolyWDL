"""Engine loop of the worker: claim, compute, checkpoint, submit locally."""

import json
import os
import time

import chess.engine

import grid_common as grid
from shard_record import evaluate_task


def checkpoint_keys(path):
    """Keys done so far; a torn last line is cut off."""
    if not os.path.exists(path):
        return set()
    with open(path, "rb+") as f:
        data = f.read()
        f.truncate(data.rfind(b"\n") + 1)
    return {record["key"] for record in grid.read_jsonl(path)}


def claim(root, shard_id, who):
    if grid.claimant(root, shard_id, grid.now()) == who:
        return
    path = os.path.join(root, "grid", "claims", f"{shard_id}.{who}.json")
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "w", encoding="utf-8", newline="\n") as f:
        stamp = grid.now().isoformat(timespec="seconds")
        json.dump({"shard_id": shard_id, "contributor": who, "claimed_at": stamp}, f)
        f.write("\n")


def run(args, manifest, shards, path, stop):
    deadline = time.monotonic() + args.max_minutes * 60
    pin, params = manifest["engine"], manifest["params"]
    # Own process group, so Ctrl+C reaches this script and not the engine.
    engine = chess.engine.SimpleEngine.popen_uci([path, *args.engine_arg], setpgrp=True)
    try:
        if engine.id.get("name") != pin["name"]:
            raise SystemExit(f"engine calls itself {engine.id.get('name')!r}, not {pin['name']!r}")
        wanted = {"Threads": args.threads, "Hash": args.hash, "UCI_ShowWDL": True}
        engine.configure({k: v for k, v in wanted.items() if k in engine.options})
        identity = {"engine_name": pin["name"], "engine_version": pin["version"],
                    "engine_sha256": grid.sha256_file(path), "threads": args.threads,
                    "hash_mb": args.hash, "contributor": args.contributor}
        for shard in shards:
            name = f"{shard['id']}.{args.contributor}.jsonl"
            work = os.path.join(args.root, "grid", "work", name)
            os.makedirs(os.path.dirname(work), exist_ok=True)
            claim(args.root, shard["id"], args.contributor)
            done = checkpoint_keys(work)
            with open(work, "a", encoding="utf-8", newline="\n") as out:
                for task in grid.read_jsonl(grid.task_path(args.root, shard)):
                    if task["key"] in done:
                        continue
                    if stop or time.monotonic() >= deadline:
                        print(f"paused; checkpoint kept in {work}")
                        return 0
                    record = evaluate_task(engine, task, shard["id"], params, identity,
                                           chess.engine.Limit(depth=params["depth"]))
                    out.write(json.dumps(record, separators=(",", ":")) + "\n")
                    out.flush()
            target = os.path.join(args.root, "grid", "submissions", name)
            os.makedirs(os.path.dirname(target), exist_ok=True)
            os.replace(work, target)
            print(f"ready for a pull request: {target}")
        return 0
    finally:
        engine.close()
