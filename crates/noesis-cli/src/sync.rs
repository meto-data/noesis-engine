#![forbid(unsafe_code)]

use crate::config::ResolvedProfile;
use crate::dates;
use crate::media;
use noesis_core::{
    LinkStatus, NoesisEngine, RawNoteInput, VaultBuildOutput, nfc, slugify_file_path,
};
use noesis_web::{SiteOutput, WebError, render_site};
use serde::{Deserialize, Serialize};
use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Instant, UNIX_EPOCH};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum BuildError {
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    #[error("web error: {0}")]
    Web(#[from] WebError),
    #[error("quiz error: {0}")]
    Quiz(#[from] noesis_quiz::QuizError),
    #[error("json error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("vault root does not exist: {0}")]
    MissingVault(PathBuf),
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
struct BuildCache {
    generated_files: BTreeSet<String>,
    media_stamps: BTreeMap<String, (u64, u64)>,
    source_stamps: BTreeMap<String, (u64, u64)>,
    #[serde(default)]
    output_hashes: BTreeMap<String, [u8; 32]>,
    #[serde(default)]
    config_hash: String,
    #[serde(default)]
    asset_fingerprint: String,
    #[serde(default)]
    static_stamps: BTreeMap<String, (u64, u64)>,
    #[serde(default)]
    quiz_stamps: BTreeMap<String, (u64, u64)>,
    #[serde(default)]
    image_dimensions: media::DimCache,
    #[serde(default)]
    media_files_synced: BTreeSet<String>,
    #[serde(default)]
    ledger_stamp: Option<(u64, u64)>,
    vault_hash: String,
    parsed_notes: u32,
    published_notes: u32,
    draft_notes: u32,
}

struct VaultEntry {
    rel: String,
    path: PathBuf,
    stamp: (u64, u64),
    is_md: bool,
}

struct StaticEntry {
    out_rel: String,
    path: PathBuf,
    stamp: (u64, u64),
}

struct VaultBuildStage {
    combined_hash: String,
    media_files: Vec<(String, PathBuf)>,
    raw_hashes: BTreeMap<String, String>,
    vault: VaultBuildOutput,
}

#[derive(Debug, Clone)]
pub struct VaultSnapshot {
    pub notes: Vec<RawNoteInput>,
    pub raw_hashes: BTreeMap<String, String>,
    pub media_files: Vec<(String, PathBuf)>,
    pub combined_hash: String,
}

#[derive(Debug, Clone)]
pub struct BuildReport {
    pub parsed_notes: u32,
    pub published_notes: u32,
    pub draft_notes: u32,
    pub html_pages: u32,
    pub folder_pages: u32,
    pub tag_pages: u32,
    pub redirects: u32,
    pub files_written: u32,
    pub media_synced: u32,
    pub static_synced: u32,
    pub pruned_files: u32,
    pub images_optimized: u32,
    pub orphans_skipped: u32,
    pub wavs_transcoded: u32,
    pub quizzes_rendered: u32,
    pub skipped_unchanged: bool,
    pub elapsed_ms: u128,
}

fn normalize_rel(rel_os: &Path) -> String {
    let raw = rel_os.to_string_lossy();
    let slash: Cow<'_, str> = if raw.contains('\\') {
        Cow::Owned(raw.replace('\\', "/"))
    } else {
        raw
    };
    nfc(&slash)
}

fn stamp_from_meta(meta: &fs::Metadata) -> (u64, u64) {
    let mtime = meta
        .modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map_or(0, |d| d.as_secs());
    (meta.len(), mtime)
}

fn file_stamp(path: &Path) -> Option<(u64, u64)> {
    let meta = fs::metadata(path).ok()?;
    Some(stamp_from_meta(&meta))
}

fn is_ignored(rel: &str, name: &str, profile: &ResolvedProfile) -> bool {
    if profile.ignore_names.iter().any(|n| n == name) {
        return true;
    }
    if profile
        .ignore_name_prefixes
        .iter()
        .any(|p| name.starts_with(p))
    {
        return true;
    }
    profile.ignore_paths.iter().any(|p| {
        rel == p
            || rel
                .strip_prefix(p.as_str())
                .is_some_and(|rest| rest.starts_with('/'))
    })
}

fn walk_entries(
    root: &Path,
    dir: &Path,
    profile: &ResolvedProfile,
    out: &mut Vec<VaultEntry>,
) -> Result<(), BuildError> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let file_type = entry.file_type()?;
        if file_type.is_symlink() {
            continue;
        }
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        let Ok(rel_os) = path.strip_prefix(root) else {
            continue;
        };
        let rel = normalize_rel(rel_os);
        if is_ignored(&rel, &name, profile) {
            continue;
        }
        if file_type.is_dir() {
            walk_entries(root, &path, profile, out)?;
        } else if file_type.is_file() && !media::is_junk_filename(&name) {
            let stamp = entry
                .metadata()
                .map(|m| stamp_from_meta(&m))
                .unwrap_or((0, 0));
            let is_md = path
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("md"));
            out.push(VaultEntry {
                rel,
                path,
                stamp,
                is_md,
            });
        }
    }
    Ok(())
}

