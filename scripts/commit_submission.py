#!/usr/bin/env python3
"""Commit to a finished submission before the audit seed exists, then reveal.

`commit` writes grid/commits/ (open a pull request with that file only) and
keeps the nonce in grid/work/. After it is merged, `reveal` publishes the
nonce; send it together with the submission.
"""

import argparse
import hashlib
import json
import os
import secrets
import sys

import grid_common as grid


def commitment(nonce, path):
    with open(path, "rb") as f:
        return hashlib.sha256(nonce.encode() + b"\n" + f.read()).hexdigest()


def new_file(path, text):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "x", encoding="utf-8", newline="\n") as f:
        f.write(text)


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("action", choices=["commit", "reveal"])
    ap.add_argument("submission")
    ap.add_argument("--root", default=".")
    args = ap.parse_args(argv)
    stem = os.path.basename(args.submission).removesuffix(".jsonl")
    shard_id, _, who = stem.partition(".")
    public = os.path.join(args.root, "grid", "commits", stem + ".json")
    local = os.path.join(args.root, "grid", "work", stem + ".nonce")
    if args.action == "commit":
        nonce = secrets.token_hex(32)
        new_file(local, nonce + "\n")
        record = {"shard_id": shard_id, "contributor": who,
                  "commitment": commitment(nonce, args.submission),
                  "committed_at": grid.now().isoformat(timespec="seconds")}
        new_file(public, json.dumps(record) + "\n")
        print(f"committed: {public}")
        return 0
    with open(local, encoding="utf-8") as f:
        nonce = f.read().strip()
    if grid.read_json(public)["commitment"] != commitment(nonce, args.submission):
        raise SystemExit("the file changed after the commitment")
    target = os.path.join(args.root, "grid", "reveals", stem + ".nonce")
    new_file(target, nonce + "\n")
    print(f"revealed: {target}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
