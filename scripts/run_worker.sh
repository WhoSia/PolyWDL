#!/bin/sh
# PolyWDL@home one-line worker. Dry run by default; --run leases a shard and evaluates it.
#   ./scripts/run_worker.sh --handle alice --engine /opt/sf19/stockfish [--shard s0001] [--hash 64] --run
# Steps: pin verdict, lease, todo, runner (threads 1), bundle (which also commits).
# Run the same command again to resume an interrupted shard. No network, no install.
# POLYWDL_ROOT and POLYWDL_PINS override at_home and profiles/engine_pins.json (tests).
set -eu
HANDLE=""; ENGINE=""; SHARD=""; HASH=64; RUN=0
ROOT="${POLYWDL_ROOT:-at_home}"; PINS="${POLYWDL_PINS:-profiles/engine_pins.json}"
while [ $# -gt 0 ]; do
  case "$1" in
    --handle) HANDLE=$2; shift 2 ;;
    --engine) ENGINE=$2; shift 2 ;;
    --shard) SHARD=$2; shift 2 ;;
    --hash) HASH=$2; shift 2 ;;
    --run) RUN=1; shift ;;
    *) echo "unknown option: $1" >&2; exit 2 ;;
  esac
done
if [ -z "$HANDLE" ] || [ -z "$ENGINE" ]; then
  echo "usage: run_worker.sh --handle NAME --engine PATH [--shard S] [--hash MB] [--run]" >&2
  exit 2
fi
case "$HASH" in ''|*[!0-9]*) echo "--hash must be a number" >&2; exit 2 ;; esac
if [ "$HASH" -lt 1 ] || [ "$HASH" -gt 4096 ]; then echo "--hash must be 1..4096" >&2; exit 2; fi
cd "$(dirname "$0")/.."
[ -f "$ENGINE" ] || { echo "engine not found: $ENGINE" >&2; exit 2; }
SHA=$(python3 -c 'import hashlib,sys; print(hashlib.sha256(open(sys.argv[1],"rb").read()).hexdigest())' "$ENGINE")
grep -q "\"$SHA\"" "$PINS" || { echo "not a pinned Stockfish 19 binary (sha256 $SHA)" >&2; exit 2; }
[ -f "$ROOT/tasks/shards/manifest.json" ] || { echo "no manifest in $ROOT yet" >&2; exit 2; }
if [ "$RUN" -eq 0 ]; then
  echo "dry run: pin ok ($SHA). Nothing written. Add --run to evaluate one shard."
  exit 0
fi
mkdir -p "$ROOT/grid/work"
if [ -n "$SHARD" ]; then
  SID=$(python3 scripts/shard_claim.py --root "$ROOT" claim --handle "$HANDLE" --shard "$SHARD")
else
  SID=$(python3 scripts/shard_claim.py --root "$ROOT" claim --handle "$HANDLE")
fi
TODO="$ROOT/grid/work/$SID.todo.jsonl"; OUT="$ROOT/grid/work/$SID.$HANDLE.jsonl"
python3 scripts/shard_claim.py --root "$ROOT" todo --shard "$SID" -o "$TODO"
python3 scripts/run_stockfish_todo.py "$TODO" -o "$OUT" --engine "$ENGINE" \
  --threads 1 --hash "$HASH" --limit 0 --max-retries 3
echo "bundle for $SID, commit these files only:"
python3 scripts/shard_claim.py --root "$ROOT" bundle --shard "$SID" --handle "$HANDLE" \
  --evals "$OUT" --engine "$ENGINE" --hash "$HASH"
echo "after the commit PR is merged, reveal the nonce with the submission:"
echo "  python3 scripts/commit_submission.py reveal $OUT --root $ROOT"
