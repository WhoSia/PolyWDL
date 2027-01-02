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


