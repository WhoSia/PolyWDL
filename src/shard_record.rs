//! One `polywdl.eval_shard.v1` line, validated again by the builder.

use std::collections::HashSet;

use crate::fen::Fen;
use crate::json::Json;
use crate::json_fields::{int, object, text, Object};
use crate::movegen::Position;
use crate::shard_pv::parse_pv;
use crate::zobrist::hash_fen;

const FIELDS: [&str; 16] = [
    "schema",
    "shard_id",
    "key",
    "fen",
    "source",
    "engine_name",
    "engine_version",
    "engine_sha256",
    "depth",
    "multipv",
    "nodes",
    "hash_mb",
    "threads",
    "pvs",
    "timestamp",
    "contributor",
];

#[derive(Clone, Debug)]
pub struct Record {
    pub key: u64,
    pub fen: String,
    pub pinned: bool,
    pub depth: i64,
    pub multipv: i64,
    /// `null` stays unknown; it is never turned into a number here.
    pub nodes: Option<i64>,
    /// `(UCI move, "cp" | "mate", White-POV value)` in engine rank order.
    pub pvs: Vec<(String, &'static str, i64)>,
    /// Legal moves of the position.
    pub legal: usize,
    pub object: Object,
    /// The input line, verbatim.
    pub raw: String,
}

impl Record {
    pub fn parse(raw: &str) -> Result<Record, String> {
        let map = object(raw)?;
        if map.len() != FIELDS.len() || !FIELDS.iter().all(|f| map.contains_key(*f)) {
            return Err("fields differ from the shard schema".to_string());
        }
        if text(&map, "schema")? != "polywdl.eval_shard.v1" {
            return Err("unknown schema".to_string());
        }
        text(&map, "timestamp")?;
        let fen = text(&map, "fen")?.to_string();
        let parsed = Fen::parse(&fen)?;
        let key = hash_fen(&parsed);
        if text(&map, "key")? != format!("{key:016x}") {
            return Err("key does not match FEN".to_string());
        }
        let pinned = match text(&map, "source")? {
            "pinned_sf" => true,
            "lichess_cloud" => false,
            other => return Err(format!("unknown source '{other}'")),
        };
        let position = Position::from_fen(&parsed);
        let Some(Json::Arr(items)) = map.get("pvs") else {
            return Err("'pvs' must be an array".to_string());
        };
        let pvs = items
            .iter()
            .map(|pv| parse_pv(pv, &position))
            .collect::<Result<Vec<_>, _>>()?;
        let distinct: HashSet<&str> = pvs.iter().map(|p| p.0.as_str()).collect();
        if pvs.is_empty() || distinct.len() != pvs.len() {
            return Err("empty or repeated PV moves".to_string());
        }
        let nodes = match map.get("nodes") {
            Some(Json::Null) if !pinned => None,
            _ => Some(int(&map, "nodes")?),
        };
        Ok(Record {
            key,
            fen,
            pinned,
            depth: int(&map, "depth")?,
            multipv: int(&map, "multipv")?,
            nodes,
            pvs,
            legal: position.legal_moves().len(),
            object: map,
            raw: raw.to_string(),
        })
    }
}
