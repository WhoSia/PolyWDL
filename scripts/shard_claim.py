#!/usr/bin/env python3
"""PolyWDL@home shard leases (24 h, write-once) and submission bundles.

    list [--json]                          state of every shard
    claim --handle H [--shard S]           lease a shard; exit 3 when none is open
    todo --shard S -o FILE                 todo rows for run_stockfish_todo.py
    bundle --shard S --handle H --evals F --engine PATH --hash MB

Works on grid_common's layout under --root (default at_home). A runner value is
never edited: bundle copies the runner output byte for byte.
"""

import argparse
import datetime
import glob
import json
import os
import sys

import grid_common as grid

LEASE = datetime.timedelta(hours=24)


def shards(root):
    return grid.read_json(grid.manifest_path(root))["shards"]


def shard_of(root, sid):
    for shard in shards(root):
        if shard["id"] == sid:
            return shard
    raise SystemExit(f"unknown shard {sid}")


def blocked(root, sid, handle):
    """True when a failed record bans this handle from this shard."""
    return os.path.exists(os.path.join(root, "grid", "failed", f"{sid}.{handle}.json"))


def live_claims(root, sid, at):
    """Unexpired claims as (claimed_at, handle), earliest first, banned handles skipped."""
    found = []
    for path in glob.glob(os.path.join(root, "grid", "claims", sid + ".*.json")):
        claim = grid.read_json(path)
        stamp = grid.parse_time(claim["claimed_at"])
        who = claim["contributor"]
        if stamp <= at + grid.SKEW and at - stamp <= LEASE and not blocked(root, sid, who):
            found.append((stamp, who))
    return sorted(found)


def submitters(root, sid):
    names = [os.path.basename(p)[len(sid) + 1 : -len(".jsonl")] for p in grid.submissions(root, sid)]
    return [h for h in names if not blocked(root, sid, h)]


def state(root, sid, at):
    """First matching rule of spec section 4 wins: verified, submitted, claimed, open."""
    if grid.verified(root, sid):
        return "verified"
    if submitters(root, sid):
        return "submitted"
    if live_claims(root, sid, at):
        return "claimed"
    return "open"


def expiry(stamp):
    return (stamp + LEASE).isoformat(timespec="seconds")


def list_states(root, at, as_json):
    rows = []
    for shard in shards(root):
        sid = shard["id"]
        live = live_claims(root, sid, at)
        rows.append({"shard_id": sid, "state": state(root, sid, at), "count": shard["count"],
                     "holder": live[0][1] if live else None,
                     "expires_at": expiry(live[0][0]) if live else None})
    if as_json:
        print(json.dumps(rows, indent=1))
    for r in rows if not as_json else []:
        print(f"{r['shard_id']}  {r['state']:<9}  {r['holder'] or '-'}  {r['expires_at'] or ''}")
    return 0


