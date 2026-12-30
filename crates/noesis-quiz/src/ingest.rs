#![forbid(unsafe_code)]

use crate::contract::{
    ImportReport, QuizError, QuizModule, QuizOption, QuizQuestion, QuizSection, QuizSectionGroup,
    QuizSimulationConfig,
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs;
use std::path::Path;
use unicode_normalization::UnicodeNormalization;

const CANONICAL_KEYS: [&str; 5] = ["A", "B", "C", "D", "E"];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NormalizedBatch {
    pub questions: Vec<QuizQuestion>,
    pub empty_stems: u32,
    pub invalid_correct: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SourceSchema {
    SchemaA,
    SchemaB,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SectionImportSpec {
    pub id: String,
    pub title: String,
    pub short_title: String,
    pub group: QuizSectionGroup,
    pub files: Vec<String>,
    #[serde(default)]
    pub week_number: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModuleImportSpec {
    pub id: String,
    pub prefix: String,
    pub folder: String,
    #[serde(default = "default_data_subdir")]
    pub data_subdir: String,
    #[serde(default)]
    pub root_datas_file: Option<String>,
    #[serde(default)]
    pub course_code: String,
    pub title: String,
    #[serde(default)]
    pub period_label: String,
    #[serde(default)]
    pub subtitle: String,
    #[serde(default = "default_icon_type")]
    pub icon_type: String,
    #[serde(default = "default_source_schema")]
    pub schema: SourceSchema,
    pub sections: Vec<SectionImportSpec>,
    #[serde(default)]
    pub core_section_ids: Vec<String>,
    #[serde(default)]
    pub advanced_section_ids: Vec<String>,
}

fn default_data_subdir() -> String {
    "datas".to_string()
}

fn default_icon_type() -> String {
    "cpu".to_string()
}

fn default_source_schema() -> SourceSchema {
    SourceSchema::SchemaA
}

fn schema_label(schema: SourceSchema) -> &'static str {
    match schema {
        SourceSchema::SchemaA => "schema-a",
        SourceSchema::SchemaB => "schema-b",
    }
}

pub(crate) fn option_key_for_index(idx: usize) -> String {
    if idx < 26 {
        let ch = (b'A' + idx as u8) as char;
        ch.to_string()
    } else {
        format!("O{}", idx + 1)
    }
}

fn nfc_trim(value: &str) -> String {
    value.nfc().collect::<String>().trim().to_string()
}

fn collapse_lower(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    let mut in_space = false;
    for ch in value.nfc() {
        if ch.is_whitespace() {
            if !in_space && !out.is_empty() {
                out.push(' ');
            }
            in_space = true;
        } else {
            for lc in ch.to_lowercase() {
                out.push(lc);
            }
            in_space = false;
        }
    }
    if out.ends_with(' ') {
        out.pop();
    }
    out
}

fn content_hash_hex(stem: &str, options: &[QuizOption]) -> String {
    let norm_stem = collapse_lower(stem);
    let mut opt_norms: Vec<String> = options
        .iter()
        .map(|opt| collapse_lower(&opt.text))
        .collect();
    opt_norms.sort();
    let mut hasher = Sha256::new();
    hasher.update(norm_stem.as_bytes());
    hasher.update([0u8]);
    for opt in &opt_norms {
        hasher.update(opt.as_bytes());
        hasher.update([0u8]);
    }
    let digest = hasher.finalize();
    let mut hex = String::with_capacity(digest.len() * 2);
    for byte in digest {
        use std::fmt::Write;
        let _ = write!(hex, "{byte:02x}");
    }
    hex
}

fn value_as_non_empty_string(
    obj: &serde_json::Map<String, serde_json::Value>,
    keys: &[&str],
) -> Option<String> {
    for key in keys {
        if let Some(serde_json::Value::String(text)) = obj.get(*key) {
            let trimmed = nfc_trim(text);
            if !trimmed.is_empty() {
                return Some(trimmed);
            }
        }
    }
    None
}

fn value_as_id_string(obj: &serde_json::Map<String, serde_json::Value>) -> Option<String> {
    match obj.get("id") {
        Some(serde_json::Value::String(text)) => {
            let trimmed = nfc_trim(text);
            if trimmed.is_empty() {
                None
            } else {
                Some(trimmed)
            }
        }
        Some(serde_json::Value::Number(num)) => Some(num.to_string()),
        _ => None,
    }
}

fn value_as_u64(obj: &serde_json::Map<String, serde_json::Value>, keys: &[&str]) -> Option<u64> {
    for key in keys {
        if let Some(val) = obj.get(*key) {
            if let Some(n) = val.as_u64() {
                return Some(n);
            }
            if let Some(s) = val.as_str()
                && let Ok(n) = s.trim().parse::<u64>()
            {
                return Some(n);
            }
        }
    }
    None
}

fn value_as_bool(obj: &serde_json::Map<String, serde_json::Value>, keys: &[&str]) -> bool {
    for key in keys {
        if let Some(serde_json::Value::Bool(flag)) = obj.get(*key)
            && *flag
        {
            return true;
        }
    }
    false
}

fn extract_raw_items(value: serde_json::Value) -> Vec<serde_json::Value> {
    match value {
        serde_json::Value::Array(items) => items,
        serde_json::Value::Object(mut map) => {
            if let Some(serde_json::Value::Array(items)) = map.remove("questions") {
                items
            } else if let Some(serde_json::Value::Array(items)) = map.remove("sorular") {
                items
            } else {
                Vec::new()
            }
        }
        _ => Vec::new(),
    }
}

fn extract_string_map(
    obj: &serde_json::Map<String, serde_json::Value>,
    keys: &[&str],
) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    for key in keys {
        if let Some(serde_json::Value::Object(map)) = obj.get(*key) {
            for (k, v) in map {
                if let serde_json::Value::String(text) = v {
                    let nk = nfc_trim(k);
                    let nv = nfc_trim(text);
                    if !nk.is_empty() && !nv.is_empty() {
                        out.entry(nk).or_insert(nv);
                    }
                }
            }
        }
    }
    out
}

fn lookup_case_insensitive<'a>(map: &'a BTreeMap<String, String>, key: &str) -> Option<&'a str> {
    if let Some(v) = map.get(key) {
        return Some(v.as_str());
    }
    let upper = key.to_ascii_uppercase();
    for (k, v) in map {
        if k.to_ascii_uppercase() == upper {
            return Some(v.as_str());
        }
    }
    None
}

