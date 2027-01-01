//! Promotions must round-trip through standard UCI text.

use polywdl::movegen::Position;

#[test]
fn every_promotion_round_trips_through_uci() {
    // White pawn on a7 promotes on a8; the king on a1 keeps the position legal.
    let fen = polywdl::fen::Fen::parse("8/P7/8/8/8/8/8/k1K5 w - - 0 1").unwrap();
    let pos = Position::from_fen(&fen);
    let promos: Vec<String> = pos
        .legal_moves()
        .into_iter()
        .filter(|m| m.promo != 0)
        .map(|m| m.to_uci())
        .collect();
    let mut sorted = promos.clone();
    sorted.sort();
    assert_eq!(sorted, ["a7a8b", "a7a8n", "a7a8q", "a7a8r"]);
    for uci in &promos {
        let after = pos.apply_uci(uci).unwrap();
        assert_ne!(
            after.zobrist(),
            pos.zobrist(),
            "{uci} must change the position"
        );
    }
}
