//! Counters of a shard build, for the manifest and sidecar.

use crate::shard_quarantine::{Quarantined, SpotStats};

/// What the shard input contributed, for the manifest and sidecar.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SourceReport {
    pub engine: (String, String),
    pub pinned_positions: usize,
    pub lichess_prior_positions: usize,
    /// Extra pinned records that lost the tie-break.
    pub pinned_extra_records: usize,
    /// Usable priors ignored because a pinned record exists.
    pub priors_shadowed: usize,
    pub priors_below_threshold: usize,
    pub unverified_submissions: usize,
    pub quarantined: Vec<Quarantined>,
    pub spot_check: SpotStats,
}
