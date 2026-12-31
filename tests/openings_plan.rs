//! Opening seeds and the Stockfish plan, on the CC0 fixture plus synthetic
//! eval records.

use polywdl::openings::{Seed, SeedSet};
use polywdl::plan::{required_lines, scan};
use polywdl::plan_json::{reuse_row, todo_row};
use polywdl::zobrist::{hash_fen_str, START_POSITION_KEY};

const TSV: &str = include_str!("../fixtures/openings_sample.tsv");
const START: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq -";

fn seeds(tsv: &str, max_ply: u32) -> SeedSet {
    let mut set = SeedSet::default();
    set.add_tsv(tsv, max_ply).unwrap();
    set
}

fn record(depth: i32, moves: &[&str]) -> String {
    let pvs: Vec<String> = moves
        .iter()
        .map(|m| format!("{{\"cp\":10,\"line\":\"{m}\"}}"))
        .collect();
    format!(
        "{{\"fen\":\"{START}\",\"evals\":[{{\"pvs\":[{}],\"knodes\":7,\"depth\":{depth}}}]}}",
        pvs.join(",")
    )
}

fn root<'a>(queue: &[&'a Seed]) -> &'a Seed {
    queue[0]
}

#[test]
fn fixture_replays_into_a_prioritized_queue() {
    let set = seeds(TSV, 30);
    let queue = set.queue();
    assert_eq!(set.opening_lines, 35);
    assert_eq!(queue.len(), 207);
    assert_eq!(root(&queue).key, START_POSITION_KEY);
    assert_eq!(root(&queue).lines, 35);
    assert!(queue.windows(2).all(|w| w[0].lines >= w[1].lines));
    assert!(queue.iter().all(|s| s.ply < 30));
    for s in &queue {
        assert_eq!(hash_fen_str(&s.fen).unwrap(), s.key, "{}", s.fen);
    }
}

#[test]
fn transpositions_merge_and_max_ply_bounds_the_seeds() {
    let tsv = "A\tx\t1. Nf3 d5 2. g3\nB\ty\t1. g3 d5 2. Nf3\n";
    let set = seeds(tsv, 30);
    // start, 1.Nf3, 1.g3, 1...d5 (x2), and one shared final position
    assert_eq!(set.queue().len(), 6);
    assert_eq!(set.queue().iter().filter(|s| s.lines == 2).count(), 2);
    assert_eq!(seeds(tsv, 1).queue().len(), 1);
    assert!(SeedSet::default().add_tsv("A\tx\t1. e5\n", 30).is_err());
}

#[test]
fn only_deep_and_wide_blocks_are_reused() {
    let set = seeds(TSV, 30);
    let queue = set.queue();
    let five = ["e2e4", "d2d4", "g1f3", "c2c4", "g2g3"];
    let run = |db: String| scan(db.as_bytes(), &queue, 5, 14).unwrap();
    let key = START_POSITION_KEY;

    // A deeper single-PV record must not hide the qualifying 5-PV one.
    let (found, bad) = run(format!(
        "{}\n{}\n",
        record(40, &five[..1]),
        record(14, &five)
    ));
    assert_eq!(bad, 0);
    let (fen, block, effort) = found[&key].reuse.as_ref().unwrap();
    assert_eq!((effort.depth, effort.pv_lines), (14, 5));
    assert!(reuse_row(fen, block).ends_with("\"knodes\":7,\"depth\":14}]}"));

    for db in [record(13, &five), record(30, &five[..4])] {
        assert!(run(db).0[&key].reuse.is_none());
    }
    // Duplicate or illegal first moves do not count as PV lines.
    let (found, _) = run(record(30, &["e2e4", "e2e4", "e2e5", "d2d4", "c2c4"]));
    assert_eq!(found[&key].widest.unwrap().pv_lines, 3);
}

#[test]
fn todo_rows_say_why_and_what_the_db_had() {
    let set = seeds(TSV, 30);
    let queue = set.queue();
    let seed = root(&queue);
    let (found, bad) = scan(
        format!("not json\n{}\n", record(9, &["e2e4"])).as_bytes(),
        &queue,
        5,
        14,
    )
    .unwrap();
    assert_eq!(bad, 1);
    let row = todo_row(seed, 1, found.get(&seed.key), 5, 14);
    assert!(row.contains("\"reason\":\"insufficient\""));
    assert!(row.contains("\"deepest\":{\"depth\":9,\"knodes\":7,\"pv_lines\":1}"));
    assert!(todo_row(seed, 1, None, 5, 14).contains("\"reason\":\"missing\""));
    assert_eq!(required_lines(seed, 5), 5);
}
