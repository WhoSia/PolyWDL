//! The Wave 2 shape (18 shards, 6,996 tasks, plies 2..29) through `grid-audit`
//! and `book-diff`. The positions are seeded random legal walks, so the test
//! is deterministic and needs no server output.

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use polywdl::movegen::{Move, Position};
use polywdl::polyglot::square_name;
use polywdl::sha256::sha256_hex;

const TOTAL: usize = 6996;
const SHARDS: usize = 18;
const BIN_SHA: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

/// xorshift64: the same sequence on every run.
struct Rng(u64);

impl Rng {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n as u64) as usize
    }
}

fn uci(mv: Move) -> String {
    format!("{}{}", square_name(mv.from), square_name(mv.to))
}

/// Non-promotion legal moves (promotions are left out of the fixture).
fn plain_moves(pos: &Position) -> Vec<Move> {
    pos.legal_moves()
        .into_iter()
        .filter(|m| m.promo == 0)
        .collect()
}

/// `TOTAL` distinct positions, each reached at ply 2..=29, with two legal PVs.
fn positions() -> Vec<(Position, usize, Vec<Move>)> {
    let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    while out.len() < TOTAL {
        let target = 2 + rng.below(28);
        let mut pos = Position::start();
        for ply in 1..=target {
            let moves = plain_moves(&pos);
            if moves.is_empty() {
                break;
            }
            pos = pos.apply(moves[rng.below(moves.len())]);
            let next = plain_moves(&pos);
            if ply >= 2 && out.len() < TOTAL && next.len() >= 2 && seen.insert(pos.zobrist()) {
                out.push((pos.clone(), ply, next));
            }
        }
    }
    out
}

fn record(id: &str, pos: &Position, pvs: &[Move]) -> String {
    let pv = |m: &Move| {
        format!(
            "{{\"move\":\"{}\",\"cp\":0,\"eval_wdl\":[500,400,100]}}",
            uci(*m)
        )
    };
    format!(
        "{{\"schema\":\"polywdl.eval_shard.v1\",\"shard_id\":\"{id}\",\"key\":\"{:016x}\",\
         \"fen\":\"{}\",\"source\":\"pinned_sf\",\"engine_name\":\"Mock\",\"engine_version\":\"1\",\
         \"engine_sha256\":\"{BIN_SHA}\",\"depth\":14,\"multipv\":2,\"nodes\":1000,\"hash_mb\":16,\
         \"threads\":1,\"contributor\":\"tester\",\"timestamp\":\"2026-12-31T00:00:00+00:00\",\
         \"pvs\":[{},{}]}}",
        pos.zobrist(),
        pos.to_fen_fields(),
        pv(&pvs[0]),
        pv(&pvs[1]),
    )
}

/// Write an 18-shard root in the Wave 2 layout: tasks with `ply`, manifest,
/// one submission and one receipt per shard.
fn write_wave2(root: &Path) {
    let all = positions();
    let (mut listed, mut plan) = (Vec::new(), Vec::new());
    let mut rest = all.as_slice();
    for s in 0..SHARDS {
        let size = if s < 6 { 388 } else { 389 };
        let (now, later) = rest.split_at(size);
        rest = later;
        let id = format!("s{:04}", s + 1);
        let tasks: String = now
            .iter()
            .map(|(p, ply, _)| {
                format!(
                    "{{\"key\":\"{:016x}\",\"fen\":\"{}\",\"ply\":{ply}}}\n",
                    p.zobrist(),
                    p.to_fen_fields()
                )
            })
            .collect();
        let body: String = now
            .iter()
            .map(|(p, _, pvs)| format!("{}\n", record(&id, p, pvs)))
            .collect();
        write(&root.join(format!("tasks/shards/{id}.jsonl")), &tasks);
        listed.push(format!(
            "{{\"id\":\"{id}\",\"file\":\"{id}.jsonl\",\"sha256\":\"{}\"}}",
            sha256_hex(tasks.as_bytes())
        ));
        plan.push((id, body, size));
    }
    let manifest = format!(
        "{{\"schema\":\"polywdl.shards.v1\",\"engine\":{{\"name\":\"Mock\",\"version\":\"1\",\
         \"sha256\":[\"{BIN_SHA}\"]}},\"params\":{{\"depth\":14,\"multipv\":2,\
         \"lichess_min_depth\":14,\"lichess_min_mpv\":2}},\"shards\":[{}]}}",
        listed.join(",")
    );
    write(&root.join("tasks/shards/manifest.json"), &manifest);
    let manifest_sha = sha256_hex(manifest.as_bytes());
    for (id, body, records) in plan {
        write(
            &root.join(format!("grid/submissions/{id}.tester.jsonl")),
            &body,
        );
        let receipt = format!(
            "{{\"shard_id\":\"{id}\",\"submission\":\"{id}.tester.jsonl\",\"records\":{records},\
             \"sha256\":\"{}\",\"strict_engine\":true,\"manifest_sha256\":\"{manifest_sha}\"}}",
            sha256_hex(body.as_bytes())
        );
        write(&root.join(format!("grid/verified/{id}.json")), &receipt);
    }
}

fn write(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

fn run(args: &[&str]) -> (bool, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_polywdl"))
        .args(args)
        .output()
        .unwrap();
    (
        out.status.success(),
        format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        ),
    )
}

fn scratch() -> PathBuf {
    let dir = std::env::temp_dir().join(format!("polywdl-wave2-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn wave2_shape_passes_grid_audit_and_diffs_books() {
    let dir = scratch();
    let root = dir.join("wave2");
    write_wave2(&root);
    let r = root.to_str().unwrap();
    let old = dir.join("old.bin");
    let new = dir.join("new.bin");

    let (built, log) = run(&["build-book", "--shards", r, "-o", old.to_str().unwrap()]);
    assert!(built, "{log}");
    let (ok, text) = run(&["grid-audit", "--shards", r, "--book", old.to_str().unwrap()]);
    assert!(ok, "{text}");
    for needle in [
        "roots=1 mode=pinned-only engine=Mock 1 max_ply=30",
        "root 0: shards=18 receipts=18 missing=0 quarantined=0 tasks=6996 ply=2..29 boundary=0",
        "total: tasks=6996 records=6996 positions=6996 duplicates=0 cross_root=0 unverified_submissions=0",
        "reproducible=true",
        "yield root 0: ",
        "audit: problems=0",
    ] {
        assert!(text.contains(needle), "missing {needle:?}\n{text}");
    }

    let (built, log) = run(&[
        "build-book",
        "--shards",
        r,
        "--tau",
        "2.0",
        "-o",
        new.to_str().unwrap(),
    ]);
    assert!(built, "{log}");
    let (ok, diff) = run(&["book-diff", old.to_str().unwrap(), new.to_str().unwrap()]);
    assert!(ok, "{diff}");
    assert!(
        diff.contains("old_positions=") && diff.contains("added_positions=0 removed_positions=0"),
        "{diff}"
    );
    assert!(diff.contains("mean_tv="), "{diff}");
    let _ = fs::remove_dir_all(&dir);
}
