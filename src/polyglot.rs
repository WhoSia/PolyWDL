//! Polyglot book entry and move codec.
//!
//! Every entry is 16 bytes, big-endian (`>QHHI`):
//!
//! | offset | size | field  | meaning                              |
//! |-------:|-----:|--------|--------------------------------------|
//! | 0      | 8    | key    | 64-bit Polyglot Zobrist hash         |
//! | 8      | 2    | move   | encoded move (see below)              |
//! | 10     | 2    | weight | 1..=65535 (0 conventionally deletes) |
//! | 12     | 4    | learn  | always 0 in generated books           |
//!
//! Move bits: bits 0-2 to-file, 3-5 to-rank, 6-8 from-file, 9-11 from-rank,
//! 12-14 promotion (0 none, 1 knight, 2 bishop, 3 rook, 4 queen). Castling is
//! encoded as the king's move onto the rook's square (`e1h1`, `e1a1`, `e8h8`,
//! `e8a8`) as the Polyglot book format specifies.

pub const ENTRY_SIZE: usize = 16;

/// Promotion codes stored in bits 12-14 of a Polyglot move.
pub const PROMO_NONE: u16 = 0;
pub const PROMO_KNIGHT: u16 = 1;
pub const PROMO_BISHOP: u16 = 2;
pub const PROMO_ROOK: u16 = 3;
pub const PROMO_QUEEN: u16 = 4;

/// One 16-byte Polyglot book entry.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Entry {
    pub key: u64,
    pub mv: u16,
    pub weight: u16,
    pub learn: u32,
}

impl Entry {
    /// New entry with `learn = 0` (the Polyglot default for generated books).
    pub fn new(key: u64, mv: u16, weight: u16) -> Self {
        Self {
            key,
            mv,
            weight,
            learn: 0,
        }
    }

    pub fn to_bytes(&self) -> [u8; ENTRY_SIZE] {
        let mut out = [0u8; ENTRY_SIZE];
        out[0..8].copy_from_slice(&self.key.to_be_bytes());
        out[8..10].copy_from_slice(&self.mv.to_be_bytes());
        out[10..12].copy_from_slice(&self.weight.to_be_bytes());
        out[12..16].copy_from_slice(&self.learn.to_be_bytes());
        out
    }

    pub fn from_bytes(bytes: &[u8; ENTRY_SIZE]) -> Entry {
        Entry {
            key: u64::from_be_bytes(bytes[0..8].try_into().unwrap()),
            mv: u16::from_be_bytes(bytes[8..10].try_into().unwrap()),
            weight: u16::from_be_bytes(bytes[10..12].try_into().unwrap()),
            learn: u32::from_be_bytes(bytes[12..16].try_into().unwrap()),
        }
    }
}

/// Encode a Polyglot move from squares (`0..63`, `a1 = 0`) and promotion code.
pub fn encode_move(from: u8, to: u8, promotion: u16) -> u16 {
    debug_assert!(from < 64 && to < 64 && promotion <= 4);
    (to as u16) | ((from as u16) << 6) | (promotion << 12)
}

pub fn move_from(mv: u16) -> u8 {
    ((mv >> 6) & 0x3f) as u8
}

pub fn move_to(mv: u16) -> u8 {
    (mv & 0x3f) as u8
}

pub fn move_promotion(mv: u16) -> u16 {
    (mv >> 12) & 0x7
}

/// True for the four Polyglot castling codes (`e1h1`, `e1a1`, `e8h8`, `e8a8`).
pub fn is_castling_encoding(mv: u16) -> bool {
    move_promotion(mv) == PROMO_NONE
        && matches!(
            (move_from(mv), move_to(mv)),
            (4, 7) | (4, 0) | (60, 63) | (60, 56)
        )
}

fn parse_square(bytes: &[u8]) -> Result<u8, String> {
    if bytes.len() != 2 {
        return Err("bad square".to_string());
    }
    let (f, r) = (bytes[0], bytes[1]);
    if !(b'a'..=b'h').contains(&f) || !(b'1'..=b'8').contains(&r) {
        return Err(format!("bad square '{}'", String::from_utf8_lossy(bytes)));
    }
    Ok((f - b'a') + 8 * (r - b'1'))
}

/// Algebraic name of a square index (`0 -> "a1"`, `63 -> "h8"`).
pub fn square_name(sq: u8) -> String {
    let file = (b'a' + (sq % 8)) as char;
    let rank = (b'1' + (sq / 8)) as char;
    format!("{file}{rank}")
}

