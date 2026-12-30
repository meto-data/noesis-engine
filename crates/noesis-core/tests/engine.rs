#![forbid(unsafe_code)]

use noesis_core::*;
fn raw(path: &str, md: &str) -> RawNoteInput {
    RawNoteInput {
        vault_path: path.into(),
        markdown: md.into(),
    }
}
fn build(inputs: &[(&str, &str)]) -> VaultBuildOutput {
    NoesisEngine::build_vault(
        inputs.iter().map(|(p, s)| raw(p, s)).collect(),
        vec![],
        &VaultConfig {
            strip_link_prefixes: vec!["ATLAS/".into()],
            ..Default::default()
        },
    )
}
fn note<'a>(v: &'a VaultBuildOutput, slug: &str) -> &'a ParsedNote {
    v.notes.iter().find(|n| n.slug == slug).unwrap()
}

#[test]
fn fragments_before_ties() {
    let v = build(&[
        ("a/X.md", "# A\n## Nested\ntext ^b\n# Wrong\n## Other"),
        ("b/X.md", "### [[Kurt Lewin]] (Erime, Değişim, Donma)"),
        (
            "b/S.md",
            "[[X#A#Nested]] [[X#^b]] [[X#Kurt Lewin (Erime, Değişim, Donma)]] [[X#A#Other]] [[ATLAS/a/X.md#A]]",
        ),
    ]);
    let links = &note(&v, "b/S").outgoing_links;
    for (i, slug) in ["a/X", "a/X", "b/X", "b/X", "a/X"].iter().enumerate() {
        assert_eq!(links[i].target_slug.as_deref(), Some(*slug));
        assert_eq!(
            links[i].status,
            if i == 3 {
                LinkStatus::HeadingMissing
            } else {
                LinkStatus::Resolved
            }
        );
    }
}
#[test]
fn four_tiers_and_paths() {
    let v = build(&[
        ("A/deep/a/X.md", "# Y"),
        ("A/deep/b/X.md", "# Y"),
        ("A/X.md", "# Y"),
        ("B/x.md", "# Y"),
        ("A/deep/a/S.md", "[[X#Y]] [[../b/X]]"),
        ("A/deep/S.md", "[[X#Y]]"),
        ("C/S.md", "[[x#Y]]"),
        ("A/sub/S.md", "[[X#Y]]"),
    ]);
    let link = |s| &note(&v, s).outgoing_links[0];
    assert_eq!(
        link("A/deep/a/S").target_slug.as_deref(),
        Some("A/deep/a/X")
    );
    assert_eq!(
        note(&v, "A/deep/a/S").outgoing_links[1]
            .target_slug
            .as_deref(),
        Some("A/deep/b/X")
    );
    assert_eq!(link("A/sub/S").target_slug.as_deref(), Some("A/X"));
    assert_eq!(link("C/S").target_slug.as_deref(), Some("B/x"));
    assert_eq!(link("A/deep/S").status, LinkStatus::AmbiguousTieBroken);
    assert!(
        matches!(&v.warnings[..],[BuildWarning::AmbiguousTieBroken{chosen_path,alternatives,..}] if chosen_path=="A/deep/a/X.md"&&alternatives==&["A/deep/b/X.md"])
    );
}
#[test]
fn quarantine_aliases_media() {
    let v = NoesisEngine::build_vault(
        vec![
            raw("a/Gizli.md", "---\ndraft: true\nalias: sır\n---\nSecret"),
            raw("a/X.md", "---\ndraft: true\n---"),
            raw("b/X.md", "---\nalias: İşletme\npermalink: kısayol\n---"),
            raw(
                "a/S.md",
                "[[Gizli]] [[sır]] [[X]] [[isletme]] [[kısayol]] [[doc.pdf#page=21|a]] ![[deneme.svg#center |450]] ![[img.png|400x300]] [[Not%20Found]]",
            ),
        ],
        vec![
            "media/doc.pdf".into(),
            "deneme.svg".into(),
            "img.png".into(),
        ],
        &VaultConfig::default(),
    );
    let s = note(&v, "a/S");
    assert_eq!(v.notes.len(), 2);
    let l = &s.outgoing_links;
    for link in &l[..2] {
        assert_eq!(link.status, LinkStatus::Forbidden);
        assert!(
            link.target_path.is_empty()
                && link.target_slug.is_none()
                && link.target_note_id.is_none()
        );
    }
    assert!(!serde_json::to_string(&s).unwrap().contains("Gizli"));
    for link in &l[2..5] {
        assert_eq!(link.target_slug.as_deref(), Some("b/X"))
    }
    assert_eq!(l[5].fragment, LinkFragment::PdfFragment("page=21".into()));
    assert_eq!(l[5].status, LinkStatus::MediaResolved);
    assert_eq!(l[6].fragment, LinkFragment::CssFragment("center".into()));
    assert_eq!(l[6].width, Some(450));
    assert_eq!((l[7].width, l[7].height), (Some(400), Some(300)));
    assert_eq!(l[8].target_path, "Not Found");
    assert_eq!(l[8].status, LinkStatus::Broken);
}
#[test]
fn slices() {
    let v = build(&[(
        "A.md",
        "# A\nP ^id\n## Child\nC\n# B\n~~~\ncode\n~~~\n\n^code\n\n> [!INFO]\n> Hi\n\n^box",
    )]);
    let n = &v.notes[0];
    let part = |f| NoesisEngine::slice_section(n, &f).unwrap();
    let a = part(LinkFragment::HeadingPath(vec!["A".into()]));
    assert_eq!((a.start_block_index, a.end_block_index), (0, 4));
    assert!(a.plain_excerpt.contains("Child"));
    assert_eq!(part(LinkFragment::None).blocks, n.blocks);
    for id in ["id", "code", "box"] {
        let b = part(LinkFragment::BlockId(id.into()));
        assert_eq!(b.blocks.len(), 1);
        assert_eq!(b.blocks[0].block_id(), Some(id));
    }
}
#[test]
fn graph_serde_determinism() {
    let inputs = [
        ("A.md", "First\n\nHere [[B#Y]] now #tag"),
        ("B.md", "# Y\n![[C]]"),
        ("C.md", "[[missing]]"),
    ];
    let v = build(&inputs);
    let b = note(&v, "B");
    assert_eq!(b.backlinks[0].context_snippet, "Here B#Y now tag");
    assert_eq!(b.backlinks[0].target_heading_slug.as_deref(), Some("y"));
    assert_eq!(v.graph.local_graph("A", 0, true).nodes.len(), 1);
    assert_eq!(v.graph.local_graph("B", 1, false).nodes.len(), 3);
    assert_eq!(v.graph.local_graph("C", 3, true).nodes.len(), 4);
    assert_eq!(v.graph.global_graph(false).edges.len(), 2);
    assert_eq!(v.graph.diagnostics.len(), 1);
    assert_eq!(
        v,
        serde_json::from_str(&serde_json::to_string(&v).unwrap()).unwrap()
    );
    assert_eq!(v, build(&[inputs[2], inputs[1], inputs[0]]));
}
#[test]
fn course_priority() {
    let cfg = VaultConfig {
        course_aliases: [("işletme bilimi".into(), "CS1003".into())].into(),
        runtime_courses: vec![CoursePair {
            code: "i\u{307}kt2005".into(),
            course_name: "İktisat".into(),
        }],
        ..Default::default()
    };
    for (path, md, want) in [
        ("CS1003/a.md", "---\ncourse_code: cs3023\n---", "CS 3023"),
        ("CS1003/CS2023/cs-3003-1.md", "", "CS 2023"),
        ("CS1003/a.md", "", "CS 1003"),
        ("cs-3003-1.md", "#cs1003", "CS 3003"),
        ("a.md", "#akademi/dersler/cs3023", "CS 3023"),
        ("isletme-bilimi/a.md", "", "CS 1003"),
        ("a.md", "---\ncourse: iktisat\n---", "IKT 2005"),
    ] {
        let n = NoesisEngine::parse_note_standalone(raw(path, md), &cfg);
        assert_eq!(n.course_codes, [want], "{path}");
    }
    assert!(
        NoesisEngine::parse_note_standalone(raw("ders-10/sha256/utf8/h11.md", ""), &cfg)
            .course_codes
            .is_empty()
    );
}
#[test]
fn highlights_scores() {
    let v = build(&[
        ("İktisat.md", "**İşletme** şirket doğrusal sınırlı #akademi"),
        ("B.md", "İktisat"),
    ]);
    for q in [
        "iktisat",
        "İktisat",
        "isletme",
        "İşletme",
        "şirket",
        "sirket",
        "doğrusal",
        "dogrusal",
        "sınırlı",
        "sinirli",
        "#akademi",
    ] {
        assert_eq!(NoesisEngine::search(&v, q, 1)[0].title, "İktisat");
    }
    let hits = NoesisEngine::search(&v, "iktisat", 10);
    assert_eq!((hits[0].score, hits[1].score), (100, 25));
    for (word, q) in [
        ("İktisat", "iktisat"),
        ("İşletme", "isletme"),
        ("I\u{307}s\u{327}letme", "isletme"),
        ("Sınırlı", "sinirli"),
    ] {
        let s = format!("🔥 {word}!");
        let r = &find_highlight_ranges(&s, q)[0];
        assert_eq!(&s[r.start as usize..r.end as usize], word);
    }
    assert_eq!(
        build_fts5_match_query("\"OR\" -- DROP TABLE; a").tr_match,
        "or drop table a"
    );
}

