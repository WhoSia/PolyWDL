//! Honest work passes; forged, unopened or edited work is quarantined.

mod common;

use common::audit::{audited, honest, params, submitted, NAME};
use common::TestGrid;
use polywdl::audit_check::audit;
use polywdl::shard_manifest::Grid;
use polywdl::shard_select::SourceMode::PinnedOnly;
use polywdl::shard_source::{load, load_with};

fn forged() -> Vec<String> {
    let mut list = honest();
    list[0] = list[0].replace("\"e2e4\",\"cp\":0", "\"e2e4\",\"cp\":300");
    list
}

fn refusal(grid: &TestGrid) -> String {
    load(std::slice::from_ref(&grid.0), PinnedOnly)
        .err()
        .unwrap()
}

#[test]
fn an_honest_shard_passes_and_is_built() {
    let grid = submitted("honest", &honest());
    audited(&grid, params('a', 200), &honest());
    let out = load_with(std::slice::from_ref(&grid.0), PinnedOnly, true).unwrap();
    let s = &out.report.spot_check;
    assert_eq!((s.passed, s.failed, s.sampled), (1, 0, 5));
    assert!(out.report.quarantined.is_empty());
}

#[test]
fn a_forged_score_is_always_redone_and_quarantines_the_shard() {
    let grid = submitted("forged", &forged());
    let sample = audited(&grid, params('a', 10), &honest());
    assert_eq!(sample.suspicious.len(), 1);
    let found = audit(&Grid::open(&grid.0).unwrap(), "s0001", NAME)
        .unwrap()
        .unwrap();
    assert_eq!(found.mismatches, sample.suspicious);
    assert!(refusal(&grid).contains("spot-check failed on 1"));
}

#[test]
fn one_bad_shard_does_not_stop_a_good_root() {
    let bad = submitted("bad-root", &forged());
    audited(&bad, params('a', 10), &honest());
    let good = submitted("good-root", &honest());
    let out = load(&[bad.0.clone(), good.0.clone()], PinnedOnly).unwrap();
    assert_eq!(out.report.quarantined.len(), 1);
    assert_eq!(out.report.quarantined[0].root, 0);
    assert_eq!(out.report.spot_check.unaudited, 1);
    assert_eq!(out.report.unverified_submissions, 0);
    assert_eq!(out.report.pinned_positions, 21);
}

#[test]
fn unanswered_or_unaudited_shards_stay_out_only_when_required() {
    let grid = submitted("incomplete", &honest());
    let roots = std::slice::from_ref(&grid.0);
    assert!(load_with(roots, PinnedOnly, true).is_err());
    audited(&grid, params('a', 200), &[]);
    let out = load(roots, PinnedOnly).unwrap();
    assert_eq!(out.report.spot_check.incomplete, 1);
    assert_eq!(out.report.spot_check.inconclusive, 5);
    assert!(load_with(roots, PinnedOnly, true).is_err());
}

#[test]
fn a_broken_commitment_quarantines_the_shard() {
    let grid = submitted("commit", &honest());
    audited(&grid, params('a', 200), &honest());
    grid.write("grid/reveals/s0001.tester.nonce", &"f".repeat(32));
    assert!(refusal(&grid).contains("does not open the commitment"));
}
