//! End-to-end CLI tests for `polywdl grid-audit` (v0.9.5).

mod common;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use common::{record, TestGrid, BIN_SHA};
use polywdl::sha256::sha256_hex;

const P: &str = "pinned_sf";

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_polywdl")
}

fn write(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

fn field(record: &str, key: &str) -> String {
    record
        .split(&format!("\"{key}\":\""))
        .nth(1)
        .unwrap()
        .split('"')
        .next()
        .unwrap()
        .to_string()
}

/// `(key, fen)` task line of a record, with an optional ply.
fn task_line(record: &str, ply: Option<i64>) -> String {
    let (key, fen) = (field(record, "key"), field(record, "fen"));
    match ply {
        Some(p) => format!("{{\"key\":\"{key}\",\"fen\":\"{fen}\",\"ply\":{p}}}\n"),
        None => format!("{{\"key\":\"{key}\",\"fen\":\"{fen}\"}}\n"),
    }
}

/// Rename a record's shard id (the fixture always says s0001).
fn in_shard(record: &str, id: &str) -> String {
    record.replace("\"shard_id\":\"s0001\"", &format!("\"shard_id\":\"{id}\""))
}

