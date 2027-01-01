#!/usr/bin/env python3
"""Write grid/status.json and grid/PROGRESS.md. Format: docs/PROGRESS_SPEC.md."""

import argparse
import glob
import json
import os

import grid_common as grid
from shard_checks import usable_prior

STATES = ("unclaimed", "claimed", "submitted", "verified")


def collect(root, at):
    manifest = grid.read_json(grid.manifest_path(root))
    priors = set()
    for path in glob.glob(os.path.join(root, "grid", "priors", "*.jsonl")):
        priors |= {r["key"] for r in grid.read_jsonl(path)
                   if usable_prior(r, manifest["params"])}
    total, by_eco, by_ply = {}, {}, {}

    def add(table, label, state, prior):
        row = table.setdefault(label, dict.fromkeys((*STATES, "lichess_prior"), 0))
        row[state] += 1
        row["lichess_prior"] += prior

    for shard in manifest["shards"]:
        state = grid.state(root, shard["id"], at)
        for task in grid.read_jsonl(grid.task_path(root, shard)):
            prior = task["key"] in priors
            add(total, "all", state, prior)
            add(by_eco, task["eco"][:1] or "-", state, prior)
            add(by_ply, f"{task['ply']:02d}", state, prior)
    return {"schema": "polywdl.progress.v1", "generated_at": at.isoformat(timespec="seconds"),
            "total": total.get("all", {}), "eco": dict(sorted(by_eco.items())),
            "ply": dict(sorted(by_ply.items()))}


def bar(row, width=20):
    size = sum(row[s] for s in STATES)
    marks = dict(zip(("verified", "submitted", "claimed"), "#+-"))
    text = "".join(mark * (row[s] * width // size) for s, mark in marks.items())
    return text.ljust(width, ".")


def markdown(status):
    lines = ["# Grid progress", "", f"Generated {status['generated_at']}.",
             "`#` verified, `+` submitted, `-` claimed, `.` unclaimed (rounded down).", ""]
    for title, table in (("ECO", status["eco"]), ("ply", status["ply"])):
        lines += [f"| {title} | progress | " + " | ".join(STATES) + " | lichess_prior |",
                  "|---" * 7 + "|"]
        for label, row in table.items():
            counts = " | ".join(str(row[k]) for k in (*STATES, "lichess_prior"))
            lines.append(f"| {label} | `{bar(row)}` | {counts} |")
        lines.append("")
    return "\n".join(lines)


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--root", default=".")
    args = ap.parse_args(argv)
    status = collect(args.root, grid.now())
    out = os.path.join(args.root, "grid")
    os.makedirs(out, exist_ok=True)
    with open(os.path.join(out, "status.json"), "w", encoding="utf-8", newline="\n") as f:
        json.dump(status, f, indent=1)
    with open(os.path.join(out, "PROGRESS.md"), "w", encoding="utf-8", newline="\n") as f:
        f.write(markdown(status))
    print(json.dumps(status["total"]))


if __name__ == "__main__":
    main()
