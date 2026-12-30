#![forbid(unsafe_code)]

mod config;
mod dates;
mod media;
mod parity;
mod server;
mod sync;

use base64::Engine as _;
use clap::{Parser, Subcommand, ValueEnum};
use noesis_bundle::{
    BundleLimits, BundleMediaInput, BundleQuizInput, BundleWriteInput, ExternalMediaEntry,
    PublicKeyRecord, SigningKeyPair, TrustStore, sha256_reader, verify_bundle_streaming_file,
    write_bundle_atomic,
};
use noesis_core::{BuildWarning, NoesisEngine, slugify_file_path};
use notify::{Event, RecommendedWatcher, RecursiveMode, Watcher};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs::{self, File, OpenOptions};
use std::io::{BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::mpsc::channel;
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const FULL_BUNDLE_MAX_ARCHIVE_BYTES: u64 = 2 * 1024 * 1024 * 1024;
const FULL_BUNDLE_MAX_ENTRY_BYTES: u64 = 512 * 1024 * 1024;
const FULL_BUNDLE_MAX_TOTAL_BYTES: u64 = 4 * 1024 * 1024 * 1024;

const STARTER_CONFIG_TOML: &str = r#"[site]
title = "Noesis"
base_url = "https://example.com"
locale = "en-US"
default_theme = "liquid-light"
default_dark_theme = "liquid-dark"

[media]
optimize_images = true
orphan_media = "prune"
transcode_wav = false
webp_quality = 84
max_width = 1600
inline_width = 800

[modules]
enabled = true
title = "Modules"
subtitle = "Interactive Practice"
institution = "Noesis"

[profiles.default]
vault_root = "./content"
output_dir = "./dist"
quizzes_dir = "./quizzes"
strip_link_prefixes = []
ignore_paths = [".obsidian", ".git"]
ignore_names = [".DS_Store", "Thumbs.db"]
ignore_name_prefixes = ["_"]
explorer_hidden_folders = ["assets", "media", "static"]
"#;

const STARTER_INDEX_MD: &str = r#"---
title: Home
---

# Welcome to Noesis

Edit `content/index.md` and run `noesis build` to compile your knowledge base.
"#;

#[derive(Debug, Serialize, Deserialize)]
struct SigningKeyFile {
    key_id: String,
    #[serde(alias = "seed", alias = "seed_b64")]
    ed25519_seed_b64: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    public_key_base64: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
struct LatestReleaseManifest {
    bundle_id: String,
    version_code: u64,
    bundle_url: String,
    sha256: String,
    size_bytes: u64,
    notes_count: u32,
    quizzes_count: u32,
    key_id: String,
    published_at: String,
}

#[derive(ValueEnum, Clone, Copy, Debug, PartialEq, Eq)]
enum BundleMediaMode {
    None,
    OptimizedImages,
    Full,
}

#[derive(Parser)]
#[command(
    name = "noesis",
    version,
    about = "Pure Rust Obsidian static site and signed offline bundle compiler"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Init {
        #[arg(long, default_value = ".")]
        dir: PathBuf,
    },
    Build {
        #[arg(long, default_value = "noesis.toml")]
        config: PathBuf,
        #[arg(long, default_value = "default")]
        profile: String,
        #[arg(long)]
        output: Option<PathBuf>,
        #[arg(long)]
        base_path: Option<String>,
        #[arg(long)]
        skip_static_modules: bool,
        #[arg(long)]
        force: bool,
    },
    Watch {
        #[arg(long, default_value = "noesis.toml")]
        config: PathBuf,
        #[arg(long, default_value = "default")]
        profile: String,
        #[arg(long)]
        output: Option<PathBuf>,
        #[arg(long)]
        base_path: Option<String>,
        #[arg(long)]
        serve: bool,
        #[arg(long, default_value = "127.0.0.1")]
        host: String,
        #[arg(long, default_value_t = 4173)]
        port: u16,
    },
    Serve {
        #[arg(long, default_value = "./dist")]
        dir: PathBuf,
        #[arg(long, default_value = "127.0.0.1")]
        host: String,
        #[arg(long, default_value_t = 4173)]
        port: u16,
    },
    Check {
        #[arg(long, default_value = "noesis.toml")]
        config: PathBuf,
        #[arg(long, default_value = "default")]
        profile: String,
    },
    Dates {
        #[arg(long, default_value = "noesis.toml")]
        config: PathBuf,
        #[arg(long, default_value = "default")]
        profile: String,
        #[arg(long)]
        seed_git: Option<PathBuf>,
    },
    ParityDiff {
        #[arg(long, default_value = "noesis.toml")]
        config: PathBuf,
        #[arg(long, default_value = "default")]
        profile: String,
        #[arg(long)]
        reference: PathBuf,
    },
    Keygen {
        #[arg(long)]
        private_out: PathBuf,
        #[arg(long)]
        public_out: PathBuf,
        #[arg(long, default_value = "noesis-pub-1")]
        key_id: String,
    },
    Bundle {
        #[arg(long, default_value = "noesis.toml")]
        config: PathBuf,
        #[arg(long, default_value = "default")]
        profile: String,
        #[arg(long)]
        output: PathBuf,
        #[arg(long, default_value = "noesis-bundle")]
        bundle_id: String,
        #[arg(long, default_value_t = 1)]
        version_code: u64,
        #[arg(long)]
        key_id: Option<String>,
        #[arg(long)]
        signing_key: Option<PathBuf>,
        #[arg(long)]
        seed: Option<String>,
        #[arg(long)]
        public_key_out: Option<PathBuf>,
        #[arg(long, value_enum, default_value_t = BundleMediaMode::OptimizedImages)]
        media_mode: BundleMediaMode,
        #[arg(long, default_value_t = true, action = clap::ArgAction::Set)]
        include_quizzes: bool,
        #[arg(long)]
        manifest_out: Option<PathBuf>,
        #[arg(long)]
        bundle_url: Option<String>,
    },
    QuizImport {
        #[arg(long)]
        from: PathBuf,
        #[arg(long)]
        out: PathBuf,
    },
    Verify {
        #[arg(long)]
        bundle: PathBuf,
        #[arg(long)]
        public_key: PathBuf,
        #[arg(long)]
        min_version: Option<u64>,
    },
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    match run(cli) {
        Ok(()) => ExitCode::SUCCESS,
        Err(msg) => {
            eprintln!("error: {msg}");
            ExitCode::FAILURE
        }
    }
}

fn file_stamp(path: &Path) -> (u64, u64) {
    let Ok(meta) = fs::metadata(path) else {
        return (0, 0);
    };
    let mtime = meta
        .modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map_or(0, |d| d.as_secs());
    (meta.len(), mtime)
}

fn ensure_parent_dir(path: &Path) -> Result<(), String> {
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    Ok(())
}

fn write_secret_file(path: &Path, content: &[u8]) -> Result<(), String> {
    ensure_parent_dir(path)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
        let mut f = OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(true)
            .mode(0o600)
            .open(path)
            .map_err(|e| e.to_string())?;
        f.write_all(content).map_err(|e| e.to_string())?;
        f.sync_all().map_err(|e| e.to_string())?;
        fs::set_permissions(path, fs::Permissions::from_mode(0o600)).map_err(|e| e.to_string())?;
    }
    #[cfg(not(unix))]
    {
        let mut f = OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(true)
            .open(path)
            .map_err(|e| e.to_string())?;
        f.write_all(content).map_err(|e| e.to_string())?;
        f.sync_all().map_err(|e| e.to_string())?;
    }
    Ok(())
}

