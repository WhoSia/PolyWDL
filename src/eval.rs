//! Lichess eval JSONL support and the `build-sample` pipeline.
//!
//! The schema is the one used by the Lichess open database
//! (`lichess_db_eval.jsonl.zst`, CC0):
//!
//! ```json
//! {"fen":"...","evals":[{"pvs":[{"line":"e2e4 e7e5","cp":19}],"knodes":123,"depth":75}]}
//! ```
//!
//! `cp` and `mate` are from White's point of view and are converted to the
//! side to move before weighting. `depth` and `knodes` are optional here.
//! The builder consumes plain JSONL: for the `.zst` file decompress upstream
//! (`zstd -dc lichess_db_eval.jsonl.zst | polywdl build-sample -o book.bin`).
//! BFS tree expansion and a direct zstd reader are v0.2 work.

use std::collections::HashSet;
use std::io::{BufRead, Write};

use crate::fen::{Color, Fen};
use crate::polyglot::{parse_uci, Entry, ENTRY_SIZE};
use crate::weighting::{assign_weights, Candidate, WeightConfig, MATE_CP};
use crate::zobrist::hash_fen;

/// One principal variation (`line` is a space-separated UCI move list).
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Pv {
    pub line: String,
    pub cp: Option<i32>,
    pub mate: Option<i32>,
}

/// One analysis block inside `evals[]`.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct EvalBlock {
    pub depth: i32,
    pub knodes: i64,
    pub pvs: Vec<Pv>,
}

/// One JSONL record: a position and its analysis blocks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PositionEval {
    pub fen: String,
    pub evals: Vec<EvalBlock>,
}

