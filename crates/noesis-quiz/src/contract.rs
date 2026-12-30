#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum QuizError {
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    #[error("json error in {path}: {message}")]
    Json { path: String, message: String },
    #[error("invalid quiz data: {0}")]
    Invalid(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum QuizSectionGroup {
    Vize,
    Final,
    Karma,
    Ek,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuizOption {
    pub key: String,
    pub text: String,
    pub is_correct: bool,
    pub explanation: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuizQuestion {
    pub id: String,
    pub section_id: String,
    pub domain_name: String,
    pub stem: String,
    pub options: Vec<QuizOption>,
    pub correct_key: String,
    pub overall_explanation: String,
    pub tooltips: BTreeMap<String, String>,
    pub highlighted: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuizSection {
    pub id: String,
    pub title: String,
    pub short_title: String,
    pub group: QuizSectionGroup,
    pub question_count: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuizSimulationConfig {
    pub total_questions: u32,
    pub core_question_count: u32,
    pub core_section_ids: Vec<String>,
    pub advanced_section_ids: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuizModule {
    pub id: String,
    pub course_code: String,
    pub title: String,
    pub period_label: String,
    pub subtitle: String,
    pub icon_type: String,
    pub sections: Vec<QuizSection>,
    pub questions: Vec<QuizQuestion>,
    pub simulation: Option<QuizSimulationConfig>,
    pub source_schema: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImportReport {
    pub module_id: String,
    pub course_code: String,
    pub raw_count: u32,
    pub deduped_count: u32,
    pub duplicates_removed: u32,
    pub section_count: u32,
    pub empty_stems: u32,
    pub invalid_correct: u32,
}
