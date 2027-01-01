//! Legal chess move generation and position transitions (standard chess).
//!
//! This is a compact, self-contained move generator used by the v0.2 BFS
//! builder: it applies UCI / Polyglot moves from the starting position (and
//! any parsed FEN), validates legality (pins, checks, castling through
//! check, en passant) and recomputes the exact Polyglot Zobrist hash of the
//! resulting position so transpositions merge on their key.
//!
//! Squares are `a1 = 0, b1 = 1, ..., h8 = 63` (Polyglot order). Promotion
//! codes are the Polyglot codes: `0` none, `1` knight, `2` bishop, `3` rook,
//! `4` queen. Castling is a standard king move (`e1g1`, `e1c1`, `e8g8`,
//! `e8c8`) internally and is converted to the Polyglot king-to-rook code
//! (`e1h1`, `e1a1`, `e8h8`, `e8a8`) only at the codec boundary.

use crate::fen::{Color, Fen, Piece, PieceKind, BK, BQ, WK, WQ};
use crate::polyglot::{
    encode_move, move_from, move_promotion, move_to, square_name, PROMO_BISHOP, PROMO_KNIGHT,
    PROMO_QUEEN, PROMO_ROOK,
};
use crate::zobrist::hash_fen;

/// Start position FEN.
pub const START_FEN: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";

const KNIGHT_DELTAS: [(i32, i32); 8] = [
    (1, 2),
    (2, 1),
    (2, -1),
    (1, -2),
    (-1, -2),
    (-2, -1),
    (-2, 1),
    (-1, 2),
];
const KING_DELTAS: [(i32, i32); 8] = [
    (1, 1),
    (1, 0),
    (1, -1),
    (0, -1),
    (-1, -1),
    (-1, 0),
    (-1, 1),
    (0, 1),
];
const BISHOP_DIRS: [(i32, i32); 4] = [(1, 1), (1, -1), (-1, 1), (-1, -1)];
const ROOK_DIRS: [(i32, i32); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];

/// A legal chess move. `promo` uses the Polyglot codes (`0..=4`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Move {
    pub from: u8,
    pub to: u8,
    pub promo: u8,
}

/// A chess position without move counters (not needed for hashing/legality).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Position {
    pub squares: [Option<Piece>; 64],
    pub turn: Color,
    pub castling: u8,
    pub ep_square: Option<u8>,
}

fn opposite(c: Color) -> Color {
    match c {
        Color::White => Color::Black,
        Color::Black => Color::White,
    }
}

impl Move {
    /// Standard UCI text: `e2e4`, or `e7e8q` with the promotion letter.
    pub fn to_uci(self) -> String {
        let mut s = format!("{}{}", square_name(self.from), square_name(self.to));
        match self.promo as u16 {
            PROMO_KNIGHT => s.push('n'),
            PROMO_BISHOP => s.push('b'),
            PROMO_ROOK => s.push('r'),
            PROMO_QUEEN => s.push('q'),
            _ => {}
        }
        s
    }
}

fn promo_kind(code: u8) -> Option<PieceKind> {
    match code as u16 {
        PROMO_KNIGHT => Some(PieceKind::Knight),
        PROMO_BISHOP => Some(PieceKind::Bishop),
        PROMO_ROOK => Some(PieceKind::Rook),
        PROMO_QUEEN => Some(PieceKind::Queen),
        _ => None,
    }
}

fn on_board(f: i32, r: i32) -> bool {
    (0..8).contains(&f) && (0..8).contains(&r)
}

fn square(f: i32, r: i32) -> usize {
    (f + 8 * r) as usize
}

impl Position {
    /// The standard chess starting position.
    pub fn start() -> Position {
        let fen = Fen::parse(START_FEN).expect("start FEN is valid");
        Position::from_fen(&fen)
    }

    pub fn from_fen(fen: &Fen) -> Position {
        Position {
            squares: fen.squares,
            turn: fen.turn,
            castling: fen.castling,
            ep_square: fen.ep_square,
        }
    }

