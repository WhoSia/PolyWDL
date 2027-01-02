#!/usr/bin/env python3
"""Fetch Lichess Opening Explorer statistics into an offline JSONL cache.

Role: statistics for a given list of FENs / task rows (`plan-adaptive --stats`).
For a breadth-first automatic expansion of the opening tree into the seeder's
explorer-format cache (`data/masters_cache.jsonl`), use
`fetch_lichess_masters_cache.py`. Both call the same public host
`explorer.lichess.ovh`; `/masters` answered 200 OK without a key (2027-01-02).

One `polywdl.lichess_stats.v1` line per position, appended as it arrives, so
an interrupted run resumes where it stopped (positions already in the cache
are skipped). The cache is the input of `polywdl plan-adaptive --stats`.

    python3 scripts/lichess_fetch.py tasks.jsonl -o lichess_stats.jsonl
    python3 scripts/lichess_fetch.py fens.txt -o lichess_stats.jsonl --endpoint both

Input lines are `plan-doe --tasks` rows (or any JSON object with `fen`), or
bare FEN strings. The explorer is a public, key-less endpoint; requests are
spaced by `--delay` seconds (default 1.1, the documented courtesy rate) and
sent one at a time. Standard library only (urllib); no account is needed.
"""

import argparse
import json
import sys
import time
import urllib.error
import urllib.parse
import urllib.request

SCHEMA = "polywdl.lichess_stats.v1"
HOST = "https://explorer.lichess.ovh"
USER_AGENT = "polywdl-lichess-cache/1.0 (opening book statistics cache)"
LICHESS_QUERY = {"variant": "standard", "speeds": "blitz,rapid,classical",
                 "ratings": "1600,1800,2000,2200,2500"}


def explorer_url(endpoint, fen):
    """URL of one explorer answer for `fen` (games tables and games omitted)."""
    query = {"fen": fen, "topGames": "0", "recentGames": "0"}
    if endpoint == "lichess":
        query.update(LICHESS_QUERY)
    return f"{HOST}/{endpoint}?{urllib.parse.urlencode(query)}"


def read_fens(path):
    """FENs of a tasks JSONL (objects with `fen`) or a one-FEN-per-line file."""
    fens = []
    with open(path, encoding="utf-8") as f:
        for line in f:
            text = line.strip()
            if not text:
                continue
            if text.startswith("{"):
                row = json.loads(text)
                fen = row.get("fen")
                if not fen:
                    continue
            else:
                fen = text
            if fen not in fens:
                fens.append(fen)
    return fens


def cached_fens(path):
    """FENs already answered in the cache (any endpoint)."""
    done = set()
    try:
        with open(path, encoding="utf-8") as f:
            for line in f:
                text = line.strip()
                if not text:
                    continue
                try:
                    done.add(json.loads(text)["fen"])
                except (ValueError, KeyError):
                    continue
    except FileNotFoundError:
        pass
    return done


def fetch(url, timeout):
    req = urllib.request.Request(url, headers={"User-Agent": USER_AGENT})
    with urllib.request.urlopen(req, timeout=timeout) as res:
        return json.loads(res.read().decode("utf-8"))


def cache_record(endpoint, fen, answer):
    """One cache line: the explorer answer plus schema, endpoint and FEN."""
    moves = [
        {key: mv[key] for key in ("uci", "san", "white", "draws", "black", "averageRating")
         if key in mv}
        for mv in answer.get("moves", [])
    ]
    white, draws, black = (int(answer.get(k, 0)) for k in ("white", "draws", "black"))
    return {
        "schema": SCHEMA, "endpoint": endpoint, "fen": fen,
        "white": white, "draws": draws, "black": black,
        "total": white + draws + black, "moves": moves,
        "fetched": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime()),
    }


def parse_args(argv):
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("source", help="tasks JSONL (objects with fen) or a FEN-per-line file")
    ap.add_argument("-o", "--out", required=True, help="cache JSONL (appended to)")
    ap.add_argument("--endpoint", choices=("masters", "lichess", "both"), default="masters")
    ap.add_argument("--delay", type=float, default=1.1, help="seconds between requests")
    ap.add_argument("--limit", type=int, default=0, help="most requests this run; 0 = all")
    ap.add_argument("--timeout", type=float, default=30.0)
    args = ap.parse_args(argv)
    if args.delay < 0 or args.limit < 0:
        ap.error("--delay and --limit must be >= 0")
    return args


def main(argv=None):
    args = parse_args(argv)
    endpoints = ("masters", "lichess") if args.endpoint == "both" else (args.endpoint,)
    done = cached_fens(args.out)
    todo = [fen for fen in read_fens(args.source) if fen not in done]
    if args.limit:
        todo = todo[: args.limit]
    sent = written = failed = 0
    with open(args.out, "a", encoding="utf-8", newline="\n") as out:
        for fen in todo:
            for endpoint in endpoints:
                if args.limit and sent >= args.limit:
                    break
                if sent:
                    time.sleep(args.delay)
                sent += 1
                try:
                    answer = fetch(explorer_url(endpoint, fen), args.timeout)
                except urllib.error.HTTPError as err:
                    failed += 1
                    print(f"error {err.code} {endpoint} {fen}", file=sys.stderr)
                    continue
                except (urllib.error.URLError, TimeoutError, ValueError) as err:
                    failed += 1
                    print(f"error {endpoint} {fen}: {err}", file=sys.stderr)
                    continue
                out.write(json.dumps(cache_record(endpoint, fen, answer),
                                     separators=(",", ":")) + "\n")
                out.flush()
                written += 1
    print(f"lichess_fetch: cached_before={len(done)} todo={len(todo)} requests={sent} "
          f"written={written} failed={failed} -> {args.out}")
    return 1 if failed and not written else 0


if __name__ == "__main__":
    sys.exit(main())
