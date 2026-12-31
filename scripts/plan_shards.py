#!/usr/bin/env python3
"""Split a `polywdl seed-openings` queue into deterministic shards.

Order is (ECO, ply, key). A queue over 400 positions gives shards of 201-400;
a smaller queue is a single shard. Standard library only.
"""

import argparse
import json
import os
import re

import grid_common as grid

MAX_SHARD = 400


def split(rows):
    keys = [row["key"] for row in rows]
    if len(set(keys)) != len(keys):
        raise SystemExit("duplicate keys in the seed queue")
    ordered = sorted(rows, key=lambda r: (r["eco"], r["ply"], r["key"]))
    count = max(1, -(-len(ordered) // MAX_SHARD))
    cuts = [len(ordered) * i // count for i in range(count + 1)]
    return [ordered[a:b] for a, b in zip(cuts, cuts[1:])]


def write(root, rows, engine, params):
    if os.path.exists(grid.manifest_path(root)):
        raise SystemExit("a manifest exists; shard ids must not be reassigned")
    os.makedirs(os.path.dirname(grid.manifest_path(root)), exist_ok=True)
    shards = []
    for number, chunk in enumerate(split(rows), 1):
        shard = {"id": f"s{number:04d}", "file": f"s{number:04d}.jsonl", "count": len(chunk)}
        with open(grid.task_path(root, shard), "w", encoding="utf-8", newline="\n") as f:
            for row in chunk:
                task = {k: row[k] for k in ("key", "fen", "eco", "ply")}
                f.write(json.dumps(task, separators=(",", ":")) + "\n")
        shard["sha256"] = grid.sha256_file(grid.task_path(root, shard))
        shard["eco"] = [chunk[0]["eco"], chunk[-1]["eco"]]
        shards.append(shard)
    manifest = {"schema": "polywdl.shards.v1", "engine": engine, "params": params,
                "total_positions": len(rows), "shards": shards}
    with open(grid.manifest_path(root), "w", encoding="utf-8", newline="\n") as f:
        json.dump(manifest, f, indent=1)
        f.write("\n")
    return manifest


def pinned_engine(ap, args):
    """The manifest's engine pin, from the pin file or the three options."""
    given = [args.engine_name, args.engine_version, args.engine_sha256]
    if args.engine_pins:
        if any(given):
            ap.error("--engine-pins replaces --engine-name, --engine-version and --engine-sha256")
        pins = grid.read_json(args.engine_pins)
        engine = {key: pins[key] for key in ("name", "version", "sha256")}
    elif all(given):
        engine = {"name": args.engine_name, "version": args.engine_version,
                  "sha256": sorted(set(args.engine_sha256))}
    else:
        ap.error("give --engine-pins, or --engine-name, --engine-version and --engine-sha256")
    if not all(re.fullmatch(r"[0-9a-f]{64}", h) for h in grid.pins(engine)):
        ap.error("an engine SHA-256 must be 64 lowercase hex digits")
    return engine


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("queue", help="seed-openings JSONL")
    ap.add_argument("--root", default=".")
    ap.add_argument("--engine-name", help="UCI id name, e.g. 'Stockfish 19'")
    ap.add_argument("--engine-version")
    ap.add_argument("--engine-sha256", action="append",
                    help="accepted binary; repeat for each platform build")
    ap.add_argument("--engine-pins", help="per-platform pin file, instead of the three above")
    ap.add_argument("--depth", type=int, required=True)
    ap.add_argument("--multipv", type=int, default=5)
    args = ap.parse_args(argv)
    engine = pinned_engine(ap, args)
    params = {"depth": args.depth, "multipv": args.multipv,
              "lichess_min_depth": 14, "lichess_min_mpv": 5}
    manifest = write(args.root, grid.read_jsonl(args.queue), engine, params)
    print(f"shards={len(manifest['shards'])} positions={manifest['total_positions']} duplicates=0")


if __name__ == "__main__":
    main()
