//! Verified submissions of one grid root, checked again before use.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use crate::json::Json;
use crate::json_fields::{int, object, text};
use crate::sha256::sha256_hex;
use crate::shard_ban::handle;
use crate::shard_manifest::{read, Grid};
use crate::shard_record::Record;

impl Grid {
    /// The records of one receipt's submission; any mismatch is an error.
    pub fn verified(&self, receipt: &Path) -> Result<(PathBuf, Vec<Record>), String> {
        let r = object(&read(receipt)?)?;
        let id = text(&r, "shard_id")?;
        let name = text(&r, "submission")?;
        if !self.tasks.contains_key(id) {
            return Err("receipt for unknown shard".to_string());
        }
        if receipt.file_stem().is_none_or(|s| s != id)
            || !name.starts_with(&format!("{id}."))
            || name.contains(['/', '\\'])
            || r.get("strict_engine") != Some(&Json::Bool(true))
            || text(&r, "manifest_sha256")? != self.manifest_sha256
        {
            return Err(format!("{id}: receipt is stale or malformed"));
        }
        let path = self.root.join("grid/submissions").join(name);
        if sha256_hex(read(&path)?.as_bytes()) != text(&r, "sha256")? {
            return Err(format!("{id}: file changed after verification"));
        }
        let records = self.submission(id, name)?;
        if int(&r, "records")? != records.len() as i64 {
            return Err(format!("{id}: submission is incomplete"));
        }
        Ok((path, records))
    }

    /// A complete submission of the shard, with or without a receipt.
    pub fn submission(&self, id: &str, name: &str) -> Result<Vec<Record>, String> {
        if !name.starts_with(&format!("{id}.")) || name.contains(['/', '\\']) {
            return Err(format!("{id}: bad submission name"));
        }
        let open = self.tasks_of(id)?;
        let body = read(&self.root.join("grid/submissions").join(name))?;
        let mut records = Vec::new();
        let mut seen = HashSet::new();
        for (number, line) in body.lines().enumerate() {
            let fail = |e: String| format!("{name} line {}: {e}", number + 1);
            let record = Record::parse(line).map_err(fail)?;
            self.check(&record, id).map_err(fail)?;
            if text(&record.object, "contributor").ok() != Some(handle(name)) {
                return Err(fail("contributor differs from the file name".to_string()));
            }
            let task = open.get(&format!("{:016x}", record.key));
            let fen = task.and_then(|t| text(t, "fen").ok());
            if fen != Some(record.fen.as_str()) || !seen.insert(record.key) {
                return Err(fail("not a task of this shard, or duplicated".to_string()));
            }
            records.push(record);
        }
        if records.len() != open.len() {
            return Err(format!("{id}: submission is incomplete"));
        }
        Ok(records)
    }

    pub(crate) fn check(&self, r: &Record, shard_id: &str) -> Result<(), String> {
        let o = &r.object;
        if !r.pinned || text(o, "shard_id")? != shard_id {
            return Err("not a pinned_sf record of this shard".to_string());
        }
        if (text(o, "engine_name")?, text(o, "engine_version")?)
            != (self.engine.0.as_str(), self.engine.1.as_str())
            || !self
                .accepted
                .iter()
                .any(|h| Some(h.as_str()) == text(o, "engine_sha256").ok())
        {
            return Err("engine differs from the manifest pin".to_string());
        }
        int(o, "hash_mb")?;
        int(o, "threads")?;
        text(o, "contributor")?;
        let need = (int(&self.params, "multipv")? as usize).min(r.legal);
        if r.depth < int(&self.params, "depth")? || r.pvs.len() < need {
            return Err("depth or line count below the shard parameters".to_string());
        }
        Ok(())
    }
}
