//! Minimal SAN / PGN movetext replay on top of [`crate::movegen`].
//!
//! Only what opening tables need: no comments, variations or NAGs.

use crate::fen::PieceKind;
use crate::movegen::{Move, Position};
use crate::polyglot::{PROMO_BISHOP, PROMO_KNIGHT, PROMO_QUEEN, PROMO_ROOK};

/// Resolve one SAN token against the legal moves of `pos`.
pub fn resolve_san(pos: &Position, san: &str) -> Result<Move, String> {
    let bad = |why: &str| format!("{why} SAN move '{san}'");
    let text = san.trim_end_matches(['+', '#', '!', '?']);
    let kind_of = |sq: u8| pos.squares[sq as usize].map(|p| p.kind);
    if let "O-O" | "O-O-O" = text {
        let files = if text == "O-O" { 2 } else { -2 };
        return pos
            .legal_moves()
            .into_iter()
            .find(|m| {
                kind_of(m.from) == Some(PieceKind::King) && m.to as i32 - m.from as i32 == files
            })
            .ok_or_else(|| bad("illegal"));
    }
    let (text, promo) = match text.split_once('=') {
        Some((head, "N")) => (head, PROMO_KNIGHT as u8),
        Some((head, "B")) => (head, PROMO_BISHOP as u8),
        Some((head, "R")) => (head, PROMO_ROOK as u8),
        Some((head, "Q")) => (head, PROMO_QUEEN as u8),
        Some(_) => return Err(bad("bad promotion in")),
        None => (text, 0),
    };
    let mut chars: Vec<char> = text.chars().filter(|&c| c != 'x').collect();
    let kind = match chars.first() {
        Some('N') => PieceKind::Knight,
        Some('B') => PieceKind::Bishop,
        Some('R') => PieceKind::Rook,
        Some('Q') => PieceKind::Queen,
        Some('K') => PieceKind::King,
        _ => PieceKind::Pawn,
    };
    if kind != PieceKind::Pawn {
        chars.remove(0);
    }
    let (rank, file) = match (chars.pop(), chars.pop()) {
        (Some(r @ '1'..='8'), Some(f @ 'a'..='h')) => (r as u8 - b'1', f as u8 - b'a'),
        _ => return Err(bad("unreadable")),
    };
    let target = file + 8 * rank;
    let mut from_file = None;
    let mut from_rank = None;
    for c in chars {
        match c {
            'a'..='h' => from_file = Some(c as u8 - b'a'),
            '1'..='8' => from_rank = Some(c as u8 - b'1'),
            _ => return Err(bad("unreadable")),
        }
    }
    // A pawn move without a file letter is a push, never a capture.
    if kind == PieceKind::Pawn && from_file.is_none() {
        from_file = Some(file);
    }
    let mut found = pos.legal_moves().into_iter().filter(|m| {
        m.to == target
            && m.promo == promo
            && kind_of(m.from) == Some(kind)
            && from_file.is_none_or(|f| m.from % 8 == f)
            && from_rank.is_none_or(|r| m.from / 8 == r)
    });
    match (found.next(), found.next()) {
        (Some(mv), None) => Ok(mv),
        (None, _) => Err(bad("illegal")),
        _ => Err(bad("ambiguous")),
    }
}

/// SAN tokens of a PGN movetext, with move numbers and results removed.
pub fn movetext_tokens(pgn: &str) -> impl Iterator<Item = &str> {
    pgn.split_whitespace()
        .map(|t| t.rsplit('.').next().unwrap_or(t))
        .filter(|t| !matches!(*t, "" | "*" | "1-0" | "0-1" | "1/2-1/2"))
}
