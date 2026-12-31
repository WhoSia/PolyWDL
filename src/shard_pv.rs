//! One PV entry of a shard record.

use crate::json::Json;
use crate::json_fields::text;
use crate::movegen::Position;

/// `(move, "cp" | "mate", value)` of a legal PV entry.
pub fn parse_pv(pv: &Json, position: &Position) -> Result<(String, &'static str, i64), String> {
    let Json::Obj(map) = pv else {
        return Err("a PV must be an object".to_string());
    };
    let uci = text(map, "move")?;
    position.legal_move_from_uci(uci).ok_or("illegal move")?;
    match map.get("eval_wdl") {
        Some(Json::Null) => {}
        Some(Json::Arr(w)) if w.len() == 3 && wdl_sum(w) == Some(1000) => {}
        _ => return Err("eval_wdl must be null or sum to 1000".to_string()),
    }
    match (map.get("cp"), map.get("mate"), map.len()) {
        (Some(Json::Int(v)), None, 3) => Ok((uci.to_string(), "cp", *v)),
        (None, Some(Json::Int(v)), 3) => Ok((uci.to_string(), "mate", *v)),
        _ => Err("a PV needs exactly move, eval_wdl and cp or mate".to_string()),
    }
}

fn wdl_sum(items: &[Json]) -> Option<i64> {
    items.iter().try_fold(0, |sum, x| match x {
        Json::Int(n) if (0..=1000).contains(n) => Some(sum + n),
        _ => None,
    })
}
