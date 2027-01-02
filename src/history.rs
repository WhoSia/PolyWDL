//! Append-only evaluation history ledger (`polywdl.history.v1`).
//!
//! Every evaluation pass of a position is one ledger line: nothing is ever
//! overwritten. A pass keeps the position FEN and Polyglot key, the search
//! depth and node count, the engine tag (`sf_ver`), where it ran (`source`),
//! when it entered the ledger (`ts`) and the MultiPV lines (`pvs`). Two passes
//! of the same position with an identical result collapse into one line (the
//! [`HistoryRecord::fingerprint`]), anything else - a deeper search, more
//! nodes, another engine, another line order - is a new line.
//!
//! ```json
//! {"schema":"polywdl.history.v1","key":"463b96181691fc9c","fen":"...",
//!  "depth":14,"knodes":282,"sf_ver":"sf_19","source":"server",
//!  "ts":"2027-01-02T10:00:00Z","multipv":5,
//!  "pvs":[{"line":"e2e4 e7e5","cp":36},{"line":"d2d4","cp":31}]}
//! ```
//!
//! A ledger line of the Lichess eval schema (`{fen, evals:[...]}`) is
//! accepted on append and turned into a history record, so one ledger merges
//! server and laptop evaluations without loss. [`materialize`] is the view
//! `build-book` reads: the strongest pass of each position (depth, then
//! knodes, then the newest timestamp) and the multi-pass agreement of the
//! whole ledger; [`consensus_record`] averages the passes of one position
//! into a single stable record instead.

use std::collections::{BTreeMap, HashMap};
use std::io::BufRead;

use crate::build::json_f64;
use crate::eval::{parse_eval_line, select_block};
use crate::fen::Fen;
use crate::json::Json;
use crate::json_fields::{self, Object};
use crate::weighting::MATE_CP;
use crate::zobrist::hash_fen;

/// Schema of one ledger line.
pub const HISTORY_SCHEMA: &str = "polywdl.history.v1";
/// Schema of the multi-pass agreement report.
pub const REPORT_SCHEMA: &str = "polywdl.history_report.v1";

/// One principal variation of a pass (White point of view, like Lichess).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HistoryPv {
    pub line: String,
    pub cp: Option<i32>,
    pub mate: Option<i32>,
}

/// One evaluation pass of one position.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HistoryRecord {
    pub key: u64,
    pub fen: String,
    pub depth: i32,
    pub knodes: i64,
    pub sf_ver: String,
    pub source: String,
    pub ts: String,
    pub pvs: Vec<HistoryPv>,
}

fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

/// The `pvs` array of a record as compact JSON.
pub fn pvs_json(pvs: &[HistoryPv]) -> String {
    let items: Vec<String> = pvs
        .iter()
        .map(|pv| {
            let score = match (pv.cp, pv.mate) {
                (_, Some(mate)) => format!(",\"mate\":{mate}"),
                (Some(cp), None) => format!(",\"cp\":{cp}"),
                (None, None) => String::new(),
            };
            format!("{{\"line\":\"{}\"{score}}}", escape(&pv.line))
        })
        .collect();
    format!("[{}]", items.join(","))
}

impl HistoryRecord {
    pub fn multipv(&self) -> usize {
        self.pvs.len()
    }

    /// The first PV line (the engine's best move) of this pass.
    pub fn top_move(&self) -> Option<&str> {
        self.pvs.first()?.line.split_whitespace().next()
    }

    /// The White-POV centipawn score of the first PV line.
    pub fn top_cp(&self) -> Option<i32> {
        self.pvs.first().and_then(|pv| pv.cp)
    }

    /// One compact ledger line.
    pub fn to_json(&self) -> String {
        format!(
            "{{\"schema\":\"{HISTORY_SCHEMA}\",\"key\":\"{:016x}\",\"fen\":\"{}\",\"depth\":{},\
             \"knodes\":{},\"sf_ver\":\"{}\",\"source\":\"{}\",\"ts\":\"{}\",\"multipv\":{},\
             \"pvs\":{}}}",
            self.key,
            escape(&self.fen),
            self.depth,
            self.knodes,
            escape(&self.sf_ver),
            escape(&self.source),
            escape(&self.ts),
            self.multipv(),
            pvs_json(&self.pvs)
        )
    }