fn scan_entries(profile: &ResolvedProfile) -> Result<Vec<VaultEntry>, BuildError> {
    if !profile.vault_root.exists() {
        return Err(BuildError::MissingVault(profile.vault_root.clone()));
    }
    let mut entries = Vec::new();
    walk_entries(
        &profile.vault_root,
        &profile.vault_root,
        profile,
        &mut entries,
    )?;
    Ok(entries)
}

fn read_note_entry(entry: &VaultEntry) -> Option<RawNoteInput> {
    match fs::read_to_string(&entry.path) {
        Ok(markdown) => Some(RawNoteInput {
            vault_path: entry.rel.clone(),
            markdown,
        }),
        Err(err) => {
            eprintln!("warning: skipping unreadable note {}: {err}", entry.rel);
            None
        }
    }
}

fn with_bounded_pool<R: Send>(f: impl FnOnce(bool) -> R + Send) -> R {
    let threads = std::thread::available_parallelism().map_or(2, |n| n.get().clamp(2, 4));
    match rayon::ThreadPoolBuilder::new().num_threads(threads).build() {
        Ok(pool) => pool.install(|| f(true)),
        Err(_) => f(false),
    }
}

fn read_snapshot_inner(entries: Vec<VaultEntry>, parallel: bool) -> VaultSnapshot {
    let mut md_entries = Vec::new();
    let mut media_files = Vec::new();
    for entry in entries {
        if entry.is_md {
            md_entries.push(entry);
        } else {
            media_files.push((entry.rel, entry.path, entry.stamp.0));
        }
    }

    let mut notes: Vec<RawNoteInput> = if parallel && md_entries.len() > 16 {
        use rayon::prelude::*;
        md_entries.par_iter().filter_map(read_note_entry).collect()
    } else {
        md_entries.iter().filter_map(read_note_entry).collect()
    };

    notes.sort_by(|a, b| a.vault_path.cmp(&b.vault_path));
    media_files.sort_by(|a, b| a.0.cmp(&b.0));

    let mut hasher = blake3::Hasher::new();
    let mut raw_hashes = BTreeMap::new();
    for n in &notes {
        hasher.update(n.vault_path.as_bytes());
        hasher.update(b"\0");
        hasher.update(n.markdown.as_bytes());
        hasher.update(b"\0");
        raw_hashes.insert(
            n.vault_path.clone(),
            blake3::hash(n.markdown.as_bytes()).to_hex().to_string(),
        );
    }
    for (rel, _, len) in &media_files {
        hasher.update(rel.as_bytes());
        hasher.update(&len.to_le_bytes());
    }
    let combined_hash = hasher.finalize().to_hex().to_string();
    let media_files = media_files
        .into_iter()
        .map(|(rel, path, _)| (rel, path))
        .collect();
    VaultSnapshot {
        notes,
        raw_hashes,
        media_files,
        combined_hash,
    }
}

fn read_snapshot(entries: Vec<VaultEntry>) -> VaultSnapshot {
    with_bounded_pool(|parallel| read_snapshot_inner(entries, parallel))
}

pub fn scan_vault(profile: &ResolvedProfile) -> Result<VaultSnapshot, BuildError> {
    let entries = scan_entries(profile)?;
    Ok(read_snapshot(entries))
}

