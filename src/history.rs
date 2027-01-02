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
}