    /// Parse one ledger line.
    pub fn from_json(line: &str) -> Result<HistoryRecord, String> {
        let map: Object = json_fields::object(line)?;
        if let Some(Json::Str(schema)) = map.get("schema") {
            if schema != HISTORY_SCHEMA {
                return Err(format!("schema '{schema}' is not {HISTORY_SCHEMA}"));
            }
        }
        let fen = json_fields::text(&map, "fen")?.to_string();
        let key = match map.get("key") {
            Some(Json::Str(s)) => {
                let hex = s.trim().strip_prefix("0x").unwrap_or(s.trim());
                u64::from_str_radix(hex, 16).map_err(|_| format!("bad key '{s}'"))?
            }
            _ => hash_fen(&Fen::parse(&fen)?),
        };
        let depth = json_fields::int(&map, "depth")? as i32;
        let knodes = map
            .get("knodes")
            .and_then(|v| match v {
                Json::Int(n) => Some(*n),
                _ => None,
            })
            .unwrap_or(0);
        let opt_text = |name: &str| match map.get(name) {
            Some(Json::Str(s)) => s.clone(),
            _ => String::new(),
        };
        let Some(Json::Arr(items)) = map.get("pvs") else {
            return Err("missing 'pvs' array".to_string());
        };
        let mut pvs = Vec::new();
        for item in items {
            let Json::Obj(pv) = item else {
                return Err("a pv must be an object".to_string());
            };
            let opt_int = |name: &str| match pv.get(name) {
                Some(Json::Int(n)) => Some(*n as i32),
                _ => None,
            };
            pvs.push(HistoryPv {
                line: json_fields::text(pv, "line")?.to_string(),
                cp: opt_int("cp"),
                mate: opt_int("mate"),
            });
        }
        Ok(HistoryRecord {
            key,
            fen,
            depth,
            knodes,
            sf_ver: opt_text("sf_ver"),
            source: opt_text("source"),
            ts: opt_text("ts"),
            pvs,
        })
    }

    /// Identity of one pass: the same key, engine, depth, nodes and lines.
    pub fn fingerprint(&self) -> String {
        format!(
            "{:016x}|{}|{}|{}|{}",
            self.key,
            self.sf_ver,
            self.depth,
            self.knodes,
            pvs_json(&self.pvs)
        )
    }

    /// The Lichess-schema eval line of this pass (`build-book` input).
    pub fn to_eval_json(&self) -> String {
        format!(
            "{{\"fen\":\"{}\",\"evals\":[{{\"pvs\":{},\"knodes\":{},\"depth\":{}}}]}}",
            escape(&self.fen),
            pvs_json(&self.pvs),
            self.knodes,
            self.depth
        )
    }

    /// Turn one Lichess-schema eval line into a pass of `source` and `ts`.
    pub fn from_eval_line(
        line: &str,
        source: &str,
        sf_ver: &str,
        ts: &str,
    ) -> Result<HistoryRecord, String> {
        let rec = parse_eval_line(line)?;
        let block = select_block(&rec.evals).ok_or("no eval block")?;
        let fen = Fen::parse(&rec.fen)?;
        Ok(HistoryRecord {
            key: hash_fen(&fen),
            fen: rec.fen,
            depth: block.depth,
            knodes: block.knodes,
            sf_ver: sf_ver.to_string(),
            source: source.to_string(),
            ts: ts.to_string(),
            pvs: block
                .pvs
                .iter()
                .map(|pv| HistoryPv {
                    line: pv.line.clone(),
                    cp: pv.cp,
                    mate: pv.mate,
                })
                .collect(),
        })
    }
}

/// Mapped score of a PV: centipawns, with a mate as +/- `MATE_CP`.
pub fn pv_score(pv: &HistoryPv) -> Option<i32> {
    pv.cp.or(match pv.mate {
        Some(m) if m > 0 => Some(MATE_CP),
        Some(m) if m < 0 => Some(-MATE_CP),
        Some(_) => Some(0),
        None => None,
    })
}

