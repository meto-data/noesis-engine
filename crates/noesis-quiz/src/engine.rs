#![forbid(unsafe_code)]

use crate::contract::{QuizModule, QuizQuestion, QuizSectionGroup};
use crate::ingest::option_key_for_index;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

struct SplitMix64 {
    state: u64,
}

impl SplitMix64 {
    fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn next_usize(&mut self, bound: usize) -> usize {
        if bound <= 1 {
            return 0;
        }
        let b = bound as u64;
        let threshold = b.wrapping_neg() % b;
        loop {
            let r = self.next_u64();
            if r >= threshold {
                return (r % b) as usize;
            }
        }
    }
}

fn shuffle_slice<T>(items: &mut [T], seed: u64) {
    let mut rng = SplitMix64::new(seed);
    for i in (1..items.len()).rev() {
        let j = rng.next_usize(i + 1);
        items.swap(i, j);
    }
}

pub fn shuffle_options(question: &QuizQuestion, seed: u64) -> QuizQuestion {
    let mut options = question.options.clone();
    shuffle_slice(&mut options, seed);
    let mut correct_key = question.correct_key.clone();
    for (idx, option) in options.iter_mut().enumerate() {
        let new_key = option_key_for_index(idx);
        if option.is_correct {
            correct_key = new_key.clone();
        }
        option.key = new_key;
    }
    QuizQuestion {
        id: question.id.clone(),
        section_id: question.section_id.clone(),
        domain_name: question.domain_name.clone(),
        stem: question.stem.clone(),
        options,
        correct_key,
        overall_explanation: question.overall_explanation.clone(),
        tooltips: question.tooltips.clone(),
        highlighted: question.highlighted,
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SimulationExamResult {
    pub questions: Vec<QuizQuestion>,
    pub core_count: u32,
    pub advanced_count: u32,
    pub fallback_count: u32,
    pub warnings: Vec<String>,
}

pub fn build_simulation_exam(
    module: &QuizModule,
    selected_section_ids: &[String],
    total_questions: u32,
    core_question_count: u32,
    seed: u64,
) -> SimulationExamResult {
    let selected_set: HashSet<&str> = if selected_section_ids.is_empty() {
        module.sections.iter().map(|s| s.id.as_str()).collect()
    } else {
        selected_section_ids.iter().map(String::as_str).collect()
    };

    let (core_sections, advanced_sections): (HashSet<&str>, HashSet<&str>) =
        match &module.simulation {
            Some(cfg) => (
                cfg.core_section_ids.iter().map(String::as_str).collect(),
                cfg.advanced_section_ids
                    .iter()
                    .map(String::as_str)
                    .collect(),
            ),
            None => {
                let mut core = HashSet::new();
                let mut advanced = HashSet::new();
                for sec in &module.sections {
                    if sec.group == QuizSectionGroup::Vize {
                        core.insert(sec.id.as_str());
                    } else {
                        advanced.insert(sec.id.as_str());
                    }
                }
                (core, advanced)
            }
        };

    let mut seen_pool_ids = HashSet::new();
    let mut core_pool: Vec<QuizQuestion> = Vec::new();
    let mut advanced_pool: Vec<QuizQuestion> = Vec::new();
    let mut other_pool: Vec<QuizQuestion> = Vec::new();

    for question in &module.questions {
        if !selected_set.contains(question.section_id.as_str()) {
            continue;
        }
        if !seen_pool_ids.insert(question.id.as_str()) {
            continue;
        }
        if core_sections.contains(question.section_id.as_str()) {
            core_pool.push(question.clone());
        } else if advanced_sections.contains(question.section_id.as_str()) {
            advanced_pool.push(question.clone());
        } else {
            other_pool.push(question.clone());
        }
    }

    shuffle_slice(&mut core_pool, seed.wrapping_add(0x1111_1111_1111_1111));
    shuffle_slice(&mut advanced_pool, seed.wrapping_add(0x2222_2222_2222_2222));
    shuffle_slice(&mut other_pool, seed.wrapping_add(0x3333_3333_3333_3333));

    let target_total = total_questions as usize;
    let target_core = (core_question_count as usize).min(target_total);

    let mut taken_ids: HashSet<String> = HashSet::new();
    let mut picked: Vec<QuizQuestion> = Vec::with_capacity(target_total);
    let mut core_count: u32 = 0;
    let mut advanced_count: u32 = 0;
    let mut fallback_count: u32 = 0;

    for question in &core_pool {
        if picked.len() >= target_core {
            break;
        }
        if taken_ids.insert(question.id.clone()) {
            picked.push(question.clone());
            core_count = core_count.saturating_add(1);
        }
    }

    for question in &advanced_pool {
        if picked.len() >= target_total {
            break;
        }
        if taken_ids.insert(question.id.clone()) {
            picked.push(question.clone());
            advanced_count = advanced_count.saturating_add(1);
        }
    }

    if picked.len() < target_total {
        let mut fallback_pool: Vec<QuizQuestion> = Vec::new();
        for question in core_pool.into_iter().chain(other_pool).chain(advanced_pool) {
            if !taken_ids.contains(&question.id) {
                fallback_pool.push(question);
            }
        }
        shuffle_slice(&mut fallback_pool, seed.wrapping_add(0x5555_5555_5555_5555));
        for question in fallback_pool {
            if picked.len() >= target_total {
                break;
            }
            if taken_ids.insert(question.id.clone()) {
                picked.push(question);
                fallback_count = fallback_count.saturating_add(1);
            }
        }
    }

    let mut warnings = Vec::new();
    if picked.len() < target_total {
        warnings.push(format!(
            "İstenen {} soru yerine havuzda bulunan {} soru seçildi.",
            total_questions,
            picked.len()
        ));
    }

    shuffle_slice(&mut picked, seed.wrapping_add(0x4444_4444_4444_4444));

    SimulationExamResult {
        questions: picked,
        core_count,
        advanced_count,
        fallback_count,
        warnings,
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UserAnswer {
    pub question_id: String,
    pub selected_key: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SectionScore {
    pub section_id: String,
    pub title: String,
    pub short_title: String,
    pub answered: u32,
    pub correct: u32,
    pub wrong: u32,
    pub accuracy_percent: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExamSummary {
    pub total_questions: u32,
    pub answered_count: u32,
    pub correct_count: u32,
    pub wrong_count: u32,
    pub unanswered_count: u32,
    pub accuracy_percent: u32,
    pub section_scores: Vec<SectionScore>,
    pub wrong_question_ids: Vec<String>,
}

fn rounded_percent(correct: u32, total: u32) -> u32 {
    if total == 0 {
        0
    } else {
        let num = (correct as u64) * 100 + (total as u64) / 2;
        (num / (total as u64)) as u32
    }
}

pub fn evaluate_answers(module: &QuizModule, answers: &[UserAnswer]) -> ExamSummary {
    let mut answer_map: HashMap<&str, String> = HashMap::new();
    for ans in answers {
        let key = ans.selected_key.trim().to_ascii_uppercase();
        if !key.is_empty() {
            answer_map.insert(ans.question_id.as_str(), key);
        }
    }

    let mut per_section: HashMap<&str, (u32, u32, u32)> = HashMap::new();
    let mut answered_count: u32 = 0;
    let mut correct_count: u32 = 0;
    let mut wrong_count: u32 = 0;
    let mut wrong_question_ids: Vec<String> = Vec::new();

    for question in &module.questions {
        if let Some(selected) = answer_map.get(question.id.as_str()) {
            answered_count = answered_count.saturating_add(1);
            let entry = per_section
                .entry(question.section_id.as_str())
                .or_insert((0, 0, 0));
            entry.0 = entry.0.saturating_add(1);
            let expected = question.correct_key.trim().to_ascii_uppercase();
            if selected == &expected {
                correct_count = correct_count.saturating_add(1);
                entry.1 = entry.1.saturating_add(1);
            } else {
                wrong_count = wrong_count.saturating_add(1);
                entry.2 = entry.2.saturating_add(1);
                wrong_question_ids.push(question.id.clone());
            }
        }
    }

    let total_questions = module.questions.len() as u32;
    let unanswered_count = total_questions.saturating_sub(answered_count);
    let accuracy_percent = rounded_percent(correct_count, answered_count);

    let mut section_scores = Vec::with_capacity(module.sections.len());
    for section in &module.sections {
        let (answered, correct, wrong) = per_section
            .get(section.id.as_str())
            .copied()
            .unwrap_or((0, 0, 0));
        section_scores.push(SectionScore {
            section_id: section.id.clone(),
            title: section.title.clone(),
            short_title: section.short_title.clone(),
            answered,
            correct,
            wrong,
            accuracy_percent: rounded_percent(correct, answered),
        });
    }

    ExamSummary {
        total_questions,
        answered_count,
        correct_count,
        wrong_count,
        unanswered_count,
        accuracy_percent,
        section_scores,
        wrong_question_ids,
    }
}