pub(crate) fn collect_referenced_media(vault: &VaultBuildOutput) -> BTreeMap<String, bool> {
    let mut referenced = BTreeMap::new();
    for note in &vault.notes {
        for link in &note.outgoing_links {
            if link.status == LinkStatus::MediaResolved
                && let Some(target_slug) = &link.target_slug
            {
                let clean = target_slug.trim_start_matches('/');
                if !clean.is_empty() {
                    let entry = referenced.entry(clean.to_owned()).or_insert(false);
                    if !link.is_embed {
                        *entry = true;
                    }
                }
            }
        }
        if let Some(audio) = &note.frontmatter.audio {
            let trimmed = audio.trim();
            if !trimmed.starts_with("http://") && !trimmed.starts_with("https://") {
                let clean = trimmed.trim_start_matches('/');
                if !clean.is_empty() {
                    let slug = slugify_file_path(clean, false);
                    if !slug.is_empty() {
                        referenced.entry(slug).or_insert(false);
                    }
                }
            }
        }
    }
    referenced
}

fn copy_if_changed_with_stamp(
    src: &Path,
    dest: &Path,
    rel_key: &str,
    stamp: (u64, u64),
    force: bool,
    cache: &mut BuildCache,
) -> Result<bool, BuildError> {
    if !force && cache.media_stamps.get(rel_key) == Some(&stamp) && dest.exists() {
        return Ok(false);
    }
    if let Some(parent) = dest.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::copy(src, dest)?;
    cache.media_stamps.insert(rel_key.to_owned(), stamp);
    Ok(true)
}

fn copy_if_changed(
    src: &Path,
    dest: &Path,
    rel_key: &str,
    cache: &mut BuildCache,
) -> Result<bool, BuildError> {
    let Some(stamp) = file_stamp(src) else {
        return Ok(false);
    };
    copy_if_changed_with_stamp(src, dest, rel_key, stamp, false, cache)
}

fn collect_static_entries(src_root: &Path) -> Result<Vec<StaticEntry>, BuildError> {
    if !src_root.exists() {
        return Ok(Vec::new());
    }
    let mut entries = Vec::new();
    let mut stack = vec![src_root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        for entry in fs::read_dir(&dir)? {
            let entry = entry?;
            let ft = entry.file_type()?;
            if ft.is_symlink() {
                continue;
            }
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().into_owned();
            if ft.is_dir() {
                stack.push(path);
            } else if ft.is_file() && !media::is_junk_filename(&name) {
                let Ok(rel) = path.strip_prefix(src_root) else {
                    continue;
                };
                let raw = rel.to_string_lossy();
                let rel_str: Cow<'_, str> = if raw.contains('\\') {
                    Cow::Owned(raw.replace('\\', "/"))
                } else {
                    raw
                };
                if matches!(
                    rel_str.as_ref(),
                    "style.css"
                        | "early.js"
                        | "app.js"
                        | "contentIndex.json"
                        | "searchIndex.json"
                        | "explorerTree.json"
                ) {
                    continue;
                }
                if let Ok(meta) = entry.metadata() {
                    entries.push(StaticEntry {
                        out_rel: format!("static/{rel_str}"),
                        path,
                        stamp: stamp_from_meta(&meta),
                    });
                }
            }
        }
    }
    entries.sort_by(|a, b| a.out_rel.cmp(&b.out_rel));
    Ok(entries)
}

fn static_module_key(out_rel: &str) -> &str {
    let mut parts = out_rel.split('/');
    let _ = parts.next();
    let module = parts.next().unwrap_or("");
    if parts.next().is_some() { module } else { "" }
}

fn is_filename_char(ch: char) -> bool {
    ch.is_ascii_alphanumeric() || matches!(ch, '_' | '-' | '.')
}