    pub fn to_fen_struct(&self) -> Fen {
        Fen {
            squares: self.squares,
            turn: self.turn,
            castling: self.castling,
            ep_square: self.ep_square,
            halfmove: None,
            fullmove: None,
        }
    }

    /// Polyglot Zobrist hash of this position.
    pub fn zobrist(&self) -> u64 {
        hash_fen(&self.to_fen_struct())
    }

    /// Total material `P + 3N + 3B + 5R + 9Q` (both sides).
    pub fn material(&self) -> u32 {
        self.squares.iter().flatten().map(Piece::material).sum()
    }

    pub fn piece_count(&self) -> usize {
        self.squares.iter().flatten().count()
    }

    fn king_square(&self, color: Color) -> Option<u8> {
        let king = Piece {
            color,
            kind: PieceKind::King,
        };
        self.squares
            .iter()
            .position(|s| *s == Some(king))
            .map(|sq| sq as u8)
    }

    /// True when `sq` is attacked by any piece of `by`.
    pub fn is_attacked(&self, sq: u8, by: Color) -> bool {
        let f = (sq % 8) as i32;
        let r = (sq / 8) as i32;

        // Pawns: a white pawn attacks upward (r+1), a black pawn downward.
        let pawn_r = if by == Color::White { r - 1 } else { r + 1 };
        if (0..8).contains(&pawn_r) {
            let pawn = Piece {
                color: by,
                kind: PieceKind::Pawn,
            };
            for df in [-1, 1] {
                let pf = f + df;
                if (0..8).contains(&pf) && self.squares[square(pf, pawn_r)] == Some(pawn) {
                    return true;
                }
            }
        }

        // Knights and the enemy king.
        for (kind, deltas) in [
            (PieceKind::Knight, KNIGHT_DELTAS),
            (PieceKind::King, KING_DELTAS),
        ] {
            let piece = Piece { color: by, kind };
            for (df, dr) in deltas {
                let (nf, nr) = (f + df, r + dr);
                if on_board(nf, nr) && self.squares[square(nf, nr)] == Some(piece) {
                    return true;
                }
            }
        }

        // Sliding pieces.
        for (dirs, kinds) in [
            (ROOK_DIRS, [PieceKind::Rook, PieceKind::Queen]),
            (BISHOP_DIRS, [PieceKind::Bishop, PieceKind::Queen]),
        ] {
            for (df, dr) in dirs {
                let (mut nf, mut nr) = (f + df, r + dr);
                while on_board(nf, nr) {
                    if let Some(p) = self.squares[square(nf, nr)] {
                        if p.color == by && kinds.contains(&p.kind) {
                            return true;
                        }
                        break;
                    }
                    nf += df;
                    nr += dr;
                }
            }
        }
        false
    }

    pub fn in_check(&self, color: Color) -> bool {
        match self.king_square(color) {
            Some(ksq) => self.is_attacked(ksq, opposite(color)),
            None => false,
        }
    }

    fn push_pawn_move(out: &mut Vec<Move>, from: u8, to: u8, promo_rank: i32, to_rank: i32) {
        if to_rank == promo_rank {
            for promo in [PROMO_KNIGHT, PROMO_BISHOP, PROMO_ROOK, PROMO_QUEEN] {
                out.push(Move {
                    from,
                    to,
                    promo: promo as u8,
                });
            }
        } else {
            out.push(Move { from, to, promo: 0 });
        }
    }

