#![forbid(unsafe_code)]

use noesis_core::{LinkStatus, VaultBuildOutput};
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ParityError {
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    #[error("json error: {0}")]
    Json(#[from] serde_json::Error),
}

#[derive(Debug, Deserialize)]
struct RefEntry {
    title: Option<String>,
    #[serde(default)]
    links: Vec<String>,
    #[serde(default)]
    tags: Vec<String>,
}

#[derive(Debug)]
pub struct ParitySummary {
    pub ref_pages: usize,
    pub rust_pages: usize,
    pub missing_in_rust: Vec<String>,
    pub extra_in_rust: Vec<String>,
    pub title_mismatches: Vec<(String, String, String)>,
    pub ref_broken_links: usize,
    pub rust_broken_links: usize,
    pub rust_missing_headings: usize,
    pub rust_resolved_links: usize,
}

pub fn run_parity_diff(
    vault: &VaultBuildOutput,
    ref_content_index: &Path,
) -> Result<ParitySummary, ParityError> {
    let raw = fs::read_to_string(ref_content_index)?;
    let ref_map: BTreeMap<String, RefEntry> = serde_json::from_str(&raw)?;
    let rust_map: BTreeMap<&str, &noesis_core::ParsedNote> =
        vault.notes.iter().map(|n| (n.slug.as_str(), n)).collect();

    let ref_keys: BTreeSet<&str> = ref_map.keys().map(String::as_str).collect();
    let rust_keys: BTreeSet<&str> = rust_map.keys().copied().collect();

    let missing_in_rust: Vec<String> = ref_keys
        .difference(&rust_keys)
        .map(|s| (*s).to_owned())
        .collect();
    let extra_in_rust: Vec<String> = rust_keys
        .difference(&ref_keys)
        .map(|s| (*s).to_owned())
        .collect();

    let mut title_mismatches = Vec::new();
    for (slug, ref_entry) in &ref_map {
        if let Some(note) = rust_map.get(slug.as_str())
            && let Some(rt) = &ref_entry.title
            && rt != &note.title
        {
            title_mismatches.push((slug.clone(), rt.clone(), note.title.clone()));
        }
    }

    let ref_simple: BTreeSet<String> = ref_map
        .keys()
        .map(|k| noesis_core::simplify_slug(k))
        .collect();
    let mut ref_broken_links = 0usize;
    for entry in ref_map.values() {
        for l in &entry.links {
            if !ref_simple.contains(l) {
                ref_broken_links += 1;
            }
        }
        let _ = entry.tags.len();
    }

    let mut rust_broken_links = 0usize;
    let mut rust_missing_headings = 0usize;
    let mut rust_resolved_links = 0usize;
    for note in &vault.notes {
        for link in &note.outgoing_links {
            match link.status {
                LinkStatus::Broken => rust_broken_links += 1,
                LinkStatus::HeadingMissing => rust_missing_headings += 1,
                LinkStatus::Resolved
                | LinkStatus::MediaResolved
                | LinkStatus::AmbiguousTieBroken => rust_resolved_links += 1,
                LinkStatus::Forbidden => {}
            }
        }
    }

    Ok(ParitySummary {
        ref_pages: ref_map.len(),
        rust_pages: vault.notes.len(),
        missing_in_rust,
        extra_in_rust,
        title_mismatches,
        ref_broken_links,
        rust_broken_links,
        rust_missing_headings,
        rust_resolved_links,
    })
}