fn replace_exact_filename(text: &str, old_name: &str, new_name: &str) -> (String, bool) {
    if old_name.is_empty() || !text.contains(old_name) {
        return (String::new(), false);
    }
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    let mut changed = false;
    while let Some(pos) = rest.find(old_name) {
        let prefix = &rest[..pos];
        let after_pos = pos + old_name.len();
        let prev_ok = prefix
            .chars()
            .next_back()
            .is_none_or(|c| !is_filename_char(c));
        let next_ok = rest[after_pos..]
            .chars()
            .next()
            .is_none_or(|c| !is_filename_char(c));
        out.push_str(prefix);
        if prev_ok && next_ok {
            out.push_str(new_name);
            changed = true;
        } else {
            out.push_str(old_name);
        }
        rest = &rest[after_pos..];
    }
    out.push_str(rest);
    (out, changed)
}

fn has_ext_ci(path: &Path, target: &str) -> bool {
    path.extension()
        .is_some_and(|e| e.eq_ignore_ascii_case(target))
}

fn sync_static_modules(
    entries: &[StaticEntry],
    out_dir: &Path,
    media_cache_dir: &Path,
    transcode_wav: bool,
    force_static: bool,
    cache: &mut BuildCache,
    tracked: &mut BTreeSet<String>,
) -> Result<(u32, u32), BuildError> {
    let mut synced = 0u32;
    let mut wavs_transcoded = 0u32;
    let mut wav_renames: BTreeMap<String, Vec<(String, String)>> = BTreeMap::new();
    let mut non_wav_entries = Vec::new();

    for entry in entries {
        if transcode_wav
            && has_ext_ci(&entry.path, "wav")
            && let Some(ogg_cached) = media::transcode_wav_cached(
                &entry.out_rel,
                &entry.path,
                entry.stamp,
                media_cache_dir,
            )
        {
            let ogg_out_rel = media::replace_ext(&entry.out_rel, "ogg");
            let old_base = entry.out_rel.rsplit('/').next().unwrap_or(&entry.out_rel);
            let new_base = ogg_out_rel.rsplit('/').next().unwrap_or(&ogg_out_rel);
            let mod_key = static_module_key(&entry.out_rel).to_owned();
            wav_renames
                .entry(mod_key)
                .or_default()
                .push((old_base.to_owned(), new_base.to_owned()));
            tracked.insert(ogg_out_rel.clone());
            let dest = out_dir.join(&ogg_out_rel);
            if copy_if_changed_with_stamp(
                &ogg_cached,
                &dest,
                &ogg_out_rel,
                entry.stamp,
                force_static,
                cache,
            )? {
                synced += 1;
            }
            wavs_transcoded += 1;
            continue;
        }
        non_wav_entries.push(entry);
    }

    for entry in non_wav_entries {
        tracked.insert(entry.out_rel.clone());
        let dest = out_dir.join(&entry.out_rel);
        let mod_key = static_module_key(&entry.out_rel);
        let renames = wav_renames.get(mod_key);
        let is_rewrite_target = has_ext_ci(&entry.path, "html") || has_ext_ci(&entry.path, "js");

        if is_rewrite_target
            && let Some(pairs) = renames
            && !pairs.is_empty()
            && let Ok(raw) = fs::read_to_string(&entry.path)
        {
            let mut content = raw;
            let mut changed = false;
            for (old_base, new_base) in pairs {
                let (updated, did_replace) = replace_exact_filename(&content, old_base, new_base);
                if did_replace {
                    content = updated;
                    changed = true;
                }
            }
            if changed {
                let bytes = content.into_bytes();
                let needs_write =
                    force_static || fs::read(&dest).ok().as_deref() != Some(bytes.as_slice());
                if needs_write {
                    if let Some(parent) = dest.parent() {
                        fs::create_dir_all(parent)?;
                    }
                    fs::write(&dest, &bytes)?;
                    cache
                        .media_stamps
                        .insert(entry.out_rel.clone(), entry.stamp);
                    synced += 1;
                }
                continue;
            }
        }

        if copy_if_changed_with_stamp(
            &entry.path,
            &dest,
            &entry.out_rel,
            entry.stamp,
            force_static,
            cache,
        )? {
            synced += 1;
        }
    }

    Ok((synced, wavs_transcoded))
}

