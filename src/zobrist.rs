//! Polyglot Zobrist hashing over the fixed 781-entry Random64 table.
//!
//! Layout: 768 piece slots (`64 * piece_index + square`, where `piece_index =
//! 2 * (kind - 1) + color_bit` with black = 0 and white = 1), 4 castling
//! rights (768 WK, 769 WQ, 770 BK, 771 BQ), 8 en passant files (772 + file,
//! hashed only when a pawn of the side to move actually attacks the en
//! passant square) and the side to move (780, hashed only when White is to
//! move).

use crate::fen::{Color, Fen, Piece, PieceKind};
use crate::zobrist_table::POLYGLOT_RANDOM;

/// Polyglot key of the starting position.
pub const START_POSITION_KEY: u64 = 0x463b_9618_1691_fc9c;

/// Piece slot index: 0 = black pawn ... 11 = white king.
pub fn piece_index(piece: &Piece) -> usize {
    let kind = match piece.kind {
        PieceKind::Pawn => 0,
        PieceKind::Knight => 1,
        PieceKind::Bishop => 2,
        PieceKind::Rook => 3,
        PieceKind::Queen => 4,
        PieceKind::King => 5,
    };
    let color_bit = match piece.color {
        Color::Black => 0,
        Color::White => 1,
    };
    2 * kind + color_bit
}

/// True when a pawn of the side to move attacks the en passant square.
fn pawn_attacks_ep(fen: &Fen, ep: u8) -> bool {
    let ep_file = ep % 8;
    let ep_rank = ep / 8;
    let pawn_rank = match fen.turn {
        Color::White => match ep_rank.checked_sub(1) {
            Some(r) => r,
            None => return false,
        },
        Color::Black => match ep_rank.checked_add(1) {
            Some(r) if r < 8 => r,
            _ => return false,
        },
    };
    let want = Piece {
        color: fen.turn,
        kind: PieceKind::Pawn,
    };
    for df in [-1i32, 1] {
        let f = ep_file as i32 + df;
        if (0..8).contains(&f) {
            let sq = f as u8 + 8 * pawn_rank;
            if fen.squares[sq as usize] == Some(want) {
                return true;
            }
        }
    }
    false
}

/// Polyglot Zobrist hash of a parsed FEN position.
pub fn hash_fen(fen: &Fen) -> u64 {
    let mut h = 0u64;
    for (sq, slot) in fen.squares.iter().enumerate() {
        if let Some(piece) = slot {
            h ^= POLYGLOT_RANDOM[64 * piece_index(piece) + sq];
        }
    }
    if fen.castling & crate::fen::WK != 0 {
        h ^= POLYGLOT_RANDOM[768];
    }
    if fen.castling & crate::fen::WQ != 0 {
        h ^= POLYGLOT_RANDOM[769];
    }
    if fen.castling & crate::fen::BK != 0 {
        h ^= POLYGLOT_RANDOM[770];
    }
    if fen.castling & crate::fen::BQ != 0 {
        h ^= POLYGLOT_RANDOM[771];
    }
    if let Some(ep) = fen.ep_square {
        if pawn_attacks_ep(fen, ep) {
            h ^= POLYGLOT_RANDOM[772 + (ep % 8) as usize];
        }
    }
    if fen.turn == Color::White {
        h ^= POLYGLOT_RANDOM[780];
    }
    h
}

/// Convenience: parse a FEN string and hash it.
pub fn hash_fen_str(fen: &str) -> Result<u64, String> {
    Ok(hash_fen(&Fen::parse(fen)?))
}

#[cfg(test)]
mod tests {
    use super::*;

    const START: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";

    #[test]
    fn start_position_key_matches_polyglot_constant() {
        assert_eq!(hash_fen_str(START).unwrap(), START_POSITION_KEY);
        assert_eq!(START_POSITION_KEY, 0x463b_9618_1691_fc9c);
    }

    #[test]
    fn after_1_e4_key_matches_python_chess_vector() {
        let key =
            hash_fen_str("rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq - 0 1").unwrap();
        assert_eq!(key, 0x823c_9b50_fd11_4196);
    }

    #[test]
    fn ep_square_only_hashes_when_a_pawn_can_capture() {
        let with_ep =
            hash_fen_str("rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq e3 0 1").unwrap();
        let without_ep =
            hash_fen_str("rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq - 0 1").unwrap();
        assert_eq!(with_ep, without_ep); // no black pawn attacks e3

        let capture =
            hash_fen_str("rnbqkbnr/ppp1pppp/8/3pP3/8/8/PPPP1PPP/RNBQKBNR w KQkq d6 0 3").unwrap();
        let no_capture =
            hash_fen_str("rnbqkbnr/ppp1pppp/8/3pP3/8/8/PPPP1PPP/RNBQKBNR w KQkq c6 0 3").unwrap();
        assert_ne!(capture, no_capture); // white pawn e5 attacks d6, not c6
    }

    #[test]
    fn castling_rights_and_turn_affect_the_hash() {
        let all = hash_fen_str("r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1").unwrap();
        let none = hash_fen_str("r3k2r/8/8/8/8/8/8/R3K2R w - - 0 1").unwrap();
        let black = hash_fen_str("r3k2r/8/8/8/8/8/8/R3K2R b KQkq - 0 1").unwrap();
        assert_ne!(all, none);
        assert_ne!(all, black);
        assert_eq!(
            all ^ none,
            POLYGLOT_RANDOM[768]
                ^ POLYGLOT_RANDOM[769]
                ^ POLYGLOT_RANDOM[770]
                ^ POLYGLOT_RANDOM[771]
        );
        assert_eq!(all ^ black, POLYGLOT_RANDOM[780]);
    }
}