fn parse_raw_options(
    obj: &serde_json::Map<String, serde_json::Value>,
    schema: SourceSchema,
) -> Vec<(String, String)> {
    let field_order: &[&str] = match schema {
        SourceSchema::SchemaA => &["options", "secenekler", "choices"],
        SourceSchema::SchemaB => &["secenekler", "options", "choices"],
    };

    for field in field_order {
        match obj.get(*field) {
            Some(serde_json::Value::Array(arr)) => {
                let mut out = Vec::with_capacity(arr.len());
                for (idx, val) in arr.iter().enumerate() {
                    let text = match val {
                        serde_json::Value::String(s) => nfc_trim(s),
                        serde_json::Value::Number(n) => n.to_string(),
                        serde_json::Value::Bool(b) => b.to_string(),
                        _ => String::new(),
                    };
                    out.push((option_key_for_index(idx), text));
                }
                return out;
            }
            Some(serde_json::Value::Object(map)) => {
                let mut normalized: BTreeMap<String, String> = BTreeMap::new();
                for (k, v) in map {
                    let nk = nfc_trim(k).to_ascii_uppercase();
                    let nv = match v {
                        serde_json::Value::String(s) => nfc_trim(s),
                        serde_json::Value::Number(n) => n.to_string(),
                        serde_json::Value::Bool(b) => b.to_string(),
                        _ => String::new(),
                    };
                    if !nk.is_empty() {
                        normalized.insert(nk, nv);
                    }
                }
                let mut out = Vec::with_capacity(normalized.len());
                let mut used = HashSet::new();
                for canonical in CANONICAL_KEYS {
                    if let Some(val) = normalized.get(canonical) {
                        out.push((canonical.to_string(), val.clone()));
                        used.insert(canonical.to_string());
                    }
                }
                for (k, val) in normalized {
                    if !used.contains(&k) {
                        out.push((k, val));
                    }
                }
                return out;
            }
            _ => {}
        }
    }
    Vec::new()
}

