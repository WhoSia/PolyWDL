//! `grid-audit`: preflight of grid roots, then book yield and determinism.

use std::path::Path;

use polywdl::build::BuildConfig;
use polywdl::shard_audit::{audit_roots, check_book, duplicates, RootAudit};
use polywdl::shard_source::SourceReport;

use crate::cli_shards::ShardArgs;

/// `--book` plus the shard flags and the build tuning flags.
fn options(args: &[String]) -> Result<(ShardArgs, BuildConfig, Option<String>), String> {
    let (mut shards, mut cfg, mut book) = (ShardArgs::default(), BuildConfig::default(), None);
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--book" => book = Some(crate::next_arg(args, &mut i)?.to_string()),
            flag if crate::parse_build_flag(&mut cfg, args, &mut i, flag)? => {}
            flag if shards.flag(args, &mut i, flag)? => {}
            other => return Err(format!("unknown argument '{other}'")),
        }
        i += 1;
    }
    Ok((shards, cfg, book))
}
