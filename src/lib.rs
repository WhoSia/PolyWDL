//! PolyWDL — Stockfish WDL-weighted Polyglot opening books.
//!
//! The crate is dependency-free (`std` only):
//!
//! * [`wdl`] — Stockfish 19 / 17.1 material-based WDL model (`uci.cpp`).
//! * [`weighting`] — expected-score softmax, blunder cutoff, `u16` quantization.
//! * [`fen`] — minimal FEN reader (placement, turn, castling, en passant).
//! * [`zobrist`] — Polyglot Zobrist hash over the official 781-entry table.
//! * [`polyglot`] — 16-byte big-endian entry and move codec.
//! * [`book`] — strict ordered writer, in-memory reader, binary-search lookup.
//! * [`eval`] — Lichess eval JSONL selection and the `build-sample` pipeline.
//! * [`movegen`] — legal move generation, position transitions and legality.
//! * [`build`] — v0.2 `build-book`: streaming pass 1 + BFS pass 2 + manifest.
//! * [`sha256`] — minimal SHA-256 for the deterministic build manifest.
//! * [`doe`] — v0.9 drop-out expansion planner (priority heap, DAG reach merge, tiers).
//! * [`reach`] — v1.0 reach-phase lanes: log reach, sharpness, phases, endgame tunnel.

pub mod adaptive;
pub mod audit_check;
pub mod audit_header;
pub mod audit_sample;
pub mod book;
pub mod book_diff;
pub mod book_stats;
pub mod build;
pub mod closure;
pub mod coverage;
pub mod doe;
pub mod eval;
pub mod fen;
pub mod history;
pub mod json;
pub mod json_fields;
pub mod movegen;
pub mod openings;
pub mod plan;
pub mod plan_json;
pub mod polyglot;
pub mod popularity;
pub mod profile;
pub mod reach;
pub mod reach_json;
pub mod san;
pub mod sha256;
pub mod shard_audit;
pub mod shard_ban;
pub mod shard_collect;
pub mod shard_grid;
pub mod shard_manifest;
pub mod shard_priors;
pub mod shard_pv;
pub mod shard_quarantine;
pub mod shard_record;
pub mod shard_report;
pub mod shard_select;
pub mod shard_source;
pub mod shard_tasks;
pub mod sidecar;
pub mod tb7_override;
pub mod wdl;
pub mod weighting;
pub mod zobrist;
mod zobrist_table;

pub use book::{BinaryBook, BookError};
pub use polyglot::Entry;