fn resolve_correct_index(
    obj: &serde_json::Map<String, serde_json::Value>,
    raw_options: &[(String, String)],
    schema: SourceSchema,
) -> Option<usize> {
    if raw_options.is_empty() {
        return None;
    }

    let letter_candidate = value_as_non_empty_string(obj, &["correct_option"]);
    let index_candidate = value_as_u64(obj, &["dogruCevap", "correctIndex", "answer"]);

    match schema {
        SourceSchema::SchemaA => {
            if let Some(letter) = letter_candidate {
                let upper = letter.to_ascii_uppercase();
                if let Some(pos) = raw_options
                    .iter()
                    .position(|(k, _)| k.to_ascii_uppercase() == upper)
                {
                    return Some(pos);
                }
            }
            if let Some(idx) = index_candidate {
                let idx_usize = idx as usize;
                if idx_usize < raw_options.len() {
                    return Some(idx_usize);
                }
            }
            None
        }
        SourceSchema::SchemaB => {
            if let Some(idx) = index_candidate {
                let idx_usize = idx as usize;
                if idx_usize < raw_options.len() {
                    return Some(idx_usize);
                }
            }
            if let Some(letter) = letter_candidate {
                let upper = letter.to_ascii_uppercase();
                if let Some(pos) = raw_options
                    .iter()
                    .position(|(k, _)| k.to_ascii_uppercase() == upper)
                {
                    return Some(pos);
                }
            }
            None
        }
    }
}

fn make_unique_id(
    raw_id: Option<String>,
    module_prefix: &str,
    section_id: &str,
    seq: u32,
    hash_hex: &str,
    used_ids: &mut HashSet<String>,
) -> String {
    let base = match raw_id {
        Some(id) => id,
        None => format!("{module_prefix}-{section_id}-q{seq:03}"),
    };
    if used_ids.insert(base.clone()) {
        return base;
    }
    let short_hash = &hash_hex[..hash_hex.len().min(6)];
    let hashed = format!("{base}-{short_hash}");
    if used_ids.insert(hashed.clone()) {
        return hashed;
    }
    let mut counter: u32 = 2;
    loop {
        let candidate = format!("{hashed}-{counter}");
        if used_ids.insert(candidate.clone()) {
            return candidate;
        }
        counter = counter.saturating_add(1);
    }
}

struct NormalizeSpec<'a> {
    source_label: &'a str,
    module_prefix: &'a str,
    section_id: &'a str,
    default_domain_name: &'a str,
    schema: SourceSchema,
}

