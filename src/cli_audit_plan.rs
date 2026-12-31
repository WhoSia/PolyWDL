//! `spot-check plan`: record the seed and write the positions to redo.

use std::fs::{self, OpenOptions};
use std::io::Write;

use polywdl::audit_check::draw;
use polywdl::audit_header::{header_path, Header};
use polywdl::audit_sample::AuditParams;
use polywdl::sha256::sha256_hex;
use polywdl::shard_manifest::{read, Grid};

pub fn plan(grid: &Grid, shard: &str, name: &str, p: AuditParams, out: &str) -> Result<(), String> {
    p.validate()?;
    let safe = |c: char| c.is_ascii_alphanumeric() || c == '.' || c == '-';
    if out.is_empty() || name.is_empty() || !name.chars().all(safe) {
        return Err("plan needs --submission <file name> and -o".to_string());
    }
    let body = read(&grid.root.join("grid/submissions").join(name))?;
    let header = Header {
        shard_id: shard.to_string(),
        submission: name.to_string(),
        submission_sha256: sha256_hex(body.as_bytes()),
        params: p,
    };
    let (records, sample) = draw(grid, &header)?;
    let keys = sample.keys();
    let plies = grid.plies(shard)?;
    let tasks: String = records
        .iter()
        .filter(|r| keys.contains(&r.key))
        .map(|r| {
            format!(
                "{{\"key\":\"{:016x}\",\"fen\":\"{}\",\"ply\":{}}}\n",
                r.key, r.fen, plies[&r.key]
            )
        })
        .collect();
    // One plan per shard: a second seed cannot be tried after the first.
    let path = header_path(&grid.root, shard);
    fs::create_dir_all(path.parent().ok_or("bad root")?).map_err(|e| e.to_string())?;
    OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)
        .and_then(|mut f| f.write_all(header.to_json().as_bytes()))
        .map_err(|e| format!("{}: {e}", path.display()))?;
    fs::write(out, tasks).map_err(|e| format!("{out}: {e}"))?;
    println!(
        "{shard}: positions={} sampled={} stratified={} suspicious={}",
        records.len(),
        keys.len(),
        sample.stratified.len(),
        sample.suspicious.len()
    );
    Ok(())
}