/// Parse a UCI move (`e2e4`, `e7e8q`, castling `e1g1`) into a Polyglot move.
/// Standard castling is normalized to the Polyglot king-to-rook encoding.
pub fn parse_uci(uci: &str) -> Result<u16, String> {
    let b = uci.as_bytes();
    if b.len() != 4 && b.len() != 5 {
        return Err(format!("bad UCI move '{uci}'"));
    }
    let from = parse_square(&b[0..2]).map_err(|_| format!("bad UCI move '{uci}'"))?;
    let mut to = parse_square(&b[2..4]).map_err(|_| format!("bad UCI move '{uci}'"))?;
    let promotion = if b.len() == 5 {
        match b[4].to_ascii_lowercase() {
            b'n' => PROMO_KNIGHT,
            b'b' => PROMO_BISHOP,
            b'r' => PROMO_ROOK,
            b'q' => PROMO_QUEEN,
            _ => return Err(format!("bad promotion in UCI move '{uci}'")),
        }
    } else {
        PROMO_NONE
    };
    if promotion == PROMO_NONE {
        to = match (from, to) {
            (4, 6) => 7,    // e1g1 -> e1h1
            (4, 2) => 0,    // e1c1 -> e1a1
            (60, 62) => 63, // e8g8 -> e8h8
            (60, 58) => 56, // e8c8 -> e8a8
            _ => to,
        };
    }
    Ok(encode_move(from, to, promotion))
}

/// Render a Polyglot move code as standard (non-Chess960) UCI.
pub fn move_to_uci(mv: u16) -> String {
    let from = move_from(mv);
    let mut to = move_to(mv);
    let promo = move_promotion(mv);
    if promo == PROMO_NONE {
        to = match (from, to) {
            (4, 7) => 6,
            (4, 0) => 2,
            (60, 63) => 62,
            (60, 56) => 58,
            _ => to,
        };
    }
    let mut s = format!("{}{}", square_name(from), square_name(to));
    if promo != PROMO_NONE {
        s.push(match promo {
            PROMO_KNIGHT => 'n',
            PROMO_BISHOP => 'b',
            PROMO_ROOK => 'r',
            PROMO_QUEEN => 'q',
            _ => '?',
        });
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn entry_bytes_are_big_endian_16() {
        let e = Entry {
            key: 0x0102030405060708,
            mv: 0x1234,
            weight: 0x5678,
            learn: 0x9abc_def0,
        };
        let bytes = e.to_bytes();
        assert_eq!(
            bytes,
            [1, 2, 3, 4, 5, 6, 7, 8, 0x12, 0x34, 0x56, 0x78, 0x9a, 0xbc, 0xde, 0xf0]
        );
        assert_eq!(Entry::from_bytes(&bytes), e);
        assert_eq!(Entry::new(1, 2, 3).learn, 0);
    }

    #[test]
    fn move_bit_layout_matches_the_polyglot_spec() {
        // e2e4: from e2 = 12, to e4 = 28
        let mv = parse_uci("e2e4").unwrap();
        assert_eq!(mv, 28 | (12 << 6));
        assert_eq!(move_from(mv), 12);
        assert_eq!(move_to(mv), 28);
        assert_eq!(move_promotion(mv), 0);
        assert_eq!(move_to_uci(mv), "e2e4");
        // e7e8q: from e7 = 52, to e8 = 60, promotion queen = 4
        let mv = parse_uci("e7e8q").unwrap();
        assert_eq!(mv, 60 | (52 << 6) | (4 << 12));
        assert_eq!(move_to_uci(mv), "e7e8q");
        // a7a8n: from 48, to 56
        let mv = parse_uci("a7a8n").unwrap();
        assert_eq!(mv, 56 | (48 << 6) | (1 << 12));
    }

    #[test]
    fn castling_is_encoded_as_king_to_rook_square() {
        assert_eq!(parse_uci("e1g1").unwrap(), encode_move(4, 7, 0));
        assert_eq!(parse_uci("e1c1").unwrap(), encode_move(4, 0, 0));
        assert_eq!(parse_uci("e8g8").unwrap(), encode_move(60, 63, 0));
        assert_eq!(parse_uci("e8c8").unwrap(), encode_move(60, 56, 0));
        assert_eq!(move_to_uci(encode_move(4, 7, 0)), "e1g1");
        assert_eq!(move_to_uci(encode_move(4, 0, 0)), "e1c1");
        assert_eq!(move_to_uci(encode_move(60, 63, 0)), "e8g8");
        assert_eq!(move_to_uci(encode_move(60, 56, 0)), "e8c8");
        assert!(is_castling_encoding(encode_move(4, 7, 0)));
        assert!(!is_castling_encoding(parse_uci("e2e4").unwrap()));
    }

    #[test]
    fn bad_uci_moves_are_rejected() {
        assert!(parse_uci("e2e").is_err());
        assert!(parse_uci("i2e4").is_err());
        assert!(parse_uci("e2e9").is_err());
        assert!(parse_uci("e7e8k").is_err());
        assert!(parse_uci("").is_err());
    }
}
