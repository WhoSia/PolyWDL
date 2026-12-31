//! Seeded reproducibility, strata and the suspicious rule.

mod common;

use std::collections::BTreeMap;

use common::audit::{honest, params};
use polywdl::audit_sample::{select, suspicious};
use polywdl::shard_record::Record;

fn records() -> Vec<Record> {
    honest().iter().map(|r| Record::parse(r).unwrap()).collect()
}

#[test]
fn the_same_seed_draws_the_same_positions_in_any_order() {
    let mut list = records();
    let plies = BTreeMap::new();
    let p = params('a', 200);
    let first = select(&list, &plies, "s0001", "c", &p);
    list.reverse();
    assert_eq!(select(&list, &plies, "s0001", "c", &p), first);
    assert_eq!(first.stratified.len(), 5);
    for other in [
        select(&list, &plies, "s0001", "c", &params('b', 200)),
        select(&list, &plies, "s0001", "d", &p),
        select(&list, &plies, "s0002", "c", &p),
    ] {
        assert_ne!(other.stratified, first.stratified);
    }
}

#[test]
fn every_ply_stratum_is_drawn_from() {
    let list = records();
    let plies: BTreeMap<u64, i64> = list
        .iter()
        .enumerate()
        .map(|(i, r)| (r.key, [0, 12, 27][i % 3]))
        .collect();
    let drawn = select(&list, &plies, "s0001", "c", &params('a', 10)).stratified;
    let mut strata: Vec<i64> = drawn.iter().map(|k| plies[k] / 10).collect();
    strata.sort();
    assert_eq!(strata, [0, 1, 2]);
}

#[test]
fn gaps_lopsided_scores_and_mates_are_suspicious() {
    let base = &honest()[0];
    let second = "\"move\":\"a2a3\",\"cp\":0";
    let first = "\"move\":\"e2e4\",\"cp\":0";
    for (from, to, expected) in [
        (second, "\"move\":\"a2a3\",\"cp\":-149", false),
        (second, "\"move\":\"a2a3\",\"cp\":-150", true),
        (first, "\"move\":\"e2e4\",\"cp\":150", true),
        (first, "\"move\":\"e2e4\",\"mate\":3", true),
    ] {
        let r = Record::parse(&base.replace(from, to)).unwrap();
        assert_eq!(suspicious(&r, &params('a', 20)), expected, "{to}");
    }
}
