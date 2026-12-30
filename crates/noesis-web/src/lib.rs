#![forbid(unsafe_code)]

pub mod config;
pub mod highlight;
pub mod html;
pub mod indexes;
pub mod quiz;
pub mod templates;

pub use config::{
    ImageAssetMeta, ImageVariant, ModuleDef, ModulesUiConfig, SiteConfig, default_modules,
    default_secret_commands, effective_modules, modules_enabled,
};
use html::{RenderContext, href_for_slug};
use indexes::{build_content_index, build_explorer_tree, build_search_index};
use noesis_core::{ParsedNote, VaultBuildOutput, slug_tag, slugify_file_path};
use rayon::prelude::*;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fs;
use std::path::Path;
use templates::{FolderListing, ShellData, SubfolderEntry};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum WebError {
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    #[error("json error: {0}")]
    Json(#[from] serde_json::Error),
}

#[derive(Debug, Clone)]
pub struct SiteOutput {
    pub files: BTreeMap<String, Vec<u8>>,
    pub page_count: u32,
    pub folder_page_count: u32,
    pub tag_page_count: u32,
    pub redirect_count: u32,
}

fn note_output_path(slug: &str) -> String {
    let clean = slug.trim_matches('/');
    if clean.is_empty() || clean == "index" {
        "index.html".into()
    } else {
        format!("{clean}.html")
    }
}

struct FolderNode<'a> {
    title: String,
    has_explicit_index: bool,
    total_notes: usize,
    child_folders: BTreeSet<String>,
    direct_notes: Vec<&'a ParsedNote>,
}

fn collect_folder_tree<'a>(notes: &'a [ParsedNote]) -> BTreeMap<String, FolderNode<'a>> {
    let mut nodes: BTreeMap<String, FolderNode<'a>> = BTreeMap::new();

    for n in notes {
        if n.slug == "index" {
            continue;
        }
        let raw_parts: Vec<&str> = n.vault_path.split('/').collect();
        let slug_parts: Vec<&str> = n.slug.split('/').collect();
        if raw_parts.len() <= 1 || slug_parts.len() <= 1 {
            continue;
        }
        let depth = (raw_parts.len() - 1).min(slug_parts.len() - 1);
        let is_folder_index = n.slug.ends_with("/index");

        for d in 1..=depth {
            let folder_slug = slug_parts[..d].join("/");
            let raw_title = raw_parts[d - 1].to_owned();
            let node = nodes
                .entry(folder_slug.clone())
                .or_insert_with(|| FolderNode {
                    title: raw_title,
                    has_explicit_index: false,
                    total_notes: 0,
                    child_folders: BTreeSet::new(),
                    direct_notes: Vec::new(),
                });
            if !is_folder_index {
                node.total_notes += 1;
            }
            if d > 1 {
                let parent_slug = slug_parts[..(d - 1)].join("/");
                if let Some(parent) = nodes.get_mut(&parent_slug) {
                    parent.child_folders.insert(folder_slug);
                }
            }
        }

        let immediate_folder = slug_parts[..depth].join("/");
        if let Some(node) = nodes.get_mut(&immediate_folder) {
            if is_folder_index {
                node.has_explicit_index = true;
                if !n.title.trim().is_empty() {
                    node.title = n.title.clone();
                }
            } else {
                node.direct_notes.push(n);
            }
        }
    }

    nodes
}

fn build_folder_listing<'a>(
    folder_slug: &str,
    tree: &BTreeMap<String, FolderNode<'a>>,
) -> FolderListing<'a> {
    let Some(node) = tree.get(folder_slug) else {
        return FolderListing::default();
    };
    let subfolders = node
        .child_folders
        .iter()
        .filter_map(|child_slug| {
            let child = tree.get(child_slug)?;
            Some(SubfolderEntry {
                slug: child_slug.clone(),
                title: child.title.clone(),
                total_notes: child.total_notes,
            })
        })
        .collect();
    FolderListing {
        subfolders,
        direct_notes: node.direct_notes.clone(),
    }
}