fn write_atomic_bytes(path: &Path, bytes: &[u8]) -> Result<(), String> {
    ensure_parent_dir(path)?;
    let name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("output.json");
    let tmp = path.with_file_name(format!(".{name}.tmp.{}", std::process::id()));
    fs::write(&tmp, bytes).map_err(|e| e.to_string())?;
    if let Err(err) = fs::rename(&tmp, path) {
        let _ = fs::remove_file(&tmp);
        return Err(err.to_string());
    }
    Ok(())
}

fn decode_seed_b64(b64: &str) -> Result<[u8; 32], String> {
    let raw = base64::engine::general_purpose::STANDARD
        .decode(b64.trim())
        .map_err(|e| e.to_string())?;
    raw.try_into()
        .map_err(|_| "signing seed must decode to 32 bytes".to_owned())
}

fn load_signing_key_file(
    path: &Path,
    key_id_override: Option<String>,
) -> Result<SigningKeyPair, String> {
    let raw = fs::read_to_string(path).map_err(|e| e.to_string())?;
    let parsed: SigningKeyFile = serde_json::from_str(&raw).map_err(|e| e.to_string())?;
    let seed = decode_seed_b64(&parsed.ed25519_seed_b64)?;
    let final_key_id = key_id_override.unwrap_or(parsed.key_id);
    if final_key_id.trim().is_empty() {
        return Err("signing key_id must not be empty".to_owned());
    }
    Ok(SigningKeyPair::from_seed_bytes(final_key_id, seed))
}

