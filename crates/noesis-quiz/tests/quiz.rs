#![forbid(unsafe_code)]

use noesis_quiz::{
    QuizModule, QuizOption, QuizQuestion, QuizSection, QuizSectionGroup, QuizSimulationConfig,
    UserAnswer, build_simulation_exam, evaluate_answers, import_all_modules, load_quiz_modules_dir,
    normalize_schema_a_json, normalize_schema_b_json, shuffle_options,
};
use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

fn temp_dir(label: &str) -> Result<PathBuf, std::io::Error> {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let path = std::env::temp_dir().join(format!(
        "noesis-quiz-test-{}-{}-{}",
        label,
        std::process::id(),
        nanos
    ));
    fs::create_dir_all(&path)?;
    Ok(path)
}

fn sample_question(id: &str, section_id: &str, correct_idx: usize) -> QuizQuestion {
    let labels = ["Alpha", "Beta", "Gamma", "Delta", "Epsilon"];
    let keys = ["A", "B", "C", "D", "E"];
    let mut options = Vec::new();
    for (idx, label) in labels.iter().enumerate() {
        options.push(QuizOption {
            key: keys[idx].to_string(),
            text: format!("{id}-{label}"),
            is_correct: idx == correct_idx,
            explanation: format!("exp-{id}-{label}"),
        });
    }
    QuizQuestion {
        id: id.to_string(),
        section_id: section_id.to_string(),
        domain_name: section_id.to_string(),
        stem: format!("Question prompt {id}?"),
        options,
        correct_key: keys[correct_idx].to_string(),
        overall_explanation: format!("General {id}"),
        tooltips: BTreeMap::new(),
        highlighted: false,
    }
}

fn sample_module(core_count: usize, adv_count: usize, other_count: usize) -> QuizModule {
    let mut questions = Vec::new();
    for i in 0..core_count {
        questions.push(sample_question(&format!("c{i}"), "h1", i % 5));
    }
    for i in 0..adv_count {
        questions.push(sample_question(&format!("a{i}"), "h8", i % 5));
    }
    for i in 0..other_count {
        questions.push(sample_question(&format!("k{i}"), "vize", i % 5));
    }

    let mut sections = vec![
        QuizSection {
            id: "h1".to_string(),
            title: "Week 1".to_string(),
            short_title: "W1".to_string(),
            group: QuizSectionGroup::Vize,
            question_count: core_count as u32,
        },
        QuizSection {
            id: "h8".to_string(),
            title: "Week 8".to_string(),
            short_title: "W8".to_string(),
            group: QuizSectionGroup::Final,
            question_count: adv_count as u32,
        },
    ];
    if other_count > 0 {
        sections.push(QuizSection {
            id: "vize".to_string(),
            title: "Mixed Review".to_string(),
            short_title: "Mixed".to_string(),
            group: QuizSectionGroup::Karma,
            question_count: other_count as u32,
        });
    }

    QuizModule {
        id: "demo".to_string(),
        course_code: "CS 101".to_string(),
        title: "Demo Module".to_string(),
        period_label: "Term 1".to_string(),
        subtitle: "Test".to_string(),
        icon_type: "cpu".to_string(),
        sections,
        questions,
        simulation: Some(QuizSimulationConfig {
            total_questions: 20,
            core_question_count: 10,
            core_section_ids: vec!["h1".to_string()],
            advanced_section_ids: vec!["h8".to_string()],
        }),
        source_schema: "schema-a".to_string(),
    }
}

#[test]
fn schema_a_supports_object_and_array_options_with_deterministic_ids()
-> Result<(), Box<dyn std::error::Error>> {
    let raw = r#"[
        {
            "domain_id": 7,
            "question": "Normlar hiyerarşisinde en üstte hangisi yer alır?",
            "tooltips": { "Norm": "Hukuk kuralı" },
            "options": { "E": "Genelge", "A": "Anayasa", "C": "Yönetmelik", "B": "Kanun", "D": "Tüzük" },
            "correct_option": "A",
            "explanations": {
                "A": "Doğru: Anayasa en üst normdur.",
                "B": "Yanlış: Kanun Anayasadan sonra gelir."
            },
            "overall_explanation": "Kelsen piramidi esas alınır."
        },
        {
            "question": "Dizi şıklı örnek soru?",
            "options": ["Birinci", "İkinci", "Üçüncü"],
            "correct_option": "B",
            "explanations": { "B": "İkinci doğru." }
        }
    ]"#;

    let batch = normalize_schema_a_json(raw, "test.json", "law", "h7", "Week 7")?;
    assert_eq!(batch.empty_stems, 0);
    assert_eq!(batch.invalid_correct, 0);
    assert_eq!(batch.questions.len(), 2);

    let q1 = &batch.questions[0];
    assert_eq!(q1.id, "law-h7-q001");
    assert_eq!(q1.correct_key, "A");
    assert_eq!(
        q1.options
            .iter()
            .map(|o| o.key.as_str())
            .collect::<Vec<_>>(),
        vec!["A", "B", "C", "D", "E"]
    );
    assert!(q1.options[0].is_correct);
    assert_eq!(q1.options[0].explanation, "Doğru: Anayasa en üst normdur.");
    assert_eq!(
        q1.options[1].explanation,
        "Yanlış: Kanun Anayasadan sonra gelir."
    );
    assert_eq!(q1.overall_explanation, "Kelsen piramidi esas alınır.");
    assert_eq!(
        q1.tooltips.get("Norm").map(String::as_str),
        Some("Hukuk kuralı")
    );

    let q2 = &batch.questions[1];
    assert_eq!(q2.id, "law-h7-q002");
    assert_eq!(q2.correct_key, "B");
    assert!(q2.options[1].is_correct);
    assert_eq!(q2.options[1].text, "İkinci");
    Ok(())
}

