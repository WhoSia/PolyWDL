//! Minimal FEN reader: piece placement, side to move, castling rights and
//! en passant square — just enough for Polyglot hashing and material counts.
//!
//! Squares follow the Polyglot order: `a1 = 0, b1 = 1, ..., h8 = 63`.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Color {
    White,
    Black,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PieceKind {
    Pawn,
    Knight,
    Bishop,
    Rook,
    Queen,
    King,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Piece {
    pub color: Color,
    pub kind: PieceKind,
}

impl Piece {
    /// White pieces are uppercase in FEN.
    pub fn from_char(c: char) -> Option<Piece> {
        let (color, kind) = match c {
            'P' => (Color::White, PieceKind::Pawn),
            'N' => (Color::White, PieceKind::Knight),
            'B' => (Color::White, PieceKind::Bishop),
            'R' => (Color::White, PieceKind::Rook),
            'Q' => (Color::White, PieceKind::Queen),
            'K' => (Color::White, PieceKind::King),
            'p' => (Color::Black, PieceKind::Pawn),
            'n' => (Color::Black, PieceKind::Knight),
            'b' => (Color::Black, PieceKind::Bishop),
            'r' => (Color::Black, PieceKind::Rook),
            'q' => (Color::Black, PieceKind::Queen),
            'k' => (Color::Black, PieceKind::King),
            _ => return None,
        };
        Some(Piece { color, kind })
    }

    /// Material count contribution: P=1, N=3, B=3, R=5, Q=9, K=0.
    pub fn material(&self) -> u32 {
        match self.kind {
            PieceKind::Pawn => 1,
            PieceKind::Knight | PieceKind::Bishop => 3,
            PieceKind::Rook => 5,
            PieceKind::Queen => 9,
            PieceKind::King => 0,
        }
    }
}

/// Castling-right bit flags (`K`, `Q`, `k`, `q`).
pub const WK: u8 = 1;
pub const WQ: u8 = 2;
pub const BK: u8 = 4;
pub const BQ: u8 = 8;

/// Parsed FEN position. The halfmove and fullmove counters are optional.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fen {
    pub squares: [Option<Piece>; 64],
    pub turn: Color,
    pub castling: u8,
    /// En passant target square from the FEN, if any (not yet filtered by capturer).
    pub ep_square: Option<u8>,
    pub halfmove: Option<u32>,
    pub fullmove: Option<u32>,
}

impl Fen {
    /// Parse a FEN string. Requires placement and side to move; castling and
    /// en passant fields are optional (treated as "-" when absent).
    pub fn parse(fen: &str) -> Result<Fen, String> {
        let fields: Vec<&str> = fen.split_whitespace().collect();
        if fields.len() < 2 {
            return Err(format!("FEN needs placement and side to move: '{fen}'"));
        }
        let mut squares = [None; 64];
        let mut rank: i32 = 7;
        let mut file: i32 = 0;
        for ch in fields[0].chars() {
            match ch {
                '/' => {
                    if file != 8 || rank == 0 {
                        return Err(format!("bad FEN placement '{fen}'"));
                    }
                    rank -= 1;
                    file = 0;
                }
                '1'..='8' => {
                    file += ch as i32 - '0' as i32;
                    if file > 8 {
                        return Err(format!("rank overflow in FEN placement '{fen}'"));
                    }
                }
                _ => {
                    let piece = Piece::from_char(ch)
                        .ok_or_else(|| format!("bad piece '{ch}' in FEN placement"))?;
                    if file > 7 {
                        return Err(format!("file overflow in FEN placement '{fen}'"));
                    }
                    squares[(file + 8 * rank) as usize] = Some(piece);
                    file += 1;
                }
            }
        }
        if rank != 0 || file != 8 {
            return Err(format!("FEN placement does not cover 8x8: '{fen}'"));
        }
        let turn = match fields[1] {
            "w" => Color::White,
            "b" => Color::Black,
            _ => return Err(format!("bad side to move '{}'", fields[1])),
        };
        let mut castling = 0u8;
        if let Some(field) = fields.get(2) {
            if *field != "-" {
                for ch in field.chars() {
                    castling |= match ch {
                        'K' => WK,
                        'Q' => WQ,
                        'k' => BK,
                        'q' => BQ,
                        _ => return Err(format!("bad castling field '{field}'")),
                    };
                }
            }
        }
        let ep_square = match fields.get(3) {
            None | Some(&"-") => None,
            Some(field) => {
                let b = field.as_bytes();
                if b.len() != 2 || !(b'a'..=b'h').contains(&b[0]) || !(b'1'..=b'8').contains(&b[1])
                {
                    return Err(format!("bad en passant square '{field}'"));
                }
                Some((b[0] - b'a') + 8 * (b[1] - b'1'))
            }
        };
        Ok(Fen {
            squares,
            turn,
            castling,
            ep_square,
            halfmove: fields.get(4).and_then(|s| s.parse().ok()),
            fullmove: fields.get(5).and_then(|s| s.parse().ok()),
        })
    }