/// True when pass `a` (ledger index `a_idx`) beats `b` for its key: deeper
/// first, then more knodes, then the newer timestamp, then the later line.
fn better_pass(a: &HistoryRecord, a_idx: usize, b: &HistoryRecord, b_idx: usize) -> bool {
    (a.depth, a.knodes, a.ts.as_str(), a_idx) > (b.depth, b.knodes, b.ts.as_str(), b_idx)
}

/// One split position: the passes disagree on the best move.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SplitSample {
    pub key: u64,
    pub passes: usize,
    pub top_moves: Vec<String>,
    pub top_cps: Vec<Option<i32>>,
}

/// Multi-pass agreement of a whole ledger.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MaterializeReport {
    pub records: usize,
    pub keys: usize,
    pub multi_pass_keys: usize,
    pub unanimous_keys: usize,
    pub split_keys: usize,
    pub agreement_mean: f64,
    pub cp_spread_mean: f64,
    pub cp_spread_max: i32,
    pub by_source: BTreeMap<String, usize>,
    pub by_depth: BTreeMap<i32, usize>,
    pub splits: Vec<SplitSample>,
}

/// Most split positions kept as samples in the report.
pub const MAX_SPLIT_SAMPLES: usize = 5;

/// A ledger: every recorded pass, grouped by Polyglot key in first-seen order.
#[derive(Clone, Debug, Default)]
pub struct Ledger {
    pub order: Vec<u64>,
    pub per_key: HashMap<u64, Vec<HistoryRecord>>,
}

impl Ledger {
    /// Read every line of a `polywdl.history.v1` ledger.
    pub fn load<R: BufRead>(reader: R) -> Result<Ledger, String> {
        let mut ledger = Ledger::default();
        for (n, line) in reader.lines().enumerate() {
            let line = line.map_err(|e| format!("read error at line {}: {e}", n + 1))?;
            let text = line.trim();
            if text.is_empty() {
                continue;
            }
            let rec = HistoryRecord::from_json(text).map_err(|e| format!("line {}: {e}", n + 1))?;
            if !ledger.per_key.contains_key(&rec.key) {
                ledger.order.push(rec.key);
            }
            ledger.per_key.entry(rec.key).or_default().push(rec);
        }
        Ok(ledger)
    }

    pub fn len(&self) -> usize {
        self.order.len()
    }

    pub fn is_empty(&self) -> bool {
        self.order.is_empty()
    }

    /// Best pass of every key (depth, then knodes, then newest timestamp).
    pub fn select(&self) -> (Vec<HistoryRecord>, MaterializeReport) {
        let mut rep = MaterializeReport::default();
        let mut selected = Vec::with_capacity(self.order.len());
        let (mut agree_sum, mut spread_sum, mut spread_n) = (0.0f64, 0.0f64, 0usize);
        for key in &self.order {
            let recs = &self.per_key[key];
            let mut best = 0usize;
            for (idx, rec) in recs.iter().enumerate() {
                if better_pass(rec, idx, &recs[best], best) {
                    best = idx;
                }
            }
            for rec in recs {
                *rep.by_source.entry(rec.source.clone()).or_insert(0) += 1;
                *rep.by_depth.entry(rec.depth).or_insert(0) += 1;
                rep.records += 1;
            }
            rep.keys += 1;
            if recs.len() > 1 {
                rep.multi_pass_keys += 1;
                let same = recs
                    .iter()
                    .filter(|r| r.top_move() == recs[best].top_move())
                    .count();
                agree_sum += same as f64 / recs.len() as f64;
                let cps: Vec<i32> = recs.iter().filter_map(|r| r.top_cp()).collect();
                if !cps.is_empty() {
                    let spread = cps.iter().max().unwrap() - cps.iter().min().unwrap();
                    spread_sum += spread as f64;
                    spread_n += 1;
                    rep.cp_spread_max = rep.cp_spread_max.max(spread);
                }
                if same == recs.len() {
                    rep.unanimous_keys += 1;
                } else {
                    rep.split_keys += 1;
                    if rep.splits.len() < MAX_SPLIT_SAMPLES {
                        let mut top_moves: Vec<String> = Vec::new();
                        for rec in recs {
                            if let Some(mv) = rec.top_move() {
                                if !top_moves.iter().any(|x| x == mv) {
                                    top_moves.push(mv.to_string());
                                }
                            }
                        }
                        rep.splits.push(SplitSample {
                            key: *key,
                            passes: recs.len(),
                            top_moves,
                            top_cps: recs.iter().map(|r| r.top_cp()).collect(),
                        });
                    }
                }
            }
            selected.push(recs[best].clone());
        }
        if rep.multi_pass_keys > 0 {
            rep.agreement_mean = agree_sum / rep.multi_pass_keys as f64;
        }
        if spread_n > 0 {
            rep.cp_spread_mean = spread_sum / spread_n as f64;
        }
        (selected, rep)
    }

