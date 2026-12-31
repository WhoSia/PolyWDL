#!/usr/bin/env python3
"""Opt-in shard worker. Without --run it only prints what it would do.

No downloads, no network, no background process: the engine is the file you
name, and it must be one the manifest pins. Ctrl+C stops after the current
position; running again resumes from grid/work/.
"""

import argparse
import shutil
import signal
import sys

import grid_common as grid
import worker_loop


def parse_args(argv):
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--root", default=".")
    ap.add_argument("--contributor", required=True, help="public handle")
    ap.add_argument("--engine", required=True, help="path of the UCI engine")
    ap.add_argument("--engine-arg", action="append", default=[])
    ap.add_argument("--threads", type=int, required=True)
    ap.add_argument("--max-minutes", type=float, required=True)
    ap.add_argument("--max-shards", type=int, required=True)
    ap.add_argument("--hash", type=int, default=128, help="MB")
    ap.add_argument("--run", action="store_true", help="really start the engine")
    args = ap.parse_args(argv)
    if not grid.HANDLE.fullmatch(args.contributor):
        ap.error("--contributor: letters, digits and '-' only")
    if min(args.threads, args.max_shards, args.hash) < 1 or args.max_minutes <= 0:
        ap.error("resource limits must be positive")
    return args


def pick(root, manifest, who, limit):
    """Open shards: unclaimed, or claimed by this contributor."""
    at, chosen = grid.now(), []
    for shard in manifest["shards"]:
        if grid.state(root, shard["id"], at) in ("unclaimed", "claimed"):
            if grid.claimant(root, shard["id"], at) in (None, who):
                chosen.append(shard)
    return chosen[:limit]


def main(argv=None):
    args = parse_args(argv)
    manifest = grid.read_json(grid.manifest_path(args.root))
    shards = pick(args.root, manifest, args.contributor, args.max_shards)
    print(f"plan: shards={[s['id'] for s in shards]} positions={sum(s['count'] for s in shards)} "
          f"threads={args.threads} hash={args.hash}MB max_minutes={args.max_minutes}")
    if not args.run:
        print("dry run: nothing was started or written (add --run)")
        return 0
    engine = shutil.which(args.engine)
    if not engine or grid.sha256_file(engine) not in grid.pins(manifest["engine"]):
        raise SystemExit("engine not found, or its SHA-256 is not pinned by the manifest")
    stop = []

    def request_stop(*_):
        if stop:
            raise KeyboardInterrupt
        stop.append(True)
        print("stopping after this position (Ctrl+C again to abort)", file=sys.stderr)

    previous = signal.signal(signal.SIGINT, request_stop)
    try:
        return worker_loop.run(args, manifest, shards, engine, stop)
    except KeyboardInterrupt:
        return 130
    finally:
        signal.signal(signal.SIGINT, previous)


if __name__ == "__main__":
    sys.exit(main())
