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
import subprocess
import sys

import grid_common as grid

LEASE = datetime.timedelta(hours=24)
HERE = os.path.dirname(os.path.abspath(__file__))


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


def claim(root, handle, want, at):
    if not grid.HANDLE.fullmatch(handle):
        raise SystemExit(f"bad handle: {handle!r}")
    ids = [s["id"] for s in shards(root)]
    held = [s for s in ids if state(root, s, at) == "claimed" and live_claims(root, s, at)[0][1] == handle]
    if held and want not in (None, held[0]):
        raise SystemExit(f"{handle} already holds {held[0]}; finish it first")
    if held:  # resume the same lease after an interruption
        print(held[0])
        return 0
    for sid in [want] if want else ids:
        if state(root, sid, at) != "open" or blocked(root, sid, handle):
            continue
        path = os.path.join(root, "grid", "claims", f"{sid}.{handle}.json")
        os.makedirs(os.path.dirname(path), exist_ok=True)
        try:
            with open(path, "x", encoding="utf-8") as f:
                json.dump({"shard_id": sid, "contributor": handle,
                           "claimed_at": at.isoformat(timespec="seconds")}, f)
                f.write("\n")
        except FileExistsError:
            continue
        print(sid)
        return 0
    if want:
        live = live_claims(root, want, at)
        where = f" by {live[0][1]} until {expiry(live[0][0])}" if live else ""
        print(f"{want} cannot be leased by {handle}: {state(root, want, at)}{where}", file=sys.stderr)
    else:
        print("no open shard", file=sys.stderr)
    return 3


def todo(root, sid, out):
    params = grid.read_json(grid.manifest_path(root))["params"]
    rows = grid.read_jsonl(grid.task_path(root, shard_of(root, sid)))
    with open(out, "w", encoding="utf-8", newline="\n") as f:
        for row in rows:
            task = {"key": row["key"], "fen": row["fen"], "ply": row["ply"],
                    "multipv": params["multipv"], "min_depth": params["depth"]}
            f.write(json.dumps(task, separators=(",", ":")) + "\n")
    return 0


def copy_new(src, dst):
    """Byte copy into a new file; an existing submission is never overwritten."""
    with open(src, "rb") as f, open(dst, "xb") as g:
        g.write(f.read())


def bundle(root, sid, handle, evals, engine, hash_mb):
    """Copy runner output, sidecar and meta into grid/submissions, then commit it."""
    stem = f"{sid}.{handle}"
    claim_path = os.path.join(root, "grid", "claims", stem + ".json")
    if not os.path.exists(claim_path):
        raise SystemExit(f"{handle} holds no lease on {sid}")
    shard = shard_of(root, sid)
    sidecar = grid.read_json(evals + ".engine.json")
    ident, engine_sha = sidecar["identity"], grid.sha256_file(engine)
    if f"sha256:{engine_sha}" not in ident["command"]:
        raise SystemExit("the runner used another engine binary than --engine")
    if ident["hash_mb"] != hash_mb:
        raise SystemExit(f"--hash {hash_mb} differs from the runner's {ident['hash_mb']}")
    sub_dir = os.path.join(root, "grid", "submissions")
    os.makedirs(sub_dir, exist_ok=True)
    jsonl, side = os.path.join(sub_dir, stem + ".jsonl"), os.path.join(sub_dir, stem + ".engine.json")
    copy_new(evals, jsonl)
    copy_new(evals + ".engine.json", side)
    subprocess.run([sys.executable, os.path.join(HERE, "commit_submission.py"), "commit",
                    jsonl, "--root", root], check=True, capture_output=True)
    commit = os.path.join(root, "grid", "commits", stem + ".json")
    with open(jsonl, encoding="utf-8") as f:
        lines = sum(1 for line in f if line.strip())
    meta = {"schema": "polywdl.at_home_submission.v1", "shard_id": sid, "contributor": handle,
            "claimed_at": grid.read_json(claim_path)["claimed_at"],
            "submitted_at": grid.now().isoformat(timespec="seconds"),
            "manifest_sha256": grid.sha256_file(grid.manifest_path(root)),
            "shard_sha256": grid.sha256_file(grid.task_path(root, shard)),
            "jsonl": {"name": stem + ".jsonl", "sha256": grid.sha256_file(jsonl),
                      "bytes": os.path.getsize(jsonl), "lines": lines},
            "engine": {"name": sidecar["engine"]["name"], "version": sidecar["engine"]["version"],
                       "sha256": engine_sha, "threads": ident["threads"], "hash_mb": hash_mb,
                       "depth": max(ident["depth"]), "multipv": max(ident["multipv"])},
            "engine_meta": {"file": stem + ".engine.json", "sha256": grid.sha256_file(side)},
            "commit": {"file": f"grid/commits/{stem}.json",
                       "commitment": grid.read_json(commit)["commitment"]}}
    meta_path = os.path.join(sub_dir, stem + ".meta.json")
    with open(meta_path, "x", encoding="utf-8", newline="\n") as f:
        json.dump(meta, f, indent=2)
        f.write("\n")
    return [jsonl, side, meta_path, commit]


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--root", default="at_home")
    cmds = ap.add_subparsers(dest="cmd", required=True)
    cmds.add_parser("list").add_argument("--json", action="store_true")
    cl = cmds.add_parser("claim")
    cl.add_argument("--handle", required=True)
    cl.add_argument("--shard")
    td = cmds.add_parser("todo")
    td.add_argument("--shard", required=True)
    td.add_argument("-o", "--out", required=True)
    bd = cmds.add_parser("bundle")
    for flag in ("--shard", "--handle", "--evals", "--engine"):
        bd.add_argument(flag, required=True)
    bd.add_argument("--hash", type=int, required=True)
    args = ap.parse_args(argv)
    at = grid.now()
    if args.cmd == "list":
        return list_states(args.root, at, args.json)
    if args.cmd == "claim":
        return claim(args.root, args.handle, args.shard, at)
    if args.cmd == "bundle":
        for path in bundle(args.root, args.shard, args.handle, args.evals, args.engine, args.hash):
            print(path)
        return 0
    return todo(args.root, args.shard, args.out)


if __name__ == "__main__":
    sys.exit(main())