    /// One weighted-consensus pass per key ([`consensus_record`]).
    pub fn consensus(
        &self,
        depth_window: i32,
        max_lines: usize,
    ) -> (Vec<HistoryRecord>, MaterializeReport) {
        let (selected, rep) = self.select();
        let mut fallback: HashMap<u64, HistoryRecord> =
            selected.into_iter().map(|r| (r.key, r)).collect();
        let mut out = Vec::with_capacity(self.order.len());
        for key in &self.order {
            let recs = &self.per_key[key];
            let rec =
                consensus_record(recs, depth_window, max_lines).or_else(|| fallback.remove(key));
            if let Some(rec) = rec {
                out.push(rec);
            }
        }
        (out, rep)
    }
}

/// Weighted consensus of the passes of one position: every move seen in any
/// PV gets the search-effort weighted mean score of its passes, where the
/// weight of a pass is `depth^2 * knodes` (a mate counts as +/- `MATE_CP`).
/// Only passes within `depth_window` plies of the deepest pass are used, the
/// lines are ranked by the mean score and cut to `max_lines`.
pub fn consensus_record(
    recs: &[HistoryRecord],
    depth_window: i32,
    max_lines: usize,
) -> Option<HistoryRecord> {
    let depth_max = recs.iter().map(|r| r.depth).max()?;
    let used: Vec<&HistoryRecord> = recs
        .iter()
        .filter(|r| r.depth >= depth_max - depth_window.max(0))
        .collect();
    // move -> (weight, weighted score, longest line, its tokens, its knodes)
    let mut by_move: BTreeMap<String, (f64, f64, String, usize, i64)> = BTreeMap::new();
    for rec in &used {
        let weight = (rec.depth.max(1) as f64).powi(2) * rec.knodes.max(1) as f64;
        for pv in &rec.pvs {
            let (Some(mv), Some(score)) = (pv.line.split_whitespace().next(), pv_score(pv)) else {
                continue;
            };
            let entry = by_move
                .entry(mv.to_string())
                .or_insert((0.0, 0.0, String::new(), 0, 0));
            entry.0 += weight;
            entry.1 += weight * score as f64;
            let tokens = pv.line.split_whitespace().count();
            if tokens > entry.3 || (tokens == entry.3 && rec.knodes > entry.4) {
                entry.2 = pv.line.clone();
                entry.3 = tokens;
                entry.4 = rec.knodes;
            }
        }
    }
    let mut ranked: Vec<(i32, String, String)> = by_move
        .into_iter()
        .map(|(mv, (w, wcp, line, _, _))| {
            let mean = if w > 0.0 { (wcp / w).round() as i32 } else { 0 };
            (mean, mv, line)
        })
        .collect();
    ranked.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    ranked.truncate(max_lines.max(1));
    if ranked.is_empty() {
        return None;
    }
    let best = used.iter().max_by(|a, b| {
        (a.depth, a.knodes, a.ts.as_str()).cmp(&(b.depth, b.knodes, b.ts.as_str()))
    })?;
    Some(HistoryRecord {
        key: best.key,
        fen: best.fen.clone(),
        depth: depth_max,
        knodes: used.iter().map(|r| r.knodes).max().unwrap_or(0),
        sf_ver: best.sf_ver.clone(),
        source: best.source.clone(),
        ts: best.ts.clone(),
        pvs: ranked
            .into_iter()
            .map(|(cp, _, line)| HistoryPv {
                line,
                cp: Some(cp),
                mate: None,
            })
            .collect(),
    })
}

