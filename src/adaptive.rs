//! Adaptive width/depth planning from Lichess game statistics (`polywdl.adaptive.v1`).
//!
//! The planner reads an offline cache of Lichess Opening Explorer answers
//! (`polywdl.lichess_stats.v1`, built by `scripts/lichess_fetch.py`) and turns
//! every frontier task into a value-of-information plan:
//!
//! ```text
//! P_reach(s)   = total(s) / root_total            games reaching s / all games
//! Ambiguity(s) = 1 - max_m share(m | s)           practical spread of the moves
//! VOI(s)       = P_reach(s) * Ambiguity(s)        expected value of an eval here
//! ```
//!
//! `VOI` picks the search depth from the profile's depth ladder and the
//! practically played moves pick the evaluation width (`MultiPV`): a core
//! position (ply <= core ply, a reach above `reach_high`, or many played
//! moves) is planned wide (4..8 lines), a rare or forced one narrow (2). The
//! book keeps every evaluated line, so width is branching and no fixed top-k
//! cap exists: the Najdorf `6. Bg5` and the `1. e4` defences can no longer be
//! cut out. When one MultiPV pass cannot see a played move (it ranked below
//! the returned lines), the ChessBase-style candidate policy of the profile
//! seeds that child position as its own single-PV evaluation task.
//!
//! Both the statistics cache and the profile JSON accept more than one shape:
//! the stats cache reads a Lichess Explorer response (`white/draws/black` plus
//! `moves:[{uci,white,draws,black}]`), the `polywdl.freq.v1` shape
//! (`total` and `moves:{uci:games}`), or the enriched cache line with `key`.

use std::collections::HashMap;
use std::io::BufRead;

use crate::json::Json;
use crate::json_fields::{self, Object};
use crate::polyglot::parse_uci;
use crate::zobrist::{hash_fen_str, START_POSITION_KEY};

/// Schema of the offline Lichess statistics cache written by `lichess_fetch.py`.
pub const STATS_SCHEMA: &str = "polywdl.lichess_stats.v1";
/// Schema of `profiles/adaptive_profiles.json`.
pub const PROFILE_SCHEMA: &str = "polywdl.adaptive.v1";

/// One position's practical-play statistics.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StatsRecord {
    /// Games reaching the position.
    pub total: u64,
    /// `(Polyglot move code, games played)` in file order.
    pub moves: Vec<(u16, u64)>,
}

/// Lichess statistics keyed by Polyglot hash, with ingest counters.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StatsTable {
    pub records: HashMap<u64, StatsRecord>,
    pub lines: usize,
    pub skipped: usize,
    pub duplicates: usize,
    pub max_total: u64,
    /// Games in the start position when the table holds it, else `max_total`.
    pub root_total: u64,
}

fn games(value: &Json) -> Option<u64> {
    match value {
        Json::Int(n) if *n > 0 => Some(*n as u64),
        _ => None,
    }
}

fn side_total(map: &Object) -> u64 {
    ["white", "draws", "black"]
        .iter()
        .filter_map(|name| map.get(*name).and_then(games))
        .sum()
}

fn parse_move_list(items: &[Json]) -> Vec<(u16, u64)> {
    let mut out = Vec::new();
    for item in items {
        let Json::Obj(map) = item else { continue };
        let Some(Json::Str(uci)) = map.get("uci") else {
            continue;
        };
        let Ok(mv) = parse_uci(uci) else { continue };
        let played = map.get("games").and_then(games).or_else(|| {
            let sum = side_total(map);
            (sum > 0).then_some(sum)
        });
        if let Some(n) = played {
            out.push((mv, n));
        }
    }
    out
}

fn parse_key(obj: &Object) -> Option<u64> {
    if let Some(Json::Str(s)) = obj.get("key") {
        let hex = s.trim().strip_prefix("0x").unwrap_or(s.trim());
        if let Ok(key) = u64::from_str_radix(hex, 16) {
            return Some(key);
        }
    }
    match obj.get("fen") {
        Some(Json::Str(fen)) => hash_fen_str(fen).ok(),
        _ => None,
    }
}

