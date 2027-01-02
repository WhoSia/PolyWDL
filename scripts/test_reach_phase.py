#!/usr/bin/env python3
"""Reach-phase policy of auto_frontier: pure helpers, safety and a mock E2E.

Unit tests need no binary. The end-to-end test runs three real cycles of
`auto_frontier.py --policy reach-phase` against `mock_uci_engine.py` (a fake
engine; Stockfish is not executed) and needs a built binary:
`cargo build --release` or `POLYWDL_BIN=/path/to/polywdl`.
"""

import json
import os
import shutil
import subprocess
import sys
import tempfile
import unittest
from unittest import mock

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.dirname(HERE)
sys.path.insert(0, HERE)

import auto_frontier as af  # noqa: E402

LINE_TSV = os.path.join(REPO, "fixtures", "capture_line.tsv")
MOCK = os.path.join(HERE, "mock_uci_engine.py")


def find_binary():
    for cand in (
        os.environ.get("POLYWDL_BIN"),
        os.path.join(REPO, "target", "release", "polywdl"),
        os.path.join(REPO, "target", "x86_64-unknown-linux-musl", "release", "polywdl"),
        os.path.join(REPO, "target", "debug", "polywdl"),
    ):
        if cand and os.path.exists(cand):
            return cand
    return None


def line_rows(last_ply=46):
    rows = []
    with open(LINE_TSV, encoding="utf-8") as f:
        for line in f:
            if line.startswith("#") or not line.strip():
                continue
            ply, fen, move, alt = line.rstrip("\n").split("\t")
            if int(ply) <= last_ply:
                rows.append((int(ply), fen, move, alt))
    return rows


def write_seed(path, last_ply=46):
    """Eval JSONL of the capture line: line move cp 0, quiet alt cp -20."""
    with open(path, "w", encoding="utf-8", newline="\n") as f:
        for ply, fen, move, alt in line_rows(last_ply):
            white = fen.split()[1] == "w"
            pvs = [{"line": move, "cp": 0}]
            if alt != "-":
                pvs.append({"line": alt, "cp": -20 if white else 20})
            rec = {"fen": fen + " 0 1", "evals": [{"pvs": pvs, "knodes": 100, "depth": 14}]}
            f.write(json.dumps(rec, separators=(",", ":")) + "\n")


def records_by_fen(path):
    out = {}
    with open(path, encoding="utf-8") as f:
        for line in f:
            if line.strip():
                rec = json.loads(line)
                out[rec["fen"]] = rec["evals"][0]["depth"]
    return out


