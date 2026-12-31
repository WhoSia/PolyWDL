//! The manifest may pin binaries as a list or per platform.

mod common;

use common::audit::honest;
use common::{TestGrid, BIN_SHA};
use polywdl::sha256::sha256_hex;
use polywdl::shard_select::SourceMode::PinnedOnly;
use polywdl::shard_source::load;

#[test]
fn a_platform_map_pins_the_same_binary_as_a_list() {
    let grid = TestGrid::new("pin-map", "1", &honest());
    let path = grid.0.join("tasks/shards/manifest.json");
    let list = std::fs::read_to_string(&path).unwrap();
    let map = list.replace(
        &format!("[\"{BIN_SHA}\"]"),
        &format!("{{\"linux\": \"{BIN_SHA}\"}}"),
    );
    assert_ne!(map, list, "the fixture pins a list");
    let roots = std::slice::from_ref(&grid.0);
    let before = load(roots, PinnedOnly).unwrap().jsonl;
    // The receipt names the manifest it was verified against.
    let receipt = grid.0.join("grid/verified/s0001.json");
    let stale = std::fs::read_to_string(&receipt).unwrap();
    let renewed = stale.replace(&sha256_hex(list.as_bytes()), &sha256_hex(map.as_bytes()));
    std::fs::write(&path, map).unwrap();
    assert!(
        load(roots, PinnedOnly).is_err(),
        "a new pin voids old receipts"
    );
    std::fs::write(&receipt, renewed).unwrap();
    assert_eq!(load(roots, PinnedOnly).unwrap().jsonl, before);
}
