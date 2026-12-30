#![forbid(unsafe_code)]

use noesis_core::{VaultBuildOutput, nfc};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::process::Command;
use std::time::UNIX_EPOCH;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct DateLedgerEntry {
    pub created: String,
    pub updated: String,
    pub content_blake3: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DateLedger {
    #[serde(default = "default_version")]
    pub version: u32,
    #[serde(default)]
    pub entries: BTreeMap<String, DateLedgerEntry>,
}

fn default_version() -> u32 {
    1
}

impl Default for DateLedger {
    fn default() -> Self {
        Self {
            version: 1,
            entries: BTreeMap::new(),
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct DateApplyStats {
    pub from_frontmatter: u32,
    pub from_ledger: u32,
    pub newly_locked: u32,
    pub content_updated: u32,
}

#[derive(Debug, Clone, Default)]
pub struct SeedStats {
    pub scanned_git_files: u32,
    pub seeded_created: u32,
    pub skipped_frontmatter: u32,
}

pub fn unix_secs_to_ymd(secs: u64) -> String {
    let z = (secs / 86_400) as i64 + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = if m <= 2 { y + 1 } else { y };
    format!("{year:04}-{m:02}-{d:02}")
}

fn fs_dates_for_path(path: &Path) -> (Option<String>, Option<String>) {
    let Ok(meta) = fs::metadata(path) else {
        return (None, None);
    };
    let mtime_secs = meta
        .modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_secs());
    let btime_secs = meta
        .created()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_secs())
        .filter(|&s| s > 0);
    let created_secs = match (btime_secs, mtime_secs) {
        (Some(b), Some(m)) => Some(b.min(m)),
        (Some(b), None) => Some(b),
        (None, Some(m)) => Some(m),
        (None, None) => None,
    };
    (
        created_secs.map(unix_secs_to_ymd),
        mtime_secs.map(unix_secs_to_ymd),
    )
}

pub fn load_ledger(path: &Path) -> DateLedger {
    fs::read_to_string(path)
        .ok()
        .and_then(|raw| serde_json::from_str(&raw).ok())
        .unwrap_or_default()
}

pub fn save_ledger_atomic(path: &Path, ledger: &DateLedger) -> Result<(), std::io::Error> {
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)?;
    }
    let tmp = path.with_extension("json.tmp");
    let bytes = serde_json::to_vec_pretty(ledger)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
    fs::write(&tmp, bytes)?;
    fs::rename(&tmp, path)?;
    Ok(())
}

pub fn apply_dates(
    vault: &mut VaultBuildOutput,
    vault_root: &Path,
    raw_hashes: &BTreeMap<String, String>,
    ledger_path: &Path,
) -> Result<DateApplyStats, std::io::Error> {
    let mut ledger = load_ledger(ledger_path);
    let mut dirty = false;
    let mut stats = DateApplyStats::default();

    for note in &mut vault.notes {
        let key = note.vault_path.clone();
        let content_hash = raw_hashes.get(&key).cloned().unwrap_or_default();
        let full_path = vault_root.join(&key);
        let (fs_created, fs_updated) = fs_dates_for_path(&full_path);
        let existing = ledger.entries.get(&key).cloned();

        let resolved_created = if let Some(fm_created) = note.frontmatter.created.clone() {
            stats.from_frontmatter += 1;
            Some(fm_created)
        } else if let Some(ref prev) = existing {
            stats.from_ledger += 1;
            Some(prev.created.clone())
        } else if let Some(fc) = fs_created.clone() {
            stats.newly_locked += 1;
            Some(fc)
        } else {
            None
        };

        let resolved_updated = if let Some(fm_updated) = note.frontmatter.updated.clone() {
            Some(fm_updated)
        } else if let Some(ref prev) = existing {
            if prev.content_blake3 == content_hash || content_hash.is_empty() {
                Some(prev.updated.clone())
            } else {
                stats.content_updated += 1;
                fs_updated
                    .clone()
                    .or_else(|| resolved_created.clone())
                    .or_else(|| Some(prev.updated.clone()))
            }
        } else {
            resolved_created.clone().or(fs_updated)
        };

        if let Some(ref c) = resolved_created {
            note.frontmatter.created = Some(c.clone());
        }
        if let Some(ref u) = resolved_updated {
            note.frontmatter.updated = Some(u.clone());
        }

        if let (Some(c), Some(u)) = (resolved_created, resolved_updated) {
            let next_entry = DateLedgerEntry {
                created: c,
                updated: u,
                content_blake3: content_hash,
            };
            if existing.as_ref() != Some(&next_entry) {
                ledger.entries.insert(key, next_entry);
                dirty = true;
            }
        }
    }

    if dirty {
        save_ledger_atomic(ledger_path, &ledger)?;
    }

    Ok(stats)
}

