#!/usr/bin/env python3
"""PolyWDL@home tests: shard leases, bundles, verifier and leaderboard.

Run with: python3 -m pytest -q scripts/test_at_home.py
The fixture has two shards of five positions and a shell wrapper around the mock engine.
"""

import contextlib
import datetime
import io
import json
import os
import shutil
import sys
import tempfile
import unittest

import chess
import chess.polyglot

import grid_common as grid
import shard_claim

HERE = os.path.dirname(os.path.abspath(__file__))
MOCK = os.path.join(HERE, "mock_uci_engine.py")
GAMES = [["e2e4", "e7e5", "g1f3", "b8c6"], ["d2d4", "d7d5", "c2c4", "e7e6"]]
PARAMS = {"depth": 4, "multipv": 2, "lichess_min_depth": 0, "lichess_min_mpv": 0}


def positions():
    """Ten positions: the five of each game, in order, split into two shards."""
    rows = []
    for moves in GAMES:
        board = chess.Board()
        for ply in range(len(moves) + 1):
            if ply:
                board.push_uci(moves[ply - 1])
            key = format(chess.polyglot.zobrist_hash(board), "016x")
            rows.append({"key": key, "fen": board.fen(), "ply": ply, "eco": ""})
    return rows


def make_engine(base):
    """An executable whose SHA-256 is the pin: it runs the mock engine in 'ok' mode."""
    path = os.path.join(base, "engine.sh")
    with open(path, "w", encoding="utf-8") as f:
        f.write(f'#!/bin/sh\nexec "{sys.executable}" "{MOCK}" ok\n')
    os.chmod(path, 0o755)
    return path


class Fixture(unittest.TestCase):
    def setUp(self):
        self.base = tempfile.mkdtemp()
        self.addCleanup(shutil.rmtree, self.base)
        self.root = os.path.join(self.base, "at_home")
        self.engine = make_engine(self.base)
        os.makedirs(os.path.join(self.root, "tasks", "shards"))
        rows, shards = positions(), []
        for n, start in enumerate((0, 5), 1):
            sid = f"s{n:04d}"
            chunk = rows[start : start + 5]
            path = grid.task_path(self.root, {"file": f"{sid}.jsonl"})
            with open(path, "w", encoding="utf-8", newline="\n") as f:
                for row in chunk:
                    f.write(json.dumps(row, separators=(",", ":")) + "\n")
            shards.append({"id": sid, "file": f"{sid}.jsonl", "count": len(chunk),
                           "sha256": grid.sha256_file(path), "eco": ["", ""]})
        engine = {"name": "MockEngine", "version": None, "sha256": [grid.sha256_file(self.engine)]}
        manifest = {"schema": "polywdl.shards.v1", "engine": engine, "params": PARAMS,
                    "total_positions": len(rows), "shards": shards}
        with open(grid.manifest_path(self.root), "w", encoding="utf-8") as f:
            json.dump(manifest, f, indent=1)

    def cli(self, *args):
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            code = shard_claim.main(["--root", self.root, *args])
        return code, out.getvalue()

    def write_json(self, rel, data):
        path = os.path.join(self.root, *rel.split("/"))
        os.makedirs(os.path.dirname(path), exist_ok=True)
        with open(path, "w", encoding="utf-8") as f:
            json.dump(data, f)

    def write_claim(self, sid, who, stamp):
        self.write_json(f"grid/claims/{sid}.{who}.json",
                        {"shard_id": sid, "contributor": who,
                         "claimed_at": stamp.isoformat(timespec="seconds")})


