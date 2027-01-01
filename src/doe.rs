//! v0.9 drop-out expansion (DOE) frontier planner on a transposition DAG.
//!
//! `plan-doe` orders the evaluation queue by
//! `I(v) = R_dag(v) * B(v) / C(v) * gamma^depth(v)`: the reach probability of
//! a position in the book DAG, its expected new entries `B` and the expected
//! Stockfish cost `C`. Transpositions merge reach into one key (`R_dag`) and
//! an evaluated position is never evaluated again (`evaluated_keys`, cost 0).
//!
//! * [`config`] — `DoeConfig`, the priority formula and the SF19 bench costs
//! * [`heap`] — deterministic max-heap of frontier snapshots
//! * [`dag`] — reach table with probability merging and delta propagation
//! * [`evalmap`] — eval JSONL into key → candidate records
//! * [`expand`] — the expansion loop and its summary
//! * [`report`] — plan JSONL lines and the summary JSON document
//! * [`tier`] — Tier S / M / L presets from the Q260 blueprint
//! * [`freq`] — real-game frequency table for the opt-in `freq-novelty` mode

pub mod config;
pub mod dag;
pub mod evalmap;
pub mod expand;
pub mod freq;
pub mod heap;
pub mod report;
pub mod tier;
