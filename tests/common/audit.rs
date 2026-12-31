//! A 21-position grid with a commitment, an audit plan and re-evaluations.

use polywdl::audit_check::draw;
use polywdl::audit_header::{header_path, Header};
use polywdl::audit_sample::{AuditParams, Sample};
use polywdl::sha256::sha256_hex;
use polywdl::shard_manifest::Grid;

use super::{record, TestGrid};

pub const NAME: &str = "s0001.tester.jsonl";
pub const NONCE: &str = "0123456789abcdef0123456789abcdef";

pub fn honest() -> Vec<String> {
    let mut out = vec![record("pinned_sf", "", "e2e4", 14, 1000)];
    for from in "abcdefgh".chars() {
        for to in [3, 4] {
            let first = format!("{from}2{from}{to}");
            out.push(record("pinned_sf", &first, "b8c6", 14, 1000));
        }
    }
    for first in ["b1a3", "b1c3", "g1f3", "g1h3"] {
        out.push(record("pinned_sf", first, "e7e5", 14, 1000));
    }
    out
}

pub fn params(seed: char, epsilon_permille: i64) -> AuditParams {
    AuditParams {
        seed: seed.to_string().repeat(64),
        epsilon_permille,
        gap_cp: 150,
        blunder_cp: 150,
    }
}

pub fn commit(grid: &TestGrid, body: &str) {
    let commitment = sha256_hex(format!("{NONCE}\n{body}").as_bytes());
    let text = format!("{{\"commitment\":\"{commitment}\"}}");
    grid.write("grid/commits/s0001.tester.json", &text);
    grid.write("grid/reveals/s0001.tester.nonce", NONCE);
}

/// Submit `records` under a commitment and a receipt.
pub fn submitted(name: &str, records: &[String]) -> TestGrid {
    let grid = TestGrid::new(name, "1", records);
    let body: String = records.iter().map(|r| format!("{r}\n")).collect();
    commit(&grid, &body);
    grid
}

/// Plan an audit and answer it from `truth`; returns the drawn sample.
pub fn audited(grid: &TestGrid, p: AuditParams, truth: &[String]) -> Sample {
    let body = std::fs::read(grid.0.join("grid/submissions").join(NAME)).unwrap();
    let header = Header {
        shard_id: "s0001".to_string(),
        submission: NAME.to_string(),
        submission_sha256: sha256_hex(&body),
        params: p,
    };
    let opened = Grid::open(&grid.0).unwrap();
    let (_, sample) = draw(&opened, &header).unwrap();
    let path = header_path(&grid.0, "s0001");
    grid.write("grid/spot_checks/s0001.json", &header.to_json());
    let wanted: Vec<String> = sample.keys().iter().map(|k| format!("{k:016x}")).collect();
    let again: String = truth
        .iter()
        .filter(|r| wanted.iter().any(|k| r.contains(k.as_str())))
        .map(|r| format!("{r}\n"))
        .collect();
    std::fs::write(path.with_extension("jsonl"), again).unwrap();
    sample
}