#[test]
fn schema_b_maps_indexed_fields_and_preserves_inline_markers()
-> Result<(), Box<dyn std::error::Error>> {
    let raw = r#"[
        {
            "hafta": 8,
            "kategori": "Unit 8",
            "text": "What does **CPU** stand for in _hardware_ contexts?",
            "secenekler": [
                "Central Processing Unit",
                "Control Power Utility",
                "Core Packet Updater",
                "Cached Process Unit"
            ],
            "dogruCevap": 0,
            "explanation": "CPU means **Central Processing Unit**.",
            "wrongExplanations": {
                "1": "Control Power Utility is incorrect.",
                "C": "Core Packet Updater is incorrect."
            },
            "vurgulu": true
        }
    ]"#;

    let batch = normalize_schema_b_json(raw, "h7.json", "sys", "h8", "Week 8")?;
    assert_eq!(batch.questions.len(), 1);
    let q = &batch.questions[0];
    assert_eq!(q.id, "sys-h8-q001");
    assert_eq!(
        q.stem,
        "What does **CPU** stand for in _hardware_ contexts?"
    );
    assert_eq!(q.correct_key, "A");
    assert!(q.highlighted);
    assert!(q.options[0].is_correct);
    assert_eq!(
        q.options[0].explanation,
        "CPU means **Central Processing Unit**."
    );
    assert_eq!(
        q.options[1].explanation,
        "Control Power Utility is incorrect."
    );
    assert_eq!(
        q.options[2].explanation,
        "Core Packet Updater is incorrect."
    );
    assert_eq!(q.options[3].explanation, "");
    Ok(())
}

#[test]
fn import_deduplicates_root_datas_against_section_files() -> Result<(), Box<dyn std::error::Error>>
{
    let src_root = temp_dir("src")?;
    let out_dir = temp_dir("out")?;

    fs::create_dir_all(src_root.join("systems").join("datas"))?;
    let manifest_json = r#"[
        {
            "id": "systems",
            "prefix": "sys",
            "folder": "systems",
            "data_subdir": "datas",
            "root_datas_file": "datas.json",
            "course_code": "CS 101",
            "title": "Systems Engineering",
            "period_label": "Term 1",
            "subtitle": "Core Systems Bank",
            "icon_type": "cpu",
            "schema": "schema-a",
            "sections": [
                {
                    "id": "s2",
                    "title": "Section 2",
                    "short_title": "S2",
                    "group": "vize",
                    "files": ["2.json"],
                    "week_number": 2
                },
                {
                    "id": "s3",
                    "title": "Section 3",
                    "short_title": "S3",
                    "group": "final",
                    "files": ["3.json"],
                    "week_number": 3
                }
            ],
            "core_section_ids": ["s2"],
            "advanced_section_ids": ["s3"]
        }
    ]"#;
    fs::write(src_root.join("manifest.json"), manifest_json)?;

    let s2_json = r#"[
        {
            "id": "S2_Q1",
            "domain_id": 2,
            "question": "Which data structure uses FIFO ordering?",
            "options": { "A": "Queue", "B": "Stack", "C": "Heap", "D": "Trie" },
            "correct_option": "A",
            "explanations": { "A": "Queues are first-in, first-out." }
        }
    ]"#;
    let root_dup_json = r#"[
        {
            "domain_id": 2,
            "question": "  which   data structure uses fifo ordering? ",
            "options": { "D": "Trie", "B": "Stack", "A": "Queue", "C": "Heap" },
            "correct_option": "A",
            "explanations": { "A": "Duplicate copy." }
        },
        {
            "domain_id": 3,
            "question": "Which traversal visits the root first?",
            "options": { "A": "Preorder", "B": "Inorder", "C": "Postorder", "D": "Reverse" },
            "correct_option": "A",
            "explanations": { "A": "Preorder visits root before subtrees." }
        }
    ]"#;

    fs::write(
        src_root.join("systems").join("datas").join("2.json"),
        s2_json,
    )?;
    fs::write(src_root.join("systems").join("datas.json"), root_dup_json)?;

    let reports = import_all_modules(&src_root, &out_dir)?;
    assert_eq!(reports.len(), 1);
    let report = &reports[0];
    assert_eq!(report.module_id, "systems");
    assert_eq!(report.raw_count, 3);
    assert_eq!(report.deduped_count, 2);
    assert_eq!(report.duplicates_removed, 1);
    assert_eq!(report.section_count, 2);

    let loaded = load_quiz_modules_dir(&out_dir)?;
    assert_eq!(loaded.len(), 1);
    assert_eq!(loaded[0].questions.len(), 2);
    assert_eq!(loaded[0].sections.len(), 2);

    let _ = fs::remove_dir_all(&src_root);
    let _ = fs::remove_dir_all(&out_dir);
    Ok(())
}

