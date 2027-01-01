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

/// A grid of the given shards: `(id, task lines, records)`; no records means
/// the shard was declared but never submitted (a missing shard).
fn write_grid(dir: &Path, shards: &[(&str, String, Vec<String>)]) {
    let mut listed = Vec::new();
    for (id, tasks, _) in shards {
        write(&dir.join(format!("tasks/shards/{id}.jsonl")), tasks);
        let sha = sha256_hex(tasks.as_bytes());
        listed.push(format!(
            "{{\"id\":\"{id}\",\"file\":\"{id}.jsonl\",\"sha256\":\"{sha}\"}}"
        ));
    }
    let manifest = format!(
        "{{\"schema\":\"polywdl.shards.v1\",\"engine\":{{\"name\":\"Mock\",\"version\":\"1\",\
         \"sha256\":[\"{BIN_SHA}\"]}},\"params\":{{\"depth\":14,\"multipv\":2,\
         \"lichess_min_depth\":14,\"lichess_min_mpv\":2}},\"shards\":[{}]}}",
        listed.join(",")
    );
    write(&dir.join("tasks/shards/manifest.json"), &manifest);
    let manifest_sha = sha256_hex(manifest.as_bytes());
    for (id, _, records) in shards {
        if records.is_empty() {
            continue;
        }
        let body: String = records.iter().map(|r| format!("{r}\n")).collect();
        write(
            &dir.join(format!("grid/submissions/{id}.tester.jsonl")),
            &body,
        );
        let receipt = format!(
            "{{\"shard_id\":\"{id}\",\"submission\":\"{id}.tester.jsonl\",\"records\":{},\
             \"sha256\":\"{}\",\"strict_engine\":true,\"manifest_sha256\":\"{manifest_sha}\"}}",
            records.len(),
            sha256_hex(body.as_bytes())
        );
        write(&dir.join(format!("grid/verified/{id}.json")), &receipt);
    }
}

fn temp_grid(tag: &str) -> (TestGrid, PathBuf) {
    let dir = std::env::temp_dir().join(format!("polywdl_ga_{tag}_{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    (TestGrid(dir.clone()), dir)
}

fn run(args: &[&str]) -> std::process::Output {
    Command::new(bin()).args(args).output().unwrap()
}

