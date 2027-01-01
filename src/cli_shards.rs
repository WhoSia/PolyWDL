//! `build-book --shards` flags.

use std::fs;
use std::path::PathBuf;

use polywdl::shard_ban::Policy;
use polywdl::shard_select::SourceMode;
use polywdl::shard_source::{load_audit, load_policy, ShardInput};

#[derive(Default)]
pub struct ShardArgs {
    roots: Vec<PathBuf>,
    mode: Option<SourceMode>,
    selected_out: Option<String>,
    policy: Policy,
}

impl ShardArgs {
    /// `false` if `flag` is not a shard flag.
    pub fn flag(&mut self, args: &[String], i: &mut usize, flag: &str) -> Result<bool, String> {
        match flag {
            "--shards" => self.roots.push(crate::next_arg(args, i)?.into()),
            "--source-mode" => self.mode = Some(SourceMode::parse(crate::next_arg(args, i)?)?),
            "--selected-out" => self.selected_out = Some(crate::next_arg(args, i)?.to_string()),
            "--require-spot-check" => self.policy.require_spot_check = true,
            "--quarantine-contributor" => self.policy.quarantine_contributor = true,
            _ => return Ok(false),
        }
        Ok(true)
    }

    /// Roots given with `--shards`, in command line order.
    pub fn roots(&self) -> &[PathBuf] {
        &self.roots
    }

    /// `None` when building from plain JSONL.
    pub fn load(&self, input: Option<&str>) -> Result<Option<(ShardInput, SourceMode)>, String> {
        self.load_with(input, false)
    }

    /// Like `load`, but an empty selection is returned, not an error.
    pub fn load_audit(&self) -> Result<Option<(ShardInput, SourceMode)>, String> {
        self.load_with(None, true)
    }

    fn load_with(
        &self,
        input: Option<&str>,
        allow_empty: bool,
    ) -> Result<Option<(ShardInput, SourceMode)>, String> {
        if self.roots.is_empty() {
            if self.mode.is_some()
                || self.selected_out.is_some()
                || self.policy != Policy::default()
            {
                return Err(
                    "--source-mode, --selected-out and shard policy flags need --shards"
                        .to_string(),
                );
            }
            return Ok(None);
        }
        if input.is_some() {
            return Err("give either an input JSONL or --shards".to_string());
        }
        let mode = self.mode.unwrap_or(SourceMode::PinnedOnly);
        let shards = if allow_empty {
            load_audit(&self.roots, mode, self.policy)?
        } else {
            load_policy(&self.roots, mode, self.policy)?
        };
        for q in &shards.report.quarantined {
            eprintln!("quarantined (root {}): {}", q.root, q.reason);
        }
        if let Some(path) = &self.selected_out {
            fs::write(path, &shards.selected).map_err(|e| format!("{path}: {e}"))?;
        }
        Ok(Some((shards, mode)))
    }
}
