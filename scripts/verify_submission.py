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


def engine_checks(ctx):
    """Engine pin, threads, depth, multipv and the runner sidecar (spec section 6)."""
    meta, side, manifest = ctx["meta"], ctx["sidecar"], ctx["manifest"]
    pin, params, eng = manifest["engine"], manifest["params"], meta["engine"]
    need((eng["name"], eng["version"]) == (pin["name"], pin["version"]), "engine name or version differs from the pin")
    need(eng["sha256"] in grid.pins(pin), "engine binary is not pinned")
    need(eng["threads"] == 1, "threads must be 1")
    need(eng["depth"] >= params["depth"] and eng["multipv"] >= params["multipv"], "depth or multipv below the manifest")
    need(1 <= eng["hash_mb"] <= 4096, "hash_mb outside 1..4096")
    need(meta["engine_meta"]["sha256"] == grid.sha256_file(ctx["side_path"]), "engine sidecar hash differs")
    need(side.get("schema") == "polywdl.engine.v1", "sidecar schema")
    ident = side["identity"]
    need(f"sha256:{eng['sha256']}" in ident["command"], "sidecar does not name the engine binary")
    need(ident["threads"] == 1 and ident["hash_mb"] == eng["hash_mb"], "sidecar threads or hash differ")
    need(max(ident["depth"]) >= params["depth"] and max(ident["multipv"]) >= params["multipv"],
         "sidecar depth or multipv below the manifest")
    need("script_version" in ident and side["engine"]["name"] == pin["name"], "sidecar engine name")


def records(raw, shard_rows, params):
    """Each line is one of the shard's positions, with legal, distinct lines. Returns key -> record."""
    tasks = {row["key"]: row for row in shard_rows}
    found = {}
    for line in raw.decode("utf-8").splitlines():
        if not line.strip():
            continue
        rec = json.loads(line)
        need(set(rec) == {"fen", "evals"} and len(rec["evals"]) == 1, "record shape")
        block = rec["evals"][0]
        board = uci_records.board_from_fen(rec["fen"])
        key = format(chess.polyglot.zobrist_hash(board), "016x")
        need(key in tasks and key not in found, f"key outside the shard or repeated: {key}")
        need(tasks[key]["fen"] == rec["fen"], "record fen differs from the task")
        uci_records.board_for(tasks[key])
        need(block["depth"] >= params["depth"], "depth below the manifest")
        need(len(block["pvs"]) == min(params["multipv"], board.legal_moves.count()), "wrong number of lines")
        firsts = set()
        for pv in block["pvs"]:
            need(("cp" in pv) != ("mate" in pv), "a line needs exactly one of cp or mate")
            moves = pv["line"].split()
            need(moves and moves[0] not in firsts, "empty or repeated first move")
            firsts.add(moves[0])
            walk = board.copy(stack=False)
            for uci in moves:
                move = chess.Move.from_uci(uci)
                need(move in walk.legal_moves, f"illegal move {uci} in a line")
                walk.push(move)
        found[key] = rec
    need(set(found) == set(tasks), "keys differ from the shard: missing or extra positions")
    return found


