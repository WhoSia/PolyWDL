//! Source priority, tie-break, engine pin and null preservation.

mod common;

use common::{record, TestGrid};
use polywdl::build::{build_book_from_jsonl, BuildConfig};
use polywdl::shard_select::SourceMode::{PinnedOnly, PinnedPlusLichessPrior as Plus};
use polywdl::shard_source::load;

const P: &str = "pinned_sf";
const L: &str = "lichess_cloud";

#[test]
fn priors_fill_gaps_but_never_replace_pinned() {
    let grid = TestGrid::new("prior", "1", &[record(P, "", "e2e4", 14, 1000)]);
    let deeper = record(L, "", "d2d4", 99, 0);
    let gap = record(L, "e2e4", "e7e5", 20, 0);
    grid.prior(&[deeper.clone(), gap.clone()]);
    let roots = std::slice::from_ref(&grid.0);

    let only = load(roots, PinnedOnly).unwrap();
    assert_eq!(only.report.pinned_positions, 1);
    assert_eq!(only.report.lichess_prior_positions, 0);
    assert_eq!(only.jsonl.lines().count(), 1);

    let plus = load(roots, Plus).unwrap();
    assert_eq!(plus.report.lichess_prior_positions, 1);
    assert_eq!(plus.report.priors_shadowed, 1);
    assert!(plus.jsonl.contains("e2e4") && !plus.jsonl.contains("d2d4"));
    // Chosen lines are verbatim, so their nulls stay nulls.
    assert!(plus.selected.lines().any(|l| l == gap));
    assert!(gap.contains("\"nodes\":null") && gap.contains("\"engine_name\":null"));
    assert!(!plus.selected.contains(&deeper));

    let mut bytes = Vec::new();
    let cfg = BuildConfig::default();
    let report = build_book_from_jsonl(plus.jsonl.as_bytes(), &mut bytes, &cfg).unwrap();
    assert_eq!(report.pass2.book_positions, 2);
}

#[test]
fn shallow_or_narrow_priors_are_not_used() {
    let grid = TestGrid::new("shallow", "1", &[record(P, "", "e2e4", 14, 1)]);
    let shallow = record(L, "e2e4", "e7e5", 13, 0);
    let narrow = record(L, "d2d4", "d7d5", 30, 0).replace("\"multipv\":2", "\"multipv\":1");
    grid.prior(&[shallow, narrow]);
    let out = load(std::slice::from_ref(&grid.0), Plus).unwrap();
    assert_eq!(out.report.priors_below_threshold, 2);
    assert_eq!(out.report.lichess_prior_positions, 0);
}

#[test]
fn pinned_tie_break_is_depth_then_nodes_then_line_order() {
    for (name, a, b, winner) in [
        ("depth", ("e2e4", 20, 1), ("d2d4", 15, 9), "e2e4"),
        ("nodes", ("e2e4", 15, 1), ("d2d4", 15, 9), "d2d4"),
        ("line", ("e2e4", 15, 5), ("d2d4", 15, 5), "d2d4"),
    ] {
        let one = TestGrid::new(&format!("{name}-a"), "1", &[record(P, "", a.0, a.1, a.2)]);
        let two = TestGrid::new(&format!("{name}-b"), "1", &[record(P, "", b.0, b.1, b.2)]);
        let forward = load(&[one.0.clone(), two.0.clone()], PinnedOnly).unwrap();
        let backward = load(&[two.0.clone(), one.0.clone()], PinnedOnly).unwrap();
        assert!(forward.jsonl.contains(winner), "{name}: {}", forward.jsonl);
        assert_eq!(forward.selected, backward.selected, "{name}");
        assert_eq!(forward.report.pinned_extra_records, 1);
    }
}

#[test]
fn mixed_engine_versions_are_refused() {
    let one = TestGrid::new("v1", "1", &[record(P, "", "e2e4", 14, 1)]);
    let two = TestGrid::new("v2", "2", &[record(P, "", "d2d4", 14, 1)]);
    for mode in [PinnedOnly, Plus] {
        let error = load(&[one.0.clone(), two.0.clone()], mode).err().unwrap();
        assert!(error.contains("mixed engines"), "{error}");
    }
}
