#!/usr/bin/env python3
"""Fill data/masters_cache.jsonl from the Lichess Opening Explorer (resumable).

Role: breadth-first expansion of the opening tree into the cache read by
seed_opening_candidates.py; `lichess_fetch.py` fetches the same host for a
given FEN list (`plan-adaptive --stats`). `GET .../masters` answered 200 OK
without a key (2027-01-02, Q522).

Breadth-first from the start position, through the root moves (default
1.e4 1.d4 1.c4 1.Nf3 1.g3). Each position is queried once; its children are
queued when their move has at least --min-games games and the ply is below
--max-ply. The output is the explorer-format cache read by
seed_opening_candidates.py: one JSON per line, {"key", "fen", "moves": [{uci,
white, draws, black}]} with the totals.

Resume: positions already in the cache are not requested again, but their
children are still walked, so an interrupted run continues where it stopped.
A partial last line is skipped. Failed positions are not written and are
retried by the next run.

Rate limits: --delay seconds before every request; HTTP 429 honours
Retry-After, otherwise exponential backoff; 5xx and network errors back off
too. The exact limits are not verified offline; see
docs/OPENING_CANDIDATE_CONTRACTS.md, section 3.

Network access is behind `fetch(url) -> (status, body_bytes, headers)`, so
the tests run without the network. Standard library plus python-chess.
"""
import argparse
import json
import os
import sys
import time
import urllib.error
import urllib.parse
import urllib.request
from collections import deque

import chess
import chess.polyglot

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
DEFAULT_OUT = os.path.join(ROOT, "data", "masters_cache.jsonl")
DEFAULT_ROOTS = ["e4", "d4", "c4", "Nf3", "g3"]
ENDPOINTS = {
    "masters": "https://explorer.lichess.ovh/masters",
    "lichess": "https://explorer.lichess.ovh/lichess",
}
BACKOFF_CAP = 120.0


def board_fen(board):
    return " ".join(board.fen().split()[:4]) + " 0 1"


def query_url(base, source, board):
    params = {"fen": board_fen(board), "moves": 30, "topGames": 0, "recentGames": 0}
    if source == "lichess":
        params.update({"speeds": "blitz,rapid,classical", "ratings": "1600,1800,2000,2200,2500"})
    return f"{base}?{urllib.parse.urlencode(params)}"


def http_fetch(url, timeout=20.0):
    """Default transport: (status, body, headers). Errors come back as statuses."""
    req = urllib.request.Request(url, headers={"User-Agent": "polywdl-masters-cache/0.1"})
    try:
        with urllib.request.urlopen(req, timeout=timeout) as resp:
            return resp.status, resp.read(), dict(resp.headers)
    except urllib.error.HTTPError as err:
        return err.code, err.read() if err.fp else b"", dict(err.headers or {})
    except (urllib.error.URLError, TimeoutError, OSError):
        return 0, b"", {}


def parse_response(body):
    """Explorer JSON -> (white, draws, black, moves) or None if the body is unusable."""
    try:
        data = json.loads(body.decode("utf-8"))
    except (ValueError, UnicodeDecodeError):
        return None
    if not isinstance(data, dict) or "moves" not in data:
        return None
    moves = []
    for m in data["moves"]:
        if "uci" not in m:
            return None
        moves.append({"uci": m["uci"], "white": int(m.get("white", 0)),
                      "draws": int(m.get("draws", 0)), "black": int(m.get("black", 0))})
    return int(data.get("white", 0)), int(data.get("draws", 0)), int(data.get("black", 0)), moves


def load_cache(path):
    """Existing cache: key -> record. A damaged line (e.g. an interrupted write) is skipped."""
    cache = {}
    if not os.path.exists(path):
        return cache
    with open(path, encoding="utf-8") as f:
        for line in f:
            if not line.strip():
                continue
            try:
                rec = json.loads(line)
            except ValueError:
                continue
            if "key" in rec and "moves" in rec:
                cache[int(rec["key"], 16)] = rec
    return cache


