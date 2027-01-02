//! JSON reader for shard files, profiles and statistics caches.
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq)]
pub enum Json {
    Null,
    Bool(bool),
    Int(i64),
    /// A number written with a fraction or exponent (e.g. `0.01`, `1e-5`).
    Float(f64),
    Str(String),
    Arr(Vec<Json>),
    Obj(BTreeMap<String, Json>),
}

impl Json {
    pub fn parse(text: &str) -> Result<Json, String> {
        let mut rest = text.trim();
        let value = value(&mut rest, 0)?;
        if rest.trim_start().is_empty() {
            Ok(value)
        } else {
            Err("trailing characters".to_string())
        }
    }
}

fn eat(s: &mut &str, token: &str) -> bool {
    *s = s.trim_start();
    s.strip_prefix(token).map(|r| *s = r).is_some()
}

fn value(s: &mut &str, depth: u8) -> Result<Json, String> {
    if depth > 16 {
        return Err("nesting too deep".to_string());
    }
    for (word, out) in [("null", Json::Null), ("true", Json::Bool(true))] {
        if eat(s, word) {
            return Ok(out);
        }
    }
    if eat(s, "false") {
        Ok(Json::Bool(false))
    } else if eat(s, "\"") {
        string(s).map(Json::Str)
    } else if eat(s, "[") {
        let mut items = Vec::new();
        while !eat(s, "]") {
            if !items.is_empty() && !eat(s, ",") {
                return Err("expected , or ]".to_string());
            }
            items.push(value(s, depth + 1)?);
        }
        Ok(Json::Arr(items))
    } else if eat(s, "{") {
        let mut map = BTreeMap::new();
        while !eat(s, "}") {
            if (!map.is_empty() && !eat(s, ",")) || !eat(s, "\"") {
                return Err("malformed object".to_string());
            }
            let key = string(s)?;
            if !eat(s, ":") || map.insert(key, value(s, depth + 1)?).is_some() {
                return Err("missing colon or duplicate key".to_string());
            }
        }
        Ok(Json::Obj(map))
    } else {
        let end =
            s.find(|c: char| !(c.is_ascii_digit() || matches!(c, '-' | '+' | '.' | 'e' | 'E')));
        let (number, rest) = s.split_at(end.unwrap_or(s.len()));
        *s = rest;
        if number.contains(['.', 'e', 'E']) {
            number
                .parse()
                .map(Json::Float)
                .map_err(|_| "bad number".to_string())
        } else {
            number
                .parse()
                .map(Json::Int)
                .map_err(|_| "bad number".to_string())
        }
    }
}

fn string(s: &mut &str) -> Result<String, String> {
    let mut out = String::new();
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        match c {
            '"' => {
                *s = chars.as_str();
                return Ok(out);
            }
            '\\' => match chars.next() {
                Some(e @ ('"' | '\\' | '/')) => out.push(e),
                Some('n') => out.push('\n'),
                Some('t') => out.push('\t'),
                Some('r') => out.push('\r'),
                Some('u') => {
                    let hex: String = chars.by_ref().take(4).collect();
                    let code = u32::from_str_radix(&hex, 16).ok();
                    out.push(code.and_then(char::from_u32).ok_or("bad \\u escape")?);
                }
                _ => return Err("unknown escape".to_string()),
            },
            _ => out.push(c),
        }
    }
    Err("unterminated string".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn floats_parse_alongside_integers() {
        let Json::Obj(map) = Json::parse(r#"{"a":0.01,"b":1e-5,"c":-2.5,"d":7,"e":"x"}"#).unwrap()
        else {
            panic!("not an object");
        };
        assert_eq!(map["a"], Json::Float(0.01));
        assert_eq!(map["b"], Json::Float(1e-5));
        assert_eq!(map["c"], Json::Float(-2.5));
        assert_eq!(map["d"], Json::Int(7));
        assert_eq!(map["e"], Json::Str("x".to_string()));
        assert!(Json::parse("12abc").is_err());
    }
}