    /// Total material count `P + 3N + 3B + 5R + 9Q` over both sides.
    pub fn material(&self) -> u32 {
        self.squares.iter().flatten().map(Piece::material).sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const START: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";

    #[test]
    fn parses_the_start_position() {
        let f = Fen::parse(START).unwrap();
        assert_eq!(f.squares.iter().flatten().count(), 32);
        assert_eq!(f.material(), 78);
        assert_eq!(f.turn, Color::White);
        assert_eq!(f.castling, WK | WQ | BK | BQ);
        assert_eq!(f.ep_square, None);
        assert_eq!(
            f.squares[4],
            Some(Piece {
                color: Color::White,
                kind: PieceKind::King
            })
        );
        assert_eq!(
            f.squares[3],
            Some(Piece {
                color: Color::White,
                kind: PieceKind::Queen
            })
        );
        assert_eq!(
            f.squares[0],
            Some(Piece {
                color: Color::White,
                kind: PieceKind::Rook
            })
        );
        assert_eq!(
            f.squares[63],
            Some(Piece {
                color: Color::Black,
                kind: PieceKind::Rook
            })
        );
        assert_eq!(
            f.squares[60],
            Some(Piece {
                color: Color::Black,
                kind: PieceKind::King
            })
        );
        assert_eq!(
            f.squares[8],
            Some(Piece {
                color: Color::White,
                kind: PieceKind::Pawn
            })
        );
    }

    #[test]
    fn parses_turn_castling_and_en_passant() {
        let f = Fen::parse("rnbqkbnr/ppp1pppp/8/3pP3/8/8/PPPP1PPP/RNBQKBNR w KQkq d6 0 3").unwrap();
        assert_eq!(f.turn, Color::White);
        assert_eq!(f.ep_square, Some(43)); // d6 = file 3 + 8 * rank 5
        assert_eq!(
            f.squares[36],
            Some(Piece {
                color: Color::White,
                kind: PieceKind::Pawn
            })
        ); // e5
        assert_eq!(
            f.squares[35],
            Some(Piece {
                color: Color::Black,
                kind: PieceKind::Pawn
            })
        ); // d5
        let f = Fen::parse("r3k2r/8/8/8/8/8/8/R3K2R b Kq - 0 1").unwrap();
        assert_eq!(f.turn, Color::Black);
        assert_eq!(f.castling, WK | BQ);
        assert_eq!(f.material(), 20);
    }

    #[test]
    fn rejects_malformed_fens() {
        assert!(Fen::parse("").is_err());
        assert!(Fen::parse("8/8/8/8/8/8/8/8").is_err()); // no side to move
        assert!(Fen::parse("8/8/8/8/8/8/8/8 x - - 0 1").is_err());
        assert!(Fen::parse("8/8/8/8/8/8/8 w - - 0 1").is_err()); // only 7 ranks
        assert!(Fen::parse("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQxq - 0 1").is_err());
        assert!(Fen::parse("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq z9 0 1").is_err());
        assert!(Fen::parse("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNX w KQkq - 0 1").is_err());
    }
}
