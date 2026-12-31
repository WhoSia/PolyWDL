//! The `sources` object of shard builds in the manifest and sidecar.

use polywdl::shard_select::SourceMode;
use polywdl::shard_source::SourceReport;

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
    let quarantined: Vec<String> = r
        .quarantined
        .iter()
        .map(|q| {
            format!(
                "{{\"root\": {}, \"shard_id\": \"{}\", \"reason\": \"{}\"}}",
                q.root,
                escape(&q.shard_id),
                escape(&q.reason)
            )
        })
        .collect();
    let s = &r.spot_check;
    let spot = format!(
        "{{\"passed\": {}, \"failed\": {}, \"incomplete\": {}, \"unaudited\": {}, \
         \"sampled\": {}, \"stratified\": {}, \"suspicious\": {}, \"mismatches\": {}, \
         \"inconclusive\": {}}}",
        s.passed,
        s.failed,
        s.incomplete,
        s.unaudited,
        s.sampled,
        s.stratified,
        s.suspicious,
        s.mismatches,
        s.inconclusive
    );
    let field = format!(
        "{{\n  \"sources\": {{\"mode\": \"{}\", \"engine_name\": \"{}\", \"engine_version\": \"{}\", \
         \"pinned_sf\": {}, \"lichess_cloud\": {}, \"pinned_extra_records\": {}, \
         \"priors_shadowed\": {}, \"priors_below_threshold\": {}, \"unverified_submissions\": {}, \
         \"spot_check\": {spot}, \"quarantined\": [{}]}},\n",
        mode.name(),
        escape(&r.engine.0),
        escape(&r.engine.1),
        r.pinned_positions,
        r.lichess_prior_positions,
        r.pinned_extra_records,
        r.priors_shadowed,
        r.priors_below_threshold,
        r.unverified_submissions,
        quarantined.join(", ")
    );
    json.replacen("{\n", &field, 1)
}