    fn pseudo_moves(&self) -> Vec<Move> {
        let us = self.turn;
        let mut out = Vec::with_capacity(48);
        for from in 0..64u8 {
            let Some(p) = self.squares[from as usize] else {
                continue;
            };
            if p.color != us {
                continue;
            }
            let f = (from % 8) as i32;
            let r = (from / 8) as i32;
            match p.kind {
                PieceKind::Pawn => {
                    let dir: i32 = if us == Color::White { 1 } else { -1 };
                    let start_rank: i32 = if us == Color::White { 1 } else { 6 };
                    let promo_rank: i32 = if us == Color::White { 7 } else { 0 };
                    let nr = r + dir;
                    if !(0..8).contains(&nr) {
                        continue;
                    }
                    let forward = square(f, nr) as u8;
                    if self.squares[forward as usize].is_none() {
                        Position::push_pawn_move(&mut out, from, forward, promo_rank, nr);
                        if r == start_rank {
                            let d2 = square(f, r + 2 * dir) as u8;
                            if self.squares[d2 as usize].is_none() {
                                out.push(Move {
                                    from,
                                    to: d2,
                                    promo: 0,
                                });
                            }
                        }
                    }
                    for df in [-1, 1] {
                        let tf = f + df;
                        if !(0..8).contains(&tf) {
                            continue;
                        }
                        let to = square(tf, nr) as u8;
                        match self.squares[to as usize] {
                            Some(q) if q.color != us => {
                                Position::push_pawn_move(&mut out, from, to, promo_rank, nr);
                            }
                            None if self.ep_square == Some(to) => {
                                let cap = if us == Color::White { to - 8 } else { to + 8 };
                                let enemy_pawn = Piece {
                                    color: opposite(us),
                                    kind: PieceKind::Pawn,
                                };
                                if self.squares[cap as usize] == Some(enemy_pawn) {
                                    out.push(Move { from, to, promo: 0 });
                                }
                            }
                            _ => {}
                        }
                    }
                }
                PieceKind::Knight => {
                    for (df, dr) in KNIGHT_DELTAS {
                        let (nf, nr) = (f + df, r + dr);
                        if !on_board(nf, nr) {
                            continue;
                        }
                        let to = square(nf, nr);
                        if self.squares[to].is_none_or(|q| q.color != us) {
                            out.push(Move {
                                from,
                                to: to as u8,
                                promo: 0,
                            });
                        }
                    }
                }
                PieceKind::Bishop | PieceKind::Rook | PieceKind::Queen => {
                    let dirs: &[(i32, i32)] = match p.kind {
                        PieceKind::Bishop => &BISHOP_DIRS,
                        PieceKind::Rook => &ROOK_DIRS,
                        _ => &[
                            (1, 0),
                            (-1, 0),
                            (0, 1),
                            (0, -1),
                            (1, 1),
                            (1, -1),
                            (-1, 1),
                            (-1, -1),
                        ],
                    };
                    for &(df, dr) in dirs {
                        let (mut nf, mut nr) = (f + df, r + dr);
                        while on_board(nf, nr) {
                            let to = square(nf, nr);
                            match self.squares[to] {
                                None => out.push(Move {
                                    from,
                                    to: to as u8,
                                    promo: 0,
                                }),
                                Some(q) => {
                                    if q.color != us {
                                        out.push(Move {
                                            from,
                                            to: to as u8,
                                            promo: 0,
                                        });
                                    }
                                    break;
                                }
                            }
                            nf += df;
                            nr += dr;
                        }
                    }
                }
                PieceKind::King => {
                    for (df, dr) in KING_DELTAS {
                        let (nf, nr) = (f + df, r + dr);
                        if !on_board(nf, nr) {
                            continue;
                        }
                        let to = square(nf, nr);
                        if self.squares[to].is_none_or(|q| q.color != us) {
                            out.push(Move {
                                from,
                                to: to as u8,
                                promo: 0,
                            });
                        }
                    }
                    let (king_sq, kingside_right, queenside_right, rank) = match us {
                        Color::White => (4u8, WK, WQ, 0i32),
                        Color::Black => (60u8, BK, BQ, 7i32),
                    };
                    if from != king_sq {
                        continue;
                    }
                    let opp = opposite(us);
                    let empty = |sq: usize| self.squares[sq].is_none();
                    let rook = |sq: usize| {
                        self.squares[sq]
                            == Some(Piece {
                                color: us,
                                kind: PieceKind::Rook,
                            })
                    };
                    if self.castling & kingside_right != 0
                        && empty(square(5, rank))
                        && empty(square(6, rank))
                        && rook(square(7, rank))
                        && !self.is_attacked(from, opp)
                        && !self.is_attacked(square(5, rank) as u8, opp)
                        && !self.is_attacked(square(6, rank) as u8, opp)
                    {
                        out.push(Move {
                            from,
                            to: square(6, rank) as u8,
                            promo: 0,
                        });
                    }
                    if self.castling & queenside_right != 0
                        && empty(square(1, rank))
                        && empty(square(2, rank))
                        && empty(square(3, rank))
                        && rook(square(0, rank))
                        && !self.is_attacked(from, opp)
                        && !self.is_attacked(square(3, rank) as u8, opp)
                        && !self.is_attacked(square(2, rank) as u8, opp)
                    {
                        out.push(Move {
                            from,
                            to: square(2, rank) as u8,
                            promo: 0,
                        });
                    }
                }
            }
        }
        out
    }

