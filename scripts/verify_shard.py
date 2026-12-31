#!/usr/bin/env python3
"""Verify a shard submission; with --receipt, record it as verified.

A submission is complete (every task position once), pinned_sf only, and by
default from one engine version. Exit status 1 on any problem.
"""

import argparse
import json
import os
import sys

import grid_common as grid
from shard_checks import check_engine, check_position


def verify(root, path, strict=True):
    """`(shard_id, record count, problems)`."""
    manifest = grid.read_json(grid.manifest_path(root))
    shard_id, _, rest = os.path.basename(path).partition(".")
    who = rest.split(".")[0]
    shard = next((s for s in manifest["shards"] if s["id"] == shard_id), None)
    if shard is None:
        return shard_id, 0, [f"unknown shard {shard_id}"]
    if grid.sha256_file(grid.task_path(root, shard)) != shard["sha256"]:
        return shard_id, 0, ["task file does not match the manifest hash"]
    tasks = {t["key"]: t["fen"] for t in grid.read_jsonl(grid.task_path(root, shard))}
    try:
        records = grid.read_jsonl(path)
    except ValueError as err:
        return shard_id, 0, [f"not JSONL: {err}"]
    problems, seen = [], set()
    for number, record in enumerate(records, 1):
        errors = check_position(record)
        if not errors:
            errors = check_engine(record, manifest["engine"], manifest["params"], strict)
            if record["shard_id"] != shard_id or tasks.get(record["key"]) != record["fen"]:
                errors.append("position is not a task of this shard")
            if record["contributor"] != who:
                errors.append("contributor differs from the file name")
            if record["key"] in seen:
                errors.append("duplicate position")
            seen.add(record["key"])
        problems += [f"line {number}: {e}" for e in errors]
    if set(tasks) - seen:
        problems.append(f"{len(set(tasks) - seen)} task positions missing")
    return shard_id, len(records), problems


def write_receipt(root, shard_id, path, count, strict):
    target = os.path.join(root, "grid", "verified", shard_id + ".json")
    os.makedirs(os.path.dirname(target), exist_ok=True)
    receipt = {"shard_id": shard_id, "submission": os.path.basename(path), "records": count,
               "sha256": grid.sha256_file(path), "strict_engine": strict,
               "manifest_sha256": grid.sha256_file(grid.manifest_path(root)),
               "verified_at": grid.now().isoformat(timespec="seconds")}
    with open(target, "w", encoding="utf-8", newline="\n") as f:
        json.dump(receipt, f, indent=1)
        f.write("\n")


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("submission")
    ap.add_argument("--root", default=".")
    ap.add_argument("--strict-engine", action=argparse.BooleanOptionalAction, default=True)
    ap.add_argument("--receipt", action="store_true")
    args = ap.parse_args(argv)
    shard_id, count, problems = verify(args.root, args.submission, args.strict_engine)
    for problem in problems[:50]:
        print(problem, file=sys.stderr)
    if args.receipt and not problems:
        if not args.strict_engine:
            raise SystemExit("--receipt needs --strict-engine")
        write_receipt(args.root, shard_id, args.submission, count, True)
    print(f"{shard_id}: records={count} problems={len(problems)}")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
