#![forbid(unsafe_code)]

use crate::media::MediaSettings;
use noesis_core::VaultConfig;
use noesis_web::{ModuleDef, ModulesUiConfig, SiteConfig};
use serde::Deserialize;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("config io error: {0}")]
    Io(#[from] std::io::Error),
    #[error("config parse error: {0}")]
    Toml(#[from] toml::de::Error),
    #[error("profile not found: {0}")]
    MissingProfile(String),
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct FileConfig {
    #[serde(default)]
    pub site: SiteSection,
    #[serde(default)]
    pub media: MediaSection,
    #[serde(default)]
    pub dates: DatesSection,
    #[serde(default)]
    pub modules: ModulesSection,
    #[serde(default)]
    pub profiles: BTreeMap<String, ProfileSection>,
    #[serde(default)]
    pub course_aliases: BTreeMap<String, String>,
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct SiteSection {
    pub title: Option<String>,
    pub base_url: Option<String>,
    pub base_path: Option<String>,
    pub locale: Option<String>,
    pub default_theme: Option<String>,
    pub default_dark_theme: Option<String>,
    pub cloudflare_beacon_token: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct DatesSection {
    pub enabled: Option<bool>,
    pub ledger: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct ModulesSection {
    pub enabled: Option<bool>,
    pub title: Option<String>,
    pub subtitle: Option<String>,
    pub institution: Option<String>,
    #[serde(default)]
    pub items: Vec<ModuleDef>,
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct MediaSection {
    pub optimize_images: Option<bool>,
    pub orphan_media: Option<String>,
    pub transcode_wav: Option<bool>,
    pub webp_quality: Option<u8>,
    pub max_width: Option<u32>,
    pub inline_width: Option<u32>,
    pub cache_dir: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct ProfileSection {
    pub vault_root: String,
    pub output_dir: String,
    pub static_modules_dir: Option<String>,
    pub quizzes_dir: Option<String>,
    #[serde(default)]
    pub strip_link_prefixes: Vec<String>,
    #[serde(default)]
    pub ignore_paths: Vec<String>,
    #[serde(default)]
    pub ignore_names: Vec<String>,
    #[serde(default)]
    pub ignore_name_prefixes: Vec<String>,
    #[serde(default)]
    pub explorer_hidden_folders: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct ResolvedProfile {
    pub vault_root: PathBuf,
    pub output_dir: PathBuf,
    pub static_modules_dir: Option<PathBuf>,
    pub quizzes_dir: Option<PathBuf>,
    pub ignore_paths: Vec<String>,
    pub ignore_names: Vec<String>,
    pub ignore_name_prefixes: Vec<String>,
    pub media: MediaSettings,
    pub dates_enabled: bool,
    pub dates_ledger_path: PathBuf,
    pub vault_config: VaultConfig,
    pub site_config: SiteConfig,
    pub config_hash: String,
}

fn update_hash(hasher: &mut blake3::Hasher, bytes: &[u8]) {
    hasher.update(&(bytes.len() as u64).to_le_bytes());
    hasher.update(bytes);
}

fn resolve_non_empty(value: Option<String>) -> Option<String> {
    value.map(|s| s.trim().to_owned()).filter(|s| !s.is_empty())
}

fn resolve_relative_to_config(config_dir: &Path, raw: &str) -> PathBuf {
    let p = PathBuf::from(raw);
    if p.is_absolute() || config_dir.as_os_str().is_empty() {
        p
    } else {
        config_dir.join(p)
    }
}

pub fn load_profile(
    config_path: &Path,
    profile_name: &str,
    output_override: Option<PathBuf>,
    base_path_override: Option<String>,
) -> Result<ResolvedProfile, ConfigError> {
    let raw = fs::read_to_string(config_path)?;
    let parsed: FileConfig = toml::from_str(&raw)?;
    let config_dir = config_path.parent().unwrap_or_else(|| Path::new(""));
    let (resolved_name, prof) = if let Some(p) = parsed.profiles.get(profile_name) {
        (profile_name.to_owned(), p)
    } else if profile_name == "default"
        && let Some((first_name, first_prof)) = parsed.profiles.iter().next()
    {
        (first_name.clone(), first_prof)
    } else {
        return Err(ConfigError::MissingProfile(profile_name.to_owned()));
    };

    let mut site_config = SiteConfig::default();
    if let Some(t) = parsed.site.title {
        site_config.title = t;
    }
    if let Some(u) = parsed.site.base_url {
        site_config.base_url = u;
    }
    if let Some(bp) = base_path_override.or(parsed.site.base_path) {
        site_config.base_path = bp.trim_end_matches('/').to_owned();
    }
    if let Some(l) = parsed.site.locale {
        site_config.locale = l;
    }
    if let Some(t) = parsed.site.default_theme {
        site_config.default_theme = t;
    }
    if let Some(t) = parsed.site.default_dark_theme {
        site_config.default_dark_theme = t;
    }
    site_config.cloudflare_beacon_token = resolve_non_empty(parsed.site.cloudflare_beacon_token)
        .or_else(|| resolve_non_empty(std::env::var("CLOUDFLARE_BEACON_TOKEN").ok()));
    if !prof.explorer_hidden_folders.is_empty() {
        site_config.explorer_hidden_folders = prof.explorer_hidden_folders.clone();
    }
    let default_mod_ui = ModulesUiConfig::default();
    site_config.modules_ui = ModulesUiConfig {
        enabled: parsed.modules.enabled.unwrap_or(default_mod_ui.enabled),
        title: resolve_non_empty(parsed.modules.title).unwrap_or(default_mod_ui.title),
        subtitle: resolve_non_empty(parsed.modules.subtitle).unwrap_or(default_mod_ui.subtitle),
        institution: resolve_non_empty(parsed.modules.institution)
            .unwrap_or(default_mod_ui.institution),
    };
    if !parsed.modules.items.is_empty() {
        site_config.modules = parsed.modules.items;
    }

    let defaults = MediaSettings::default();
    let media = MediaSettings {
        optimize_images: parsed
            .media
            .optimize_images
            .unwrap_or(defaults.optimize_images),
        orphan_media: resolve_non_empty(parsed.media.orphan_media).unwrap_or(defaults.orphan_media),
        transcode_wav: parsed.media.transcode_wav.unwrap_or(defaults.transcode_wav),
        webp_quality: parsed
            .media
            .webp_quality
            .unwrap_or(defaults.webp_quality)
            .clamp(1, 100),
        max_width: parsed.media.max_width.unwrap_or(defaults.max_width).max(1),
        inline_width: parsed
            .media
            .inline_width
            .unwrap_or(defaults.inline_width)
            .max(1),
        cache_dir: resolve_non_empty(parsed.media.cache_dir)
            .map(|p| resolve_relative_to_config(config_dir, &p)),
    };

    let vault_config = VaultConfig {
        strip_link_prefixes: prof.strip_link_prefixes.clone(),
        course_aliases: parsed.course_aliases,
        runtime_courses: Vec::new(),
    };

    let vault_root = resolve_relative_to_config(config_dir, &prof.vault_root);
    let output_dir =
        output_override.unwrap_or_else(|| resolve_relative_to_config(config_dir, &prof.output_dir));
    let static_modules_dir = resolve_non_empty(prof.static_modules_dir.clone())
        .map(|p| resolve_relative_to_config(config_dir, &p));
    let quizzes_dir = resolve_non_empty(prof.quizzes_dir.clone())
        .map(|p| resolve_relative_to_config(config_dir, &p));

    let dates_enabled = parsed.dates.enabled.unwrap_or(true);
    let dates_ledger_path = resolve_non_empty(parsed.dates.ledger)
        .map(|p| resolve_relative_to_config(config_dir, &p))
        .unwrap_or_else(|| {
            if config_dir.as_os_str().is_empty() {
                output_dir.join(".noesis-dates.json")
            } else {
                config_dir.join(".noesis-dates.json")
            }
        });

    let mut config_hasher = blake3::Hasher::new();
    update_hash(&mut config_hasher, raw.as_bytes());
    update_hash(&mut config_hasher, resolved_name.as_bytes());
    update_hash(&mut config_hasher, output_dir.to_string_lossy().as_bytes());
    update_hash(&mut config_hasher, site_config.base_path.as_bytes());
    update_hash(&mut config_hasher, site_config.title.as_bytes());
    update_hash(&mut config_hasher, site_config.default_theme.as_bytes());
    update_hash(
        &mut config_hasher,
        site_config.default_dark_theme.as_bytes(),
    );
    update_hash(
        &mut config_hasher,
        &[u8::from(site_config.modules_ui.enabled)],
    );
    update_hash(&mut config_hasher, site_config.modules_ui.title.as_bytes());
    update_hash(
        &mut config_hasher,
        site_config.modules_ui.subtitle.as_bytes(),
    );
    update_hash(
        &mut config_hasher,
        site_config.modules_ui.institution.as_bytes(),
    );
    update_hash(
        &mut config_hasher,
        site_config
            .cloudflare_beacon_token
            .as_deref()
            .unwrap_or("")
            .as_bytes(),
    );
    update_hash(&mut config_hasher, &[u8::from(media.optimize_images)]);
    update_hash(&mut config_hasher, media.orphan_media.as_bytes());
    update_hash(&mut config_hasher, &[u8::from(media.transcode_wav)]);
    update_hash(&mut config_hasher, &[media.webp_quality]);
    update_hash(&mut config_hasher, &media.max_width.to_le_bytes());
    update_hash(&mut config_hasher, &media.inline_width.to_le_bytes());
    update_hash(
        &mut config_hasher,
        media
            .cache_dir
            .as_ref()
            .map(|p| p.to_string_lossy())
            .as_deref()
            .unwrap_or("")
            .as_bytes(),
    );
    update_hash(
        &mut config_hasher,
        quizzes_dir
            .as_ref()
            .map(|p| p.to_string_lossy())
            .as_deref()
            .unwrap_or("")
            .as_bytes(),
    );
    update_hash(&mut config_hasher, &[u8::from(dates_enabled)]);
    update_hash(
        &mut config_hasher,
        dates_ledger_path.to_string_lossy().as_bytes(),
    );
    let config_hash = config_hasher.finalize().to_hex().to_string();

    Ok(ResolvedProfile {
        vault_root,
        output_dir,
        static_modules_dir,
        quizzes_dir,
        ignore_paths: prof.ignore_paths.clone(),
        ignore_names: prof.ignore_names.clone(),
        ignore_name_prefixes: prof.ignore_name_prefixes.clone(),
        media,
        dates_enabled,
        dates_ledger_path,
        vault_config,
        site_config,
        config_hash,
    })
}