    /// All legal moves for the side to move.
    pub fn legal_moves(&self) -> Vec<Move> {
        let us = self.turn;
        self.pseudo_moves()
            .into_iter()
            .filter(|&mv| !self.apply(mv).in_check(us))
            .collect()
    }

    /// Apply a move generated by [`Position::legal_moves`].
    pub fn apply(&self, mv: Move) -> Position {
        let mut next = self.clone();
        let piece = self.squares[mv.from as usize].expect("move source must hold a piece");
        next.ep_square = None;
        next.squares[mv.from as usize] = None;
        let mut placed = piece;

        if piece.kind == PieceKind::Pawn {
            if mv.promo != 0 {
                placed.kind = promo_kind(mv.promo).expect("promotion code 1..=4");
            }
            let from_file = mv.from % 8;
            let to_file = mv.to % 8;
            if from_file != to_file && self.squares[mv.to as usize].is_none() {
                // En passant: the captured pawn sits behind the target square.
                let cap = if piece.color == Color::White {
                    mv.to - 8
                } else {
                    mv.to + 8
                };
                next.squares[cap as usize] = None;
            }
            if (mv.from as i32 - mv.to as i32).abs() == 16 {
                next.ep_square = Some((mv.from + mv.to) / 2);
            }
        }
        next.squares[mv.to as usize] = Some(placed);

        if piece.kind == PieceKind::King {
            next.castling &= match piece.color {
                Color::White => !(WK | WQ),
                Color::Black => !(BK | BQ),
            };
            if (mv.from as i32 - mv.to as i32).abs() == 2 {
                let (rfrom, rto) = match (mv.from, mv.to) {
                    (4, 6) => (7, 5),
                    (4, 2) => (0, 3),
                    (60, 62) => (63, 61),
                    (60, 58) => (56, 59),
                    _ => unreachable!("king move two files is castling"),
                };
                next.squares[rto] = next.squares[rfrom].take();
            }
        }
        if piece.kind == PieceKind::Rook {
            next.castling &= match mv.from {
                0 => !WQ,
                7 => !WK,
                56 => !BQ,
                63 => !BK,
                _ => 0xff,
            };
        }
        next.castling &= match mv.to {
            0 => !WQ,
            7 => !WK,
            56 => !BQ,
            63 => !BK,
            _ => 0xff,
        };
        next.turn = opposite(self.turn);
        next
    }

    /// Find the legal move matching `(from, to, promo)`.
    pub fn find_legal(&self, from: u8, to: u8, promo: u8) -> Option<Move> {
        self.legal_moves()
            .into_iter()
            .find(|m| m.from == from && m.to == to && m.promo == promo)
    }