def get_with_retries(url, fetch, max_retries, sleep, log):
    """Body bytes of a successful request, or None after the retries run out."""
    delay = 2.0
    for attempt in range(max_retries + 1):
        status, body, headers = fetch(url)
        if status == 200:
            return body
        if status == 429:
            wait = float(headers.get("Retry-After", delay))
        elif status == 0 or status >= 500:
            wait = delay
        else:
            log(f"giving up: HTTP {status}")
            return None
        if attempt == max_retries:
            break
        log(f"HTTP {status}; waiting {wait:.0f}s (retry {attempt + 1}/{max_retries})")
        sleep(min(wait, BACKOFF_CAP))
        delay = min(delay * 2, BACKOFF_CAP)
    return None


def crawl(args, fetch, sleep, log):
    cache = load_cache(args.out)
    stats = {"requested": 0, "cached": 0, "failed": 0, "written": 0, "illegal": 0}
    start = chess.Board()
    queue = deque([(start, 0)])
    for san in args.roots:
        board = chess.Board()
        try:
            board.push_san(san)
        except ValueError:
            raise SystemExit(f"bad root move: {san}")
        queue.append((board, 1))
    seen = set()
    base = ENDPOINTS[args.source] if args.endpoint is None else args.endpoint
    with open(args.out, "a", encoding="utf-8", newline="\n") as out:
        while queue:
            board, ply = queue.popleft()
            key = chess.polyglot.zobrist_hash(board)
            if key in seen:
                continue
            seen.add(key)
            rec = cache.get(key)
            if rec is None:
                if args.max_requests and stats["requested"] >= args.max_requests:
                    log("request budget reached")
                    break
                sleep(args.delay)
                body = get_with_retries(query_url(base, args.source, board), fetch,
                                        args.max_retries, sleep, log)
                stats["requested"] += 1
                parsed = parse_response(body) if body is not None else None
                if parsed is None:
                    stats["failed"] += 1
                    moves = None
                else:
                    white, draws, black, moves = parsed
                    rec = {"key": f"{key:016x}", "fen": " ".join(board.fen().split()[:4]),
                           "source": args.source, "white": white, "draws": draws,
                           "black": black, "moves": moves}
                    cache[key] = rec
                    out.write(json.dumps(rec, separators=(",", ":")) + "\n")
                    out.flush()
                    stats["written"] += 1
            else:
                stats["cached"] += 1
                moves = rec["moves"]
            if moves is None or ply >= args.max_ply:
                continue
            for m in moves:
                games = m["white"] + m["draws"] + m["black"]
                if games < args.min_games:
                    continue
                try:
                    move = chess.Move.from_uci(m["uci"])
                except ValueError:
                    stats["illegal"] = stats.get("illegal", 0) + 1
                    continue
                if move not in board.legal_moves:
                    stats["illegal"] = stats.get("illegal", 0) + 1
                    continue
                child = board.copy(stack=False)
                child.push(move)
                queue.append((child, ply + 1))
    return stats


def parse_args(argv):
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--out", default=DEFAULT_OUT)
    ap.add_argument("--source", choices=sorted(ENDPOINTS), default="masters")
    ap.add_argument("--endpoint", default=None, help="override the explorer base URL")
    ap.add_argument("--roots", type=lambda s: [x for x in s.split(",") if x], default=DEFAULT_ROOTS)
    ap.add_argument("--max-ply", type=int, default=12,
                    help="positions at this ply are fetched but not expanded")
    ap.add_argument("--min-games", type=int, default=50)
    ap.add_argument("--delay", type=float, default=1.0, help="seconds before each request")
    ap.add_argument("--max-requests", type=int, default=0, help="0 = no budget")
    ap.add_argument("--max-retries", type=int, default=5)
    return ap.parse_args(argv)


def main(argv=None):
    args = parse_args(argv)
    os.makedirs(os.path.dirname(os.path.abspath(args.out)), exist_ok=True)
    stats = crawl(args, http_fetch, time.sleep, lambda m: print(m, file=sys.stderr))
    print(f"masters cache: requested={stats['requested']} cached={stats['cached']} "
          f"written={stats['written']} failed={stats['failed']} -> {args.out}")
    return 1 if stats["failed"] else 0


if __name__ == "__main__":
    raise SystemExit(main())