pub fn seed_from_git(
    repo_path: &Path,
    vault: &VaultBuildOutput,
    vault_root: &Path,
    raw_hashes: &BTreeMap<String, String>,
    ledger_path: &Path,
) -> Result<SeedStats, String> {
    let output = Command::new("git")
        .arg("-C")
        .arg(repo_path)
        .arg("-c")
        .arg("core.quotepath=false")
        .args([
            "log",
            "--diff-filter=A",
            "--format=COMMIT:%cs",
            "--name-only",
        ])
        .output()
        .map_err(|e| format!("failed to run git log: {e}"))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!("git log failed: {}", stderr.trim()));
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    let mut by_rel: BTreeMap<String, String> = BTreeMap::new();
    let mut by_base_all: BTreeMap<String, (String, u32)> = BTreeMap::new();
    let mut current_date = String::new();

    for line in stdout.lines() {
        let trimmed = line.trim();
        if let Some(d) = trimmed.strip_prefix("COMMIT:") {
            current_date = d.trim().to_owned();
            continue;
        }
        if trimmed.is_empty() || current_date.is_empty() {
            continue;
        }
        if !trimmed.to_ascii_lowercase().ends_with(".md") {
            continue;
        }
        let norm = nfc(trimmed.trim_start_matches("content/"));
        let keep_older = |slot: &mut String, candidate: &str| {
            if candidate < slot.as_str() {
                *slot = candidate.to_owned();
            }
        };
        by_rel
            .entry(norm.clone())
            .and_modify(|cur| keep_older(cur, &current_date))
            .or_insert_with(|| current_date.clone());

        let base = norm.rsplit('/').next().unwrap_or(&norm).to_lowercase();
        by_base_all
            .entry(base)
            .and_modify(|(cur, count)| {
                keep_older(cur, &current_date);
                *count += 1;
            })
            .or_insert_with(|| (current_date.clone(), 1));
    }

    let mut ledger = load_ledger(ledger_path);
    let mut stats = SeedStats {
        scanned_git_files: by_rel.len() as u32,
        ..Default::default()
    };
    let mut dirty = false;

    for note in &vault.notes {
        if note.frontmatter.created.is_some() {
            stats.skipped_frontmatter += 1;
            continue;
        }
        let key = &note.vault_path;
        let base = key.rsplit('/').next().unwrap_or(key).to_lowercase();
        let git_date = by_rel.get(key).cloned().or_else(|| {
            by_base_all
                .get(&base)
                .filter(|(_, count)| *count == 1)
                .map(|(d, _)| d.clone())
        });
        let Some(gd) = git_date else {
            continue;
        };
        let content_hash = raw_hashes.get(key).cloned().unwrap_or_default();
        let (fs_created, fs_updated) = fs_dates_for_path(&vault_root.join(key));

        let should_seed = match ledger.entries.get(key) {
            Some(existing) => gd < existing.created,
            None => true,
        };
        if should_seed {
            let best_created = match fs_created {
                Some(fc) if fc < gd => fc,
                _ => gd,
            };
            let existing_updated = ledger
                .entries
                .get(key)
                .map(|e| e.updated.clone())
                .or(fs_updated)
                .unwrap_or_else(|| best_created.clone());
            let final_updated = if existing_updated < best_created {
                best_created.clone()
            } else {
                existing_updated
            };
            ledger.entries.insert(
                key.clone(),
                DateLedgerEntry {
                    created: best_created,
                    updated: final_updated,
                    content_blake3: content_hash,
                },
            );
            stats.seeded_created += 1;
            dirty = true;
        }
    }

    if dirty {
        save_ledger_atomic(ledger_path, &ledger).map_err(|e| e.to_string())?;
    }

    Ok(stats)
}

