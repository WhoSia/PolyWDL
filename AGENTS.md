# AGENTS.md — PolyWDL thin router

Read this first, then only the file your task needs. This is a **public**
repository: never add personal paths, hostnames, account names, internal IDs,
or secrets.

## Where things are

- Design, math, format contract, v0.2 plan: `docs/DESIGN_V0_1.md`
- Overview and confirmed build defaults: `README.md`
- Rust core: `src/` — `wdl.rs`, `weighting.rs`, `fen.rs`, `zobrist.rs`,
  `zobrist_table.rs` (generated), `polyglot.rs`, `book.rs`, `eval.rs`,
  `main.rs`
- Python tools: `scripts/audit_book.py`, `scripts/test_audit_book.py`,
  `scripts/verify_with_python_chess.py`
- Fixtures / tests: `fixtures/zobrist_vectors.tsv`,
  `fixtures/sample_eval.jsonl`, `tests/roundtrip.rs`

## Commands

```sh
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --check
python3 scripts/test_audit_book.py
cargo run --release -- build-sample fixtures/sample_eval.jsonl -o /tmp/sample.bin
python3 scripts/audit_book.py /tmp/sample.bin --strict
python3 scripts/verify_with_python_chess.py --book /tmp/sample.bin  # pip install chess
```

## Invariants (do not break)

1. The `.bin` is standard, spec-pure Polyglot: 16-byte big-endian `>QHHI`,
   keys ascending, weights descending within a key, `learn = 0`,
   `weight >= 1`, per-position sum ≤ 65,535 (PolyWDL emits 65,000), castling
   `e1h1` / `e1a1` / `e8h8` / `e8a8`. No consumer-specific workarounds.
2. Production defaults in `src/weighting.rs`: tau 1.0, cutoff Δu ≤ 5.0 AND
   Δcp ≤ 150, beta 0.0, MultiPV 5, max_ply 30, quant sum 65,000. The best
   move is never dropped; ties break on the lower move code.
3. `src/zobrist_table.rs` is generated from python-chess
   `POLYGLOT_RANDOM_ARRAY` — never hand-edit. The hash must match
   `fixtures/zobrist_vectors.tsv` (28 vectors, incl. EP and castling).
4. Zero external Rust dependencies (std only, offline `cargo test`).
5. License is not chosen yet: do not add a `LICENSE` file or Cargo `license`
   field.
6. WDL formulas and coefficients follow `docs/DESIGN_V0_1.md` §4.

## Conventions

- Commit small and atomic (one logical change), git author and committer
  `WhoSia <71053804+WhoSia@users.noreply.github.com>`, no AI trailers.
- Every behavior change needs a test; keep `cargo fmt` and clippy clean.
- Do not add `.github/workflows/` unless the token has `workflows` permission.
- v0.1 `build-sample` does not expand a tree; BFS + `max_ply` is v0.2 work.

## Public-repo hygiene

- No usernames, hostnames, local paths, tokens, or internal tracker IDs.
  Lucas Chess appears only as one example consumer.
- Keep fixtures tiny; never commit a large `.bin` (build sample books on the fly).