struct JsonParser<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> JsonParser<'a> {
    fn new(s: &'a str) -> Self {
        Self {
            bytes: s.as_bytes(),
            pos: 0,
        }
    }

    fn error(&self, msg: &str) -> String {
        format!("JSON error at byte {}: {msg}", self.pos)
    }

    fn skip_ws(&mut self) {
        while self.pos < self.bytes.len()
            && matches!(self.bytes[self.pos], b' ' | b'\t' | b'\n' | b'\r')
        {
            self.pos += 1;
        }
    }

    fn peek(&mut self) -> Option<u8> {
        self.skip_ws();
        self.bytes.get(self.pos).copied()
    }

    fn expect(&mut self, c: u8) -> Result<(), String> {
        self.skip_ws();
        if self.bytes.get(self.pos) == Some(&c) {
            self.pos += 1;
            Ok(())
        } else {
            Err(self.error(&format!("expected '{}'", c as char)))
        }
    }

    fn parse_string(&mut self) -> Result<String, String> {
        self.expect(b'"')?;
        let mut out = String::new();
        while let Some(&c) = self.bytes.get(self.pos) {
            self.pos += 1;
            match c {
                b'"' => return Ok(out),
                b'\\' => {
                    let esc = *self
                        .bytes
                        .get(self.pos)
                        .ok_or_else(|| self.error("truncated escape"))?;
                    self.pos += 1;
                    match esc {
                        b'"' => out.push('"'),
                        b'\\' => out.push('\\'),
                        b'/' => out.push('/'),
                        b'n' => out.push('\n'),
                        b't' => out.push('\t'),
                        b'r' => out.push('\r'),
                        b'u' => {
                            if self.pos + 4 > self.bytes.len() {
                                return Err(self.error("truncated \\u escape"));
                            }
                            let hex = std::str::from_utf8(&self.bytes[self.pos..self.pos + 4])
                                .map_err(|_| self.error("bad \\u escape"))?;
                            let code = u32::from_str_radix(hex, 16)
                                .map_err(|_| self.error("bad \\u escape"))?;
                            out.push(char::from_u32(code).unwrap_or('\u{FFFD}'));
                            self.pos += 4;
                        }
                        _ => return Err(self.error("unknown escape")),
                    }
                }
                _ => out.push(c as char),
            }
        }
        Err(self.error("unterminated string"))
    }

    fn parse_i64(&mut self) -> Result<i64, String> {
        self.skip_ws();
        let start = self.pos;
        if matches!(self.bytes.get(self.pos), Some(b'-') | Some(b'+')) {
            self.pos += 1;
        }
        while self.pos < self.bytes.len() && self.bytes[self.pos].is_ascii_digit() {
            self.pos += 1;
        }
        if self.pos == start {
            return Err(self.error("expected number"));
        }
        std::str::from_utf8(&self.bytes[start..self.pos])
            .map_err(|_| self.error("bad number"))?
            .parse::<i64>()
            .map_err(|_| self.error("bad number"))
    }

    fn parse_literal(&mut self) -> Result<(), String> {
        self.skip_ws();
        for lit in ["true", "false", "null"] {
            if self.bytes[self.pos..].starts_with(lit.as_bytes()) {
                self.pos += lit.len();
                return Ok(());
            }
        }
        Err(self.error("expected literal"))
    }

    fn skip_value(&mut self) -> Result<(), String> {
        match self.peek().ok_or_else(|| self.error("unexpected end"))? {
            b'"' => {
                self.parse_string()?;
                Ok(())
            }
            b'-' | b'0'..=b'9' => {
                self.parse_i64()?;
                Ok(())
            }
            b't' | b'f' | b'n' => self.parse_literal(),
            b'{' => {
                self.pos += 1;
                if self.peek() == Some(b'}') {
                    self.pos += 1;
                    return Ok(());
                }
                loop {
                    self.parse_string()?;
                    self.expect(b':')?;
                    self.skip_value()?;
                    match self.peek() {
                        Some(b',') => self.pos += 1,
                        Some(b'}') => {
                            self.pos += 1;
                            return Ok(());
                        }
                        _ => return Err(self.error("expected , or }")),
                    }
                }
            }
            b'[' => {
                self.pos += 1;
                if self.peek() == Some(b']') {
                    self.pos += 1;
                    return Ok(());
                }
                loop {
                    self.skip_value()?;
                    match self.peek() {
                        Some(b',') => self.pos += 1,
                        Some(b']') => {
                            self.pos += 1;
                            return Ok(());
                        }
                        _ => return Err(self.error("expected , or ]")),
                    }
                }
            }
            _ => Err(self.error("unexpected value")),
        }
    }

    fn parse_position(&mut self) -> Result<PositionEval, String> {
        self.expect(b'{')?;
        let mut fen = String::new();
        let mut evals = Vec::new();
        if self.peek() == Some(b'}') {
            return Err(self.error("empty position object"));
        }
        loop {
            let key = self.parse_string()?;
            self.expect(b':')?;
            match key.as_str() {
                "fen" => fen = self.parse_string()?,
                "evals" => {
                    self.expect(b'[')?;
                    if self.peek() == Some(b']') {
                        self.pos += 1;
                    } else {
                        loop {
                            evals.push(self.parse_block()?);
                            match self.peek() {
                                Some(b',') => self.pos += 1,
                                Some(b']') => {
                                    self.pos += 1;
                                    break;
                                }
                                _ => return Err(self.error("expected , or ] in evals")),
                            }
                        }
                    }
                }
                _ => self.skip_value()?,
            }
            match self.peek() {
                Some(b',') => self.pos += 1,
                Some(b'}') => {
                    self.pos += 1;
                    break;
                }
                _ => return Err(self.error("expected , or }")),
            }
        }
        if fen.is_empty() {
            return Err("position object has no 'fen'".to_string());
        }
        Ok(PositionEval { fen, evals })
    }

    fn parse_block(&mut self) -> Result<EvalBlock, String> {
        self.expect(b'{')?;
        let mut block = EvalBlock::default();
        if self.peek() == Some(b'}') {
            self.pos += 1;
            return Ok(block);
        }
        loop {
            let key = self.parse_string()?;
            self.expect(b':')?;
            match key.as_str() {
                "pvs" => {
                    self.expect(b'[')?;
                    if self.peek() == Some(b']') {
                        self.pos += 1;
                    } else {
                        loop {
                            block.pvs.push(self.parse_pv()?);
                            match self.peek() {
                                Some(b',') => self.pos += 1,
                                Some(b']') => {
                                    self.pos += 1;
                                    break;
                                }
                                _ => return Err(self.error("expected , or ] in pvs")),
                            }
                        }
                    }
                }
                "depth" => block.depth = self.parse_i64()? as i32,
                "knodes" => block.knodes = self.parse_i64()?,
                _ => self.skip_value()?,
            }
            match self.peek() {
                Some(b',') => self.pos += 1,
                Some(b'}') => {
                    self.pos += 1;
                    break;
                }
                _ => return Err(self.error("expected , or }")),
            }
        }
        Ok(block)
    }

    fn parse_pv(&mut self) -> Result<Pv, String> {
        self.expect(b'{')?;
        let mut pv = Pv::default();
        if self.peek() == Some(b'}') {
            self.pos += 1;
            return Ok(pv);
        }
        loop {
            let key = self.parse_string()?;
            self.expect(b':')?;
            match key.as_str() {
                "line" => pv.line = self.parse_string()?,
                "cp" => pv.cp = Some(self.parse_i64()? as i32),
                "mate" => pv.mate = Some(self.parse_i64()? as i32),
                _ => self.skip_value()?,
            }
            match self.peek() {
                Some(b',') => self.pos += 1,
                Some(b'}') => {
                    self.pos += 1;
                    break;
                }
                _ => return Err(self.error("expected , or } in pv")),
            }
        }
        Ok(pv)
    }
}