fn collect_quiz_stamps(
    quizzes_dir: Option<&Path>,
) -> Result<BTreeMap<String, (u64, u64)>, BuildError> {
    let mut stamps = BTreeMap::new();
    let Some(dir) = quizzes_dir else {
        return Ok(stamps);
    };
    if !dir.exists() {
        return Ok(stamps);
    }
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let ft = entry.file_type()?;
        if ft.is_symlink() || !ft.is_file() {
            continue;
        }
        let path = entry.path();
        if has_ext_ci(&path, "json")
            && let Ok(meta) = entry.metadata()
        {
            let name = entry.file_name().to_string_lossy().into_owned();
            stamps.insert(name, stamp_from_meta(&meta));
        }
    }
    Ok(stamps)
}

fn prune_empty_dirs(root: &Path, dir: &Path) {
    let Ok(rd) = fs::read_dir(dir) else {
        return;
    };
    for entry in rd.flatten() {
        let Ok(ft) = entry.file_type() else {
            continue;
        };
        if ft.is_symlink() || !ft.is_dir() {
            continue;
        }
        let path = entry.path();
        prune_empty_dirs(root, &path);
        if path != root {
            let _ = fs::remove_dir(&path);
        }
    }
}

fn sweep_junk_files(root: &Path, dir: &Path, tracked: &BTreeSet<String>) -> u32 {
    let mut removed = 0u32;
    let Ok(rd) = fs::read_dir(dir) else {
        return 0;
    };
    for entry in rd.flatten() {
        let Ok(ft) = entry.file_type() else {
            continue;
        };
        if ft.is_symlink() {
            continue;
        }
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        if ft.is_dir() {
            removed += sweep_junk_files(root, &path, tracked);
        } else if ft.is_file() && name != ".noesis-cache.json" && media::is_junk_filename(&name) {
            let rel = path
                .strip_prefix(root)
                .ok()
                .map(normalize_rel)
                .unwrap_or_default();
            if !tracked.contains(&rel) && fs::remove_file(&path).is_ok() {
                removed += 1;
            }
        }
    }
    removed
}

fn outputs_intact(output_dir: &Path, output_hashes: &BTreeMap<String, [u8; 32]>) -> bool {
    !output_hashes.is_empty()
        && output_hashes
            .keys()
            .all(|rel| output_dir.join(rel).is_file())
}

fn skipped_report(cache: &BuildCache, started: Instant) -> BuildReport {
    BuildReport {
        parsed_notes: cache.parsed_notes,
        published_notes: cache.published_notes,
        draft_notes: cache.draft_notes,
        html_pages: cache.published_notes,
        folder_pages: 0,
        tag_pages: 0,
        redirects: 0,
        files_written: 0,
        media_synced: 0,
        static_synced: 0,
        pruned_files: 0,
        images_optimized: 0,
        orphans_skipped: 0,
        wavs_transcoded: 0,
        quizzes_rendered: cache.quiz_stamps.len() as u32,
        skipped_unchanged: true,
        elapsed_ms: started.elapsed().as_millis(),
    }
}

fn write_cache_atomic(cache_path: &Path, cache: &BuildCache) -> Result<(), BuildError> {
    let tmp_cache = cache_path.with_file_name(".noesis-cache.json.tmp");
    fs::write(&tmp_cache, serde_json::to_vec(cache)?)?;
    fs::rename(&tmp_cache, cache_path)?;
    Ok(())
}

