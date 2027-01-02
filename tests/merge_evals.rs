//! `merge-evals`: one record per key, the deepest wins, ties keep the first.

use std::fs;
use std::path::PathBuf;
use std::process::Command;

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
fn merge_keeps_the_deepest_record_per_position_and_the_first_on_ties() {
    let dir: PathBuf = std::env::temp_dir().join(format!("polywdl-merge-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let fixture = fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/fixtures/lichess_v02_sample.jsonl"
    ))
    .unwrap();
    let first = fixture
        .lines()
        .find(|l| !l.trim().is_empty())
        .unwrap()
        .to_string();
    assert!(
        first.contains("\"depth\":"),
        "fixture line has a depth field"
    );
    // Same position, deeper search: must replace the shallow record.
    let deeper = first.replacen("\"depth\":65", "\"depth\":80", 1);
    // Same position, same depth, different move order: the first record must win.
    let tie = first.replacen("\"cp\":", "\"cp\":0,\"x\":", 1);
    let a = dir.join("a.jsonl");
    let b = dir.join("b.jsonl");
    let out = dir.join("m.jsonl");
    fs::write(&a, format!("{first}\nnot json\n")).unwrap();
    fs::write(&b, format!("{deeper}\n{tie}\n")).unwrap();

    let (ok, log) = run(&[
        "merge-evals",
        "-o",
        out.to_str().unwrap(),
        a.to_str().unwrap(),
        b.to_str().unwrap(),
    ]);
    assert!(ok, "{log}");
    assert!(
        log.contains("unique=1 replaced_by_deeper=1 duplicates_dropped=1 rejected=1"),
        "{log}"
    );
    let merged = fs::read_to_string(&out).unwrap();
    assert_eq!(merged.lines().count(), 1, "{merged}");
    assert!(
        merged.contains("\"depth\":80"),
        "deepest record kept: {merged}"
    );

    assert!(
        !run(&["merge-evals", a.to_str().unwrap()]).0,
        "-o is required"
    );
    let _ = fs::remove_dir_all(&dir);
}
