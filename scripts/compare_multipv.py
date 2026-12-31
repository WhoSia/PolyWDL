#!/usr/bin/env python3
"""Compare MultiPV settings on one seed set: search, build and coverage with N.

Only command-line flags change; no default is modified. Requires: pip install chess.
"""

import argparse
import json
import os
import re
import subprocess
import sys
import time

HERE = os.path.dirname(os.path.abspath(__file__))


def run(*command):
    done = subprocess.run(command, capture_output=True, text=True)
    if done.returncode:
        raise SystemExit(f"{' '.join(command)}\n{done.stderr}")
    return done.stdout


def number(text, pattern):
    return int(re.search(pattern, text).group(1))


def measure(args, n):
    base = os.path.join(args.work, f"mpv{n}")
    todo, evals, book = base + ".todo.jsonl", base + ".eval.jsonl", base + ".bin"
    for stale in (evals, evals + ".engine.json"):
        if os.path.exists(stale):
            os.remove(stale)
    run(args.polywdl, "plan-stockfish", *args.tsv, "--db", os.devnull,
        "-o", todo, "--multipv", str(n))
    began = time.monotonic()
    run(sys.executable, os.path.join(HERE, "run_stockfish_todo.py"), todo, "-o", evals,
        "--limit", "0", "--engine", args.engine)
    seconds = time.monotonic() - began
    run(args.polywdl, "build-book", evals, "-o", book, "--multipv", str(n))
    report = run(args.polywdl, "coverage", *args.tsv, "--db", evals, "--book", book,
                 "--multipv", str(n))
    with open(evals) as f:
        knodes = sum(json.loads(line)["evals"][0]["knodes"] for line in f)

    def fate(name):
        row = re.search(rf"^{name}\s+(\d+)\s+(\d+)", report, re.M)
        return int(row.group(1)) + int(row.group(2))

    with open(evals + ".engine.json") as f:
        engine = json.load(f)["engine"]["name"]
    return {
        "multipv": n, "engine": engine, "seconds": round(seconds, 1), "knodes": knodes,
        "seeds": number(report, r"seeds=(\d+)"), "in_book": fate("in_book"),
        "outside_multipv": fate("not_in_pv"), "cutoff": fate("cutoff"),
        "entries": number(report, r"entries=(\d+)"),
        "cut_moves": number(report, r" cut=(\d+)"),
        "delta_u_only": number(report, r"delta_u_only=(\d+)"),
        "delta_cp_only": number(report, r"delta_cp_only=(\d+)"),
        "both": number(report, r"both=(\d+)"),
    }


def main():
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("tsv", nargs="+")
    ap.add_argument("--work", required=True, help="directory for intermediate files")
    ap.add_argument("--polywdl", default="target/release/polywdl")
    ap.add_argument("--engine", default="stockfish")
    ap.add_argument("--multipv", type=int, nargs="+", default=[5, 8, 10])
    args = ap.parse_args()
    os.makedirs(args.work, exist_ok=True)
    rows = [measure(args, n) for n in args.multipv]
    print("| " + " | ".join(rows[0]) + " |")
    print("|" + "---|" * len(rows[0]))
    for r in rows:
        print("| " + " | ".join(str(v) for v in r.values()) + " |")


if __name__ == "__main__":
    main()
