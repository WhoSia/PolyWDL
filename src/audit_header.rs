//! The audit plan of a shard and the contributor's commitment.

use std::path::{Path, PathBuf};

use crate::audit_sample::AuditParams;
use crate::json_fields::{int, object, text};
use crate::sha256::sha256_hex;
use crate::shard_manifest::{read, Grid};

pub struct Header {
    pub shard_id: String,
    /// File name in `grid/submissions/`.
    pub submission: String,
    pub submission_sha256: String,
    pub params: AuditParams,
}

pub fn header_path(root: &Path, shard_id: &str) -> PathBuf {
    root.join(format!("grid/spot_checks/{shard_id}.json"))
}

impl Header {
    pub fn read(path: &Path) -> Result<Header, String> {
        let m = object(&read(path)?)?;
        let params = AuditParams {
            seed: text(&m, "seed")?.to_string(),
            epsilon_permille: int(&m, "epsilon_permille")?,
            gap_cp: int(&m, "gap_cp")?,
            blunder_cp: int(&m, "blunder_cp")?,
        };
        params.validate()?;
        let safe = |c: char| c.is_ascii_alphanumeric() || c == '.' || c == '-';
        if !text(&m, "submission")?.chars().all(safe) {
            return Err("bad submission name".to_string());
        }
        Ok(Header {
            shard_id: text(&m, "shard_id")?.to_string(),
            submission: text(&m, "submission")?.to_string(),
            submission_sha256: text(&m, "submission_sha256")?.to_string(),
            params,
        })
    }

    /// Only call with validated names: no field is escaped.
    pub fn to_json(&self) -> String {
        format!(
            "{{\"shard_id\": \"{}\", \"submission\": \"{}\", \"submission_sha256\": \"{}\",\n \
             \"seed\": \"{}\", \"epsilon_permille\": {}, \"gap_cp\": {}, \"blunder_cp\": {}}}\n",
            self.shard_id,
            self.submission,
            self.submission_sha256,
            self.params.seed,
            self.params.epsilon_permille,
            self.params.gap_cp,
            self.params.blunder_cp
        )
    }
}

/// `commitment = SHA-256(nonce "\n" submission bytes)`. Errors unless the
/// revealed nonce and the submission open the committed value.
pub fn commitment(grid: &Grid, submission: &str) -> Result<String, String> {
    let stem = submission
        .strip_suffix(".jsonl")
        .ok_or("bad submission name")?;
    let commit_path = grid.root.join(format!("grid/commits/{stem}.json"));
    let committed = object(&read(&commit_path)?)?;
    let nonce = read(&grid.root.join(format!("grid/reveals/{stem}.nonce")))?;
    let nonce = nonce.trim();
    if nonce.len() < 32 {
        return Err("nonce is shorter than 32 characters".to_string());
    }
    let body = read(&grid.root.join("grid/submissions").join(submission))?;
    let opened = sha256_hex(format!("{nonce}\n{body}").as_bytes());
    if text(&committed, "commitment")? != opened {
        return Err("submission does not open the commitment".to_string());
    }
    Ok(opened)
}