#[test]
fn shuffle_options_is_deterministic_and_preserves_option_integrity() {
    let original = sample_question("q1", "h1", 2);
    let s1 = shuffle_options(&original, 42);
    let s2 = shuffle_options(&original, 42);
    assert_eq!(s1, s2);

    let keys: Vec<&str> = s1.options.iter().map(|o| o.key.as_str()).collect();
    assert_eq!(keys, vec!["A", "B", "C", "D", "E"]);

    let correct_opts: Vec<&QuizOption> = s1.options.iter().filter(|o| o.is_correct).collect();
    assert_eq!(correct_opts.len(), 1);
    assert_eq!(correct_opts[0].key, s1.correct_key);
    assert_eq!(correct_opts[0].text, "q1-Gamma");
    assert_eq!(correct_opts[0].explanation, "exp-q1-Gamma");

    let mut orig_triples: Vec<(&str, bool, &str)> = original
        .options
        .iter()
        .map(|o| (o.text.as_str(), o.is_correct, o.explanation.as_str()))
        .collect();
    let mut shuf_triples: Vec<(&str, bool, &str)> = s1
        .options
        .iter()
        .map(|o| (o.text.as_str(), o.is_correct, o.explanation.as_str()))
        .collect();
    orig_triples.sort();
    shuf_triples.sort();
    assert_eq!(orig_triples, shuf_triples);
}

#[test]
fn build_simulation_exam_balances_core_advanced_and_warns_on_shortfall() {
    let full = sample_module(15, 15, 5);
    let selected = vec!["h1".to_string(), "h8".to_string(), "vize".to_string()];
    let res = build_simulation_exam(&full, &selected, 20, 10, 777);
    assert_eq!(res.questions.len(), 20);
    assert_eq!(res.core_count, 10);
    assert_eq!(res.advanced_count, 10);
    assert_eq!(res.fallback_count, 0);
    assert!(res.warnings.is_empty());

    let unique_ids: HashSet<&str> = res.questions.iter().map(|q| q.id.as_str()).collect();
    assert_eq!(unique_ids.len(), 20);

    let small = sample_module(4, 3, 2);
    let small_res = build_simulation_exam(&small, &[], 20, 10, 99);
    assert_eq!(small_res.questions.len(), 9);
    assert_eq!(small_res.core_count, 4);
    assert_eq!(small_res.advanced_count, 3);
    assert_eq!(small_res.fallback_count, 2);
    assert_eq!(small_res.warnings.len(), 1);
}

#[test]
fn evaluate_answers_computes_totals_section_scores_and_wrong_ids() {
    let module = sample_module(3, 2, 0);
    let answers = vec![
        UserAnswer {
            question_id: "c0".to_string(),
            selected_key: "a".to_string(),
        },
        UserAnswer {
            question_id: "c1".to_string(),
            selected_key: "B".to_string(),
        },
        UserAnswer {
            question_id: "c2".to_string(),
            selected_key: "A".to_string(),
        },
        UserAnswer {
            question_id: "a0".to_string(),
            selected_key: "D".to_string(),
        },
    ];

    let summary = evaluate_answers(&module, &answers);
    assert_eq!(summary.total_questions, 5);
    assert_eq!(summary.answered_count, 4);
    assert_eq!(summary.correct_count, 2);
    assert_eq!(summary.wrong_count, 2);
    assert_eq!(summary.unanswered_count, 1);
    assert_eq!(summary.accuracy_percent, 50);
    assert_eq!(summary.wrong_question_ids, vec!["c2", "a0"]);

    let h1 = &summary.section_scores[0];
    assert_eq!(h1.section_id, "h1");
    assert_eq!(h1.answered, 3);
    assert_eq!(h1.correct, 2);
    assert_eq!(h1.wrong, 1);
    assert_eq!(h1.accuracy_percent, 67);

    let h8 = &summary.section_scores[1];
    assert_eq!(h8.section_id, "h8");
    assert_eq!(h8.answered, 1);
    assert_eq!(h8.correct, 0);
    assert_eq!(h8.wrong, 1);
    assert_eq!(h8.accuracy_percent, 0);
}