fn parse_stats_line(text: &str) -> Option<(u64, StatsRecord)> {
    let obj = json_fields::object(text).ok()?;
    let key = parse_key(&obj)?;
    let moves = match obj.get("moves") {
        Some(Json::Arr(items)) => parse_move_list(items),
        Some(Json::Obj(map)) => map
            .iter()
            .filter_map(|(uci, v)| Some((parse_uci(uci).ok()?, games(v)?)))
            .collect(),
        _ => Vec::new(),
    };
    let given = obj.get("total").and_then(games).unwrap_or(0);
    let sides = side_total(&obj);
    let played: u64 = moves.iter().map(|(_, n)| n).sum();
    let total = [given, sides, played].into_iter().max().unwrap_or(0);
    if total == 0 {
        return None;
    }
    Some((key, StatsRecord { total, moves }))
}

impl StatsTable {
    /// Stream a statistics cache (a `polywdl.lichess_stats.v1`, Explorer or
    /// `polywdl.freq.v1` line per position). The first record of a key wins.
    pub fn load<R: BufRead>(mut reader: R) -> Result<StatsTable, String> {
        let mut table = StatsTable::default();
        let mut buf = Vec::new();
        loop {
            buf.clear();
            let n = reader
                .read_until(b'\n', &mut buf)
                .map_err(|e| format!("read error: {e}"))?;
            if n == 0 {
                break;
            }
            let text = String::from_utf8_lossy(&buf);
            let text = text.trim();
            if text.is_empty() {
                continue;
            }
            table.lines += 1;
            match parse_stats_line(text) {
                Some((key, rec)) => {
                    if table.records.contains_key(&key) {
                        table.duplicates += 1;
                        continue;
                    }
                    table.max_total = table.max_total.max(rec.total);
                    table.records.insert(key, rec);
                }
                None => table.skipped += 1,
            }
        }
        table.root_total = match table.records.get(&START_POSITION_KEY) {
            Some(rec) => rec.total,
            None => table.max_total,
        };
        Ok(table)
    }

    pub fn get(&self, key: u64) -> Option<&StatsRecord> {
        self.records.get(&key)
    }

    pub fn len(&self) -> usize {
        self.records.len()
    }

    pub fn is_empty(&self) -> bool {
        self.records.is_empty()
    }
}

/// One rung of the VOI depth ladder: `depth` applies while `voi >= min_voi`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DepthTier {
    pub min_voi: f64,
    pub depth: u32,
}

/// One adaptive profile of `profiles/adaptive_profiles.json`.
#[derive(Clone, Debug, PartialEq)]
pub struct AdaptiveProfile {
    pub name: String,
    pub description: String,
    /// Positions with `ply <= core_ply` are always planned as core width.
    pub core_ply: u32,
    pub reach_high: f64,
    pub reach_low: f64,
    /// A move is "practical" at this share of the games reaching the position.
    pub min_share: f64,
    /// At this many practical moves the position is core width.
    pub wide_k: usize,
    /// Hard floor of the MultiPV width inside the core opening.
    pub early_min_multipv: usize,
    pub core_multipv: usize,
    pub main_multipv: usize,
    pub rare_multipv: usize,
    /// Pieces at or below which the tablebase answer replaces the search.
    pub exact_pieces: u32,
    /// Pieces of the bridge band: force a capture down to `exact_pieces`.
    pub bridge_pieces: u32,
    pub depth_tiers: Vec<DepthTier>,
}

/// The profile file embedded at build time, so code and JSON cannot drift.
pub const PROFILES_JSON: &str = include_str!("../profiles/adaptive_profiles.json");

fn parse_tiers(obj: &Object) -> Result<Vec<DepthTier>, String> {
    let Some(Json::Arr(items)) = obj.get("depth_tiers") else {
        return Err("missing 'depth_tiers' array".to_string());
    };
    let mut tiers = Vec::new();
    for item in items {
        let Json::Obj(map) = item else {
            return Err("a depth tier must be an object".to_string());
        };
        tiers.push(DepthTier {
            min_voi: json_fields::number(map, "min_voi")?,
            depth: json_fields::int(map, "depth")? as u32,
        });
    }
    if tiers.is_empty() || tiers.last().is_some_and(|t| t.min_voi > 0.0) {
        return Err("depth_tiers must end with a min_voi 0.0 tier".to_string());
    }
    if tiers.windows(2).any(|w| w[0].min_voi <= w[1].min_voi) {
        return Err("depth_tiers must be strictly descending by min_voi".to_string());
    }
    Ok(tiers)
}

