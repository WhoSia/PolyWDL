#!/usr/bin/env bash
# End to end: mock engine -> eval JSONL -> book -> coverage. Needs: pip install chess.
set -euo pipefail
cd "$(dirname "$0")/.."
export PYTHONDONTWRITEBYTECODE=1
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
bin=target/release/polywdl
tsv=fixtures/openings_sample.tsv
cargo build --release --quiet
"$bin" plan-stockfish "$tsv" --db /dev/null -o "$tmp/todo.jsonl"
python3 scripts/run_stockfish_todo.py "$tmp/todo.jsonl" -o "$tmp/eval.jsonl" --limit 0 \
  --engine python3 scripts/mock_uci_engine.py
"$bin" build-book "$tmp/eval.jsonl" -o "$tmp/book.bin" >/dev/null
"$bin" coverage "$tsv" --db "$tmp/eval.jsonl" --book "$tmp/book.bin" -o "$tmp/rows.jsonl"
test "$(wc -l < "$tmp/rows.jsonl")" -eq 207
# negative control: a book from other parameters must be refused
if "$bin" coverage "$tsv" --db "$tmp/eval.jsonl" --book "$tmp/book.bin" --max-ply 1 2>/dev/null; then
  echo "coverage accepted a mismatched book" >&2
  exit 1
fi
echo "coverage CLI test: ok"
