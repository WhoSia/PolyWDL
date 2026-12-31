//! One failed spot-check can set aside all of a contributor's shards.

mod common;

use common::audit::{audited, honest, params, submitted};
use common::TestGrid;
use polywdl::sha256::sha256_hex;
use polywdl::shard_ban::{record_failure, Policy};
use polywdl::shard_select::SourceMode::PinnedOnly;
use polywdl::shard_source::{load, load_policy};

const BAN: Policy = Policy {
    require_spot_check: false,
    quarantine_contributor: true,
};

/// An honest grid whose submission belongs to `who`.
fn by(who: &str, name: &str) -> TestGrid {
    let records: Vec<String> = honest()
        .iter()
        .map(|r| r.replace("\"tester\"", &format!("\"{who}\"")))
        .collect();
    let grid = TestGrid::new(name, "1", &records);
    let body: String = records.iter().map(|r| format!("{r}\n")).collect();
    let file = format!("s0001.{who}.jsonl");
    grid.write(&format!("grid/submissions/{file}"), &body);
    let old = std::fs::read_to_string(grid.0.join("grid/verified/s0001.json")).unwrap();
    grid.write(
        "grid/verified/s0001.json",
        &old.replace("s0001.tester.jsonl", &file),
    );
    if who != "tester" {
        std::fs::remove_file(grid.0.join("grid/submissions/s0001.tester.jsonl")).unwrap_or(());
    }
    assert!(old.contains(&sha256_hex(body.as_bytes())));
    grid
}

fn forged_root(name: &str) -> TestGrid {
    let mut records = honest();
    records[0] = records[0].replace("\"e2e4\",\"cp\":0", "\"e2e4\",\"cp\":300");
    let grid = submitted(name, &records);
    audited(&grid, params('a', 10), &honest());
    grid
}

#[test]
fn a_failure_spreads_to_the_same_contributor_only() {
    let bad = forged_root("ban-bad");
    let same = by("tester", "ban-same");
    let other = by("alice", "ban-other");
    let roots = [bad.0.clone(), same.0.clone(), other.0.clone()];
    let without = load(&roots, PinnedOnly).unwrap().report;
    assert_eq!(without.quarantined.len(), 1);
    let with = load_policy(&roots, PinnedOnly, BAN).unwrap().report;
    let out: Vec<usize> = with.quarantined.iter().map(|q| q.root).collect();
    assert_eq!(out, [0, 1]);
    assert!(with.quarantined[1].reason.contains("contributor tester"));
}

#[test]
fn a_recorded_failure_outlives_the_shard_that_failed() {
    let grid = by("Tester", "ban-record");
    let roots = std::slice::from_ref(&grid.0);
    record_failure(&grid.0, "s0009.tester.jsonl", 2).unwrap();
    assert!(load(roots, PinnedOnly).is_ok());
    let error = load_policy(roots, PinnedOnly, BAN).err().unwrap();
    assert!(error.contains("contributor Tester failed"), "{error}");
}

#[test]
fn records_must_name_the_contributor_of_their_file() {
    let records: Vec<String> = honest()
        .iter()
        .map(|r| r.replace("\"tester\"", "\"alice\""))
        .collect();
    let grid = TestGrid::new("ban-name", "1", &records);
    let error = load(std::slice::from_ref(&grid.0), PinnedOnly)
        .err()
        .unwrap();
    assert!(error.contains("differs from the file name"), "{error}");
}
