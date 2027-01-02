#!/usr/bin/env python3
"""Opening-tree pages (Mermaid + PGN/FEN/Polyglot per node) and FEN/PGN subtree search.

Default: writes docs/tree/eco-A..E.md (one per ECO letter) and one page per
classical line. --fen or --pgn prints the Mermaid subtree at that position.
Positions with no eval in --evals are unexplored and sit behind dotted edges.
"""

import argparse
import os
import re
import sys

from tree_eval import key_fen, load_eval_index
from uci_records import board_from_fen
from tree_model import add_line, find_fen, find_pgn, read_rows, start_node
from tree_render import mermaid, page

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
ECO = os.path.join(ROOT, "fixtures", "openings_sample.tsv")
CLASSICAL = os.path.join(ROOT, "fixtures", "classical_lines.tsv")


def build(lines, evals):
    root = start_node(evals)
    for _, sans in lines:
        add_line(root, sans, evals)
    return root


def write_pages(out_dir, eco, classical, evals, evals_name):
    os.makedirs(out_dir, exist_ok=True)
    count = 0
    for letter in "ABCDE":
        rows = [r for r in eco if r[0][:1] == letter]
        if not rows:
            continue
        source = (f"출처: `fixtures/openings_sample.tsv` (ECO {letter}, {len(rows)}줄) · "
                  f"평가: `{evals_name}` (깊이 최대 블록). 점선 = 평가 없음(미탐색).")
        path = os.path.join(out_dir, f"eco-{letter}.md")
        _write(path, page(f"ECO {letter}", build(rows, evals), source))
        count += 1
    for i, (family, sans) in enumerate(classical, 1):
        slug = re.sub(r"[^a-z0-9]+", "-", family.lower()).strip("-")
        source = (f"출처: `fixtures/classical_lines.tsv` ({family}) · "
                  f"평가: `{evals_name}`. 점선 = 평가 없음(미탐색).")
        path = os.path.join(out_dir, f"classical-{i:02d}-{slug}.md")
        _write(path, page(family, build([(family, sans)], evals), source))
        count += 1
    return count


def _write(path, text):
    with open(path, "w", encoding="utf-8") as f:
        f.write(text)


def main(argv=None):
    p = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    p.add_argument("--evals", required=True, help="Lichess-schema eval JSONL")
    p.add_argument("--out-dir", default=os.path.join(ROOT, "docs", "tree"))
    search = p.add_mutually_exclusive_group()
    search.add_argument("--fen", help="print the Mermaid subtree at this position")
    search.add_argument("--pgn", help="print the Mermaid subtree at the end of this line")
    args = p.parse_args(argv)
    evals = load_eval_index(args.evals)
    eco, classical = read_rows(ECO, 2), read_rows(CLASSICAL, 1)
    if args.fen or args.pgn:
        root = build(eco + classical, evals)
        node = (find_fen(root, key_fen(board_from_fen(args.fen))) if args.fen
                else find_pgn(root, args.pgn))
        if node is None:
            print("not in the tree: no line or position matches", file=sys.stderr)
            return 1
        print(mermaid(node, "검색 노드"))
        return 0
    count = write_pages(args.out_dir, eco, classical, evals, os.path.basename(args.evals))
    print(f"wrote {count} pages to {args.out_dir}", file=sys.stderr)
    return 0


if __name__ == "__main__":
    sys.exit(main())
