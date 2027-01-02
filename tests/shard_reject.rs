//! Unverified, stale and damaged input is never built from.

mod common;

use common::{record, TestGrid, BIN_SHA};
use polywdl::json::Json;
use polywdl::shard_select::SourceMode::{PinnedOnly, PinnedPlusLichessPrior as Plus};
use polywdl::shard_source::load;

fn good() -> String {
    record("pinned_sf", "", "e2e4", 14, 1000)
}

fn error(grid: &TestGrid) -> String {
    load(std::slice::from_ref(&grid.0), PinnedOnly)
        .err()
        .unwrap()
}

#[test]
fn a_submission_without_a_receipt_is_not_read() {
    let grid = TestGrid::new("unverified", "1", &[good()]);
    grid.write("grid/submissions/s0001.other.jsonl", "not even json\n");
    let report = load(std::slice::from_ref(&grid.0), PinnedOnly)
        .unwrap()
        .report;
    assert_eq!(report.unverified_submissions, 1);
    std::fs::remove_file(grid.0.join("grid/verified/s0001.json")).unwrap();
    assert!(error(&grid).contains("no verified record"));
}

#[test]
fn edits_after_verification_are_refused() {
    let grid = TestGrid::new("edited", "1", &[good()]);
    let edited = good().replace("e2e4", "d2d4") + "\n";
    grid.write("grid/submissions/s0001.tester.jsonl", &edited);
    assert!(error(&grid).contains("changed after verification"));
    let grid = TestGrid::new("manifest", "1", &[good()]);
    let path = grid.0.join("tasks/shards/manifest.json");
    let manifest = std::fs::read_to_string(&path).unwrap() + "\n";
    std::fs::write(path, manifest).unwrap();
    assert!(error(&grid).contains("stale"));
}

#[test]
fn damaged_records_are_refused_even_with_a_matching_receipt() {
    let other_sha = "b".repeat(64);
    let cases = [
        ("\"e2e4\"", "\"e2e5\"", "illegal move"),
        ("\"depth\":14", "\"depth\":13", "below the shard parameters"),
        (
            "\"engine_name\":\"Mock\"",
            "\"engine_name\":\"Other\"",
            "pin",
        ),
        (BIN_SHA, other_sha.as_str(), "pin"),
        ("\"nodes\":1000", "\"nodes\":null", "nodes"),
        ("[500,400,100]", "[1,1,1]", "eval_wdl"),
        ("\"hash_mb\":16,", "", "fields differ"),
        ("\"pinned_sf\"", "\"lichess_cloud\"", "not a pinned_sf"),
        ("\"depth\":14", "\"depth\":14,\"depth\":99", "duplicate key"),
    ];
    for (i, (from, to, expected)) in cases.into_iter().enumerate() {
        let grid = TestGrid::new(&format!("bad{i}"), "1", &[good()]);
        grid.submit(&(good().replacen(from, to, 1) + "\n"));
        let message = error(&grid);
        assert!(message.contains(expected), "{expected}: {message}");
    }
    let grid = TestGrid::new("torn", "1", &[good()]);
    grid.submit("{\"schema\":");
    assert!(load(std::slice::from_ref(&grid.0), PinnedOnly).is_err());
}

#[test]
fn bad_priors_stop_the_build_only_when_priors_are_read() {
    let grid = TestGrid::new("badprior", "1", &[good()]);
    for bad in [good(), "{".to_string()] {
        grid.prior(&[bad]);
        assert!(load(std::slice::from_ref(&grid.0), Plus).is_err());
        assert!(load(std::slice::from_ref(&grid.0), PinnedOnly).is_ok());
    }
}

#[test]
fn the_json_reader_keeps_null_floats_and_rejects_extra_text() {
    assert_eq!(
        Json::parse("[null,-3,1.5]").unwrap(),
        Json::Arr(vec![Json::Null, Json::Int(-3), Json::Float(1.5)])
    );
    for bad in ["{} x", "[1,]", "{\"a\":1,}", &"[".repeat(40)] {
        assert!(Json::parse(bad).is_err(), "{bad}");
    }
}
