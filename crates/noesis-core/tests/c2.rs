#![forbid(unsafe_code)]

use noesis_core::*;
use serde_json::{Value, json};
use std::collections::BTreeMap;

fn links() -> Value {
    serde_json::from_str(include_str!("link-vectors.json")).unwrap()
}
fn search_vectors() -> Value {
    serde_json::from_str(include_str!("search-vectors.json")).unwrap()
}
fn rows<'a>(v: &'a Value, key: &str) -> &'a [Value] {
    v[key].as_array().unwrap()
}
fn string<'a>(v: &'a Value, key: &str) -> &'a str {
    v[key].as_str().unwrap()
}

#[test]
fn search_normalization() {
    let data = search_vectors();
    for case in rows(&data, "normalization_cases") {
        let (tr, ascii) = search::channels(string(case, "input"));
        assert_eq!(tr, case["turkish"]);
        assert_eq!(ascii, case["ascii"]);
    }
    for case in rows(&data, "query_expression_cases") {
        let q = search::fts5_query(
            string(case, "raw_query"),
            case["prefix_last"].as_bool().unwrap(),
        );
        assert_eq!(q.tr_match, case["expected_tr"]);
        assert_eq!(q.ascii_match, case["expected_ascii"]);
    }
}
#[test]
fn ranking() {
    let data = search_vectors();
    let corpus = rows(&data, "ranking_corpus")
        .iter()
        .map(|n| RawNoteInput {
            vault_path: format!("{}.md", string(n, "note_id")),
            markdown: format!(
                "---\ntitle: {}\nis_concept: {}\n---\n{}",
                string(n, "title"),
                n["is_concept"],
                string(n, "body")
            ),
        })
        .collect();
    let vault = NoesisEngine::build_vault(corpus, vec![], &VaultConfig::default());
    for case in rows(&data, "ranking_cases") {
        let q = &case["query"];
        let hits = NoesisEngine::search(
            &vault,
            string(q, "raw_query"),
            q["limit"].as_u64().unwrap() as u32,
        );
        assert_eq!(
            json!(hits.iter().map(|h| &h.slug).collect::<Vec<_>>()),
            case["expected_order"]
        );
    }
}
#[test]
fn extraction() {
    let data = links();
    let cfg = VaultConfig::default();
    for case in rows(&data, "extraction_cases") {
        let note = NoesisEngine::parse_note_standalone(
            RawNoteInput {
                vault_path: "S.md".into(),
                markdown: string(case, "markdown").into(),
            },
            &cfg,
        );
        let fields: Vec<_> = note
            .outgoing_links
            .iter()
            .map(|l| json!({"raw_inner":l.raw_inner,"is_embed":l.is_embed}))
            .collect();
        assert_eq!(fields, rows(case, "expected"));
    }
    for case in rows(&data, "parse_cases") {
        let link = parse_link(
            string(case, "raw_inner"),
            case["is_embed"].as_bool().unwrap(),
            &cfg,
        );
        let (heading, block) = match link.fragment {
            LinkFragment::HeadingPath(h) => (h.first().cloned(), None),
            LinkFragment::BlockId(id) => (None, Some(id)),
            _ => (None, None),
        };
        assert_eq!(
            json!({"target_path":link.target_path,"is_embed":link.is_embed,"display_alias":link.display_alias,"target_heading":heading,"target_block_id":block}),
            case["expected"]
        );
    }
}
#[test]
fn resolution() {
    let data = links();
    let mut inputs = BTreeMap::new();
    for n in rows(&data, "catalog") {
        let mut markdown = format!("---\naliases: {}\n---\n", n["aliases"]);
        for h in rows(n, "headings") {
            markdown.push_str(&format!("# {}\n", h.as_str().unwrap()));
        }
        for b in rows(n, "block_ids") {
            markdown.push_str(&format!("p ^{}\n\n", b.as_str().unwrap()));
        }
        inputs.insert(
            string(n, "note_id"),
            RawNoteInput {
                vault_path: string(n, "vault_path").into(),
                markdown,
            },
        );
    }
    let cfg = VaultConfig::default();
    for case in rows(&data, "resolve_cases") {
        let src = string(case, "source_note_id");
        let mut corpus = inputs.clone();
        corpus
            .get_mut(src)
            .unwrap()
            .markdown
            .push_str(&format!("\n[[{}]]", string(case, "raw_inner")));
        let mut notes: Vec<_> = corpus.into_values().collect();
        notes.extend(rows(&data, "forbidden_paths").iter().map(|s| RawNoteInput {
            vault_path: format!("{}.md", s.as_str().unwrap()),
            markdown: "---\ndraft: true\n---".into(),
        }));
        let v = NoesisEngine::build_vault(notes, vec![], &cfg);
        let n = v
            .notes
            .iter()
            .find(|n| n.vault_path == inputs[src].vault_path)
            .unwrap();
        let l = &n.outgoing_links[0];
        let expected = &case["expected"];
        match string(expected, "status") {
            "resolved" => {
                assert_eq!(l.status, LinkStatus::Resolved);
                let target = &inputs[string(expected, "target_note_id")];
                assert_eq!(
                    l.target_slug.as_deref(),
                    Some(slugify_file_path(&target.vault_path, false).as_str())
                );
                if let Some(h) = expected["target_heading"].as_str() {
                    assert_eq!(l.target_heading_slug, Some(slug_heading(h)))
                }
                if let Some(b) = expected["target_block_id"].as_str() {
                    assert_eq!(l.fragment, LinkFragment::BlockId(b.into()))
                }
            }
            "ambiguous" => {
                assert_eq!(l.status, LinkStatus::AmbiguousTieBroken);
                let BuildWarning::AmbiguousTieBroken {
                    chosen_path,
                    alternatives,
                    ..
                } = &n.warnings[0]
                else {
                    panic!()
                };
                let paths: Vec<_> = rows(expected, "candidate_note_ids")
                    .iter()
                    .map(|id| &inputs[id.as_str().unwrap()].vault_path)
                    .collect();
                assert_eq!(
                    paths,
                    std::iter::once(chosen_path)
                        .chain(alternatives)
                        .collect::<Vec<_>>()
                );
            }
            "forbidden" => assert_eq!(l.status, LinkStatus::Forbidden),
            "broken" => assert_eq!(l.status, LinkStatus::Broken),
            _ => panic!(),
        }
    }
}

#[test]
fn embed_guards() {
    let data = links();
    for case in rows(&data, "embed_cases") {
        let target = rows(&data, "catalog")
            .iter()
            .find(|n| string(n, "vault_path").trim_end_matches(".md") == string(case, "raw_inner"))
            .unwrap();
        let chain: Vec<String> = serde_json::from_value(case["active_chain"].clone()).unwrap();
        let num = |key: &str| case[key].as_u64().unwrap() as u32;
        let decision = resolver::check_embed(
            string(target, "note_id"),
            &chain,
            num("current_expansions"),
            num("max_depth"),
            num("max_expansions_per_note"),
        );
        let expected = &case["expected"];
        match decision {
            EmbedDecision::CycleDetected { chain_note_ids } => {
                assert_eq!(expected["status"], "cycle_detected");
                assert_eq!(json!(chain_note_ids), expected["chain_note_ids"])
            }
            EmbedDecision::DepthExceeded { max_depth } => {
                assert_eq!(expected["status"], "depth_exceeded");
                assert_eq!(max_depth, expected["max_depth"])
            }
            _ => panic!(),
        }
    }
    assert_eq!(
        resolver::check_embed("id", &[], 3, 4, 3),
        EmbedDecision::BudgetExceeded { max_expansions: 3 }
    );
}