fn run_init(dir: &Path) -> Result<(bool, bool), String> {
    fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let cfg_path = dir.join("noesis.toml");
    let content_dir = dir.join("content");
    fs::create_dir_all(&content_dir).map_err(|e| e.to_string())?;
    let index_path = content_dir.join("index.md");

    let mut created_cfg = false;
    if !cfg_path.exists() {
        fs::write(&cfg_path, STARTER_CONFIG_TOML).map_err(|e| e.to_string())?;
        created_cfg = true;
    }
    let mut created_index = false;
    if !index_path.exists() {
        fs::write(&index_path, STARTER_INDEX_MD).map_err(|e| e.to_string())?;
        created_index = true;
    }
    Ok((created_cfg, created_index))
}

fn run_keygen(
    private_out: &Path,
    public_out: &Path,
    key_id: &str,
) -> Result<PublicKeyRecord, String> {
    let trimmed_id = key_id.trim();
    if trimmed_id.is_empty() {
        return Err("key_id must not be empty".to_owned());
    }
    let kp = SigningKeyPair::generate(trimmed_id);
    let pub_rec = kp.public_record();
    let pub_json = serde_json::to_string_pretty(&pub_rec).map_err(|e| e.to_string())?;
    PublicKeyRecord::from_json_str(&pub_json).map_err(|e| e.to_string())?;

    let seed_b64 = base64::engine::general_purpose::STANDARD.encode(kp.seed_bytes());
    let priv_file = SigningKeyFile {
        key_id: trimmed_id.to_owned(),
        ed25519_seed_b64: seed_b64,
        public_key_base64: Some(pub_rec.public_key_base64.clone()),
    };
    let priv_json = serde_json::to_string_pretty(&priv_file).map_err(|e| e.to_string())?;

    write_secret_file(private_out, priv_json.as_bytes())?;
    write_atomic_bytes(public_out, pub_json.as_bytes())?;
    Ok(pub_rec)
}

