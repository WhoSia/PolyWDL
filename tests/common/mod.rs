//! Small synthetic grids for the shard source tests.
#![allow(dead_code, unused_imports)]

pub mod audit;
mod records;
pub use records::{position, record, BIN_SHA};

use std::fs;
use std::path::PathBuf;

use polywdl::sha256::sha256_hex;

pub struct TestGrid(pub PathBuf);

impl Drop for TestGrid {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

impl TestGrid {
    /// A grid whose one shard holds the positions of `records`.
    pub fn new(name: &str, engine: &str, records: &[String]) -> TestGrid {
        let dir = format!("polywdl-{}-{name}", std::process::id());
        let grid = TestGrid(std::env::temp_dir().join(dir));
        let _ = fs::remove_dir_all(&grid.0);
        let tasks: String = records
            .iter()
            .map(|r| {
                let field = |k: &str| r.split(&format!("\"{k}\":\"")).nth(1).unwrap();
                let value = |k: &str| field(k).split('"').next().unwrap();
                format!(
                    "{{\"key\":\"{}\",\"fen\":\"{}\"}}\n",
                    value("key"),
                    value("fen")
                )
            })
            .collect();
        grid.write("tasks/shards/s0001.jsonl", &tasks);
        let manifest = format!(
            "{{\"schema\":\"polywdl.shards.v1\",\"engine\":{{\"name\":\"Mock\",\
             \"version\":\"{engine}\",\"sha256\":[\"{BIN_SHA}\"]}},\"params\":{{\"depth\":14,\
             \"multipv\":2,\"lichess_min_depth\":14,\"lichess_min_mpv\":2}},\"shards\":[\
             {{\"id\":\"s0001\",\"file\":\"s0001.jsonl\",\"sha256\":\"{}\"}}]}}",
            sha256_hex(tasks.as_bytes())
        );
        grid.write("tasks/shards/manifest.json", &manifest);
        let body: String = records
            .iter()
            .map(|r| {
                r.replace(
                    "\"engine_version\":\"1\"",
                    &format!("\"engine_version\":\"{engine}\""),
                ) + "\n"
            })
            .collect();
        grid.submit(&body);
        grid
    }

    pub fn write(&self, path: &str, text: &str) {
        let path = self.0.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    /// Write the submission and a receipt that matches it.
    pub fn submit(&self, body: &str) {
        self.write("grid/submissions/s0001.tester.jsonl", body);
        let manifest = fs::read(self.0.join("tasks/shards/manifest.json")).unwrap();
        let receipt = format!(
            "{{\"shard_id\":\"s0001\",\"submission\":\"s0001.tester.jsonl\",\"records\":{},\
             \"sha256\":\"{}\",\"strict_engine\":true,\"manifest_sha256\":\"{}\"}}",
            body.lines().count(),
            sha256_hex(body.as_bytes()),
            sha256_hex(&manifest)
        );
        self.write("grid/verified/s0001.json", &receipt);
    }

    pub fn prior(&self, records: &[String]) {
        self.write("grid/priors/a.jsonl", &(records.join("\n") + "\n"));
    }
}
