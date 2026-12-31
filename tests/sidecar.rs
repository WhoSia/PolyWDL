//! `build-book --sidecar`: optional metadata that never changes the `.bin`.

use std::process::Command;

use polywdl::sha256::sha256_hex;

fn build(dir: &std::path::Path, name: &str, extra: &[&str]) -> Vec<u8> {
    let book = dir.join(name);
    let status = Command::new(env!("CARGO_BIN_EXE_polywdl"))
        .args(["build-book", "fixtures/lichess_v02_sample.jsonl", "-o"])
        .arg(&book)
        .args(extra)
        .status()
        .unwrap();
    assert!(status.success());
    std::fs::read(book).unwrap()
}

#[test]
fn sidecar_is_optional_and_leaves_the_book_unchanged() {
    let dir = std::env::temp_dir().join(format!("polywdl-sidecar-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let plain = build(&dir, "plain.bin", &[]);
    assert!(!dir.join("plain.bin.polywdl.json").exists());
    let book = build(&dir, "side.bin", &["--sidecar"]);
    assert_eq!(plain, book);

    let json = std::fs::read_to_string(dir.join("side.bin.polywdl.json")).unwrap();
    assert!(json.contains("\"schema\": \"polywdl.sidecar.v1\""));
    assert!(json.contains(&format!("\"book_sha256\": \"{}\"", sha256_hex(&book))));
    assert!(json.contains(
        "\"tau\":1.0,\"cutoff_delta_u\":5.0,\"cutoff_delta_cp\":150,\
         \"cutoff_rule\":\"and\",\"beta\":0.0,\"max_ply\":30,\"multipv\":5"
    ));
    assert!(json.contains("\"min_pv_lines\":"));
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn honesty_counts_positions_short_of_pv_lines() {
    use polywdl::sidecar::{SearchHonesty, SearchInfo};
    let p = |depth, pv_lines, short_of_lines| SearchInfo {
        depth,
        pv_lines,
        short_of_lines,
    };
    let h =
        SearchHonesty::summarize([p(10, 1, true), p(20, 5, false), p(40, 3, false)].into_iter())
            .unwrap();
    assert_eq!((h.min_pv_lines, h.shallow_pv_count), (1, 1));
    assert_eq!((h.depth_min, h.depth_median, h.depth_max), (10, 20, 40));
    assert_eq!(h.below_shallow_depth, 1);
    assert_eq!(SearchHonesty::summarize(std::iter::empty()), None);
}
