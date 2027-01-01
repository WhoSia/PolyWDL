//! `book-inspect`: the book entries for one position, with probabilities and legality.

use std::fs;

use polywdl::fen::Fen;
use polywdl::movegen::Position;
use polywdl::polyglot::{move_to_uci, Entry};

use crate::cli_book::load_book;

/// One book entry for the position.
pub struct Row {
    pub uci: String,
    pub weight: u32,
    pub probability: f64,
    pub legal: bool,
}

/// The entries stored under the position's key.
pub struct Inspection {
    pub key: u64,
    pub total_weight: u32,
    pub rows: Vec<Row>,
}

/// Collect the entries for `pos`; `legal` is false when the book move is not a legal move here.
pub fn inspect(entries: &[Entry], pos: &Position) -> Inspection {
    let key = pos.zobrist();
    let mine: Vec<&Entry> = entries.iter().filter(|e| e.key == key).collect();
    let total: u32 = mine.iter().map(|e| e.weight as u32).sum();
    let legal = pos.legal_moves();
    let rows = mine
        .iter()
        .map(|e| Row {
            uci: move_to_uci(e.mv),
            weight: e.weight as u32,
            probability: if total == 0 {
                0.0
            } else {
                e.weight as f64 / total as f64
            },
            legal: legal.iter().any(|m| pos.encode_polyglot(*m) == e.mv),
        })
        .collect();
    Inspection {
        key,
        total_weight: total,
        rows,
    }
}

/// JSON with schema `polywdl.bookinspect.v1`.
pub fn inspect_json(ins: &Inspection) -> String {
    let rows: Vec<String> = ins
        .rows
        .iter()
        .map(|r| {
            format!(
                "{{\"move\":\"{}\",\"weight\":{},\"probability\":{:.6},\"legal\":{}}}",
                r.uci, r.weight, r.probability, r.legal
            )
        })
        .collect();
    format!(
        "{{\"schema\":\"polywdl.bookinspect.v1\",\"key\":\"0x{:016x}\",\"total_weight\":{},\"entries\":[{}]}}\n",
        ins.key,
        ins.total_weight,
        rows.join(",")
    )
}

/// `polywdl book-inspect <BOOK.bin> --fen <FEN> [--json <OUT.json>]`
pub fn cmd_book_inspect(args: &[String]) -> Result<(), String> {
    let (mut book, mut fen, mut json) = (None, None, None);
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--fen" => fen = Some(crate::next_arg(args, &mut i)?.to_string()),
            "--json" => json = Some(crate::next_arg(args, &mut i)?.to_string()),
            other if other.starts_with('-') => return Err(format!("unknown argument '{other}'")),
            other => book = Some(other.to_string()),
        }
        i += 1;
    }
    let book = book.ok_or("book-inspect needs <BOOK.bin>")?;
    let fen = fen.ok_or("book-inspect needs --fen '<FEN>'")?;
    let pos = Position::from_fen(&Fen::parse(&fen)?);
    let ins = inspect(&load_book(&book)?, &pos);
    println!("key: 0x{:016x}", ins.key);
    if ins.rows.is_empty() {
        println!("not in book");
    } else {
        println!("total_weight: {}", ins.total_weight);
        for r in &ins.rows {
            println!(
                "{}  weight={}  p={:.4}  legal={}",
                r.uci,
                r.weight,
                r.probability,
                if r.legal { "yes" } else { "no" }
            );
        }
    }
    if let Some(path) = json {
        fs::write(&path, inspect_json(&ins)).map_err(|e| format!("{path}: {e}"))?;
        println!("json: {path}");
    }
    Ok(())
}