#[test]
fn nfc_ids_and_slug_fallback() {
    let v = build(&[
        (
            "I\u{307}s\u{327}/Örnek.md",
            "# İktisat ve İşletme\n## Son\nson",
        ),
        (
            "S.md",
            "[[İş/Örnek#iktisat-ve-isletme]] [[ornek#İKTİSAT VE İŞLETME#Son]] [[%C4%B0%C5%9F/%C3%96rnek.md#Son]]",
        ),
    ]);
    let n = note(&v, "İş/Örnek");
    assert_eq!(n.vault_path, "İş/Örnek.md");
    assert_eq!(n.note_id, "n-49a67cc9209f468b");
    for link in &note(&v, "S").outgoing_links {
        assert_eq!(link.status, LinkStatus::Resolved);
        assert_eq!(link.target_note_id.as_ref(), Some(&n.note_id))
    }
}
#[test]
fn multiple_courses_and_explicit_fields() {
    for key in [
        "ders",
        "course",
        "Ders",
        "course_code",
        "course_codes",
        "ders_kodu",
    ] {
        let n = NoesisEngine::parse_note_standalone(
            raw(
                "CS1003/a.md",
                &format!("---\n{key}: [CS3023, İKT2005]\n---"),
            ),
            &VaultConfig::default(),
        );
        assert_eq!(n.course_codes, ["CS 3023", "IKT 2005"]);
    }
}
#[test]
fn search_ties_and_prefixes() {
    let v = build(&[
        ("A.md", "---\ntitle: İşletme\n---"),
        ("B.md", "---\ntitle: İşletme\n---"),
        ("C.md", "İşletmeler"),
    ]);
    let hits = NoesisEngine::search(&v, "isletme", 3);
    assert_eq!(
        hits.iter().map(|h| h.score).collect::<Vec<_>>(),
        [60, 60, 5]
    );
    assert!(hits[0].note_id < hits[1].note_id);
    assert_eq!(NoesisEngine::search(&v, "işlet", 1)[0].score, 10);
    assert!(NoesisEngine::search(&v, " ()* ", 3).is_empty());
}

