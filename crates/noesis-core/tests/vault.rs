#![forbid(unsafe_code)]

use noesis_core::*;
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

fn walk_vault(root: &Path, dir: &Path, notes: &mut Vec<RawNoteInput>, media: &mut Vec<String>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let Some(name) = entry.file_name().to_str().map(str::to_owned) else {
            continue;
        };
        if name.starts_with('.') {
            continue;
        }
        let Ok(rel_os) = path.strip_prefix(root) else {
            continue;
        };
        let Some(relative) = rel_os.to_str() else {
            continue;
        };
        let Ok(kind) = entry.file_type() else {
            continue;
        };
        if kind.is_symlink() {
            continue;
        }
        if kind.is_dir() {
            walk_vault(root, &path, notes, media);
        } else if kind.is_file() {
            if relative.ends_with(".md") {
                if let Ok(markdown) = fs::read_to_string(&path) {
                    notes.push(RawNoteInput {
                        vault_path: relative.replace('\\', "/"),
                        markdown,
                    });
                }
            } else {
                media.push(relative.replace('\\', "/"));
            }
        }
    }
}

#[test]
fn real_vault_env_smoke() {
    let Ok(raw_root) = std::env::var("NOESIS_REAL_VAULT") else {
        return;
    };
    let root = PathBuf::from(raw_root.trim());
    if !root.is_dir() {
        return;
    }
    let mut notes = Vec::new();
    let mut media = Vec::new();
    walk_vault(&root, &root, &mut notes, &mut media);
    let input_count = notes.len();
    let vault = NoesisEngine::build_vault(notes, media, &VaultConfig::default());
    assert_eq!(vault.parsed_count as usize, input_count);
    assert_eq!(vault.notes.len() + vault.draft_count as usize, input_count);
    assert!(vault.notes.iter().all(|n| n.frontmatter.published()));
    let unique_edges: HashSet<_> = vault
        .graph
        .edges
        .iter()
        .map(|e| (&e.source, &e.target))
        .collect();
    assert_eq!(unique_edges.len(), vault.graph.edges.len());
}