/// Parse one JSONL line of the Lichess eval database schema.
pub fn parse_eval_line(line: &str) -> Result<PositionEval, String> {
    let mut p = JsonParser::new(line);
    let out = p.parse_position()?;
    p.skip_ws();
    if p.pos != p.bytes.len() {
        return Err(p.error("trailing characters"));
    }
    Ok(out)
}

/// Pick the eval block to use: highest `depth`, then most PVs, then most
/// `knodes`; the earlier block wins ties.
pub fn select_block(evals: &[EvalBlock]) -> Option<&EvalBlock> {
    let mut best: Option<&EvalBlock> = None;
    for b in evals {
        match best {
            None => best = Some(b),
            Some(cur) => {
                let key = |x: &EvalBlock| (x.depth, x.pvs.len(), x.knodes);
                if key(b) > key(cur) {
                    best = Some(b);
                }
            }
        }
    }
    best
}

/// Convert a White-POV PV score to side-to-move centipawns (mate -> ±10,000).
pub fn pv_score_side_to_move(pv: &Pv, white_to_move: bool) -> Option<i32> {
    let raw = if let Some(cp) = pv.cp {
        cp
    } else {
        let m = pv.mate?;
        match m.cmp(&0) {
            std::cmp::Ordering::Greater => MATE_CP,
            std::cmp::Ordering::Less => -MATE_CP,
            std::cmp::Ordering::Equal => 0,
        }
    };
    Some(if white_to_move { raw } else { -raw })
}

/// Build the weighted entries for one position (up to `multipv` PVs).
pub fn entries_for_position(
    fen_str: &str,
    block: &EvalBlock,
    cfg: &WeightConfig,
    multipv: usize,
) -> Result<Vec<Entry>, String> {
    let fen = Fen::parse(fen_str)?;
    let key = hash_fen(&fen);
    let material = fen.material();
    let white_to_move = fen.turn == Color::White;
    let mut candidates: Vec<Candidate> = Vec::new();
    for pv in block.pvs.iter().take(multipv) {
        let first = match pv.line.split_whitespace().next() {
            Some(m) => m,
            None => continue,
        };
        let mv = match parse_uci(first) {
            Ok(m) => m,
            Err(_) => continue,
        };
        let cp = match pv_score_side_to_move(pv, white_to_move) {
            Some(c) => c,
            None => continue,
        };
        candidates.push(Candidate::new(mv, cp));
    }
    if candidates.is_empty() {
        return Err("no usable PV".to_string());
    }
    let outcome = assign_weights(material, &candidates, cfg);
    Ok(outcome
        .moves
        .into_iter()
        .map(|m| Entry::new(key, m.mv, m.weight))
        .collect())
}

/// Summary of a `build-sample` run.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BuildReport {
    pub lines_read: usize,
    pub lines_skipped: usize,
    pub positions_built: usize,
    pub duplicate_positions_skipped: usize,
    pub entries: usize,
    pub bytes: usize,
}

