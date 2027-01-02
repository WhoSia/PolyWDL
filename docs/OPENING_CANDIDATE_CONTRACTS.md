# Opening candidate contracts

Status: merged into `main` (v0.11.0). These are the data contracts
between the candidate seeder, the Lichess data fetchers and the child
evaluator. Read with `docs/CHESSBASE_CHILD_EVAL_DESIGN.md`.

## 1. Tablebase contract (positions of at most 7 pieces)

`seed_opening_candidates.py --tablebase` asks the Lichess tablebase for any
position with at most 7 pieces (kings included). The request is
`https://tablebase.lichess.ovh/standard?fen=<full FEN>`.

The response is read as:

- `category`: the outcome for the side to move (`win`, `cursed-win`, `draw`,
  `blessed-loss`, `loss`).
- `moves[]`: each legal move with `uci`, its `category` from the position after
  that move (the opponent is now to move), and `dtz`, the distance to zeroing.

The seeder keeps at most one move:

| position `category` | kept move | rule |
|---|---|---|
| `win`, `cursed-win` | a move whose child category is `loss` or `blessed-loss` | smallest `abs(dtz)` |
| `draw` | a move whose child category is `draw` | lowest UCI string |
| `loss`, `blessed-loss` | the move with the largest `abs(dtz)` | longest defence |

Ties break on the lower UCI string, so the result is deterministic. A position
above 7 pieces, a missing position, or an unknown category gives no tablebase
answer, and the normal candidates stay in place. The tablebase replaces the
candidate list for that position only.

Status: the contract follows the documented Lichess tablebase response. The
live API was not reachable from the build environment, so the rules are tested
on fixtures only.

## 2. Masters cache format

`data/masters_cache.jsonl` is written by `fetch_lichess_masters_cache.py` and
read by `seed_opening_candidates.py` (automatically when the file exists, or
with `--masters`; `--no-masters` ignores it). One JSON object per line:

```json
{"key":"463b96181691fc9c","fen":"rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq -",
 "source":"masters","white":1200000,"draws":500000,"black":800000,
 "moves":[{"uci":"e2e4","white":520000,"draws":210000,"black":290000}]}
```

- `key`: the Polyglot key, as 16 hex digits. The seeder uses it directly.
- `fen`: the first four FEN fields, for reading by hand.
- `source`: `masters` or `lichess` (the Human database).
- The totals are the explorer's counts. `moves` has only the UCI and the three
  counts; the seeder takes games as `white + draws + black`.

Fixture: `tests/fixtures/lichess_masters_response.json`, written from the
documented explorer response shape. It is not a recorded live response.

## 3. Fetch rules and rate limits

`fetch_lichess_masters_cache.py`:

- Breadth-first from the start position through `--roots` (default `e4, d4,
  c4, Nf3, g3`). A position is queried once. Its children are queued when their
  move has at least `--min-games` games and the ply is below `--max-ply`.
- A position at `--max-ply` is fetched but not expanded.
- Resume: cached positions are not requested again, and their children are still
  walked. A damaged line is skipped.
- Delay: `--delay` seconds before each request (default 1.0).
- HTTP 429: the `Retry-After` header is honoured, otherwise the wait doubles from
  2 s, capped at 120 s. 5xx and network errors back off the same way. After
  `--max-retries` the position is counted as failed, not cached, and is retried
  by the next run.
- `--max-requests` caps one run.

Not verified: the exact rate limit of the public explorer for bulk use. The
host and the key-less `/masters` GET were verified live on 2027-01-02
(`200 OK`, 144 positions fetched by Q522); `/lichess` returned 401 on that
network, so the script counts the HTTP error as a failed request and goes on.
The default delay is conservative, but the first bulk run should still watch
for 429 responses and lower the request rate if they appear.

## 4. Two Lichess fetchers

- `scripts/lichess_fetch.py`: statistics for a given list of FENs / task rows,
  written as `polywdl.lichess_stats.v1` for `polywdl plan-adaptive --stats`.
- `scripts/fetch_lichess_masters_cache.py`: breadth-first automatic expansion
  of the opening tree from `--roots`, written as the explorer-format
  `data/masters_cache.jsonl` that `seed_opening_candidates.py` reads.

Both use the public host `https://explorer.lichess.ovh` and need no account.