#[cfg(test)]
mod tests {
    use super::*;
    use noesis_core::{NoesisEngine, RawNoteInput, VaultConfig};
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_dir(name: &str) -> std::path::PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos());
        let dir = std::env::temp_dir().join(format!("noesis-dates-test-{name}-{nanos}"));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn converts_unix_epochs_to_iso_dates() {
        assert_eq!(unix_secs_to_ymd(0), "1970-01-01");
        assert_eq!(unix_secs_to_ymd(1_709_164_800), "2024-02-29");
        assert_eq!(unix_secs_to_ymd(1_798_588_800), "2026-12-30");
    }

    #[test]
    fn locks_created_date_and_only_bumps_updated_on_content_change() {
        let root = temp_dir("lock");
        let ledger_path = root.join(".noesis-dates.json");
        let note_rel = "a.md".to_owned();
        let note_path = root.join(&note_rel);
        let md_v1 = "# Note A\nInitial body";
        fs::write(&note_path, md_v1).unwrap();

        let hash_v1 = blake3::hash(md_v1.as_bytes()).to_hex().to_string();
        let mut raw_hashes = BTreeMap::new();
        raw_hashes.insert(note_rel.clone(), hash_v1.clone());

        let mut initial_ledger = DateLedger::default();
        initial_ledger.entries.insert(
            note_rel.clone(),
            DateLedgerEntry {
                created: "2024-05-10".into(),
                updated: "2024-05-10".into(),
                content_blake3: hash_v1,
            },
        );
        save_ledger_atomic(&ledger_path, &initial_ledger).unwrap();

        let mut vault = NoesisEngine::build_vault(
            vec![RawNoteInput {
                vault_path: note_rel.clone(),
                markdown: md_v1.into(),
            }],
            vec![],
            &VaultConfig::default(),
        );
        let st1 = apply_dates(&mut vault, &root, &raw_hashes, &ledger_path).unwrap();
        assert_eq!(st1.from_ledger, 1);
        assert_eq!(st1.content_updated, 0);
        assert_eq!(
            vault.notes[0].frontmatter.created.as_deref(),
            Some("2024-05-10")
        );
        assert_eq!(
            vault.notes[0].frontmatter.updated.as_deref(),
            Some("2024-05-10")
        );

        let md_v2 = "# Note A\nEdited body";
        fs::write(&note_path, md_v2).unwrap();
        raw_hashes.insert(
            note_rel.clone(),
            blake3::hash(md_v2.as_bytes()).to_hex().to_string(),
        );
        let mut vault2 = NoesisEngine::build_vault(
            vec![RawNoteInput {
                vault_path: note_rel.clone(),
                markdown: md_v2.into(),
            }],
            vec![],
            &VaultConfig::default(),
        );
        let st2 = apply_dates(&mut vault2, &root, &raw_hashes, &ledger_path).unwrap();
        assert_eq!(st2.content_updated, 1);
        assert_eq!(
            vault2.notes[0].frontmatter.created.as_deref(),
            Some("2024-05-10")
        );
        assert_ne!(
            vault2.notes[0].frontmatter.updated.as_deref(),
            Some("2024-05-10")
        );

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn frontmatter_created_always_wins_over_ledger() {
        let root = temp_dir("fm");
        let ledger_path = root.join(".noesis-dates.json");
        let note_rel = "b.md".to_owned();
        let md = "---\ncreated: 2023-01-15\n---\nBody";
        fs::write(root.join(&note_rel), md).unwrap();

        let mut initial_ledger = DateLedger::default();
        initial_ledger.entries.insert(
            note_rel.clone(),
            DateLedgerEntry {
                created: "2026-12-30".into(),
                updated: "2026-12-30".into(),
                content_blake3: "old".into(),
            },
        );
        save_ledger_atomic(&ledger_path, &initial_ledger).unwrap();

        let mut raw_hashes = BTreeMap::new();
        raw_hashes.insert(
            note_rel.clone(),
            blake3::hash(md.as_bytes()).to_hex().to_string(),
        );
        let mut vault = NoesisEngine::build_vault(
            vec![RawNoteInput {
                vault_path: note_rel,
                markdown: md.into(),
            }],
            vec![],
            &VaultConfig::default(),
        );
        let st = apply_dates(&mut vault, &root, &raw_hashes, &ledger_path).unwrap();
        assert_eq!(st.from_frontmatter, 1);
        assert_eq!(
            vault.notes[0].frontmatter.created.as_deref(),
            Some("2023-01-15")
        );

        let _ = fs::remove_dir_all(&root);
    }
}