    /// Parse a UCI move and resolve it against the legal move list.
    ///
    /// Castling is accepted both as a king move (`e1g1`) and in the
    /// UCI_Chess960 king-takes-rook form (`e1h1`) used by the Lichess eval DB.
    pub fn legal_move_from_uci(&self, uci: &str) -> Option<Move> {
        let mv = parse_uci_move(uci).ok()?;
        let is_king = |p: Piece| p.kind == PieceKind::King && p.color == self.turn;
        let to = match (mv.from, mv.to) {
            _ if !self.squares[mv.from as usize].is_some_and(is_king) => mv.to,
            (4, 7) => 6,
            (4, 0) => 2,
            (60, 63) => 62,
            (60, 56) => 58,
            _ => mv.to,
        };
        self.find_legal(mv.from, to, mv.promo)
    }

    /// Apply a standard UCI move (e.g. `e2e4`, `e7e8q`, `e1g1`).
    pub fn apply_uci(&self, uci: &str) -> Result<Position, String> {
        let mv = self
            .legal_move_from_uci(uci)
            .ok_or_else(|| format!("illegal UCI move '{uci}'"))?;
        Ok(self.apply(mv))
    }

    /// Encode a legal move as a Polyglot move code (castling as king-to-rook).
    pub fn encode_polyglot(&self, mv: Move) -> u16 {
        let mut to = mv.to;
        let is_king = self.squares[mv.from as usize].is_some_and(|p| p.kind == PieceKind::King);
        if mv.promo == 0 && is_king {
            to = match (mv.from, mv.to) {
                (4, 6) => 7,
                (4, 2) => 0,
                (60, 62) => 63,
                (60, 58) => 56,
                _ => to,
            };
        }
        encode_move(mv.from, to, mv.promo as u16)
    }

    /// Decode a Polyglot move code and apply it if it is legal in this position.
    pub fn apply_polyglot(&self, mv: u16) -> Result<Position, String> {
        let from = move_from(mv);
        let mut to = move_to(mv);
        let promo = move_promotion(mv);
        if promo > 4 {
            return Err(format!("bad Polyglot promotion code {promo}"));
        }
        if promo == 0 {
            let king_home = match from {
                4 => Some(Color::White),
                60 => Some(Color::Black),
                _ => None,
            };
            if let Some(color) = king_home {
                let is_king = self.squares[from as usize]
                    == Some(Piece {
                        color,
                        kind: PieceKind::King,
                    });
                if is_king {
                    to = match (from, to) {
                        (4, 7) => 6,
                        (4, 0) => 2,
                        (60, 63) => 62,
                        (60, 56) => 58,
                        _ => to,
                    };
                }
            }
        }
        let legal = self
            .find_legal(from, to, promo as u8)
            .ok_or_else(|| format!("illegal Polyglot move {mv:#06x}"))?;
        Ok(self.apply(legal))
    }

    /// Four-field FEN (`placement turn castling ep`) without move counters.
    pub fn to_fen_fields(&self) -> String {
        let mut placement = String::new();
        for rank in (0..8).rev() {
            let mut empty = 0;
            for file in 0..8 {
                match self.squares[file + 8 * rank] {
                    Some(p) => {
                        if empty > 0 {
                            placement.push_str(&empty.to_string());
                            empty = 0;
                        }
                        placement.push(piece_char(p));
                    }
                    None => empty += 1,
                }
            }
            if empty > 0 {
                placement.push_str(&empty.to_string());
            }
            if rank > 0 {
                placement.push('/');
            }
        }
        let turn = if self.turn == Color::White { "w" } else { "b" };
        let mut castling = String::new();
        for (bit, ch) in [(WK, 'K'), (WQ, 'Q'), (BK, 'k'), (BQ, 'q')] {
            if self.castling & bit != 0 {
                castling.push(ch);
            }
        }
        if castling.is_empty() {
            castling.push('-');
        }
        let ep = match self.ep_square {
            Some(sq) => square_name(sq),
            None => "-".to_string(),
        };
        format!("{placement} {turn} {castling} {ep}")
    }
}

fn piece_char(p: Piece) -> char {
    let c = match p.kind {
        PieceKind::Pawn => 'p',
        PieceKind::Knight => 'n',
        PieceKind::Bishop => 'b',
        PieceKind::Rook => 'r',
        PieceKind::Queen => 'q',
        PieceKind::King => 'k',
    };
    if p.color == Color::White {
        c.to_ascii_uppercase()
    } else {
        c
    }
}

