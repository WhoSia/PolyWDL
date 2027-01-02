//! Reach-phase planning (v1.0): log-space reach, sharpness, phases and the
//! endgame tunnel.
//!
//! [`plan_lanes`] reuses the v0.9 transposition DAG ([`expand_with`]) and adds
//! what the flat `plan-doe` frontier lacks:
//!
//! * `log_r(s)` — `ln R(s)`, the book reach probability summed over every path
//!   in log space ([`log_sum_exp`]), so a deep node never underflows to 0.
//! * `sharp(s)` — `1 / (1 + gap(s) / gap_scale)` from the WDL expected-score
//!   gap between the best and the second-best move: a small gap (a sharp
//!   contest) raises the priority `R * sharp`.
//! * [`Phase`] — `endgame` (pieces <= endgame_pieces, material first), else
//!   `opening` (ply <= 24), else `middlegame`.
//! * [`tunnel_from`] — the **endgame tunnel**: a beam descent from a
//!   high-reach middlegame anchor that prefers captures, then the top PV, and
//!   stops at a position with at most `endgame_pieces` pieces. A position
//!   missing from the master (or evaluated shallower than `min_depth`) stops
//!   the path and becomes a tunnel task.
//!
//! The plan returns three task lanes — opening (ordered by the `plan-doe`
//! priority), middlegame (ordered by `R * sharp`) and endgame (tunnel tasks
//! first, then endgame frontier by priority).

use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};

use crate::doe::config::{piece_count, DoeConfig};
use crate::doe::dag::{NodeStatus, ReachDag};
use crate::doe::evalmap::{EvalMap, EvalRecord};
use crate::doe::expand::{expand_with, PlanReport};
use crate::doe::freq::FreqTable;
use crate::fen::Fen;
use crate::movegen::Position;
use crate::weighting::{assign_weights, expected_score_u, WeightConfig};
use crate::zobrist::START_POSITION_KEY;

/// Last ply that still counts as the opening (`ply <= 24`).
pub const OPENING_MAX_PLY: u32 = 24;
/// Default material threshold of the endgame phase and the tunnel goal.
pub const DEFAULT_ENDGAME_PIECES: u32 = 12;
/// Default scale of the gap term in WDL `u` points: `sharp = 1/(1+gap/scale)`.
pub const DEFAULT_GAP_SCALE: f64 = 1.0;
/// Default beam width of the endgame tunnel descent.
pub const DEFAULT_TUNNEL_BEAM: usize = 2;
/// Default cap on tunnel steps from one anchor (safety bound).
pub const DEFAULT_TUNNEL_MAX_STEPS: usize = 128;
/// Default number of tunnel anchors (highest-reach middlegame nodes).
pub const DEFAULT_TUNNEL_ANCHORS: usize = 8;
/// Default cap on the tasks kept in one lane list.
pub const DEFAULT_MAX_TASKS: usize = 500;

/// Game phase of a position: material decides first, then the ply.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Phase {
    Opening,
    Middlegame,
    Endgame,
}

impl Phase {
    pub const ALL: [Phase; 3] = [Phase::Opening, Phase::Middlegame, Phase::Endgame];

    /// `endgame` when `pieces <= endgame_pieces` (material decides), else
    /// `opening` when `ply <= OPENING_MAX_PLY`, else `middlegame`.
    /// `endgame_pieces == 0` switches the endgame class off.
    pub fn classify(ply: u32, pieces: u32, endgame_pieces: u32) -> Phase {
        if endgame_pieces > 0 && pieces > 0 && pieces <= endgame_pieces {
            Phase::Endgame
        } else if ply <= OPENING_MAX_PLY {
            Phase::Opening
        } else {
            Phase::Middlegame
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Phase::Opening => "opening",
            Phase::Middlegame => "middlegame",
            Phase::Endgame => "endgame",
        }
    }
}