#[test]
fn path_constraints_and_literal_percent() {
    let v = build(&[
        ("A/index.md", ""),
        ("A/ders-1.md", ""),
        ("A/%50.md", ""),
        ("A/P.md", ""),
        (
            "S.md",
            "[[no/index]] [[no/ders-1]] [[A/%50]] [[ATLAS/A/ders-1]]",
        ),
    ]);
    let s = note(&v, "S");
    assert_eq!(s.outgoing_links[0].status, LinkStatus::Broken);
    assert_eq!(s.outgoing_links[1].status, LinkStatus::Broken);
    assert_eq!(
        s.outgoing_links[2].target_slug.as_deref(),
        Some("A/-percent50")
    );
    assert!(s.plain_text.raw_plain.ends_with("%50 ders-1"));
}
#[test]
fn scoped_nested_headings() {
    let v = build(&[
        (
            "A.md",
            "~~~col-md\n##### **[[Temel işletmeler]]**\niç\n##### Son\nbaşka\n~~~\n\n> [!tip]\n> ## Ana\n> ### Alt\n> alt içerik\n> ## Diğer\n> dış",
        ),
        ("S.md", "[[A#Temel işletmeler]] [[A#Ana#Alt]]"),
    ]);
    let n = note(&v, "A");
    assert_eq!(n.headings.len(), 5);
    assert_eq!(n.headings[0].column_index, Some(0));
    for l in &note(&v, "S").outgoing_links {
        assert_eq!(l.status, LinkStatus::Resolved);
        let part = extract_section(n, &l.fragment).unwrap();
        assert_eq!(part.heading_slug, l.target_heading_slug);
        assert!(!part.plain_excerpt.contains("başka") && !part.plain_excerpt.contains("dış"));
    }
}
#[test]
fn ordinary_dates_are_not_course_codes() {
    for prefix in [
        "Ocak", "Bahar", "Final", "Dönem", "Tarih", "MART", "Eylül", "Güz", "Deneme", "Not", "Ara",
    ] {
        let n = NoesisEngine::parse_note_standalone(
            raw(&format!("{prefix} 1923/{prefix} 2026.md"), ""),
            &VaultConfig::default(),
        );
        assert!(n.course_codes.is_empty(), "{prefix}");
    }
}
#[test]
fn tag_filter_and_concept_scope() {
    let v = build(&[
        (
            "Depo/Kavramlar/İş.md",
            "---\ntags: [Akademi/dersler/CS2023, akademi/dersler/cs2023]\n---\niçerik",
        ),
        ("B.md", "akademi dersler CS2023 içerik"),
        ("C.md", "#İş #iş"),
    ]);
    let n = note(&v, "Depo/Kavramlar/İş");
    assert_eq!(n.tags.len(), 1);
    assert_eq!(note(&v, "C").tags.len(), 1);
    for q in ["#akademi", "#akademi/dersler/cs2023", "içerik #AKADEMİ"] {
        let hits = NoesisEngine::search(&v, q, 5);
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].note_id, n.note_id);
    }
    assert_eq!(NoesisEngine::search(&v, "iş", 5)[0].score, 140);
    assert_eq!(NoesisEngine::search(&v, "içerik #akademi", 5)[0].score, 25);
}
#[test]
fn graph_dedup_and_hidden_targets() {
    let v = build(&[
        ("S.md", "[[A]] [[A]] ![[A]] [[B#missing]] [[hidden]]"),
        ("A.md", ""),
        ("B.md", ""),
        ("hidden.md", "---\npublish: false\n---\nsecret"),
    ]);
    assert_eq!(v.graph.edges.len(), 2);
    assert!(v.graph.edges[0].is_embed);
    assert_eq!(note(&v, "A").backlinks.len(), 1);
    assert_eq!(note(&v, "B").backlinks.len(), 1);
    assert_eq!(v.notes.len(), 3);
    assert_eq!(
        note(&v, "S").outgoing_links[4].status,
        LinkStatus::Forbidden
    );
    assert!(!serde_json::to_string(&v).unwrap().contains("secret"));
}
#[test]
fn dimensions_are_not_labels() {
    let cfg = VaultConfig::default();
    let a = parse_link("cevre.svg|903", true, &cfg);
    assert_eq!((a.width, a.display_alias), (Some(903), None));
    let a = parse_link("img.png|Alt açıklama|400x300", true, &cfg);
    assert_eq!(
        (a.width, a.height, a.display_alias),
        (Some(400), Some(300), Some("Alt açıklama".into()))
    );
    assert_eq!(
        parse_link("A|123", false, &cfg).display_alias.as_deref(),
        Some("123")
    );
}

