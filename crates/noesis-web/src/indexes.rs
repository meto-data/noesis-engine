#![forbid(unsafe_code)]

use crate::config::SiteConfig;
use noesis_core::{
    LinkStatus, ParsedNote, VaultBuildOutput, cmp_turkish_natural, simplify_slug, slug_tag,
    tr_lower,
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContentIndexEntry {
    pub slug: String,
    #[serde(rename = "filePath")]
    pub file_path: String,
    pub title: String,
    pub links: Vec<String>,
    pub tags: Vec<String>,
    #[serde(rename = "courseCodes")]
    pub course_codes: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchIndexEntry {
    pub slug: String,
    pub title: String,
    pub tags: Vec<String>,
    pub content: String,
    #[serde(rename = "isConcept")]
    pub is_concept: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExplorerNode {
    pub name: String,
    pub title: String,
    pub slug: String,
    #[serde(rename = "isFolder")]
    pub is_folder: bool,
    pub children: Vec<ExplorerNode>,
}

pub fn build_content_index(vault: &VaultBuildOutput) -> BTreeMap<String, ContentIndexEntry> {
    let mut out = BTreeMap::new();
    for note in &vault.notes {
        let mut links = BTreeSet::new();
        for l in &note.outgoing_links {
            if matches!(
                l.status,
                LinkStatus::Resolved | LinkStatus::AmbiguousTieBroken | LinkStatus::HeadingMissing
            ) && let Some(slug) = &l.target_slug
            {
                links.insert(simplify_slug(slug));
            }
        }
        let tags: Vec<String> = note.tags.iter().map(|t| slug_tag(t)).collect();
        out.insert(
            note.slug.clone(),
            ContentIndexEntry {
                slug: note.slug.clone(),
                file_path: note.vault_path.clone(),
                title: note.title.clone(),
                links: links.into_iter().collect(),
                tags,
                course_codes: note.course_codes.clone(),
            },
        );
    }
    out
}

pub fn build_search_index(vault: &VaultBuildOutput) -> BTreeMap<String, SearchIndexEntry> {
    let mut out = BTreeMap::new();
    for note in &vault.notes {
        let tags: Vec<String> = note.tags.iter().map(|t| slug_tag(t)).collect();
        out.insert(
            note.slug.clone(),
            SearchIndexEntry {
                slug: note.slug.clone(),
                title: note.title.clone(),
                tags,
                content: note.plain_text.raw_plain.clone(),
                is_concept: note.frontmatter.is_concept,
            },
        );
    }
    out
}

fn strip_numeric_prefix(name: &str) -> String {
    let trimmed = name.trim();
    let digits = trimmed.bytes().take_while(u8::is_ascii_digit).count();
    let after = if digits > 0 {
        let rest = trimmed[digits..].trim_start();
        if let Some(tail) = rest.strip_prefix('-') {
            tail.trim_start()
        } else {
            trimmed
        }
    } else {
        trimmed
    };
    tr_lower(after)
}

fn is_hidden_folder(segment: &str, cfg: &SiteConfig) -> bool {
    let cleaned = strip_numeric_prefix(segment);
    cfg.explorer_hidden_folders
        .iter()
        .any(|h| tr_lower(h) == cleaned)
}

#[derive(Default)]
struct TreeBuilder {
    title: Option<String>,
    slug: Option<String>,
    folders: BTreeMap<String, TreeBuilder>,
    files: Vec<(String, String, String)>,
}

impl TreeBuilder {
    fn into_children(self, cfg: &SiteConfig) -> Vec<ExplorerNode> {
        let mut nodes = Vec::new();
        for (name, child) in self.folders {
            if is_hidden_folder(&name, cfg) {
                continue;
            }
            let title = child.title.clone().unwrap_or_else(|| name.clone());
            let slug = child.slug.clone().unwrap_or_default();
            let children = child.into_children(cfg);
            if children.is_empty() && slug.is_empty() {
                continue;
            }
            nodes.push(ExplorerNode {
                name,
                title,
                slug,
                is_folder: true,
                children,
            });
        }
        nodes.sort_by(|a, b| cmp_turkish_natural(&a.title, &b.title));
        let mut file_nodes: Vec<ExplorerNode> = self
            .files
            .into_iter()
            .map(|(name, title, slug)| ExplorerNode {
                name,
                title,
                slug,
                is_folder: false,
                children: Vec::new(),
            })
            .collect();
        file_nodes.sort_by(|a, b| cmp_turkish_natural(&a.title, &b.title));
        nodes.extend(file_nodes);
        nodes
    }
}

pub fn build_explorer_tree(notes: &[ParsedNote], cfg: &SiteConfig) -> Vec<ExplorerNode> {
    let mut root = TreeBuilder::default();
    for note in notes {
        if note.slug == "index" {
            continue;
        }
        let segments: Vec<&str> = note.vault_path.split('/').collect();
        if segments.is_empty() {
            continue;
        }
        if segments.len() >= 2
            && segments[..segments.len() - 1]
                .iter()
                .any(|seg| is_hidden_folder(seg, cfg))
        {
            continue;
        }
        let is_folder_index = segments
            .last()
            .is_some_and(|s| s.eq_ignore_ascii_case("index.md"));
        let mut cur = &mut root;
        let folder_count = segments.len().saturating_sub(1);
        let mut slug_prefix = Vec::new();
        for seg in &segments[..folder_count] {
            slug_prefix.push(noesis_core::sluggify(seg));
            cur = cur.folders.entry((*seg).into()).or_default();
            if cur.slug.is_none() {
                cur.slug = Some(slug_prefix.join("/"));
            }
        }
        if is_folder_index {
            cur.title = Some(note.title.clone());
            cur.slug = Some(simplify_slug(&note.slug));
        } else {
            let file_name = segments.last().copied().unwrap_or_default().to_owned();
            cur.files
                .push((file_name, note.title.clone(), note.slug.clone()));
        }
    }
    root.into_children(cfg)
}
