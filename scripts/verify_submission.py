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