#[test]
fn heading_path_cannot_jump_between_columns() {
    let v = build(&[(
        "A.md",
        "~~~~col\n~~~col-md\n## First\n~~~\n~~~col-md\n### Second\n~~~\n~~~~",
    )]);
    let n = &v.notes[0];
    assert_eq!(n.headings.len(), 2);
    assert!(
        extract_section(
            n,
            &LinkFragment::HeadingPath(vec!["First".into(), "Second".into()])
        )
        .is_none()
    );
}

#[test]
fn turkish_percent_literals_and_nested_section_boundaries() {
    let v = build(&[
        (
            "A.md",
            "# Kâr (%25) ve Oran (%20) ve (A%28B%29)\n\n> [!note] Outer\n> > [!tip] Inner\n> > ## İç\n> > iç bölüm\n>\n> dış bölüm\n\n- Ana madde\n  ## Liste Başlığı\n  liste içi",
        ),
        (
            "S.md",
            "[[A#Kâr (%25) ve Oran (%20) ve (A%28B%29)]] [[A#İç]] [[A#Liste Başlığı]]",
        ),
    ]);
    let a = note(&v, "A");
    let s = note(&v, "S");
    assert_eq!(s.outgoing_links[0].status, LinkStatus::Resolved);
    let inner = extract_section(a, &s.outgoing_links[1].fragment).unwrap();
    assert!(inner.plain_excerpt.contains("iç bölüm"));
    assert!(!inner.plain_excerpt.contains("dış bölüm"));
    let list_sec = extract_section(a, &s.outgoing_links[2].fragment).unwrap();
    let NoteBlock::List { items, .. } = &list_sec.blocks[0] else {
        panic!("{:?}", list_sec.blocks)
    };
    assert!(
        items[0]
            .spans
            .iter()
            .any(|sp| matches!(sp, InlineSpan::Text { text, .. } if text == "Ana madde"))
    );
}
