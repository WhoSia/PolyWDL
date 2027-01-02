#!/usr/bin/env python3
"""Render the PolyWDL@home leaderboard from verified receipts of opted-in contributors.

    render_leaderboard.py [--root at_home] [--out docs/LEADERBOARD.md]
                          [--json docs/leaderboard.json] [--now ISO]

Only handles that at_home/contributors.json lists with "public": true are ranked.
A receipt whose files no longer match is skipped and counted as stale.
"""

import argparse
import glob
import json
import os
import re
import sys

import grid_common as grid
import shard_claim

BAR = {"verified": "#", "submitted": "+", "claimed": "-", "open": "."}
NICK = re.compile(r"[A-Za-z0-9_-]{2,24}")


def optin(root):
    """handle -> public name (nickname, else handle); no entry means not shown."""
    path = os.path.join(root, "contributors.json")
    if not os.path.exists(path):
        return {}
    names = {}
    for row in grid.read_json(path):
        if row.get("public") is not True:
            continue
        nick = row.get("nickname")
        if nick is not None and not NICK.fullmatch(nick):
            raise SystemExit(f"bad nickname for {row['handle']!r}")
        names[row["handle"]] = nick or row["handle"]
    return names


def build(root, at):
    names, people, stale, bar = optin(root), {}, 0, []
    counts = {key: 0 for key in BAR}
    for shard in grid.read_json(grid.manifest_path(root))["shards"]:
        sid = shard["id"]
        state = shard_claim.state(root, sid, at)
        counts[state] += 1
        bar.append(BAR[state])
        path = os.path.join(root, "grid", "verified", sid + ".json")
        if not os.path.exists(path):
            continue
        if not grid.verified(root, sid):
            stale += 1
            continue
        receipt = grid.read_json(path)
        who = receipt["contributor"]
        if who not in names:
            continue
        row = people.setdefault(who, {"handle": who, "name": names[who], "shards": 0,
                                      "positions": 0, "last_verified": ""})
        row["shards"] += 1
        row["positions"] += receipt["records"]
        row["last_verified"] = max(row["last_verified"], receipt["verified_at"][:10])
        version = receipt.get("engine_version")
        row["engine"] = f"{receipt['engine_name']} {version}" if version else receipt["engine_name"]
    ranked = sorted(people.values(),
                    key=lambda r: (-r["shards"], -r["positions"], r["name"].lower(), r["handle"]))
    for rank, row in enumerate(ranked, 1):
        row["rank"] = rank
    failed = len(glob.glob(os.path.join(root, "grid", "failed", "*.json")))
    return {"schema": "polywdl.leaderboard.v1", "generated_at": at.isoformat(timespec="seconds"),
            "progress": counts, "state_bar": "".join(bar), "failed_records": failed,
            "stale_receipts": stale, "contributors": ranked}


def markdown(doc):
    p = doc["progress"]
    lines = ["# PolyWDL@home leaderboard", "",
             f"Generated {doc['generated_at']}. Shards: {p['verified']} verified, "
             f"{p['submitted']} submitted, {p['claimed']} claimed, {p['open']} open.", "",
             f"State: `{doc['state_bar']}` (# verified, + submitted, - claimed, . open)", ""]
    if not doc["contributors"]:
        lines.append("No opted-in contributor has a verified shard yet.")
    else:
        lines += ["| Rank | Contributor | Verified shards | Verified positions | Engine | Last verified |",
                  "|---:|---|---:|---:|---|---|"]
        for r in doc["contributors"]:
            lines.append(f"| {r['rank']} | {r['name']} | {r['shards']} | {r['positions']} "
                         f"| {r['engine']} | {r['last_verified']} |")
    return "\n".join(lines) + "\n"


def write(path, text):
    os.makedirs(os.path.dirname(path) or ".", exist_ok=True)
    with open(path, "w", encoding="utf-8", newline="\n") as f:
        f.write(text)


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--root", default="at_home")
    ap.add_argument("--out", default="docs/LEADERBOARD.md")
    ap.add_argument("--json", default="docs/leaderboard.json")
    ap.add_argument("--now")
    args = ap.parse_args(argv)
    at = grid.parse_time(args.now) if args.now else grid.now()
    doc = build(args.root, at)
    write(args.out, markdown(doc))
    write(args.json, json.dumps(doc, indent=1) + "\n")
    print(f"ranked {len(doc['contributors'])}, stale {doc['stale_receipts']} -> {args.out}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
