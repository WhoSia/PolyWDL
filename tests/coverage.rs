//! Seed survival classification on small hand-made books.

use std::collections::HashMap;

use polywdl::book::read_book_bytes;
use polywdl::build::{accumulate, build_book_from_jsonl, BuildConfig, CutCounts};
use polywdl::coverage::{classify, Evidence, Fate};
use polywdl::movegen::Position;
use polywdl::openings::SeedSet;
use polywdl::sha256::Sha256;

fn key(moves: &str) -> u64 {
    let mut pos = Position::start();
    for m in moves.split_whitespace() {
        pos = pos.apply_uci(m).unwrap();
    }
    pos.zobrist()
}

/// A record after `moves` whose PVs are `(move, White-POV cp)`.
fn record(moves: &str, pvs: &[(&str, i32)]) -> String {
    let mut pos = Position::start();
    for m in moves.split_whitespace() {
        pos = pos.apply_uci(m).unwrap();
    }
    let pvs: Vec<String> = pvs
        .iter()
        .map(|(m, cp)| format!("{{\"cp\":{cp},\"line\":\"{m}\"}}"))
        .collect();
    format!(
        "{{\"fen\":\"{}\",\"evals\":[{{\"pvs\":[{}],\"knodes\":1,\"depth\":20}}]}}\n",
        pos.to_fen_fields(),
        pvs.join(",")
    )
}

fn evidence(moves: &[&str], accepted: bool) -> Evidence {
    let pos = Position::start();
    Evidence {
        accepted,
        pv_moves: moves
            .iter()
            .map(|m| pos.encode_polyglot(pos.legal_move_from_uci(m).unwrap()))
            .collect(),
    }
}

#[test]
fn every_fate_is_told_apart() {
    // Book: only 1.e4 from the start (1.a4 is in the PVs but cut off).
    let db = record("", &[("e2e4", 30), ("a2a4", -300)]) + &record("a2a4", &[("e7e5", -300)]);
    let mut bytes = Vec::new();
    let cfg = BuildConfig::default();
    build_book_from_jsonl(db.as_bytes(), &mut bytes, &cfg).unwrap();
    let entries = read_book_bytes(&bytes).unwrap();

    let mut seeds = SeedSet::default();
    seeds
        .add_tsv("A\tx\t1. e4 e5\nA\ty\t1. a4 e5\nA\tz\t1. d4 d5\n", 30)
        .unwrap();
    let mut found = HashMap::from([
        (key(""), evidence(&["e2e4", "a2a4"], true)),
        (
            key("a2a4"),
            Evidence {
                accepted: true,
                ..Evidence::default()
            },
        ),
    ]);
    let out = classify(&seeds, &entries, &found, 30);
    let got = |m: &str| {
        (
            out[&key(m)].fate,
            out[&key(m)].reachable,
            out[&key(m)].stop_ply,
        )
    };
    assert_eq!(out.len(), seeds.queue().len());
    assert_eq!(got(""), (Fate::InBook, true, 0));
    assert_eq!(got("e2e4"), (Fate::MissingEval, true, 1));
    assert_eq!(got("e2e4 e7e5"), (Fate::MissingEval, false, 1));
    assert_eq!(got("a2a4"), (Fate::Cutoff, false, 0));
    assert_eq!(got("a2a4 e7e5"), (Fate::Cutoff, false, 0));
    assert_eq!(got("d2d4 d7d5"), (Fate::NotInPv, false, 0));

    found.insert(key("e2e4"), Evidence::default());
    assert_eq!(
        classify(&seeds, &entries, &found, 30)[&key("e2e4")].fate,
        Fate::RejectedEval
    );
    found.insert(key("e2e4"), evidence(&[], true));
    assert_eq!(
        classify(&seeds, &entries, &found, 1)[&key("e2e4")].fate,
        Fate::MaxPly
    );
}

#[test]
fn cutoff_removals_are_counted_by_the_limit_exceeded() {
    let db = record("", &[("e2e4", 30), ("a2a4", -300)]);
    let (nodes, _) =
        accumulate(db.as_bytes(), &BuildConfig::default(), &mut Sha256::new()).unwrap();
    let both = CutCounts {
        both: 1,
        ..CutCounts::default()
    };
    assert_eq!(nodes[&key("")].cut, both);
}
