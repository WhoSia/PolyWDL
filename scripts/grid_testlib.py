"""Temporary grid with a small task set, filled by the worker and mock engine."""

import contextlib
import io
import json
import os
import stat
import sys
import tempfile

import chess
import chess.polyglot

import grid_common as grid
import plan_shards
import worker_stub

MOCK = os.path.join(os.path.dirname(os.path.abspath(__file__)), "mock_uci_engine.py")


def quiet(function, *args):
    with contextlib.redirect_stdout(io.StringIO()), contextlib.redirect_stderr(io.StringIO()):
        return function(*args)


def queue_rows():
    rows, board = [], chess.Board()
    for ply, move in enumerate(["e2e4", "e7e5", "g1f3", None]):
        fen = " ".join(board.fen().split()[:4])
        key = f"{chess.polyglot.zobrist_hash(board):016x}"
        rows.append({"key": key, "fen": fen, "eco": "C40", "ply": ply})
        if move:
            board.push_uci(move)
    return rows


class Grid:
    def __init__(self, case):
        tmp = tempfile.TemporaryDirectory()
        case.addCleanup(tmp.cleanup)
        self.root = tmp.name
        # The pinned "binary" is a wrapper script around the mock engine.
        self.engine = os.path.join(self.root, "engine")
        with open(self.engine, "w") as f:
            f.write(f'#!/bin/sh\nexec "{sys.executable}" "{MOCK}" ok\n')
        os.chmod(self.engine, stat.S_IRWXU)
        pin = {"name": "MockEngine", "version": "1",
               "sha256": [grid.sha256_file(self.engine)]}
        params = {"depth": 14, "multipv": 5, "lichess_min_depth": 14, "lichess_min_mpv": 5}
        self.manifest = plan_shards.write(self.root, queue_rows(), pin, params)
        self.submission = os.path.join(self.root, "grid", "submissions", "s0001.tester.jsonl")

    def work(self, *extra):
        argv = ["--root", self.root, "--contributor", "tester", "--engine", self.engine,
                "--threads", "1", "--max-minutes", "5", "--max-shards", "1", *extra]
        return quiet(worker_stub.main, argv)

    def records(self):
        return grid.read_jsonl(self.submission)

    def rewrite(self, records):
        with open(self.submission, "w") as f:
            f.writelines(json.dumps(r) + "\n" for r in records)