fn normalize_question_list(
    raw_json: &str,
    spec: &NormalizeSpec<'_>,
    used_ids: &mut HashSet<String>,
    seq_counter: &mut u32,
) -> Result<NormalizedBatch, QuizError> {
    let source_label = spec.source_label;
    let module_prefix = spec.module_prefix;
    let section_id = spec.section_id;
    let default_domain_name = spec.default_domain_name;
    let schema = spec.schema;
    let value: serde_json::Value =
        serde_json::from_str(raw_json).map_err(|err| QuizError::Json {
            path: source_label.to_string(),
            message: err.to_string(),
        })?;
    let items = extract_raw_items(value);

    let mut questions = Vec::with_capacity(items.len());
    let mut empty_stems: u32 = 0;
    let mut invalid_correct: u32 = 0;

    for item in items {
        let obj = match item {
            serde_json::Value::Object(map) => map,
            _ => {
                empty_stems = empty_stems.saturating_add(1);
                continue;
            }
        };

        let stem = match schema {
            SourceSchema::SchemaA => {
                value_as_non_empty_string(&obj, &["question", "text", "stem", "soru"])
            }
            SourceSchema::SchemaB => {
                value_as_non_empty_string(&obj, &["text", "soru", "question", "stem"])
            }
        };
        let stem = match stem {
            Some(s) => s,
            None => {
                empty_stems = empty_stems.saturating_add(1);
                continue;
            }
        };

        let raw_options = parse_raw_options(&obj, schema);
        let correct_idx = match resolve_correct_index(&obj, &raw_options, schema) {
            Some(idx) => idx,
            None => {
                invalid_correct = invalid_correct.saturating_add(1);
                continue;
            }
        };

        let explanations_map = extract_string_map(&obj, &["explanations"]);
        let wrong_explanations_map =
            extract_string_map(&obj, &["wrongExplanations", "yanlisAciklamalari"]);
        let correct_explanation_single =
            value_as_non_empty_string(&obj, &["explanation", "aciklama"]);
        let overall_explanation =
            value_as_non_empty_string(&obj, &["overall_explanation", "overallExplanation"])
                .unwrap_or_default();
        let tooltips = extract_string_map(&obj, &["tooltips"]);
        let highlighted = value_as_bool(&obj, &["vurgulu", "highlighted", "important"]);
        let domain_name = match schema {
            SourceSchema::SchemaA => {
                value_as_non_empty_string(&obj, &["domain_name", "kategori", "category"])
            }
            SourceSchema::SchemaB => {
                value_as_non_empty_string(&obj, &["kategori", "category", "domain_name"])
            }
        }
        .unwrap_or_else(|| default_domain_name.to_string());

        let mut options = Vec::with_capacity(raw_options.len());
        let mut correct_key = String::new();

        for (idx, (key, text)) in raw_options.into_iter().enumerate() {
            let is_correct = idx == correct_idx;
            if is_correct {
                correct_key = key.clone();
            }
            let idx_key = idx.to_string();
            let explanation = if is_correct {
                match schema {
                    SourceSchema::SchemaA => lookup_case_insensitive(&explanations_map, &key)
                        .or(correct_explanation_single.as_deref())
                        .unwrap_or("")
                        .to_string(),
                    SourceSchema::SchemaB => correct_explanation_single
                        .as_deref()
                        .or_else(|| lookup_case_insensitive(&explanations_map, &key))
                        .unwrap_or("")
                        .to_string(),
                }
            } else {
                wrong_explanations_map
                    .get(&idx_key)
                    .map(String::as_str)
                    .or_else(|| lookup_case_insensitive(&wrong_explanations_map, &key))
                    .or_else(|| lookup_case_insensitive(&explanations_map, &key))
                    .unwrap_or("")
                    .to_string()
            };
            options.push(QuizOption {
                key,
                text,
                is_correct,
                explanation,
            });
        }

        let hash_hex = content_hash_hex(&stem, &options);
        *seq_counter = seq_counter.saturating_add(1);
        let id = make_unique_id(
            value_as_id_string(&obj),
            module_prefix,
            section_id,
            *seq_counter,
            &hash_hex,
            used_ids,
        );

        questions.push(QuizQuestion {
            id,
            section_id: section_id.to_string(),
            domain_name,
            stem,
            options,
            correct_key,
            overall_explanation,
            tooltips,
            highlighted,
        });
    }

    Ok(NormalizedBatch {
        questions,
        empty_stems,
        invalid_correct,
    })
}

pub fn normalize_schema_a_json(
    raw_json: &str,
    source_label: &str,
    module_prefix: &str,
    section_id: &str,
    default_domain_name: &str,
) -> Result<NormalizedBatch, QuizError> {
    let mut used_ids = HashSet::new();
    let mut seq = 0u32;
    normalize_question_list(
        raw_json,
        &NormalizeSpec {
            source_label,
            module_prefix,
            section_id,
            default_domain_name,
            schema: SourceSchema::SchemaA,
        },
        &mut used_ids,
        &mut seq,
    )
}

pub fn normalize_schema_b_json(
    raw_json: &str,
    source_label: &str,
    module_prefix: &str,
    section_id: &str,
    default_domain_name: &str,
) -> Result<NormalizedBatch, QuizError> {
    let mut used_ids = HashSet::new();
    let mut seq = 0u32;
    normalize_question_list(
        raw_json,
        &NormalizeSpec {
            source_label,
            module_prefix,
            section_id,
            default_domain_name,
            schema: SourceSchema::SchemaB,
        },
        &mut used_ids,
        &mut seq,
    )
}

fn resolve_root_section<'a>(
    spec: &'a ModuleImportSpec,
    obj: &serde_json::Map<String, serde_json::Value>,
) -> &'a str {
    if let Some(sec_id) = value_as_non_empty_string(obj, &["section_id", "sectionId"])
        && let Some(found) = spec.sections.iter().find(|s| s.id == sec_id)
    {
        return found.id.as_str();
    }
    if let Some(week) = value_as_u64(obj, &["hafta", "domain_id", "week"])
        && let Some(found) = spec.sections.iter().find(|s| s.week_number == Some(week))
    {
        return found.id.as_str();
    }
    spec.sections.first().map(|s| s.id.as_str()).unwrap_or("s1")
}

