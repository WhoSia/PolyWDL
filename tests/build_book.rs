//! End-to-end CLI tests for the v0.2 `build-book` command.

use std::fs;
use std::io::Write;
use std::process::{Command, Stdio};

const FIXTURE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/fixtures/lichess_v02_sample.jsonl"
);

fn strip_wall_time(manifest: &str) -> String {
    manifest
        .lines()
        .map(|line| {
            if line.trim_start().starts_with("\"wall_time_ms\"") {
                "  \"wall_time_ms\": 0".to_string()
            } else {
                line.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn cli_build_book_is_deterministic_from_file_and_stdin() {
    let bin = env!("CARGO_BIN_EXE_polywdl");
    let dir = std::env::temp_dir().join(format!("polywdl_build_book_{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let book_a = dir.join("a.bin");
    let book_b = dir.join("b.bin");
    let man_a = dir.join("a.manifest.json");
    let man_b = dir.join("b.manifest.json");

    let out_a = Command::new(bin)
        .args(["build-book", FIXTURE, "-o"])
        .arg(&book_a)
        .output()
        .unwrap();
    assert!(
        out_a.status.success(),
        "{}",
        String::from_utf8_lossy(&out_a.stderr)
    );
    let stdout = String::from_utf8(out_a.stdout).unwrap();
    for needle in [
        "build-book: model=sf19",
        "tau=1 ",
        "cutoff_u=5 ",
        "cutoff_cp=150 ",
        "beta=0 ",
        "multipv=5 ",
        "max_ply=30 ",
        "quant_sum=65000 ",
        "input: lines=49 blank=0 skipped=0 filtered_out=0",
        "pass1: accepted=48 duplicates=1 illegal_pv=0 no_candidates=0",
        "pass2: visited=129 book_positions=44 entries=130 illegal_dropped=0 \
         unreachable_dropped=4 beyond_max_ply_dropped=0 dropped_entries=9 max_ply_reached=17",
        "output: bytes=2080",
    ] {
        assert!(stdout.contains(needle), "missing {needle:?} in\n{stdout}");
    }
    assert!(
        man_a.exists(),
        "default manifest path is <book>.manifest.json"
    );

    // Second run through stdin must produce the same bytes and manifest.
    let input = fs::read(FIXTURE).unwrap();
    let mut child = Command::new(bin)
        .args(["build-book", "-o"])
        .arg(&book_b)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(&input).unwrap();
    let out_b = child.wait_with_output().unwrap();
    assert!(
        out_b.status.success(),
        "{}",
        String::from_utf8_lossy(&out_b.stderr)
    );

    let bytes_a = fs::read(&book_a).unwrap();
    let bytes_b = fs::read(&book_b).unwrap();
    assert_eq!(bytes_a.len(), 2080);
    assert_eq!(bytes_a, bytes_b, "deterministic .bin bytes");

    let json_a = fs::read_to_string(&man_a).unwrap();
    let json_b = fs::read_to_string(&man_b).unwrap();
    assert_eq!(
        strip_wall_time(&json_a),
        strip_wall_time(&json_b),
        "deterministic manifest"
    );
    assert!(json_a.contains("\"bytes\": 2080"), "{json_a}");
    assert!(json_a.contains("\"max_ply_reached\": 17"), "{json_a}");

    // sha256 of the book is the SHA-256 of the written bytes.
    let digest = polywdl::sha256::sha256_hex(&bytes_a);
    assert!(
        json_a.contains(&format!("\"sha256\": \"{digest}\"")),
        "{json_a}"
    );

    fs::remove_dir_all(&dir).ok();
}

#[test]
fn cli_build_book_options_and_errors() {
    let bin = env!("CARGO_BIN_EXE_polywdl");
    let dir = std::env::temp_dir().join(format!("polywdl_build_opts_{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let book = dir.join("c.bin");
    let manifest = dir.join("c.manifest.json");

    let out = Command::new(bin)
        .args(["build-book", FIXTURE, "-o"])
        .arg(&book)
        .arg("--manifest")
        .arg(&manifest)
        .args(["--max-ply", "4", "--multipv", "3", "--min-depth", "40"])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let json = fs::read_to_string(&manifest).unwrap();
    for needle in [
        "\"max_ply\": 4",
        "\"multipv\": 3",
        "\"min_depth\": 40",
        "\"records_filtered_out\": 2",
        "\"book_positions\": 10",
        "\"max_ply_reached\": 4",
    ] {
        assert!(json.contains(needle), "missing {needle} in\n{json}");
    }
    assert!(book.exists());

    // Unknown option -> exit code 2.
    let bad = Command::new(bin)
        .args(["build-book", FIXTURE, "-o"])
        .arg(&book)
        .arg("--bogus")
        .output()
        .unwrap();
    assert_eq!(bad.status.code(), Some(2));

    // Invalid numeric option -> exit code 2.
    let bad = Command::new(bin)
        .args(["build-book", FIXTURE, "-o"])
        .arg(&book)
        .args(["--tau", "0"])
        .output()
        .unwrap();
    assert_eq!(bad.status.code(), Some(2));

    // Missing -o -> exit code 2.
    let bad = Command::new(bin)
        .args(["build-book", FIXTURE])
        .output()
        .unwrap();
    assert_eq!(bad.status.code(), Some(2));

    fs::remove_dir_all(&dir).ok();
}

#[test]
fn cli_build_book_profile_sets_defaults_and_flags_override() {
    let bin = env!("CARGO_BIN_EXE_polywdl");
    let dir = std::env::temp_dir().join(format!("polywdl_build_profile_{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let book = dir.join("p.bin");
    let manifest = dir.join("p.manifest.json");

    let out = Command::new(bin)
        .args(["build-book", FIXTURE, "-o"])
        .arg(&book)
        .arg("--manifest")
        .arg(&manifest)
        .args(["--profile", "sharp", "--tau", "0.8"])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8(out.stdout).unwrap();
    assert!(
        stdout.contains("tau=0.8 cutoff_u=2 cutoff_cp=60"),
        "{stdout}"
    );
    let json = fs::read_to_string(&manifest).unwrap();
    for needle in [
        "\"profile\": \"sharp\"",
        "\"tau\": 0.8",
        "\"cutoff_delta_u\": 2.0",
        "\"cutoff_delta_cp\": 60",
    ] {
        assert!(json.contains(needle), "missing {needle} in\n{json}");
    }

    // Every preset name is accepted; an unknown one exits 2.
    for name in ["balanced", "wide", "tournament"] {
        let ok = Command::new(bin)
            .args(["build-book", FIXTURE, "-o"])
            .arg(&book)
            .args(["--profile", name])
            .output()
            .unwrap();
        assert!(ok.status.success(), "{name} failed");
    }
    let bad = Command::new(bin)
        .args(["build-book", FIXTURE, "-o"])
        .arg(&book)
        .args(["--profile", "hyper"])
        .output()
        .unwrap();
    assert_eq!(bad.status.code(), Some(2));

    fs::remove_dir_all(&dir).ok();
}