/// The report as JSON (`polywdl.history_report.v1`).
pub fn report_json(rep: &MaterializeReport, consensus: bool) -> String {
    let by_source: Vec<String> = rep
        .by_source
        .iter()
        .map(|(k, v)| format!("\"{}\":{v}", escape(k)))
        .collect();
    let by_depth: Vec<String> = rep
        .by_depth
        .iter()
        .map(|(k, v)| format!("\"{k}\":{v}"))
        .collect();
    let splits: Vec<String> = rep
        .splits
        .iter()
        .map(|s| {
            let moves: Vec<String> = s
                .top_moves
                .iter()
                .map(|m| format!("\"{}\"", escape(m)))
                .collect();
            let cps: Vec<String> = s
                .top_cps
                .iter()
                .map(|c| c.map_or("null".to_string(), |v| v.to_string()))
                .collect();
            format!(
                "{{\"key\":\"{:016x}\",\"passes\":{},\"top_moves\":[{}],\"top_cps\":[{}]}}",
                s.key,
                s.passes,
                moves.join(","),
                cps.join(",")
            )
        })
        .collect();
    format!(
        "{{\"schema\":\"{REPORT_SCHEMA}\",\"consensus\":{consensus},\"records\":{},\"keys\":{},\
         \"multi_pass_keys\":{},\"unanimous_keys\":{},\"split_keys\":{},\"agreement_mean\":{},\
         \"cp_spread_mean\":{},\"cp_spread_max\":{},\"by_source\":{{{}}},\"by_depth\":{{{}}},\
         \"splits\":[{}]}}\n",
        rep.records,
        rep.keys,
        rep.multi_pass_keys,
        rep.unanimous_keys,
        rep.split_keys,
        json_f64(rep.agreement_mean),
        json_f64(rep.cp_spread_mean),
        rep.cp_spread_max,
        by_source.join(","),
        by_depth.join(","),
        splits.join(",")
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::zobrist::START_POSITION_KEY;

    const ROOT_FEN: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";
    const EVAL_LINE: &str = r#"{"fen":"rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1","evals":[{"pvs":[{"line":"e2e4 e7e5","cp":36},{"line":"d2d4 e7e6","cp":31}],"knodes":282,"depth":14}]}"#;

    #[test]
    fn an_eval_line_becomes_a_pass_and_round_trips() {
        let rec =
            HistoryRecord::from_eval_line(EVAL_LINE, "server", "sf_19", "2027-01-02T10:00:00Z")
                .unwrap();
        assert_eq!(rec.key, START_POSITION_KEY);
        assert_eq!(rec.fen, ROOT_FEN);
        assert_eq!((rec.depth, rec.knodes, rec.multipv()), (14, 282, 2));
        assert_eq!(rec.top_move(), Some("e2e4"));
        assert_eq!(rec.top_cp(), Some(36));
        let back = HistoryRecord::from_json(&rec.to_json()).unwrap();
        assert_eq!(back, rec);
        assert_eq!(
            rec.fingerprint(),
            "463b96181691fc9c|sf_19|14|282|[{\"line\":\"e2e4 e7e5\",\"cp\":36},{\"line\":\"d2d4 e7e6\",\"cp\":31}]"
        );
        assert!(rec
            .to_eval_json()
            .starts_with("{\"fen\":\"rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1\""));
        assert!(HistoryRecord::from_eval_line("not json", "s", "v", "t").is_err());
        assert!(HistoryRecord::from_json(&rec.to_json().replace(HISTORY_SCHEMA, "other")).is_err());
    }

    fn pass(
        key: u64,
        depth: i32,
        knodes: i64,
        ts: &str,
        source: &str,
        pvs: &[(&str, i32)],
    ) -> HistoryRecord {
        HistoryRecord {
            key,
            fen: ROOT_FEN.to_string(),
            depth,
            knodes,
            sf_ver: "sf_19".to_string(),
            source: source.to_string(),
            ts: ts.to_string(),
            pvs: pvs
                .iter()
                .map(|(line, cp)| HistoryPv {
                    line: line.to_string(),
                    cp: Some(*cp),
                    mate: None,
                })
                .collect(),
        }
    }

    #[test]
    fn select_picks_the_deepest_pass_and_reports_split_agreement() {
        let ledger_text = [
            pass(
                7,
                14,
                282,
                "2027-01-02T10:00:00Z",
                "server",
                &[("e2e4 e7e5", 36), ("d2d4", 31)],
            ),
            pass(
                7,
                16,
                500,
                "2027-01-02T11:00:00Z",
                "laptop",
                &[("d2d4 e7e6", 30), ("e2e4", 28)],
            ),
            pass(
                7,
                16,
                300,
                "2027-01-02T12:00:00Z",
                "server",
                &[("d2d4", 29), ("e2e4", 27)],
            ),
            pass(9, 12, 90, "2027-01-02T12:00:00Z", "server", &[("e2e4", 20)]),
        ]
        .iter()
        .map(|r| r.to_json())
        .collect::<Vec<_>>()
        .join("\n");
        let ledger = Ledger::load(ledger_text.as_bytes()).unwrap();
        assert_eq!((ledger.len(), ledger.per_key[&7].len()), (2, 3));
        let (selected, rep) = ledger.select();
        assert_eq!(selected.len(), 2);
        assert_eq!(selected[0].depth, 16);
        assert_eq!(selected[0].knodes, 500);
        assert_eq!(selected[0].source, "laptop");
        assert_eq!(selected[0].top_move(), Some("d2d4"));
        assert_eq!(rep.records, 4);
        assert_eq!(rep.keys, 2);
        assert_eq!(rep.multi_pass_keys, 1);
        assert_eq!((rep.unanimous_keys, rep.split_keys), (0, 1));
        assert!((rep.agreement_mean - 2.0 / 3.0).abs() < 1e-12);
        assert_eq!((rep.cp_spread_mean, rep.cp_spread_max), (7.0, 7));
        assert_eq!(rep.by_source["server"], 3);
        assert_eq!(rep.by_source["laptop"], 1);
        assert_eq!(rep.by_depth[&16], 2);
        assert_eq!(rep.splits[0].key, 7);
        assert_eq!(rep.splits[0].top_moves, vec!["e2e4", "d2d4"]);
        assert_eq!(rep.splits[0].top_cps, vec![Some(36), Some(30), Some(29)]);
        let json = report_json(&rep, false);
        assert!(json.contains("\"schema\":\"polywdl.history_report.v1\""));
        assert!(json.contains("\"split_keys\":1"));
        assert!(json.starts_with("{\"schema\":\"polywdl.history_report.v1\",\"consensus\":false"));
    }

    #[test]
    fn consensus_weights_each_move_by_depth_and_knodes() {
        let recs = vec![
            pass(
                7,
                14,
                282,
                "t1",
                "server",
                &[("e2e4 e7e5", 36), ("d2d4 e7e6", 31)],
            ),
            pass(
                7,
                16,
                500,
                "t2",
                "laptop",
                &[("d2d4 e7e6", 30), ("e2e4", 28)],
            ),
            pass(7, 16, 300, "t3", "server", &[("d2d4", 29), ("e2e4", 27)]),
        ];
        let c = consensus_record(&recs, 0, 8).unwrap();
        assert_eq!((c.depth, c.knodes), (16, 500));
        // depth 16 passes only: d2d4 30 and 29 -> 30 (knodes-weighted), e2e4 28 and 27 -> 28
        assert_eq!(
            c.pvs[0],
            HistoryPv {
                line: "d2d4 e7e6".to_string(),
                cp: Some(30),
                mate: None
            }
        );
        assert_eq!(c.pvs[1].cp, Some(28));
        assert_eq!(c.pvs[1].line, "e2e4");
        let wide = consensus_record(&recs, 2, 8).unwrap();
        // all three passes: e2e4 = (128000*28 + 76800*27 + 4968*36) / (128000+76800+4968)
        let w1 = 128000.0f64;
        let w2 = 76800.0f64;
        let w3 = 14.0f64 * 14.0 * 282.0;
        let e4 = ((w1 * 28.0 + w2 * 27.0 + w3 * 36.0) / (w1 + w2 + w3)).round() as i32;
        let d4 = ((w1 * 30.0 + w2 * 29.0 + w3 * 31.0) / (w1 + w2 + w3)).round() as i32;
        assert_eq!(wide.pvs[0].cp, Some(d4.max(e4)));
        assert_eq!(wide.pvs.len(), 2);
        assert!(consensus_record(&[], 0, 8).is_none());
    }
}