fn run(cli: Cli) -> Result<(), String> {
    match cli.command {
        Commands::Init { dir } => {
            let (created_cfg, created_index) = run_init(&dir)?;
            println!(
                "noesis init complete | dir={} config_created={} index_created={}",
                dir.display(),
                created_cfg,
                created_index
            );
            Ok(())
        }
        Commands::Build {
            config: cfg_path,
            profile,
            output,
            base_path,
            skip_static_modules,
            force,
        } => {
            let resolved = config::load_profile(&cfg_path, &profile, output, base_path)
                .map_err(|e| e.to_string())?;
            let (report, _) = sync::build_site(&resolved, skip_static_modules, force)
                .map_err(|e| e.to_string())?;
            println!(
                "noesis build complete in {} ms | parsed={} published={} drafts={} html={} folders={} tags={} redirects={} written={} media={} static={} pruned={} opt_img={} wav_ogg={} orphans_skipped={} quizzes={} unchanged={}",
                report.elapsed_ms,
                report.parsed_notes,
                report.published_notes,
                report.draft_notes,
                report.html_pages,
                report.folder_pages,
                report.tag_pages,
                report.redirects,
                report.files_written,
                report.media_synced,
                report.static_synced,
                report.pruned_files,
                report.images_optimized,
                report.wavs_transcoded,
                report.orphans_skipped,
                report.quizzes_rendered,
                report.skipped_unchanged
            );
            Ok(())
        }
        Commands::Watch {
            config: cfg_path,
            profile,
            output,
            base_path,
            serve,
            host,
            port,
        } => {
            let resolved = config::load_profile(&cfg_path, &profile, output, base_path)
                .map_err(|e| e.to_string())?;
            let (report, _) =
                sync::build_site(&resolved, false, false).map_err(|e| e.to_string())?;
            println!(
                "initial build in {} ms ({} published notes -> {})",
                report.elapsed_ms,
                report.published_notes,
                resolved.output_dir.display()
            );
            if serve {
                let out_dir = resolved.output_dir.clone();
                let bind_host = host.clone();
                thread::spawn(move || {
                    if let Err(err) = server::serve_dir(&out_dir, &bind_host, port) {
                        eprintln!("serve error: {err}");
                    }
                });
            }
            let (tx, rx) = channel::<notify::Result<Event>>();
            let mut watcher: RecommendedWatcher = notify::recommended_watcher(move |res| {
                let _ = tx.send(res);
            })
            .map_err(|e| e.to_string())?;
            watcher
                .watch(&resolved.vault_root, RecursiveMode::Recursive)
                .map_err(|e| e.to_string())?;
            println!(
                "watching {} (Ctrl+C to stop)...",
                resolved.vault_root.display()
            );
            let mut last_build = Instant::now();
            while let Ok(evt) = rx.recv() {
                let relevant =
                    matches!(evt, Ok(ref e) if !matches!(e.kind, notify::EventKind::Access(_)));
                if relevant && last_build.elapsed() >= Duration::from_millis(250) {
                    while rx.try_recv().is_ok() {}
                    match sync::build_site(&resolved, false, false) {
                        Ok((rep, _)) => {
                            if !rep.skipped_unchanged {
                                println!(
                                    "rebuilt in {} ms (written={} media={} pruned={} opt_img={})",
                                    rep.elapsed_ms,
                                    rep.files_written,
                                    rep.media_synced,
                                    rep.pruned_files,
                                    rep.images_optimized
                                );
                            }
                        }
                        Err(err) => eprintln!("rebuild error: {err}"),
                    }
                    last_build = Instant::now();
                }
            }
            Ok(())
        }
        Commands::Serve { dir, host, port } => {
            server::serve_dir(&dir, &host, port).map_err(|e| e.to_string())
        }
        Commands::Check {
            config: cfg_path,
            profile,
        } => {
            let resolved =
                config::load_profile(&cfg_path, &profile, None, None).map_err(|e| e.to_string())?;
            let snap = sync::scan_vault(&resolved).map_err(|e| e.to_string())?;
            let media: Vec<String> = snap.media_files.iter().map(|(r, _)| r.clone()).collect();
            let vault = NoesisEngine::build_vault(snap.notes, media, &resolved.vault_config);
            let mut broken = 0u32;
            let mut missing_h = 0u32;
            let mut ties = 0u32;
            let mut bad_dates = 0u32;
            for w in &vault.warnings {
                match w {
                    BuildWarning::BrokenLink { .. } => broken += 1,
                    BuildWarning::HeadingMissing { .. } => missing_h += 1,
                    BuildWarning::AmbiguousTieBroken { .. } => ties += 1,
                    BuildWarning::InvalidFrontmatterDate { .. } => bad_dates += 1,
                    BuildWarning::FrontmatterParseError { .. } => {}
                }
            }
            let with_courses = vault
                .notes
                .iter()
                .filter(|n| !n.course_codes.is_empty())
                .count();
            println!(
                "check ok | parsed={} published={} drafts={} broken_links={} missing_headings={} ties={} bad_dates={} course_tagged={}",
                vault.parsed_count,
                vault.notes.len(),
                vault.draft_count,
                broken,
                missing_h,
                ties,
                bad_dates,
                with_courses
            );
            Ok(())
        }
        Commands::Dates {
            config: cfg_path,
            profile,
            seed_git,
        } => {
            let resolved =
                config::load_profile(&cfg_path, &profile, None, None).map_err(|e| e.to_string())?;
            let snap = sync::scan_vault(&resolved).map_err(|e| e.to_string())?;
            let media: Vec<String> = snap.media_files.iter().map(|(r, _)| r.clone()).collect();
            let mut vault = NoesisEngine::build_vault(snap.notes, media, &resolved.vault_config);
            if let Some(repo) = seed_git {
                let seed = dates::seed_from_git(
                    &repo,
                    &vault,
                    &resolved.vault_root,
                    &snap.raw_hashes,
                    &resolved.dates_ledger_path,
                )?;
                println!(
                    "dates seed | repo={} scanned_git_files={} seeded_created={} skipped_frontmatter={}",
                    repo.display(),
                    seed.scanned_git_files,
                    seed.seeded_created,
                    seed.skipped_frontmatter
                );
            }
            let missing_frontmatter = vault
                .notes
                .iter()
                .filter(|n| n.frontmatter.created.is_none())
                .count();
            let apply_stats = if resolved.dates_enabled {
                dates::apply_dates(
                    &mut vault,
                    &resolved.vault_root,
                    &snap.raw_hashes,
                    &resolved.dates_ledger_path,
                )
                .map_err(|e| e.to_string())?
            } else {
                dates::DateApplyStats::default()
            };
            let missing_resolved = vault
                .notes
                .iter()
                .filter(|n| n.frontmatter.created.is_none())
                .count();
            let invalid_dates: Vec<_> = vault
                .warnings
                .iter()
                .filter_map(|w| match w {
                    BuildWarning::InvalidFrontmatterDate { source_path, raw } => {
                        Some((source_path.as_str(), raw.as_str()))
                    }
                    _ => None,
                })
                .collect();
            println!(
                "dates audit | published={} missing_frontmatter={} from_frontmatter={} from_ledger={} newly_locked={} content_updated={} missing_resolved={} invalid_dates={} ledger={}",
                vault.notes.len(),
                missing_frontmatter,
                apply_stats.from_frontmatter,
                apply_stats.from_ledger,
                apply_stats.newly_locked,
                apply_stats.content_updated,
                missing_resolved,
                invalid_dates.len(),
                resolved.dates_ledger_path.display()
            );
            for (path, raw) in invalid_dates {
                println!("  invalid date: {path} -> {raw:?}");
            }
            Ok(())
        }
        Commands::ParityDiff {
            config: cfg_path,
            profile,
            reference,
        } => {
            let resolved =
                config::load_profile(&cfg_path, &profile, None, None).map_err(|e| e.to_string())?;
            let snap = sync::scan_vault(&resolved).map_err(|e| e.to_string())?;
            let media: Vec<String> = snap.media_files.iter().map(|(r, _)| r.clone()).collect();
            let vault = NoesisEngine::build_vault(snap.notes, media, &resolved.vault_config);
            let summary = parity::run_parity_diff(&vault, &reference).map_err(|e| e.to_string())?;
            println!(
                "parity-diff | ref_pages={} rust_pages={} missing_in_rust={} extra_in_rust={} title_mismatches={} ref_broken={} rust_broken={} rust_missing_headings={} rust_resolved={}",
                summary.ref_pages,
                summary.rust_pages,
                summary.missing_in_rust.len(),
                summary.extra_in_rust.len(),
                summary.title_mismatches.len(),
                summary.ref_broken_links,
                summary.rust_broken_links,
                summary.rust_missing_headings,
                summary.rust_resolved_links
            );
            for m in summary.missing_in_rust.iter().take(10) {
                println!("  missing_in_rust: {m}");
            }
            for e in summary.extra_in_rust.iter().take(10) {
                println!("  extra_in_rust: {e}");
            }
            for (s, rt, nt) in summary.title_mismatches.iter().take(10) {
                println!("  title_mismatch: {s} | ref={rt:?} rust={nt:?}");
            }
            Ok(())
        }
        Commands::Keygen {
            private_out,
            public_out,
            key_id,
        } => {
            let pub_rec = run_keygen(&private_out, &public_out, &key_id)?;
            println!(
                "keygen ok | key_id={} private={} public={}",
                pub_rec.key_id,
                private_out.display(),
                public_out.display()
            );
            Ok(())
        }
        Commands::Bundle {
            config: cfg_path,
            profile,
            output,
            bundle_id,
            version_code,
            key_id,
            signing_key,
            seed,
            public_key_out,
            media_mode,
            include_quizzes,
            manifest_out,
            bundle_url,
        } => {
            let started = Instant::now();
            let resolved =
                config::load_profile(&cfg_path, &profile, None, None).map_err(|e| e.to_string())?;
            let snap = sync::scan_vault(&resolved).map_err(|e| e.to_string())?;
            let mut raw_map = BTreeMap::new();
            for n in &snap.notes {
                raw_map.insert(n.vault_path.clone(), n.markdown.clone());
            }
            let media_paths: Vec<String> =
                snap.media_files.iter().map(|(r, _)| r.clone()).collect();
            let mut vault =
                NoesisEngine::build_vault(snap.notes, media_paths, &resolved.vault_config);
            if resolved.dates_enabled {
                dates::apply_dates(
                    &mut vault,
                    &resolved.vault_root,
                    &snap.raw_hashes,
                    &resolved.dates_ledger_path,
                )
                .map_err(|e| e.to_string())?;
            }
            let referenced = sync::collect_referenced_media(&vault);
            let media_cache_dir = resolved.media.resolved_cache_dir(&resolved.output_dir);

            let mut media_inputs: Vec<BundleMediaInput> = Vec::new();
            let mut external_media: Vec<ExternalMediaEntry> = Vec::new();

            match media_mode {
                BundleMediaMode::None => {}
                BundleMediaMode::OptimizedImages => {
                    for (rel, src_path) in &snap.media_files {
                        let out_slug = slugify_file_path(rel, false);
                        if !referenced.contains_key(&out_slug) {
                            continue;
                        }
                        if media::is_raster_image(&out_slug) {
                            let stamp = file_stamp(src_path);
                            if let Some((webp_slug, cached_path)) =
                                media::optimize_single_for_bundle(
                                    &out_slug,
                                    src_path,
                                    stamp,
                                    &media_cache_dir,
                                    &resolved.media,
                                )
                            {
                                media_inputs
                                    .push(BundleMediaInput::from_file(webp_slug, cached_path));
                            } else {
                                media_inputs.push(BundleMediaInput::from_file(
                                    rel.clone(),
                                    src_path.clone(),
                                ));
                            }
                        } else if media::is_image_ext(&out_slug) {
                            media_inputs
                                .push(BundleMediaInput::from_file(rel.clone(), src_path.clone()));
                        } else {
                            let file = File::open(src_path).map_err(|e| e.to_string())?;
                            let (sha256, size_bytes) =
                                sha256_reader(BufReader::new(file)).map_err(|e| e.to_string())?;
                            external_media.push(ExternalMediaEntry {
                                path: format!("media/{out_slug}"),
                                sha256,
                                size_bytes,
                                mime: server::mime_for(src_path).to_owned(),
                            });
                        }
                    }
                }
                BundleMediaMode::Full => {
                    for (rel, src_path) in &snap.media_files {
                        let out_slug = slugify_file_path(rel, false);
                        if !referenced.contains_key(&out_slug) {
                            continue;
                        }
                        media_inputs
                            .push(BundleMediaInput::from_file(rel.clone(), src_path.clone()));
                    }
                }
            }

            let kp = if let Some(key_path) = signing_key {
                load_signing_key_file(&key_path, key_id)?
            } else if let Some(b64) = seed {
                let seed_bytes = decode_seed_b64(&b64)?;
                let kid = key_id.unwrap_or_else(|| "noesis-pub-1".to_owned());
                SigningKeyPair::from_seed_bytes(kid, seed_bytes)
            } else {
                let kid = key_id.unwrap_or_else(|| "noesis-pub-1".to_owned());
                SigningKeyPair::generate(kid)
            };
            let pub_rec = kp.public_record();
            let mut trust = TrustStore::new();
            trust.add_record(&pub_rec).map_err(|e| e.to_string())?;
            if let Some(pk_out) = public_key_out {
                let json = serde_json::to_string_pretty(&pub_rec).map_err(|e| e.to_string())?;
                PublicKeyRecord::from_json_str(&json).map_err(|e| e.to_string())?;
                write_atomic_bytes(&pk_out, json.as_bytes())?;
            }
            let mut limits = BundleLimits::default();
            if media_mode == BundleMediaMode::Full {
                limits.max_archive_bytes = FULL_BUNDLE_MAX_ARCHIVE_BYTES;
                limits.max_entry_bytes = FULL_BUNDLE_MAX_ENTRY_BYTES;
                limits.max_total_uncompressed_bytes = FULL_BUNDLE_MAX_TOTAL_BYTES;
            }
            let mut quiz_inputs: Vec<BundleQuizInput> = Vec::new();
            if include_quizzes
                && let Some(qdir) = &resolved.quizzes_dir
                && qdir.exists()
            {
                let modules =
                    noesis_quiz::load_quiz_modules_dir(qdir).map_err(|e| e.to_string())?;
                for qm in modules {
                    let path = qdir.join(format!("{}.json", qm.id));
                    quiz_inputs.push(BundleQuizInput::from_file(qm.id, qm.course_code, path));
                }
            }

            let created_utc = now_utc_rfc3339();
            let input = BundleWriteInput {
                bundle_id,
                version_code,
                created_utc,
                vault: &vault,
                raw_markdown_by_path: &raw_map,
                media: &media_inputs,
                external_media: &external_media,
                quizzes: &quiz_inputs,
                signing_key: &kp,
            };
            let manifest =
                write_bundle_atomic(&output, &input, &trust, &limits).map_err(|e| e.to_string())?;
            let bundle_file = File::open(&output).map_err(|e| e.to_string())?;
            let (bundle_sha256, size) =
                sha256_reader(BufReader::new(bundle_file)).map_err(|e| e.to_string())?;

            if let Some(mf_out) = manifest_out {
                let resolved_url = bundle_url.unwrap_or_else(|| {
                    output
                        .file_name()
                        .and_then(|n| n.to_str())
                        .unwrap_or("bundle.noesis")
                        .to_owned()
                });
                let latest = LatestReleaseManifest {
                    bundle_id: manifest.bundle_id.clone(),
                    version_code: manifest.version_code,
                    bundle_url: resolved_url,
                    sha256: bundle_sha256,
                    size_bytes: size,
                    notes_count: manifest.note_count,
                    quizzes_count: manifest.quiz_count,
                    key_id: manifest.key_id.clone(),
                    published_at: manifest.created_utc.clone(),
                };
                let json = serde_json::to_string_pretty(&latest).map_err(|e| e.to_string())?;
                write_atomic_bytes(&mf_out, json.as_bytes())?;
            }

            println!(
                "bundle ok in {} ms | path={} bytes={} ({:.2} MiB) notes={} courses={} media={} external_media={} quizzes={} version={}",
                started.elapsed().as_millis(),
                output.display(),
                size,
                size as f64 / (1024.0 * 1024.0),
                manifest.note_count,
                manifest.course_index.len(),
                manifest.media_count,
                external_media.len(),
                manifest.quiz_count,
                manifest.version_code
            );
            Ok(())
        }
        Commands::QuizImport { from, out } => {
            let reports: Vec<noesis_quiz::ImportReport> =
                noesis_quiz::import_all_modules(&from, &out).map_err(|e| e.to_string())?;
            let mut total_raw = 0u64;
            let mut total_deduped = 0u64;
            let mut total_dups = 0u64;
            let mut total_sections = 0u64;
            let mut total_empty = 0u64;
            let mut total_invalid = 0u64;
            for r in &reports {
                total_raw += u64::from(r.raw_count);
                total_deduped += u64::from(r.deduped_count);
                total_dups += u64::from(r.duplicates_removed);
                total_sections += u64::from(r.section_count);
                total_empty += u64::from(r.empty_stems);
                total_invalid += u64::from(r.invalid_correct);
                println!(
                    "quiz-import | module={} course={} raw={} deduped={} dups_removed={} sections={} empty_stems={} invalid_correct={}",
                    r.module_id,
                    r.course_code,
                    r.raw_count,
                    r.deduped_count,
                    r.duplicates_removed,
                    r.section_count,
                    r.empty_stems,
                    r.invalid_correct
                );
            }
            println!(
                "quiz-import total | modules={} raw={} deduped={} dups_removed={} sections={} empty_stems={} invalid_correct={}",
                reports.len(),
                total_raw,
                total_deduped,
                total_dups,
                total_sections,
                total_empty,
                total_invalid
            );
            if total_empty > 0 || total_invalid > 0 {
                return Err(format!(
                    "quiz-import validation failed: empty_stems={total_empty} invalid_correct={total_invalid}"
                ));
            }
            Ok(())
        }
        Commands::Verify {
            bundle,
            public_key,
            min_version,
        } => {
            let pk_raw = fs::read_to_string(&public_key).map_err(|e| e.to_string())?;
            let mut trust = TrustStore::new();
            trust.add_json_str(&pk_raw).map_err(|e| e.to_string())?;
            let mut verified = verify_bundle_streaming_file(
                &bundle,
                &trust,
                &BundleLimits::default(),
                min_version,
            )
            .map_err(|e| e.to_string())?;
            let index = verified.read_index().map_err(|e| e.to_string())?;
            println!(
                "verify ok | bundle_id={} version={} notes={} files={} media={} external_media={} quizzes={} key_id={}",
                verified.manifest.bundle_id,
                verified.manifest.version_code,
                index.notes.len(),
                verified.manifest.files.len(),
                verified.manifest.media_count,
                verified.manifest.external_media.len(),
                verified.manifest.quiz_count,
                verified.manifest.key_id
            );
            Ok(())
        }
    }
}

