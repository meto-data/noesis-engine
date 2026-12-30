#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ModulesUiConfig {
    pub title: String,
    pub subtitle: String,
    pub institution: String,
    pub enabled: bool,
}

impl Default for ModulesUiConfig {
    fn default() -> Self {
        Self {
            title: "Modules".into(),
            subtitle: "Interactive Practice".into(),
            institution: "Noesis".into(),
            enabled: true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ModuleDef {
    pub id: String,
    #[serde(default)]
    pub course_code: String,
    pub slug_pattern: String,
    pub title: String,
    pub period_label: String,
    pub period_order: u32,
    pub module_url: String,
    #[serde(default)]
    pub notes_url: String,
    pub icon_type: String,
    #[serde(default)]
    pub grade: u8,
    pub subtitle: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct ImageVariant {
    pub slug: String,
    pub width: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct ImageAssetMeta {
    pub width: u32,
    pub height: u32,
    #[serde(default)]
    pub webp_variants: Vec<ImageVariant>,
    #[serde(default)]
    pub fallback_slug: Option<String>,
    #[serde(default)]
    pub lightbox_slug: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SiteConfig {
    pub title: String,
    pub base_url: String,
    pub base_path: String,
    pub locale: String,
    pub default_theme: String,
    pub default_dark_theme: String,
    pub build_id: String,
    pub explorer_hidden_folders: Vec<String>,
    pub modules: Vec<ModuleDef>,
    #[serde(default)]
    pub modules_ui: ModulesUiConfig,
    pub secret_commands: BTreeMap<String, String>,
    pub footer_links: Vec<(String, String)>,
    pub image_assets: BTreeMap<String, ImageAssetMeta>,
    pub cloudflare_beacon_token: Option<String>,
    pub emit_edge_headers: bool,
    #[serde(default)]
    pub quiz_modules: Vec<noesis_quiz::QuizModule>,
}

impl Default for SiteConfig {
    fn default() -> Self {
        Self {
            title: "Noesis".into(),
            base_url: "https://example.com".into(),
            base_path: String::new(),
            locale: "en-US".into(),
            default_theme: "liquid-light".into(),
            default_dark_theme: "liquid-dark".into(),
            build_id: "noesis-v1".into(),
            explorer_hidden_folders: vec![
                "pdf".into(),
                "images".into(),
                "image".into(),
                "media".into(),
                "assets".into(),
                "static".into(),
                "files".into(),
                "file".into(),
                "attachments".into(),
                "attachment".into(),
            ],
            modules: default_modules(),
            modules_ui: ModulesUiConfig::default(),
            secret_commands: default_secret_commands(),
            footer_links: Vec::new(),
            image_assets: BTreeMap::new(),
            cloudflare_beacon_token: None,
            emit_edge_headers: true,
            quiz_modules: Vec::new(),
        }
    }
}

pub fn default_modules() -> Vec<ModuleDef> {
    Vec::new()
}

pub fn default_secret_commands() -> BTreeMap<String, String> {
    BTreeMap::new()
}

fn infer_grade_from_period(period_label: &str) -> u8 {
    let trimmed = period_label.trim_start();
    let digits: String = trimmed.chars().take_while(|c| c.is_ascii_digit()).collect();
    if digits.is_empty() {
        return 0;
    }
    digits
        .parse::<u8>()
        .ok()
        .filter(|&g| (1..=6).contains(&g))
        .unwrap_or(0)
}

fn build_slug_pattern(id: &str, course_code: &str) -> String {
    let mut parts = Vec::new();
    let compact_code: String = course_code
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect();
    if !compact_code.is_empty() {
        parts.push(regex::escape(&compact_code));
    }
    let clean_id = id.trim();
    if !clean_id.is_empty() {
        parts.push(regex::escape(clean_id));
    }
    parts.join("|")
}

pub fn effective_modules(cfg: &SiteConfig) -> Vec<ModuleDef> {
    let mut out = cfg.modules.clone();
    let mut seen: BTreeSet<String> = out.iter().map(|m| m.id.clone()).collect();
    for qm in &cfg.quiz_modules {
        if seen.insert(qm.id.clone()) {
            let grade = infer_grade_from_period(&qm.period_label);
            let period_order = if grade > 0 { u32::from(grade - 1) } else { 0 };
            out.push(ModuleDef {
                id: qm.id.clone(),
                course_code: qm.course_code.clone(),
                slug_pattern: build_slug_pattern(&qm.id, &qm.course_code),
                title: qm.title.clone(),
                period_label: qm.period_label.clone(),
                period_order,
                module_url: format!("static/{}-module/index.html", qm.id),
                notes_url: String::new(),
                icon_type: qm.icon_type.clone(),
                grade,
                subtitle: qm.subtitle.clone(),
            });
        }
    }
    out
}

pub fn modules_enabled(cfg: &SiteConfig, effective: &[ModuleDef]) -> bool {
    cfg.modules_ui.enabled && !effective.is_empty()
}