/// Parse a UCI move token (`e2e4`, `e7e8q`, `e1g1`) into a [`Move`] without
/// checking legality. Promotion letters map to Polyglot codes 1..=4.
pub fn parse_uci_move(uci: &str) -> Result<Move, String> {
    let b = uci.as_bytes();
    if b.len() != 4 && b.len() != 5 {
        return Err(format!("bad UCI move '{uci}'"));
    }
    let sq = |bytes: &[u8]| -> Result<u8, String> {
        let (f, r) = (bytes[0], bytes[1]);
        if !(b'a'..=b'h').contains(&f) || !(b'1'..=b'8').contains(&r) {
            return Err(format!("bad UCI move '{uci}'"));
        }
        Ok((f - b'a') + 8 * (r - b'1'))
    };
    let from = sq(&b[0..2])?;
    let to = sq(&b[2..4])?;
    let promo = if b.len() == 5 {
        match b[4].to_ascii_lowercase() {
            b'n' => PROMO_KNIGHT as u8,
            b'b' => PROMO_BISHOP as u8,
            b'r' => PROMO_ROOK as u8,
            b'q' => PROMO_QUEEN as u8,
            _ => return Err(format!("bad promotion in UCI move '{uci}'")),
        }
    } else {
        0
    };
    Ok(Move { from, to, promo })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn perft(pos: &Position, depth: u32) -> u64 {
        if depth == 0 {
            return 1;
        }
        let mut nodes = 0;
        for mv in pos.legal_moves() {
            nodes += perft(&pos.apply(mv), depth - 1);
        }
        nodes
    }

    fn from_fen(fen: &str) -> Position {
        Position::from_fen(&Fen::parse(fen).unwrap())
    }

    #[test]
    fn start_position_has_twenty_legal_moves_and_known_hash() {
        let pos = Position::start();
        assert_eq!(pos.legal_moves().len(), 20);
        assert_eq!(pos.zobrist(), crate::zobrist::START_POSITION_KEY);
        let after = pos.apply_uci("e2e4").unwrap();
        assert_eq!(
            after.to_fen_fields(),
            "rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq e3"
        );
        assert_eq!(after.zobrist(), 0x823c_9b50_fd11_4196);
        assert_eq!(after.material(), 78);
        assert_eq!(after.piece_count(), 32);
    }

    #[test]
    fn perft_start_position() {
        let pos = Position::start();
        assert_eq!(perft(&pos, 1), 20);
        assert_eq!(perft(&pos, 2), 400);
        assert_eq!(perft(&pos, 3), 8902);
        assert_eq!(perft(&pos, 4), 197_281);
    }

    #[test]
    fn perft_kiwipete_position() {
        let pos = from_fen("r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1");
        assert_eq!(perft(&pos, 1), 48);
        assert_eq!(perft(&pos, 2), 2039);
        assert_eq!(perft(&pos, 3), 97_862);
    }

    #[test]
    fn perft_en_passant_and_pin_positions() {
        let pos = from_fen("8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1");
        assert_eq!(perft(&pos, 1), 14);
        assert_eq!(perft(&pos, 2), 191);
        assert_eq!(perft(&pos, 3), 2812);
        assert_eq!(perft(&pos, 4), 43_238);
    }

    #[test]
    fn perft_promotion_and_castling_positions() {
        let pos = from_fen("r3k2r/Pppp1ppp/1b3nbN/nP6/BBP1P3/q4N2/Pp1P2PP/R2Q1RK1 w kq - 0 1");
        assert_eq!(perft(&pos, 1), 6);
        assert_eq!(perft(&pos, 2), 264);
        assert_eq!(perft(&pos, 3), 9467);

        let pos = from_fen("rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ - 1 8");
        assert_eq!(perft(&pos, 1), 44);
        assert_eq!(perft(&pos, 2), 1486);
        assert_eq!(perft(&pos, 3), 62_379);

        let pos =
            from_fen("r4rk1/1pp1qppp/p1np1n2/2b1p1B1/2B1P1b1/P1NP1N2/1PP1QPPP/R4RK1 w - - 0 10");
        assert_eq!(perft(&pos, 1), 46);
        assert_eq!(perft(&pos, 2), 2079);
        assert_eq!(perft(&pos, 3), 89_890);
    }

    #[test]
    fn castling_moves_king_and_rook_and_clears_rights() {
        let pos = from_fen("r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1");
        let moves = pos.legal_moves();
        assert!(moves.iter().any(|m| (m.from, m.to) == (4, 6)));
        assert!(moves.iter().any(|m| (m.from, m.to) == (4, 2)));
        let short = pos.apply_uci("e1g1").unwrap();
        assert_eq!(short.to_fen_fields(), "r3k2r/8/8/8/8/8/8/R4RK1 b kq -");
        let long = pos.apply_uci("e1c1").unwrap();
        assert_eq!(long.to_fen_fields(), "r3k2r/8/8/8/8/8/8/2KR3R b kq -");
        let black = from_fen("r3k2r/8/8/8/8/8/8/R3K2R b KQkq - 0 1");
        assert_eq!(
            black.apply_uci("e8g8").unwrap().to_fen_fields(),
            "r4rk1/8/8/8/8/8/8/R3K2R w KQ -"
        );
        assert_eq!(
            black.apply_uci("e8c8").unwrap().to_fen_fields(),
            "2kr3r/8/8/8/8/8/8/R3K2R w KQ -"
        );
        // Castling encodes as king-to-rook in Polyglot and decodes back.
        let mv = pos.legal_move_from_uci("e1g1").unwrap();
        let code = pos.encode_polyglot(mv);
        assert_eq!(code, encode_move(4, 7, 0));
        let mut back = pos.clone();
        back.turn = Color::White;
        assert_eq!(
            back.apply_polyglot(code).unwrap().to_fen_fields(),
            short.to_fen_fields()
        );
    }

    #[test]
    fn castling_is_blocked_by_attack_or_occupied_squares() {
        // Black rook on f8 attacks f1: O-O is illegal, O-O-O is legal.
        let pos = from_fen("4kr2/8/8/8/8/8/8/R3K2R w KQ - 0 1");
        let moves = pos.legal_moves();
        assert!(!moves.iter().any(|m| (m.from, m.to) == (4, 6)));
        assert!(moves.iter().any(|m| (m.from, m.to) == (4, 2)));
        // Piece on b1 blocks O-O-O.
        let pos = from_fen("4k3/8/8/8/8/8/8/RN2K2R w KQ - 0 1");
        let moves = pos.legal_moves();
        assert!(moves.iter().any(|m| (m.from, m.to) == (4, 6)));
        assert!(!moves.iter().any(|m| (m.from, m.to) == (4, 2)));
        // In check: no castling at all.
        let pos = from_fen("4k3/8/8/8/8/8/4r3/R3K2R w KQ - 0 1");
        let moves = pos.legal_moves();
        assert!(!moves.iter().any(|m| (m.from, m.to) == (4, 6)));
        assert!(!moves.iter().any(|m| (m.from, m.to) == (4, 2)));
    }

    #[test]
    fn en_passant_captures_and_exposes_the_hash_correctly() {
        let pos = from_fen("rnbqkbnr/pp2pppp/8/2ppP3/8/8/PPPP1PPP/RNBQKBNR w KQkq d6 0 3");
        let mv = pos
            .legal_move_from_uci("e5d6")
            .expect("en passant is legal");
        let code = pos.encode_polyglot(mv);
        assert_eq!(code, encode_move(36, 43, 0));
        let after = pos.apply_polyglot(code).unwrap();
        assert_eq!(
            after.to_fen_fields(),
            "rnbqkbnr/pp2pppp/3P4/2p5/8/8/PPPP1PPP/RNBQKBNR b KQkq -"
        );
        // The ep square changes the hash only when a capturing pawn exists.
        let with_ep = from_fen("rnbqkbnr/pp2pppp/8/2ppP3/8/8/PPPP1PPP/RNBQKBNR w KQkq d6 0 3");
        let without_ep = from_fen("rnbqkbnr/pp2pppp/8/2ppP3/8/8/PPPP1PPP/RNBQKBNR w KQkq - 0 3");
        assert_ne!(with_ep.zobrist(), without_ep.zobrist());
    }

    #[test]
    fn en_passant_is_illegal_when_it_exposes_the_king() {
        // White Ka5, Pe5; black Pd5, Rh5. exd6 vacates e5 and d5 -> RxK line.
        let pos = from_fen("8/8/8/K2pP2r/8/8/8/7k w - d6 0 1");
        assert!(pos.legal_move_from_uci("e5d6").is_none());
        let moves = pos.legal_moves();
        assert!(!moves.iter().any(|m| (m.from, m.to) == (36, 43)));
    }

    #[test]
    fn pins_filter_illegal_moves() {
        // White Ke1, Ne2; black Re8: the knight is pinned.
        let pos = from_fen("4r2k/8/8/8/8/8/4N3/4K3 w - - 0 1");
        let moves = pos.legal_moves();
        assert!(!moves.iter().any(|m| m.from == 12));
        // White Ke1, Re2; black Re8: the rook may only move along the e-file.
        let pos = from_fen("4r2k/8/8/8/8/8/4R3/4K3 w - - 0 1");
        let moves = pos.legal_moves();
        assert!(moves.iter().any(|m| m.from == 12 && m.to == 20));
        assert!(!moves.iter().any(|m| m.from == 12 && m.to == 19));
    }

    #[test]
    fn promotions_generate_all_four_pieces_and_apply() {
        let pos = from_fen("8/P7/8/8/8/8/8/k6K w - - 0 1");
        let promo_moves: Vec<Move> = pos
            .legal_moves()
            .into_iter()
            .filter(|m| m.from == 48)
            .collect();
        assert_eq!(promo_moves.len(), 4);
        let queen = pos.legal_move_from_uci("a7a8q").unwrap();
        let qcode = pos.encode_polyglot(queen);
        assert_eq!(qcode, encode_move(48, 56, PROMO_QUEEN));
        let after_q = pos.apply_polyglot(qcode).unwrap();
        assert_eq!(after_q.to_fen_fields(), "Q7/8/8/8/8/8/8/k6K b - -");
        let knight = pos.legal_move_from_uci("a7a8n").unwrap();
        let after_n = pos.apply(knight);
        assert_eq!(after_n.to_fen_fields(), "N7/8/8/8/8/8/8/k6K b - -");
    }

    #[test]
    fn illegal_uci_and_polyglot_moves_are_rejected() {
        let pos = Position::start();
        assert!(pos.legal_move_from_uci("e2e5").is_none());
        assert!(pos.apply_uci("e2e5").is_err());
        assert!(pos.apply_polyglot(encode_move(12, 44, 0)).is_err()); // e2e6
        assert!(pos
            .apply_polyglot(encode_move(12, 28, 0) | (5 << 12))
            .is_err()); // bad promo code
        assert!(parse_uci_move("e2e").is_err());
        assert!(parse_uci_move("i2e4").is_err());
    }

    #[test]
    fn rook_move_or_capture_clears_castling_rights() {
        let pos = from_fen("r3k2r/8/8/8/8/8/8/R3K2R w KQq - 0 1");
        let after = pos.apply_uci("a1a2").unwrap();
        assert_eq!(after.castling, WK | BQ);
        let pos = from_fen("r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1");
        let after = pos.apply_uci("a1a8").unwrap(); // Rxa8 clears white O-O-O and black O-O-O
        assert_eq!(after.castling, WK | BK);
        let after = pos.apply_uci("h1h8").unwrap(); // Rxh8 clears black O-O and white O-O
        assert_eq!(after.castling, WQ | BQ);
    }
}