fn now_utc_rfc3339() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs()) as i64;
    let days = secs.div_euclid(86_400);
    let rem = secs.rem_euclid(86_400);
    let h = rem / 3600;
    let m = (rem % 3600) / 60;
    let s = rem % 60;
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let mo = if mp < 10 { mp + 3 } else { mp - 9 };
    let yr = if mo <= 2 { y + 1 } else { y };
    format!("{yr:04}-{mo:02}-{d:02}T{h:02}:{m:02}:{s:02}Z")
}

#[cfg(test)]
mod tests {
    use super::*;
    use noesis_bundle::BundleErrorCode;

    fn fresh_temp(label: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos());
        let dir = std::env::temp_dir().join(format!(
            "noesis-cli-test-{label}-{}-{nanos}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn init_build_keygen_bundle_and_verify_end_to_end() {
        let root = fresh_temp("e2e");
        let (created_cfg, created_idx) = run_init(&root).unwrap();
        assert!(created_cfg && created_idx);
        let (created_cfg2, created_idx2) = run_init(&root).unwrap();
        assert!(!created_cfg2 && !created_idx2);

        let cfg_path = root.join("noesis.toml");
        let resolved = config::load_profile(&cfg_path, "default", None, None).unwrap();
        let (report, _) = sync::build_site(&resolved, false, false).unwrap();
        assert_eq!(report.published_notes, 1);
        assert!(resolved.output_dir.join(".nojekyll").is_file());
        let html = fs::read_to_string(resolved.output_dir.join("index.html")).unwrap();
        assert!(!html.contains("data-open-modules"));

        let priv_path = root.join("keys").join("publisher.key.json");
        let pub_path = root.join("public-key.json");
        let pub_rec = run_keygen(&priv_path, &pub_path, "noesis-pub-1").unwrap();
        assert_eq!(pub_rec.key_id, "noesis-pub-1");

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = fs::metadata(&priv_path).unwrap().permissions().mode() & 0o777;
            assert_eq!(mode, 0o600);
        }

        let pub_raw = fs::read_to_string(&pub_path).unwrap();
        assert!(!pub_raw.contains("seed"));
        assert!(PublicKeyRecord::from_json_str(&pub_raw).is_ok());

        let priv_raw = fs::read_to_string(&priv_path).unwrap();
        assert_eq!(
            PublicKeyRecord::from_json_str(&priv_raw).unwrap_err().code,
            BundleErrorCode::PrivateKeyRejected
        );

        let bundle_path = root.join("dist").join("atlas.noesis");
        let manifest_path = root.join("dist").join("latest.json");
        run(Cli {
            command: Commands::Bundle {
                config: cfg_path,
                profile: "default".into(),
                output: bundle_path.clone(),
                bundle_id: "atlas".into(),
                version_code: 42,
                key_id: None,
                signing_key: Some(priv_path),
                seed: None,
                public_key_out: None,
                media_mode: BundleMediaMode::OptimizedImages,
                include_quizzes: true,
                manifest_out: Some(manifest_path.clone()),
                bundle_url: Some("https://example.com/atlas.noesis".into()),
            },
        })
        .unwrap();

        assert!(bundle_path.is_file());
        assert!(manifest_path.is_file());
        let latest: LatestReleaseManifest =
            serde_json::from_str(&fs::read_to_string(&manifest_path).unwrap()).unwrap();
        assert_eq!(latest.bundle_id, "atlas");
        assert_eq!(latest.version_code, 42);
        assert_eq!(latest.bundle_url, "https://example.com/atlas.noesis");
        assert_eq!(latest.notes_count, 1);
        assert_eq!(latest.quizzes_count, 0);
        assert_eq!(latest.key_id, "noesis-pub-1");
        assert_eq!(latest.sha256.len(), 64);
        assert_eq!(latest.size_bytes, fs::metadata(&bundle_path).unwrap().len());

        run(Cli {
            command: Commands::Verify {
                bundle: bundle_path,
                public_key: pub_path,
                min_version: Some(41),
            },
        })
        .unwrap();

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn load_profile_falls_back_to_first_profile_when_default_absent() {
        let root = fresh_temp("fallback");
        let cfg = root.join("noesis.toml");
        fs::write(
            &cfg,
            "[profiles.custom]\nvault_root = \"./notes\"\noutput_dir = \"./out\"\n",
        )
        .unwrap();
        let resolved = config::load_profile(&cfg, "default", None, None).unwrap();
        assert_eq!(resolved.vault_root, root.join("./notes"));
        assert_eq!(resolved.output_dir, root.join("./out"));
        let _ = fs::remove_dir_all(&root);
    }
}
