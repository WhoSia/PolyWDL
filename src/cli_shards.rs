//! `build-book --shards` flags and the source counts in manifest and sidecar.

use std::fs;
use std::path::PathBuf;

use polywdl::shard_select::SourceMode;
use polywdl::shard_source::{load, ShardInput, SourceReport};

#[derive(Default)]
pub struct ShardArgs {
    roots: Vec<PathBuf>,
    mode: Option<SourceMode>,
    selected_out: Option<String>,
}

impl ShardArgs {
    /// `false` if `flag` is not a shard flag.
    pub fn flag(&mut self, args: &[String], i: &mut usize, flag: &str) -> Result<bool, String> {
        match flag {
            "--shards" => self.roots.push(crate::next_arg(args, i)?.into()),
            "--source-mode" => self.mode = Some(SourceMode::parse(crate::next_arg(args, i)?)?),
            "--selected-out" => self.selected_out = Some(crate::next_arg(args, i)?.to_string()),
            _ => return Ok(false),
        }
        Ok(true)
    }

    /// `None` when building from plain JSONL.
    pub fn load(&self, input: Option<&str>) -> Result<Option<(ShardInput, SourceMode)>, String> {
        if self.roots.is_empty() {
            if self.mode.is_some() || self.selected_out.is_some() {
                return Err("--source-mode and --selected-out need --shards".to_string());
            }
            return Ok(None);
        }
        if input.is_some() {
            return Err("give either an input JSONL or --shards".to_string());
        }
        let mode = self.mode.unwrap_or(SourceMode::PinnedOnly);
        let shards = load(&self.roots, mode)?;
        if let Some(path) = &self.selected_out {
            fs::write(path, &shards.selected).map_err(|e| format!("{path}: {e}"))?;
        }
        Ok(Some((shards, mode)))
    }
}

fn escape(s: &str) -> String {
    s.chars()
        .filter(|c| !c.is_control())
        .flat_map(|c| {
            (c == '"' || c == '\\')
                .then_some('\\')
                .into_iter()
                .chain([c])
        })
        .collect()
}

/// Add a `sources` object to a manifest or sidecar document.
pub fn with_sources(json: String, sources: Option<&(SourceReport, SourceMode)>) -> String {
    let Some((r, mode)) = sources else {
        return json;
    };
    let field = format!(
        "{{\n  \"sources\": {{\"mode\": \"{}\", \"engine_name\": \"{}\", \"engine_version\": \"{}\", \
         \"pinned_sf\": {}, \"lichess_cloud\": {}, \"pinned_extra_records\": {}, \
         \"priors_shadowed\": {}, \"priors_below_threshold\": {}, \"unverified_submissions\": {}}},\n",
        mode.name(),
        escape(&r.engine.0),
        escape(&r.engine.1),
        r.pinned_positions,
        r.lichess_prior_positions,
        r.pinned_extra_records,
        r.priors_shadowed,
        r.priors_below_threshold,
        r.unverified_submissions
    );
    json.replacen("{\n", &field, 1)
}