impl AdaptiveProfile {
    /// Parse profile `name` out of a `polywdl.adaptive.v1` document.
    pub fn parse(text: &str, name: &str) -> Result<AdaptiveProfile, String> {
        let mut doc = json_fields::object(text)?;
        if let Some(Json::Str(schema)) = doc.get("schema") {
            if schema != PROFILE_SCHEMA {
                return Err(format!(
                    "profile schema is '{schema}', expected {PROFILE_SCHEMA}"
                ));
            }
        }
        let Some(Json::Arr(items)) = doc.remove("profiles") else {
            return Err("missing 'profiles' array".to_string());
        };
        let mut names = Vec::new();
        for item in items {
            let Json::Obj(map) = item else { continue };
            let Ok(pname) = json_fields::text(&map, "name") else {
                continue;
            };
            names.push(pname.to_string());
            if pname != name {
                continue;
            }
            return Self::from_object(&map);
        }
        Err(format!(
            "unknown adaptive profile '{name}' (expected one of: {})",
            names.join(", ")
        ))
    }

    fn from_object(map: &Object) -> Result<AdaptiveProfile, String> {
        let description = match map.get("description") {
            Some(Json::Str(s)) => s.clone(),
            _ => String::new(),
        };
        let profile = AdaptiveProfile {
            name: json_fields::text(map, "name")?.to_string(),
            description,
            core_ply: json_fields::int(map, "core_ply")? as u32,
            reach_high: json_fields::number(map, "reach_high")?,
            reach_low: json_fields::number(map, "reach_low")?,
            min_share: json_fields::number(map, "min_share")?,
            wide_k: json_fields::int(map, "wide_k")? as usize,
            early_min_multipv: json_fields::int(map, "early_min_multipv")? as usize,
            core_multipv: json_fields::int(map, "core_multipv")? as usize,
            main_multipv: json_fields::int(map, "main_multipv")? as usize,
            rare_multipv: json_fields::int(map, "rare_multipv")? as usize,
            exact_pieces: json_fields::int(map, "exact_pieces")? as u32,
            bridge_pieces: json_fields::int(map, "bridge_pieces")? as u32,
            depth_tiers: parse_tiers(map)?,
        };
        profile.validate()?;
        Ok(profile)
    }

    pub fn validate(&self) -> Result<(), String> {
        if !(self.min_share > 0.0 && self.min_share < 1.0) {
            return Err(format!(
                "min_share must be in (0, 1) (got {})",
                self.min_share
            ));
        }
        if self.reach_low > self.reach_high {
            return Err("reach_low must be <= reach_high".to_string());
        }
        if self.rare_multipv == 0 || self.early_min_multipv > self.core_multipv {
            return Err("need 1 <= rare_multipv and early_min_multipv <= core_multipv".to_string());
        }
        if self.main_multipv > self.core_multipv {
            return Err("main_multipv must be <= core_multipv".to_string());
        }
        if self.bridge_pieces <= self.exact_pieces {
            return Err("bridge_pieces must be > exact_pieces".to_string());
        }
        Ok(())
    }

    /// The built-in profile `name` of `profiles/adaptive_profiles.json`.
    pub fn builtin(name: &str) -> Result<AdaptiveProfile, String> {
        Self::parse(PROFILES_JSON, name)
    }

    /// Depth of the first ladder rung with `min_voi <= voi`.
    pub fn depth_for(&self, voi: f64) -> u32 {
        match self.depth_tiers.iter().find(|t| voi >= t.min_voi) {
            Some(t) => t.depth,
            None => self.depth_tiers[self.depth_tiers.len() - 1].depth,
        }
    }
}

/// Width class of a position: how wide its evaluation and book branching go.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WidthClass {
    /// Core theory: early game, high reach, or many practically played moves.
    Core,
    /// Ordinary main line.
    Main,
    /// Rare, forced or never-seen position.
    Rare,
    /// Endgame inside the tablebase: one exact move, no engine search.
    Exact,
}

impl WidthClass {
    pub fn name(self) -> &'static str {
        match self {
            WidthClass::Core => "core",
            WidthClass::Main => "main",
            WidthClass::Rare => "rare",
            WidthClass::Exact => "exact",
        }
    }
}

