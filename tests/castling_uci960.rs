//! The Lichess eval DB writes PV moves in UCI_Chess960 form (`e1h1`).

use polywdl::fen::Fen;
use polywdl::movegen::Position;

fn pos(fen: &str) -> Position {
    Position::from_fen(&Fen::parse(fen).unwrap())
}

#[test]
fn king_takes_rook_castling_resolves_to_the_standard_move() {
    for (turn, pairs) in [
        ("w", [("e1h1", "e1g1"), ("e1a1", "e1c1")]),
        ("b", [("e8h8", "e8g8"), ("e8a8", "e8c8")]),
    ] {
        let p = pos(&format!("r3k2r/8/8/8/8/8/8/R3K2R {turn} KQkq - 0 1"));
        for (chess960, standard) in pairs {
            let mv = p.legal_move_from_uci(standard);
            assert!(mv.is_some(), "{standard}");
            assert_eq!(p.legal_move_from_uci(chess960), mv, "{chess960}");
        }
    }
}

#[test]
fn a_rook_or_queen_on_the_king_square_is_not_rewritten() {
    let p = pos("7k/8/8/8/8/8/8/4R2K w - - 0 1");
    let mv = p.legal_move_from_uci("e1a1").expect("rook move");
    assert_eq!(mv.to, 0);
}

#[test]
fn castling_without_the_right_stays_illegal() {
    let p = pos("r3k2r/8/8/8/8/8/8/R3K2R w - - 0 1");
    assert_eq!(p.legal_move_from_uci("e1h1"), None);
}
