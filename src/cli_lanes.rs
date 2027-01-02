//! `plan-lanes` — the v1.0 reach-phase lane planner.
//!
//! Reads the eval master JSONL, runs the v0.9 DAG expansion (with the same
//! `--mode`, `--freq` and ply-rule flags as `plan-doe`) and writes the three
//! task lanes (`opening`, `middlegame`, `endgame`), the endgame tunnels and
//! the phase statistics.

use std::fs;
use std::io::{self, BufReader};

use polywdl::doe::config::{DoeConfig, Mode};
use polywdl::doe::evalmap::load;
use polywdl::doe::freq::FreqTable;
use polywdl::reach::{plan_lanes, LaneConfig};
use polywdl::reach_json::{plan_json, summary_json};

/// The parsed and validated `plan-lanes` arguments.
pub struct LaneArgs {
    pub input: Option<String>,
    pub out: Option<String>,
    pub summary_path: Option<String>,
    pub freq_path: Option<String>,
    pub cfg: DoeConfig,
    pub lc: LaneConfig,
}