/// The plan of one position: evaluation width, depth and the statistics behind them.
#[derive(Clone, Debug, PartialEq)]
pub struct Plan {
    pub class: WidthClass,
    pub depth: u32,
    pub multipv: usize,
    /// Pieces <= `exact_pieces`: the tablebase gives ONE optimal move.
    pub exact: bool,
    /// Pieces == `bridge_pieces`: prefer moves that force a capture to the tablebase.
    pub bridge: bool,
    pub voi: f64,
    pub p_reach: f64,
    pub total: u64,
    pub max_share: f64,
    pub ambiguity: f64,
    /// Moves played at or above `min_share` of the games reaching the position.
    pub k_practical: usize,
}

/// Plan one position from its Lichess statistics (or `None` when unseen).
///
/// The width is how many lines the engine evaluates here (`MultiPV`); the book
/// keeps all of them (no top-k cap), so width and book branching are the same
/// number. The early game is always core width with `multipv >=
/// early_min_multipv`, so a fixed top-2 book can never return: `1. e4` keeps
/// its main defences and the Najdorf keeps `6. Bg5` among the played moves.
/// When `k_practical` undercounts the real candidate list (one MultiPV pass
/// cannot see a move the engine ranked below its MultiPV), the ChessBase-style
/// candidate policy of the profile (`candidate_policy`) seeds the missing
/// children as their own evaluation tasks.
pub fn plan_position(
    profile: &AdaptiveProfile,
    ply: u32,
    pieces: u32,
    stats: Option<&StatsRecord>,
    root_total: u64,
) -> Plan {
    let (total, max_share, k_practical) = match stats {
        Some(rec) if rec.total > 0 => {
            let total = rec.total;
            let max = rec.moves.iter().map(|(_, n)| *n).max().unwrap_or(0);
            let floor = profile.min_share * total as f64;
            let k = rec.moves.iter().filter(|(_, n)| *n as f64 >= floor).count();
            (total, max as f64 / total as f64, k)
        }
        _ => (0, 0.0, 0),
    };
    let p_reach = if root_total > 0 {
        total as f64 / root_total as f64
    } else {
        0.0
    };
    let ambiguity = if total > 0 {
        (1.0 - max_share).max(0.0)
    } else {
        0.0
    };
    let voi = p_reach * ambiguity;

    let exact = pieces <= profile.exact_pieces;
    let bridge = pieces == profile.bridge_pieces;
    let early = ply <= profile.core_ply;
    let class = if exact {
        WidthClass::Exact
    } else if early {
        WidthClass::Core
    } else if total == 0 || p_reach < profile.reach_low {
        WidthClass::Rare
    } else if p_reach >= profile.reach_high || k_practical >= profile.wide_k {
        WidthClass::Core
    } else if k_practical <= 1 {
        WidthClass::Rare
    } else {
        WidthClass::Main
    };

    // One line per practical move plus one spare, within the class budget.
    let multipv = match class {
        WidthClass::Core => {
            let floor = if early { profile.early_min_multipv } else { 1 };
            (k_practical + 1).clamp(floor, profile.core_multipv)
        }
        WidthClass::Main => (k_practical + 1).clamp(2, profile.main_multipv),
        WidthClass::Rare => profile.rare_multipv,
        WidthClass::Exact => 1,
    };

    Plan {
        class,
        depth: if exact { 0 } else { profile.depth_for(voi) },
        multipv,
        exact,
        bridge,
        voi,
        p_reach,
        total,
        max_share,
        ambiguity,
        k_practical,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ROOT_FEN: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";

    fn stats(total: u64, moves: &[(&str, u64)]) -> StatsRecord {
        StatsRecord {
            total,
            moves: moves
                .iter()
                .map(|(uci, n)| (parse_uci(uci).unwrap(), *n))
                .collect(),
        }
    }

    #[test]
    fn loads_the_explorer_master_shape() {
        let line = format!(
            r#"{{"fen":"{ROOT_FEN}","white":958331,"draws":1346565,"black":692516,"moves":[{{"uci":"e2e4","white":431551,"draws":610338,"black":326236}},{{"uci":"d2d4","white":342556,"draws":488326,"black":239633}}]}}"#
        );
        let table = StatsTable::load(line.as_bytes()).unwrap();
        let rec = table.get(START_POSITION_KEY).unwrap();
        assert_eq!(rec.total, 2_997_412);
        assert_eq!(table.root_total, 2_997_412);
        assert_eq!(rec.moves[0], (parse_uci("e2e4").unwrap(), 1_368_125));
        assert_eq!(rec.moves[1], (parse_uci("d2d4").unwrap(), 1_070_515));
    }

    #[test]
    fn loads_freq_shapes_and_reports_skips() {
        let text = format!(
            "{}\n{}\n{{\"fen\":\"{ROOT_FEN}\",\"moves\":{{\"e2e4\":3,\"d2d4\":2}}}}\nnot json\n\
             {{\"key\":\"0000000000000001\",\"moves\":{{\"e2e4\":4}}}}\n{{\"total\":9}}\n",
            r#"{"key":"463b96181691fc9c","total":1000,"moves":{"e2e4":548,"d2d4":452}}"#,
            r#"{"key":"0x463b96181691fc9c","total":5}"#
        );
        let t = StatsTable::load(text.as_bytes()).unwrap();
        assert_eq!(t.lines, 6);
        assert_eq!(t.duplicates, 2);
        assert_eq!(t.skipped, 2);
        assert_eq!(t.len(), 2);
        assert_eq!(t.root_total, 1000);
        assert_eq!(t.get(1).unwrap().total, 4);
        assert_eq!(t.get(START_POSITION_KEY).unwrap().moves.len(), 2);
        assert_eq!(hash_fen_str(ROOT_FEN).unwrap(), START_POSITION_KEY);
    }

    #[test]
    fn builtin_profile_carries_no_fixed_top_k_cap() {
        let p = AdaptiveProfile::builtin("adaptive-v1").unwrap();
        assert_eq!(p.core_ply, 16);
        assert_eq!((p.core_multipv, p.main_multipv, p.rare_multipv), (8, 5, 2));
        assert_eq!(p.early_min_multipv, 4);
        assert_eq!(p.depth_tiers.len(), 6);
        assert_eq!(p.depth_for(0.544), 20);
        assert_eq!(p.depth_for(0.0298), 16);
        assert_eq!(p.depth_for(0.00196), 12);
        assert_eq!(p.depth_for(0.0), 10);
        // The only top_k in the file is the documented null of the recommended build.
        assert!(!PROFILES_JSON.contains("top_k\": 2"));
        assert_eq!(PROFILES_JSON.matches("top_k").count(), 1);
        let err = AdaptiveProfile::builtin("hyper").unwrap_err();
        assert!(err.contains("unknown adaptive profile 'hyper'"));
        assert!(err.contains("adaptive-v1"));
    }

    #[test]
    fn a_malformed_profile_is_rejected() {
        let bad = PROFILES_JSON.replace("\"min_voi\": 0.0", "\"min_voi\": 0.1");
        assert!(AdaptiveProfile::parse(&bad, "adaptive-v1")
            .unwrap_err()
            .contains("min_voi 0.0"));
        let bad = PROFILES_JSON.replace("\"rare_multipv\": 2", "\"rare_multipv\": 0");
        assert!(AdaptiveProfile::parse(&bad, "adaptive-v1")
            .unwrap_err()
            .contains("rare_multipv"));
    }

    #[test]
    fn the_early_game_is_never_a_fixed_top_two() {
        let p = AdaptiveProfile::builtin("adaptive-v1").unwrap();
        // 1. e4: the masters reply distribution (e5, c5, e6, c6, d5, d6, g6...)
        let after_e4 = stats(
            1_368_125,
            &[
                ("e7e5", 430_000),
                ("c7c5", 380_000),
                ("e7e6", 190_000),
                ("c7c6", 165_000),
                ("d7d5", 70_000),
                ("d7d6", 45_000),
                ("g7g6", 40_000),
            ],
        );
        let plan = plan_position(&p, 1, 30, Some(&after_e4), 2_997_412);
        assert_eq!(plan.class, WidthClass::Core);
        assert_eq!(plan.k_practical, 7);
        assert_eq!(plan.multipv, 8);
        assert_eq!(plan.depth, 20);

        // A position the cache never saw still gets the early floor, not 2.
        let unseen = plan_position(&p, 8, 30, None, 2_997_412);
        assert_eq!(unseen.class, WidthClass::Core);
        assert_eq!((unseen.multipv, unseen.depth), (4, 10));
    }

    #[test]
    fn najdorf_keeps_bg5_in_the_planned_width() {
        let p = AdaptiveProfile::builtin("adaptive-v1").unwrap();
        // Lichess masters after 1.e4 c5 2.Nf3 d6 3.d4 cxd4 4.Nxd4 Nf6 5.Nc3 a6:
        // 134,173 games; Bg5 is the second most played move (20.7 %).
        let najdorf = stats(
            134_173,
            &[
                ("c1e3", 44_889),
                ("c1g5", 27_802),
                ("f1e2", 16_777),
                ("h2h3", 11_873),
                ("f2f3", 8_856),
                ("f1c4", 7_861),
                ("f2f4", 4_545),
                ("g2g3", 4_022),
                ("a2a4", 2_213),
                ("f1d3", 1_621),
            ],
        );
        let plan = plan_position(&p, 10, 24, Some(&najdorf), 2_997_412);
        assert_eq!(plan.class, WidthClass::Core);
        assert_eq!(plan.k_practical, 10);
        assert_eq!(plan.multipv, 8);
        assert_eq!(plan.depth, 16);
        assert!(plan.voi > 0.02 && plan.voi < 0.04);
    }

    #[test]
    fn rare_and_slanted_positions_get_cheap_narrow_plans() {
        let p = AdaptiveProfile::builtin("adaptive-v1").unwrap();
        // Ruy Lopez 3...a6: Ba4 91.2 %, Bxc6 8.7 % -> slanted, k_practical 2.
        let ruy = stats(
            123_591,
            &[("b5a4", 112_756), ("b5c6", 10_780), ("b5c4", 51)],
        );
        // ply 10 is still core width, and the floor keeps 4 lines (not 2).
        let early = plan_position(&p, 10, 28, Some(&ruy), 2_997_412);
        assert_eq!(early.class, WidthClass::Core);
        assert_eq!(early.multipv, 4);
        // The same shape past the core ply, with middling reach, is main.
        let mid = stats(
            8_000,
            &[
                ("a2a3", 4_800),
                ("b2b3", 2_000),
                ("c2c3", 800),
                ("d2d3", 100),
            ],
        );
        let main = plan_position(&p, 24, 20, Some(&mid), 2_997_412);
        assert_eq!(main.class, WidthClass::Main);
        assert_eq!(main.multipv, 5);
        assert_eq!(main.k_practical, 4);
        assert_eq!(main.depth, 12);
        assert!((main.voi - 0.00107).abs() < 1e-5);
        // One practical move beyond the core ply is rare: two lines, depth 10.
        let forced = stats(11_884, &[("e7e5", 11_740), ("e7e6", 100), ("g7g6", 40)]);
        let rare = plan_position(&p, 20, 16, Some(&forced), 2_997_412);
        assert_eq!(rare.class, WidthClass::Rare);
        assert_eq!((rare.multipv, rare.depth), (2, 10));
        // Unseen beyond the core ply: rare too, zero value.
        let unseen = plan_position(&p, 30, 14, None, 2_997_412);
        assert_eq!(unseen.class, WidthClass::Rare);
        assert_eq!(unseen.voi, 0.0);
    }

    #[test]
    fn endgame_is_one_exact_move_and_eight_pieces_bridges_to_it() {
        let p = AdaptiveProfile::builtin("adaptive-v1").unwrap();
        assert_eq!((p.exact_pieces, p.bridge_pieces), (7, 8));
        let stats7 = stats(4_000, &[("a2a3", 2_000), ("b2b3", 1_500), ("c2c3", 500)]);
        let exact = plan_position(&p, 80, 7, Some(&stats7), 2_997_412);
        assert_eq!(exact.class, WidthClass::Exact);
        assert_eq!((exact.multipv, exact.depth), (1, 0));
        assert!(exact.exact && !exact.bridge);
        let eight = plan_position(&p, 70, 8, Some(&stats7), 2_997_412);
        assert!(!eight.exact && eight.bridge);
        assert_ne!(eight.class, WidthClass::Exact);
        assert!(eight.multipv > 1);
        let nine = plan_position(&p, 70, 9, Some(&stats7), 2_997_412);
        assert!(!nine.exact && !nine.bridge);
    }
}