/// Stream JSONL eval records into a sorted, strictly valid Polyglot book.
///
/// v0.1 contract: one position per JSONL line, evaluated with the best
/// `evals[]` block (see [`select_block`]); the first occurrence of a position
/// key wins. Tree expansion (BFS from the start position, `max_ply`) and a
/// direct zstd reader are v0.2 work.
pub fn build_book_from_jsonl<R: BufRead, W: Write>(
    reader: R,
    writer: W,
    cfg: &WeightConfig,
    multipv: usize,
) -> Result<BuildReport, String> {
    cfg.validate()?;
    let mut report = BuildReport::default();
    let mut seen: HashSet<u64> = HashSet::new();
    let mut entries: Vec<Entry> = Vec::new();
    for line in reader.lines() {
        let line = line.map_err(|e| e.to_string())?;
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        report.lines_read += 1;
        let pos = match parse_eval_line(line) {
            Ok(p) => p,
            Err(_) => {
                report.lines_skipped += 1;
                continue;
            }
        };
        let block = match select_block(&pos.evals) {
            Some(b) => b,
            None => {
                report.lines_skipped += 1;
                continue;
            }
        };
        let built = match entries_for_position(&pos.fen, block, cfg, multipv) {
            Ok(e) => e,
            Err(_) => {
                report.lines_skipped += 1;
                continue;
            }
        };
        if built.is_empty() {
            report.lines_skipped += 1;
            continue;
        }
        if !seen.insert(built[0].key) {
            report.duplicate_positions_skipped += 1;
            continue;
        }
        report.positions_built += 1;
        entries.extend(built);
    }
    entries.sort_by(|a, b| {
        a.key
            .cmp(&b.key)
            .then(b.weight.cmp(&a.weight))
            .then(a.mv.cmp(&b.mv))
    });
    report.entries = entries.len();
    let mut writer = writer;
    crate::book::write_book(&mut writer, &entries).map_err(|e| e.to_string())?;
    report.bytes = entries.len() * ENTRY_SIZE;
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::book::validate_entries;
    use crate::weighting::{DEFAULT_MULTIPV, QUANT_SUM};
    use crate::zobrist::START_POSITION_KEY;

    const FIXTURE: &str = include_str!("../fixtures/sample_eval.jsonl");

    #[test]
    fn parses_a_lichess_eval_line() {
        let line = FIXTURE.lines().next().unwrap();
        let pos = parse_eval_line(line).unwrap();
        assert_eq!(
            pos.fen,
            "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1"
        );
        assert_eq!(pos.evals.len(), 1);
        assert_eq!(pos.evals[0].pvs.len(), 3);
        assert_eq!(pos.evals[0].pvs[0].line, "e2e4 e7e5 g1f3");
        assert_eq!(pos.evals[0].pvs[0].cp, Some(19));
    }

    #[test]
    fn parses_depth_knodes_mate_and_unknown_fields() {
        let line = r#"{"extra":{"a":[1,true,null,"x"]},"fen":"8/8/8/8/8/8/8/K6k w - - 0 1","evals":[{"pvs":[{"line":"a1b1","mate":-3,"depth":40}],"knodes":500,"depth":22,"cp":3},{"pvs":[{"line":"a1b2","cp":15}],"depth":30}]}"#;
        let pos = parse_eval_line(line).unwrap();
        assert_eq!(pos.evals.len(), 2);
        assert_eq!(pos.evals[0].pvs[0].mate, Some(-3));
        assert_eq!(pos.evals[0].knodes, 500);
        assert_eq!(select_block(&pos.evals).unwrap().depth, 30);
    }

    #[test]
    fn select_block_prefers_depth_then_pvs_then_knodes_then_first() {
        let b = |depth, n, knodes| EvalBlock {
            depth,
            knodes,
            pvs: vec![Pv::default(); n],
        };
        let deeper = [b(20, 1, 0), b(30, 1, 0)];
        assert_eq!(select_block(&deeper).unwrap().depth, 30);
        let more_pvs = [b(30, 1, 0), b(30, 2, 0)];
        assert_eq!(select_block(&more_pvs).unwrap().pvs.len(), 2);
        let more_knodes = [b(30, 2, 10), b(30, 2, 99)];
        assert_eq!(select_block(&more_knodes).unwrap().knodes, 99);
        let tie = [b(30, 2, 99), b(30, 2, 99)];
        assert!(std::ptr::eq(select_block(&tie).unwrap(), &tie[0]));
        assert!(select_block(&[]).is_none());
    }

    #[test]
    fn scores_convert_to_side_to_move_and_mate_maps_to_10000() {
        let cp = Pv {
            line: String::new(),
            cp: Some(22),
            mate: None,
        };
        assert_eq!(pv_score_side_to_move(&cp, true), Some(22));
        assert_eq!(pv_score_side_to_move(&cp, false), Some(-22));
        let mate = Pv {
            line: String::new(),
            cp: None,
            mate: Some(-5),
        };
        assert_eq!(pv_score_side_to_move(&mate, true), Some(-MATE_CP));
        assert_eq!(pv_score_side_to_move(&mate, false), Some(MATE_CP));
        assert_eq!(pv_score_side_to_move(&Pv::default(), true), None);
    }

    #[test]
    fn rejects_malformed_lines() {
        assert!(parse_eval_line("").is_err());
        assert!(parse_eval_line("{}").is_err());
        assert!(parse_eval_line(r#"{"fen":"x""#).is_err());
        assert!(parse_eval_line(r#"{"fen":"x"} trailing"#).is_err());
        let no_evals = parse_eval_line(r#"{"fen":"x"}"#).unwrap();
        assert!(no_evals.evals.is_empty());
        assert!(select_block(&no_evals.evals).is_none());
    }

    #[test]
    fn builds_weights_for_the_two_fixture_positions() {
        let cfg = WeightConfig::default();
        let lines: Vec<&str> = FIXTURE.lines().collect();
        let p0 = parse_eval_line(lines[0]).unwrap();
        let e0 = entries_for_position(&p0.fen, &p0.evals[0], &cfg, DEFAULT_MULTIPV).unwrap();
        assert_eq!(e0.len(), 3);
        assert_eq!(e0[0].key, START_POSITION_KEY);
        assert_eq!(
            e0.iter().map(|e| e.weight).collect::<Vec<_>>(),
            vec![27567, 19488, 17945]
        );
        // 1.e4 is black to move: white-POV 22, 27, 32 -> side-to-move -22, -27, -32.
        let p1 = parse_eval_line(lines[1]).unwrap();
        let e1 = entries_for_position(&p1.fen, &p1.evals[0], &cfg, DEFAULT_MULTIPV).unwrap();
        assert_eq!(e1[0].key, 0x823c_9b50_fd11_4196);
        assert_eq!(
            e1.iter().map(|e| e.weight).collect::<Vec<_>>(),
            vec![33756, 20119, 11125]
        );
    }

    #[test]
    fn builds_a_valid_sorted_book_from_the_fixture() {
        let cfg = WeightConfig::default();
        let out =
            build_book_from_jsonl(FIXTURE.as_bytes(), Vec::new(), &cfg, DEFAULT_MULTIPV).unwrap();
        assert_eq!(out.lines_read, 2);
        assert_eq!(out.lines_skipped, 0);
        assert_eq!(out.positions_built, 2);
        assert_eq!(out.entries, 6);
        assert_eq!(out.bytes, 96);

        let mut buf = Vec::new();
        let _ = build_book_from_jsonl(FIXTURE.as_bytes(), &mut buf, &cfg, DEFAULT_MULTIPV).unwrap();
        let entries = crate::book::read_book_bytes(&buf).unwrap();
        assert!(validate_entries(&entries).is_ok());
        assert_eq!(entries[0].key, START_POSITION_KEY);
        assert_eq!(entries[3].key, 0x823c_9b50_fd11_4196);
        let sum0: u32 = entries[0..3].iter().map(|e| e.weight as u32).sum();
        assert_eq!(sum0, QUANT_SUM);
        let sum1: u32 = entries[3..6].iter().map(|e| e.weight as u32).sum();
        assert_eq!(sum1, QUANT_SUM);

        // Same records twice: duplicate position keys are skipped, not merged.
        let twice = format!("{FIXTURE}{FIXTURE}");
        let report =
            build_book_from_jsonl(twice.as_bytes(), Vec::new(), &cfg, DEFAULT_MULTIPV).unwrap();
        assert_eq!(report.positions_built, 2);
        assert_eq!(report.duplicate_positions_skipped, 2);
        assert_eq!(report.entries, 6);
    }

    #[test]
    fn malformed_lines_are_counted_and_skipped() {
        let input = format!("not json\n\n{FIXTURE}\n{{\"fen\":\"bad\"}}\n");
        let cfg = WeightConfig::default();
        let report =
            build_book_from_jsonl(input.as_bytes(), Vec::new(), &cfg, DEFAULT_MULTIPV).unwrap();
        assert_eq!(report.lines_read, 4);
        assert_eq!(report.lines_skipped, 2);
        assert_eq!(report.positions_built, 2);
    }
}
