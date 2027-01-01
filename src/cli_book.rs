//! `book-diff` and `book-report`: compare books and audit a book's evaluation data.

use std::fs;

use polywdl::book::read_book_bytes;
use polywdl::book_diff::{diff, diff_json, summary_line};
use polywdl::polyglot::Entry;

/// Read a `.bin` book, naming the file in any error.
pub(crate) fn load_book(path: &str) -> Result<Vec<Entry>, String> {
    let data = fs::read(path).map_err(|e| format!("{path}: {e}"))?;
    read_book_bytes(&data).map_err(|e| format!("{path}: {e}"))
}

/// `polywdl book-diff <OLD.bin> <NEW.bin> [--json <OUT.json>]`
pub fn cmd_book_diff(args: &[String]) -> Result<(), String> {
    let (mut books, mut json) = (Vec::new(), None);
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--json" => json = Some(crate::next_arg(args, &mut i)?.to_string()),
            other if other.starts_with('-') => return Err(format!("unknown argument '{other}'")),
            other => books.push(other.to_string()),
        }
        i += 1;
    }
    let [old, new] = books.as_slice() else {
        return Err("book-diff needs <OLD.bin> <NEW.bin>".to_string());
    };
    let d = diff(&load_book(old)?, &load_book(new)?);
    println!("{old} -> {new}");
    println!("{}", summary_line(&d));
    if let Some(path) = json {
        fs::write(&path, diff_json(&d)).map_err(|e| format!("{path}: {e}"))?;
        println!("json: {path}");
    }
    Ok(())
}