fn collect_tags<'a>(notes: &'a [ParsedNote]) -> BTreeMap<String, Vec<&'a ParsedNote>> {
    let mut map: BTreeMap<String, Vec<&'a ParsedNote>> = BTreeMap::new();
    for n in notes {
        let mut seen = BTreeSet::new();
        for tag in &n.tags {
            let mut prefix = String::new();
            for seg in tag.split('/') {
                if !prefix.is_empty() {
                    prefix.push('/');
                }
                prefix.push_str(seg);
                let norm = slug_tag(&prefix);
                if seen.insert(norm) {
                    map.entry(prefix.clone()).or_default().push(n);
                }
            }
        }
    }
    map
}

pub fn render_site(vault: &VaultBuildOutput, cfg: &SiteConfig) -> Result<SiteOutput, WebError> {
    let effective_mods = effective_modules(cfg);
    let show_modules = modules_enabled(cfg, &effective_mods);
    let modules_json = serde_json::to_string(&effective_mods)?;
    let modules_meta_json = serde_json::to_string(&cfg.modules_ui)?;
    let secrets_json = serde_json::to_string(&cfg.secret_commands)?;
    let shell_data = ShellData {
        modules_json: &modules_json,
        modules_meta_json: &modules_meta_json,
        secrets_json: &secrets_json,
        modules_visible: show_modules,
    };
    let compiled_modules = if show_modules {
        templates::compile_modules(&effective_mods)
    } else {
        Vec::new()
    };
    let notes_by_id: HashMap<String, &ParsedNote> =
        vault.notes.iter().map(|n| (n.note_id.clone(), n)).collect();
    let ctx = RenderContext {
        notes_by_id: &notes_by_id,
        base_prefix: &cfg.base_path,
        image_assets: &cfg.image_assets,
    };

    let folder_tree = collect_folder_tree(&vault.notes);
    let content_pages: Vec<(String, Vec<u8>)> = vault
        .notes
        .par_iter()
        .map(|note| {
            let listing = note
                .slug
                .strip_suffix("/index")
                .map(|prefix| build_folder_listing(prefix, &folder_tree))
                .unwrap_or_default();
            let html = templates::render_content_page(
                note,
                &ctx,
                cfg,
                &compiled_modules,
                &listing,
                &shell_data,
            );
            (note_output_path(&note.slug), html.into_bytes())
        })
        .collect();

    let generated_folders: Vec<(&String, &FolderNode<'_>)> = folder_tree
        .iter()
        .filter(|(_, node)| !node.has_explicit_index)
        .collect();
    let folder_pages: Vec<(String, Vec<u8>)> = generated_folders
        .par_iter()
        .map(|(slug, node)| {
            let listing = build_folder_listing(slug, &folder_tree);
            let html = templates::render_folder_page(
                slug,
                &node.title,
                &listing,
                cfg,
                &compiled_modules,
                &shell_data,
            );
            (format!("{slug}/index.html"), html.into_bytes())
        })
        .collect();

    let tag_map = collect_tags(&vault.notes);
    let tag_pages: Vec<(String, Vec<u8>)> = tag_map
        .iter()
        .collect::<Vec<_>>()
        .par_iter()
        .map(|(tag, entries)| {
            let html = templates::render_tag_page(tag, entries, cfg, &shell_data);
            (format!("tags/{}.html", slug_tag(tag)), html.into_bytes())
        })
        .collect();

    let mut files = BTreeMap::new();
    let page_count = content_pages.len() as u32;
    let folder_page_count = folder_pages.len() as u32;
    let tag_page_count = tag_pages.len() as u32;

    for (p, b) in content_pages {
        files.insert(p, b);
    }
    for (p, b) in folder_pages {
        files.entry(p).or_insert(b);
    }
    for (p, b) in tag_pages {
        files.insert(p, b);
    }
    files.insert(
        "tags/index.html".into(),
        templates::render_tag_index_page(&tag_map, cfg, &shell_data).into_bytes(),
    );

    let mut redirect_count = 0u32;
    for note in &vault.notes {
        let target_href = href_for_slug(&cfg.base_path, &note.slug);
        for alias in note
            .frontmatter
            .aliases
            .iter()
            .chain(&note.frontmatter.permalink)
        {
            let alias_slug = slugify_file_path(alias, true);
            if alias_slug.is_empty() || alias_slug == note.slug {
                continue;
            }
            let out_path = note_output_path(&alias_slug);
            if let std::collections::btree_map::Entry::Vacant(e) = files.entry(out_path) {
                e.insert(templates::render_redirect_page(&target_href).into_bytes());
                redirect_count += 1;
            }
        }
    }

    files.insert(".nojekyll".into(), Vec::new());
    files.insert(
        "404.html".into(),
        templates::render_not_found_page(cfg, &shell_data).into_bytes(),
    );
    files.insert(
        "offline.html".into(),
        templates::render_offline_page(cfg).into_bytes(),
    );
    files.insert(
        "sitemap.xml".into(),
        templates::render_sitemap_xml(&vault.notes, cfg).into_bytes(),
    );
    files.insert(
        "index.xml".into(),
        templates::render_rss_xml(&vault.notes, cfg).into_bytes(),
    );
    files.insert(
        "manifest.webmanifest".into(),
        templates::render_manifest_webmanifest(cfg).into_bytes(),
    );
    files.insert("sw.js".into(), templates::render_sw_js(cfg).into_bytes());
    if cfg.emit_edge_headers {
        files.insert(
            "_headers".into(),
            templates::render_edge_headers(cfg).into_bytes(),
        );
    }
    files.insert(
        "static/style.css".into(),
        templates::STYLE_CSS.as_bytes().to_vec(),
    );
    files.insert(
        "static/early.js".into(),
        templates::EARLY_JS.as_bytes().to_vec(),
    );
    files.insert(
        "static/app.js".into(),
        templates::APP_JS.as_bytes().to_vec(),
    );

    let content_index = build_content_index(vault);
    let search_index = build_search_index(vault);
    let explorer_tree = build_explorer_tree(&vault.notes, cfg);
    files.insert(
        "static/contentIndex.json".into(),
        serde_json::to_vec(&content_index)?,
    );
    files.insert(
        "static/searchIndex.json".into(),
        serde_json::to_vec(&search_index)?,
    );
    files.insert(
        "static/explorerTree.json".into(),
        serde_json::to_vec(&explorer_tree)?,
    );

    if !cfg.quiz_modules.is_empty() {
        let asset_ver = templates::asset_fingerprint();
        files.insert(
            "static/quiz-engine/quiz.css".into(),
            quiz::QUIZ_CSS.as_bytes().to_vec(),
        );
        files.insert(
            "static/quiz-engine/quiz.js".into(),
            quiz::QUIZ_JS.as_bytes().to_vec(),
        );
        for qm in &cfg.quiz_modules {
            let norm_code = normalize_code(&qm.course_code);
            let notes_url = effective_mods
                .iter()
                .find(|m| {
                    m.id == qm.id
                        || (!norm_code.is_empty() && normalize_code(&m.course_code) == norm_code)
                })
                .map(|m| m.notes_url.as_str())
                .unwrap_or("");
            let html = quiz::render_quiz_module_html(qm, cfg, notes_url, asset_ver);
            let dir = format!("static/{}-module", qm.id);
            files.insert(format!("{dir}/index.html"), html.into_bytes());
            files.insert(format!("{dir}/data.json"), serde_json::to_vec(qm)?);
        }
    }

    Ok(SiteOutput {
        files,
        page_count,
        folder_page_count,
        tag_page_count,
        redirect_count,
    })
}

fn normalize_code(raw: &str) -> String {
    raw.chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .flat_map(char::to_uppercase)
        .collect()
}

pub fn write_site(output: &SiteOutput, out_dir: &Path) -> Result<u32, WebError> {
    fs::create_dir_all(out_dir)?;
    let mut written = 0u32;
    for (rel, bytes) in &output.files {
        let dest = out_dir.join(rel);
        if let Some(parent) = dest.parent() {
            fs::create_dir_all(parent)?;
        }
        let needs_write = match fs::read(&dest) {
            Ok(existing) => existing != *bytes,
            Err(_) => true,
        };
        if needs_write {
            fs::write(&dest, bytes)?;
            written += 1;
        }
    }
    Ok(written)
}
