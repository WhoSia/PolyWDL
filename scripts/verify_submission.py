#!/usr/bin/env python3
"""Verify one PolyWDL@home submission: static checks, then an optional 2 % engine recheck.

    verify_submission.py at_home/grid/submissions/s0001.alice.jsonl --root at_home
        [--recheck --engine PATH [--seed HEX64]] [--receipt] [--quarantine-contributor]

Exit 0 pass, 1 reject (a failed/ record is written), 2 inconclusive (no receipt, no ban).
Parses JSON only: nothing a submission names is imported or executed.
"""

import argparse
import hashlib
import json
import os
import re
import secrets
import sys

import chess
import chess.engine
import chess.polyglot

import grid_common as grid
import uci_records

MAX_JSONL, MAX_LINES, MAX_SIDE = 2 * 1024 * 1024, 400, 16 * 1024
EPSILON_PCT = 2
STRATA = ((0, 9), (10, 19), (20, 10**9))
SEED = re.compile(r"[0-9a-f]{64}")


class Reject(Exception):
    """A static problem or a mismatch: the submission is refused."""

    def __init__(self, message, keys=()):
        super().__init__(message)
        self.keys = list(keys)


class Inconclusive(Exception):
    """The check could not run (engine missing or another binary): no receipt, no ban."""


def need(ok, message):
    if not ok:
        raise Reject(message)


def sha_bytes(data):
    return hashlib.sha256(data).hexdigest()


def capped(path, limit):
    """JSON of a small file; size is checked before parsing."""
    need(os.path.isfile(path) and not os.path.islink(path), f"not a regular file: {os.path.basename(path)}")
    need(os.path.getsize(path) <= limit, f"over {limit} bytes: {os.path.basename(path)}")
    return grid.read_json(path)


def parts(path):
    name = os.path.basename(path)
    need(name.endswith(".jsonl") and name.count(".") == 2, "name must be <shard>.<handle>.jsonl")
    sid, who = name[: -len(".jsonl")].split(".")
    need(grid.HANDLE.fullmatch(who) is not None, f"bad handle {who!r}")
    return sid, who


def static(root, path, sid, who):
    """Caps, names, claim, manifest, meta, commit-reveal and engine hashes (spec section 6)."""
    stem = f"{sid}.{who}"
    need(os.path.isfile(path) and not os.path.islink(path), "submission is not a regular file")
    need(os.path.getsize(path) <= MAX_JSONL, "submission over 2 MiB")
    with open(path, "rb") as f:
        raw = f.read()
    need(raw.count(b"\n") <= MAX_LINES, "more than 400 lines")
    sub_dir = os.path.join(root, "grid", "submissions")
    meta_path = os.path.join(sub_dir, stem + ".meta.json")
    side_path = os.path.join(sub_dir, stem + ".engine.json")
    meta, sidecar = capped(meta_path, MAX_SIDE), capped(side_path, MAX_SIDE)
    need(meta.get("schema") == "polywdl.at_home_submission.v1", "meta schema")
    need((meta["shard_id"], meta["contributor"]) == (sid, who), "meta names differ from the file name")
    need(meta["jsonl"]["name"] == os.path.basename(path), "meta names another jsonl")
    need(meta["engine_meta"]["file"] == stem + ".engine.json", "meta names another sidecar")
    claim = capped(os.path.join(root, "grid", "claims", stem + ".json"), MAX_SIDE)
    need((claim["contributor"], claim["shard_id"]) == (who, sid), "claim holder differs")
    need(claim["claimed_at"] == meta["claimed_at"], "claimed_at differs from the claim")
    manifest = grid.read_json(grid.manifest_path(root))
    shard = next((s for s in manifest["shards"] if s["id"] == sid), None)
    need(shard is not None, f"{sid} is not in the manifest")
    task = grid.task_path(root, shard)
    need(grid.sha256_file(task) == shard["sha256"], "task file differs from the manifest")
    need(meta["manifest_sha256"] == grid.sha256_file(grid.manifest_path(root)), "manifest hash differs")
    need(meta["shard_sha256"] == shard["sha256"], "shard hash differs")
    lines = [line for line in raw.decode("utf-8").splitlines() if line.strip()]
    jl = meta["jsonl"]
    need((jl["sha256"], jl["bytes"], jl["lines"]) == (sha_bytes(raw), len(raw), len(lines)),
         "jsonl hash, size or line count differs")
    commit = capped(os.path.join(root, "grid", "commits", stem + ".json"), MAX_SIDE)
    reveal = os.path.join(root, "grid", "reveals", stem + ".nonce")
    need(os.path.isfile(reveal), "no reveal file")
    with open(reveal, encoding="utf-8") as f:
        nonce = f.read().strip()
    need(commit["commitment"] == sha_bytes(nonce.encode() + b"\n" + raw), "commitment does not match the reveal")
    need(meta["commit"]["commitment"] == commit["commitment"], "meta commitment differs")
    need(grid.parse_time(commit["committed_at"]) <= grid.parse_time(meta["submitted_at"]),
         "submitted before committed")
    return {"raw": raw, "meta": meta, "meta_path": meta_path, "manifest": manifest,
            "sidecar": sidecar, "side_path": side_path, "commit": commit,
            "rows": grid.read_jsonl(task)}
