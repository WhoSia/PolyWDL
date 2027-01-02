//! `check-evals`: counts ok, rejected, duplicate, endgame and depth records.

use std::fs;
use std::path::PathBuf;
use std::process::Command;

const EG_FEN: &str = "4k3/8/8/8/8/8/4P3/R3K2r w - - 0 1"; // 5 pieces

fn run(args: &[&str]) -> (bool, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_polywdl"))
        .args(args)
        .output()
        .expect("run polywdl");
    (
        out.status.success(),
        format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        ),
    )
}

#[test]
fn check_evals_counts_ok_rejected_duplicate_and_endgame_records() {
    let dir: PathBuf = std::env::temp_dir().join(format!("polywdl-check-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let fixture = fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/fixtures/lichess_v02_sample.jsonl"
    ))
    .unwrap();
    let valid = fixture
        .lines()
        .find(|l| !l.trim().is_empty())
        .unwrap()
        .to_string();
    // The same record with its FEN replaced by a 5-piece endgame.
    let start = valid.find("\"fen\":\"").unwrap() + 7;
    let end = start + valid[start..].find('"').unwrap();
    let endgame = format!("{}{EG_FEN}{}", &valid[..start], &valid[end..]);
    let input = dir.join("in.jsonl");
    let body = format!("{valid}\n{endgame}\n{{not json\n\n{valid}\n");
    fs::write(&input, body).unwrap();
    let json = dir.join("r.json");

    let (ok, out) = run(&[
        "check-evals",
        input.to_str().unwrap(),
        "--json",
        json.to_str().unwrap(),
    ]);
    assert!(ok, "{out}");
    assert!(
        out.contains("check-evals: lines=4 ok=3 rejected=1 duplicate_keys=1"),
        "{out}"
    );
    assert!(out.contains("endgame_le7=1"), "{out}");
    assert!(out.contains("pieces: min=5 max=32"), "{out}");
    assert!(out.contains("rejected line 3"), "{out}");

    let text = fs::read_to_string(&json).unwrap();
    assert!(
        text.contains("\"schema\":\"polywdl.checkevals.v1\""),
        "{text}"
    );
    assert!(text.contains("\"endgame_le7\":1"), "{text}");
    assert!(text.contains("\"5\":1"), "{text}");

    assert!(!run(&["check-evals"]).0, "an input file is required");
    assert!(!run(&["check-evals", input.to_str().unwrap(), "--bogus"]).0);
    let _ = fs::remove_dir_all(&dir);
}