def draw(seed, sid, commitment, rows):
    """2 % per ply stratum, at least one per non-empty stratum, ordered by a seeded hash."""
    picked, counts = [], []
    for lo, hi in STRATA:
        group = [row for row in rows if lo <= row["ply"] <= hi]
        counts.append(len(group))
        if group:
            k = max(1, -(-EPSILON_PCT * len(group) // 100))
            order = sorted(group, key=lambda row: sha_bytes(f"{seed}:{sid}:{commitment}:{row['key']}".encode()))
            picked += order[:k]
    return picked, counts


def recheck(engine_path, meta, picked, found, params):
    """Re-evaluate the drawn positions with the maintainer's engine; returns mismatching keys."""
    if not os.path.isfile(engine_path):
        raise Inconclusive(f"engine not found: {engine_path}")
    if grid.sha256_file(engine_path) != meta["engine"]["sha256"]:
        raise Inconclusive("the engine binary is not the one the submission names")
    try:
        engine = chess.engine.SimpleEngine.popen_uci([engine_path])
    except (OSError, chess.engine.EngineError) as err:
        raise Inconclusive(f"engine did not start: {err}")
    wrong = []
    try:
        options = {"Threads": 1, "Hash": meta["engine"]["hash_mb"]}
        engine.configure({k: v for k, v in options.items() if k in engine.options})
        for row in picked:
            task = {"key": row["key"], "fen": row["fen"], "multipv": params["multipv"],
                    "min_depth": params["depth"]}
            try:
                got = uci_records.evaluate(engine, uci_records.board_for(task), task,
                                           chess.engine.Limit(depth=params["depth"]))
            except ValueError:
                got = None
            if got != found[row["key"]]:
                wrong.append(row["key"])
    except (chess.engine.EngineError, TimeoutError) as err:
        raise Inconclusive(f"engine failed during the recheck: {err}")
    finally:
        engine.quit()
    return wrong


def write_new(path, data):
    """Write a new JSON file; returns False, and changes nothing, if it already exists."""
    if os.path.exists(path):
        return False
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "x", encoding="utf-8", newline="\n") as f:
        json.dump(data, f, indent=1)
        f.write("\n")
    return True


def ban(root, sid, who, reason, sha, keys, everywhere):
    """failed/ record; with everywhere, one per shard of the manifest (quarantine)."""
    sids = [s["id"] for s in grid.read_json(grid.manifest_path(root))["shards"]] if everywhere else [sid]
    at = grid.now().isoformat(timespec="seconds")
    for target in sids:
        data = {"shard_id": target, "contributor": who, "submission_sha256": sha,
                "keys": list(keys) if target == sid else [], "reason": reason, "at": at}
        write_new(os.path.join(root, "grid", "failed", f"{target}.{who}.json"), data)


def receipt(root, path, ctx, seed, picked, counts, wrong):
    meta, eng = ctx["meta"], ctx["meta"]["engine"]
    spot = {"seed": seed, "epsilon": EPSILON_PCT / 100, "drawn": len(picked), "strata": counts,
            "matched": len(picked) - len(wrong), "mismatched": len(wrong)}
    data = {"schema": "polywdl.at_home_receipt.v1", "shard_id": meta["shard_id"],
            "contributor": meta["contributor"], "submission": os.path.basename(path),
            "sha256": sha_bytes(ctx["raw"]), "meta_sha256": grid.sha256_file(ctx["meta_path"]),
            "records": len(ctx["found"]), "manifest_sha256": meta["manifest_sha256"],
            "engine_sha256": eng["sha256"], "engine_name": eng["name"],
            "engine_version": eng["version"], "depth": eng["depth"], "multipv": eng["multipv"],
            "spot_check": spot, "strict_engine": True,
            "verified_at": grid.now().isoformat(timespec="seconds")}
    return write_new(os.path.join(root, "grid", "verified", meta["shard_id"] + ".json"), data)


def check(args, root, sid, who, stem):
    ctx = static(root, args.submission, sid, who)
    engine_checks(ctx)
    params = ctx["manifest"]["params"]
    ctx["found"] = records(ctx["raw"], ctx["rows"], params)
    if not args.recheck:
        print(f"static checks pass: {stem}")
        return 0
    seed = args.seed or secrets.token_hex(32)
    picked, counts = draw(seed, sid, ctx["commit"]["commitment"], ctx["rows"])
    wrong = recheck(args.engine, ctx["meta"], picked, ctx["found"], params)
    write_new(os.path.join(root, "grid", "spot_checks", stem + ".json"),
              {"shard_id": sid, "contributor": who, "seed": seed, "drawn": [r["key"] for r in picked],
               "strata": counts, "engine_sha256": ctx["meta"]["engine"]["sha256"]})
    if wrong:
        raise Reject(f"{len(wrong)} of {len(picked)} spot-checked positions differ", keys=wrong)
    print(f"spot-check passes: {len(picked)} positions")
    if args.receipt:
        wrote = receipt(root, args.submission, ctx, seed, picked, counts, wrong)
        print("receipt written" if wrote else "shard already has a receipt; none written")
    return 0


def run(args):
    sid, who = parts(args.submission)
    stem, root = f"{sid}.{who}", args.root
    if os.path.exists(os.path.join(root, "grid", "failed", stem + ".json")):
        print(f"{stem} is refused: a failed record exists", file=sys.stderr)
        return 1
    try:
        return check(args, root, sid, who, stem)
    except (Reject, KeyError, TypeError, ValueError, OSError) as err:
        reject = isinstance(err, Reject)
        reason = str(err) if reject else f"malformed: {err!r}"
        sha = grid.sha256_file(args.submission) if os.path.isfile(args.submission) else None
        ban(root, sid, who, reason, sha, err.keys if reject else [], args.quarantine_contributor)
        print(f"rejected {stem}: {reason}", file=sys.stderr)
        return 1


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("submission")
    ap.add_argument("--root", default="at_home")
    ap.add_argument("--recheck", action="store_true")
    ap.add_argument("--engine")
    ap.add_argument("--seed")
    ap.add_argument("--receipt", action="store_true")
    ap.add_argument("--quarantine-contributor", action="store_true")
    args = ap.parse_args(argv)
    if args.recheck and not args.engine:
        ap.error("--recheck needs --engine")
    if args.receipt and not args.recheck:
        ap.error("--receipt needs --recheck")
    if args.seed and not SEED.fullmatch(args.seed):
        ap.error("--seed is 64 lowercase hex digits")
    try:
        return run(args)
    except Reject as err:
        print(f"rejected: {err}", file=sys.stderr)
        return 1
    except Inconclusive as err:
        print(f"inconclusive: {err}", file=sys.stderr)
        return 2


if __name__ == "__main__":
    sys.exit(main())
