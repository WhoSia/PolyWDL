//! Typed access to fields of a parsed JSON object.

use std::collections::BTreeMap;

use crate::json::Json;

pub type Object = BTreeMap<String, Json>;

pub fn object(text: &str) -> Result<Object, String> {
    match Json::parse(text)? {
        Json::Obj(map) => Ok(map),
        _ => Err("not a JSON object".to_string()),
    }
}

pub fn text<'a>(map: &'a Object, name: &str) -> Result<&'a str, String> {
    match map.get(name) {
        Some(Json::Str(s)) => Ok(s),
        _ => Err(format!("'{name}' must be a string")),
    }
}

pub fn int(map: &Object, name: &str) -> Result<i64, String> {
    match map.get(name) {
        Some(Json::Int(n)) if *n >= 0 => Ok(*n),
        _ => Err(format!("'{name}' must be a non-negative integer")),
    }
}

/// A JSON number as `f64`; an integer or a float token both qualify.
pub fn number(map: &Object, name: &str) -> Result<f64, String> {
    match map.get(name) {
        Some(Json::Int(n)) => Ok(*n as f64),
        Some(Json::Float(x)) if x.is_finite() => Ok(*x),
        _ => Err(format!("'{name}' must be a number")),
    }
}

/// An optional field: `Ok(None)` when the key is absent or null.
pub fn opt_number(map: &Object, name: &str) -> Result<Option<f64>, String> {
    match map.get(name) {
        None | Some(Json::Null) => Ok(None),
        Some(_) => number(map, name).map(Some),
    }
}