pub fn import_module_from_spec(
    spec: &ModuleImportSpec,
    src_root: &Path,
    out_dir: &Path,
) -> Result<ImportReport, QuizError> {
    let module_dir = src_root.join(&spec.folder);
    if !module_dir.is_dir() {
        return Err(QuizError::Invalid(format!(
            "missing module directory: {}",
            module_dir.display()
        )));
    }
    fs::create_dir_all(out_dir)?;

    let data_dir = module_dir.join(&spec.data_subdir);
    let mut seen_hashes = HashSet::new();
    let mut used_ids = HashSet::new();
    let mut section_counts: HashMap<String, u32> = HashMap::new();
    let mut section_seqs: HashMap<String, u32> = HashMap::new();
    let mut all_questions = Vec::new();
    let mut raw_count: u32 = 0;
    let mut duplicates_removed: u32 = 0;
    let mut empty_stems: u32 = 0;
    let mut invalid_correct: u32 = 0;

    for section in &spec.sections {
        for filename in &section.files {
            let file_path = data_dir.join(filename);
            if !file_path.exists() {
                continue;
            }
            let content = fs::read_to_string(&file_path)?;
            let label = file_path.display().to_string();
            let seq_entry = section_seqs.entry(section.id.clone()).or_insert(0);
            let batch = normalize_question_list(
                &content,
                &NormalizeSpec {
                    source_label: &label,
                    module_prefix: &spec.prefix,
                    section_id: &section.id,
                    default_domain_name: &section.title,
                    schema: spec.schema,
                },
                &mut used_ids,
                seq_entry,
            )?;
            raw_count = raw_count
                .saturating_add(batch.questions.len() as u32)
                .saturating_add(batch.empty_stems)
                .saturating_add(batch.invalid_correct);
            empty_stems = empty_stems.saturating_add(batch.empty_stems);
            invalid_correct = invalid_correct.saturating_add(batch.invalid_correct);

            for q in batch.questions {
                let hash = content_hash_hex(&q.stem, &q.options);
                if seen_hashes.insert(hash) {
                    let count = section_counts.entry(q.section_id.clone()).or_insert(0);
                    *count = count.saturating_add(1);
                    all_questions.push(q);
                } else {
                    duplicates_removed = duplicates_removed.saturating_add(1);
                }
            }
        }
    }

    if let Some(root_file) = &spec.root_datas_file {
        let root_path = module_dir.join(root_file);
        if root_path.exists() {
            let content = fs::read_to_string(&root_path)?;
            let label = root_path.display().to_string();
            let root_val: serde_json::Value =
                serde_json::from_str(&content).map_err(|err| QuizError::Json {
                    path: label.clone(),
                    message: err.to_string(),
                })?;
            let items = extract_raw_items(root_val);
            for item in items {
                let section_id = match &item {
                    serde_json::Value::Object(map) => resolve_root_section(spec, map),
                    _ => spec.sections.first().map(|s| s.id.as_str()).unwrap_or("s1"),
                };
                let section_title = spec
                    .sections
                    .iter()
                    .find(|s| s.id == section_id)
                    .map(|s| s.title.as_str())
                    .unwrap_or(spec.title.as_str());
                let single_json =
                    serde_json::to_string(&vec![item]).map_err(|err| QuizError::Json {
                        path: label.clone(),
                        message: err.to_string(),
                    })?;
                let seq_entry = section_seqs.entry(section_id.to_string()).or_insert(0);
                let batch = normalize_question_list(
                    &single_json,
                    &NormalizeSpec {
                        source_label: &label,
                        module_prefix: &spec.prefix,
                        section_id,
                        default_domain_name: section_title,
                        schema: spec.schema,
                    },
                    &mut used_ids,
                    seq_entry,
                )?;
                raw_count = raw_count
                    .saturating_add(batch.questions.len() as u32)
                    .saturating_add(batch.empty_stems)
                    .saturating_add(batch.invalid_correct);
                empty_stems = empty_stems.saturating_add(batch.empty_stems);
                invalid_correct = invalid_correct.saturating_add(batch.invalid_correct);

                for q in batch.questions {
                    let hash = content_hash_hex(&q.stem, &q.options);
                    if seen_hashes.insert(hash) {
                        let count = section_counts.entry(q.section_id.clone()).or_insert(0);
                        *count = count.saturating_add(1);
                        all_questions.push(q);
                    } else {
                        duplicates_removed = duplicates_removed.saturating_add(1);
                    }
                }
            }
        }
    }

    let mut sections = Vec::new();
    for section in &spec.sections {
        let count = section_counts.get(&section.id).copied().unwrap_or(0);
        if count > 0 {
            sections.push(QuizSection {
                id: section.id.clone(),
                title: section.title.clone(),
                short_title: section.short_title.clone(),
                group: section.group,
                question_count: count,
            });
        }
    }

    let module = QuizModule {
        id: spec.id.clone(),
        course_code: spec.course_code.clone(),
        title: spec.title.clone(),
        period_label: spec.period_label.clone(),
        subtitle: spec.subtitle.clone(),
        icon_type: spec.icon_type.clone(),
        sections,
        questions: all_questions,
        simulation: Some(QuizSimulationConfig {
            total_questions: 20,
            core_question_count: 10,
            core_section_ids: spec.core_section_ids.clone(),
            advanced_section_ids: spec.advanced_section_ids.clone(),
        }),
        source_schema: schema_label(spec.schema).to_string(),
    };

    let final_path = out_dir.join(format!("{}.json", module.id));
    let tmp_path = out_dir.join(format!(".{}.json.tmp", module.id));
    let serialized = serde_json::to_string_pretty(&module).map_err(|err| QuizError::Json {
        path: final_path.display().to_string(),
        message: err.to_string(),
    })?;
    fs::write(&tmp_path, serialized)?;
    if let Err(err) = fs::rename(&tmp_path, &final_path) {
        let _ = fs::remove_file(&tmp_path);
        return Err(QuizError::Io(err));
    }

    Ok(ImportReport {
        module_id: module.id,
        course_code: module.course_code,
        raw_count,
        deduped_count: module.questions.len() as u32,
        duplicates_removed,
        section_count: module.sections.len() as u32,
        empty_stems,
        invalid_correct,
    })
}

