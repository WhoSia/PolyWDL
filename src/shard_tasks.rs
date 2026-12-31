//! The task lines of a shard.

use std::collections::BTreeMap;

use crate::json_fields::{int, object, text, Object};
use crate::sha256::sha256_hex;
use crate::shard_manifest::{read, Grid};

impl Grid {
    /// Task lines of one shard, checked against the manifest hash.
    pub(crate) fn tasks_of(&self, id: &str) -> Result<BTreeMap<String, Object>, String> {
        let (file, task_hash) = self.tasks.get(id).ok_or("unknown shard")?;
        let task_text = read(&self.root.join("tasks/shards").join(file))?;
        if sha256_hex(task_text.as_bytes()) != *task_hash {
            return Err(format!("{id}: file changed after verification"));
        }
        let mut open = BTreeMap::new();
        for line in task_text.lines() {
            let task = object(line)?;
            open.insert(text(&task, "key")?.to_string(), task);
        }
        Ok(open)
    }

    /// Ply of each task position; 0 where the task does not say.
    pub fn plies(&self, id: &str) -> Result<BTreeMap<u64, i64>, String> {
        let mut out = BTreeMap::new();
        for (key, task) in self.tasks_of(id)? {
            let key = u64::from_str_radix(&key, 16).map_err(|_| "bad task key")?;
            out.insert(key, int(&task, "ply").unwrap_or(0));
        }
        Ok(out)
    }
}