pub fn build_site(
    profile: &ResolvedProfile,
    skip_static_modules: bool,
    force: bool,
) -> Result<(BuildReport, Option<VaultBuildOutput>), BuildError> {
    let started = Instant::now();
    fs::create_dir_all(&profile.output_dir)?;
    let cache_path = profile.output_dir.join(".noesis-cache.json");
    let mut cache: BuildCache = fs::read_to_string(&cache_path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default();

    let current_asset_fp = noesis_web::templates::asset_fingerprint();
    let static_entries = if skip_static_modules {
        Vec::new()
    } else if let Some(static_dir) = &profile.static_modules_dir {
        collect_static_entries(static_dir)?
    } else {
        Vec::new()
    };
    let current_static_stamps: BTreeMap<String, (u64, u64)> = static_entries
        .iter()
        .map(|entry| (entry.out_rel.clone(), entry.stamp))
        .collect();
    let current_quiz_stamps = collect_quiz_stamps(profile.quizzes_dir.as_deref())?;
    let current_ledger_stamp = profile
        .dates_enabled
        .then(|| file_stamp(&profile.dates_ledger_path))
        .flatten();

    let entries = scan_entries(profile)?;
    let current_stamps: BTreeMap<String, (u64, u64)> =
        entries.iter().map(|e| (e.rel.clone(), e.stamp)).collect();
    let can_skip = !force
        && !cache.generated_files.is_empty()
        && cache.config_hash == profile.config_hash
        && cache.asset_fingerprint == current_asset_fp
        && cache.static_stamps == current_static_stamps
        && cache.quiz_stamps == current_quiz_stamps
        && cache.ledger_stamp == current_ledger_stamp
        && outputs_intact(&profile.output_dir, &cache.output_hashes);

    if can_skip && cache.source_stamps == current_stamps {
        return Ok((skipped_report(&cache, started), None));
    }

    let expected_vault_hash = can_skip.then_some(cache.vault_hash.as_str());
    let stage = with_bounded_pool(|parallel| -> Option<VaultBuildStage> {
        let snapshot = read_snapshot_inner(entries, parallel);
        if expected_vault_hash == Some(snapshot.combined_hash.as_str()) {
            return None;
        }
        let media_paths: Vec<String> = snapshot
            .media_files
            .iter()
            .map(|(r, _)| r.clone())
            .collect();
        let vault = NoesisEngine::build_vault(snapshot.notes, media_paths, &profile.vault_config);
        Some(VaultBuildStage {
            combined_hash: snapshot.combined_hash,
            media_files: snapshot.media_files,
            raw_hashes: snapshot.raw_hashes,
            vault,
        })
    });

    let Some(VaultBuildStage {
        combined_hash,
        media_files,
        raw_hashes,
        mut vault,
    }) = stage
    else {
        cache.source_stamps = current_stamps;
        write_cache_atomic(&cache_path, &cache)?;
        return Ok((skipped_report(&cache, started), None));
    };

    if profile.dates_enabled {
        dates::apply_dates(
            &mut vault,
            &profile.vault_root,
            &raw_hashes,
            &profile.dates_ledger_path,
        )?;
    }

    let referenced_media = collect_referenced_media(&vault);
    let prune_orphans = profile.media.orphan_media.eq_ignore_ascii_case("prune");
    let mut selected_media = Vec::new();
    let mut orphans_skipped = 0u32;
    let mut image_items = Vec::new();

    for (rel, src_path) in media_files {
        let out_rel = slugify_file_path(&rel, false);
        if out_rel.is_empty() {
            continue;
        }
        let ref_entry = referenced_media.get(&out_rel).copied();
        if prune_orphans && ref_entry.is_none() {
            orphans_skipped += 1;
            continue;
        }
        let stamp = current_stamps
            .get(&rel)
            .copied()
            .or_else(|| file_stamp(&src_path))
            .unwrap_or((0, 0));
        if media::is_image_ext(&out_rel) {
            let is_direct_raw = ref_entry.unwrap_or(false);
            image_items.push((out_rel.clone(), src_path.clone(), stamp, is_direct_raw));
        }
        selected_media.push((rel, src_path, out_rel, stamp));
    }

    let media_cache_dir = profile.media.resolved_cache_dir(&profile.output_dir);
    let media::PreparedImagesOutput {
        image_assets,
        generated_outputs: generated_webps,
        keep_originals: keep_original_slugs,
        newly_encoded: images_optimized,
    } = media::prepare_images(
        &image_items,
        &mut cache.image_dimensions,
        &media_cache_dir,
        &profile.media,
    );

    let mut site_cfg = profile.site_config.clone();
    site_cfg.build_id = combined_hash.chars().take(12).collect();
    site_cfg.image_assets = image_assets;
    if let Some(qdir) = &profile.quizzes_dir
        && qdir.exists()
    {
        site_cfg.quiz_modules = noesis_quiz::load_quiz_modules_dir(qdir)?;
    }
    let quizzes_rendered = site_cfg.quiz_modules.len() as u32;
    let site_output: SiteOutput = with_bounded_pool(|_| render_site(&vault, &site_cfg))?;

    let mut files_written = 0u32;
    let mut new_output_hashes = BTreeMap::new();
    for (rel, content) in &site_output.files {
        let hash = *blake3::hash(content).as_bytes();
        let dest = profile.output_dir.join(rel);
        let unchanged = !force && cache.output_hashes.get(rel) == Some(&hash) && dest.is_file();
        if !unchanged {
            if let Some(parent) = dest.parent() {
                fs::create_dir_all(parent)?;
            }
            fs::write(&dest, content)?;
            files_written += 1;
        }
        new_output_hashes.insert(rel.clone(), hash);
    }

    let mut tracked: BTreeSet<String> = site_output.files.keys().cloned().collect();
    let mut synced_media_set = BTreeSet::new();
    let mut media_synced = 0u32;
    let keep_set: BTreeSet<&str> = keep_original_slugs.iter().map(String::as_str).collect();

    for (webp_slug, cached_path) in &generated_webps {
        tracked.insert(webp_slug.clone());
        synced_media_set.insert(webp_slug.clone());
        let dest = profile.output_dir.join(webp_slug);
        if copy_if_changed(cached_path, &dest, webp_slug, &mut cache)? {
            media_synced += 1;
        }
    }

    for (_rel, src_path, out_rel, stamp) in &selected_media {
        if media::is_image_ext(out_rel) && !keep_set.contains(out_rel.as_str()) {
            continue;
        }
        tracked.insert(out_rel.clone());
        synced_media_set.insert(out_rel.clone());
        let dest = profile.output_dir.join(out_rel);
        if copy_if_changed_with_stamp(src_path, &dest, out_rel, *stamp, false, &mut cache)? {
            media_synced += 1;
        }
    }

    let force_static = force || cache.config_hash != profile.config_hash;
    let (static_synced, wavs_transcoded) = sync_static_modules(
        &static_entries,
        &profile.output_dir,
        &media_cache_dir,
        profile.media.transcode_wav,
        force_static,
        &mut cache,
        &mut tracked,
    )?;

    let mut pruned_files = 0u32;
    for old_rel in cache
        .generated_files
        .iter()
        .chain(cache.static_stamps.keys())
    {
        if !tracked.contains(old_rel) {
            let old_path = profile.output_dir.join(old_rel);
            if old_path.is_file() && fs::remove_file(&old_path).is_ok() {
                pruned_files += 1;
            }
            cache.media_stamps.remove(old_rel);
        }
    }
    pruned_files += sweep_junk_files(&profile.output_dir, &profile.output_dir, &tracked);
    let static_out_dir = profile.output_dir.join("static");
    if static_out_dir.is_dir() {
        prune_empty_dirs(&static_out_dir, &static_out_dir);
    }

    cache.generated_files = tracked;
    cache.media_files_synced = synced_media_set;
    cache.source_stamps = current_stamps;
    cache.output_hashes = new_output_hashes;
    cache.config_hash = profile.config_hash.clone();
    cache.asset_fingerprint = current_asset_fp.to_owned();
    cache.static_stamps = current_static_stamps;
    cache.quiz_stamps = current_quiz_stamps;
    cache.ledger_stamp = profile
        .dates_enabled
        .then(|| file_stamp(&profile.dates_ledger_path))
        .flatten();
    cache.vault_hash = combined_hash;
    cache.parsed_notes = vault.parsed_count;
    cache.published_notes = vault.notes.len() as u32;
    cache.draft_notes = vault.draft_count;
    write_cache_atomic(&cache_path, &cache)?;

    let report = BuildReport {
        parsed_notes: vault.parsed_count,
        published_notes: vault.notes.len() as u32,
        draft_notes: vault.draft_count,
        html_pages: site_output.page_count,
        folder_pages: site_output.folder_page_count,
        tag_pages: site_output.tag_page_count,
        redirects: site_output.redirect_count,
        files_written,
        media_synced,
        static_synced,
        pruned_files,
        images_optimized,
        orphans_skipped,
        wavs_transcoded,
        quizzes_rendered,
        skipped_unchanged: false,
        elapsed_ms: started.elapsed().as_millis(),
    };
    Ok((report, Some(vault)))
}