pub fn import_all_modules(src_root: &Path, out_dir: &Path) -> Result<Vec<ImportReport>, QuizError> {
    if !src_root.is_dir() {
        return Err(QuizError::Invalid(format!(
            "source root is not a directory: {}",
            src_root.display()
        )));
    }
    let manifest_path = src_root.join("manifest.json");
    if !manifest_path.is_file() {
        return Err(QuizError::Invalid(format!(
            "missing quiz import manifest: {}",
            manifest_path.display()
        )));
    }
    let raw = fs::read_to_string(&manifest_path)?;
    let specs: Vec<ModuleImportSpec> =
        serde_json::from_str(&raw).map_err(|err| QuizError::Json {
            path: manifest_path.display().to_string(),
            message: err.to_string(),
        })?;
    fs::create_dir_all(out_dir)?;

    let mut reports = Vec::with_capacity(specs.len());
    for spec in &specs {
        reports.push(import_module_from_spec(spec, src_root, out_dir)?);
    }
    Ok(reports)
}

pub fn load_quiz_modules_dir(dir: &Path) -> Result<Vec<QuizModule>, QuizError> {
    if !dir.is_dir() {
        return Err(QuizError::Invalid(format!(
            "quiz module directory does not exist: {}",
            dir.display()
        )));
    }
    let mut modules = Vec::new();
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let file_name = match path.file_name().and_then(|s| s.to_str()) {
            Some(name) => name,
            None => continue,
        };
        if file_name.starts_with('.') {
            continue;
        }
        let is_json = path
            .extension()
            .and_then(|s| s.to_str())
            .map(|ext| ext.eq_ignore_ascii_case("json"))
            .unwrap_or(false);
        if !is_json {
            continue;
        }
        let content = fs::read_to_string(&path)?;
        let module: QuizModule = serde_json::from_str(&content).map_err(|err| QuizError::Json {
            path: path.display().to_string(),
            message: err.to_string(),
        })?;
        modules.push(module);
    }
    modules.sort_by(|a, b| a.id.cmp(&b.id));
    Ok(modules)
}
