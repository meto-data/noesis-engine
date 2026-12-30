#![forbid(unsafe_code)]

use noesis_core::*;
fn parse(md: &str) -> ParsedNote {
    NoesisEngine::parse_note_standalone(
        RawNoteInput {
            vault_path: "A.md".into(),
            markdown: md.into(),
        },
        &VaultConfig::default(),
    )
}

#[test]
fn quartz() {
    for (s, w) in [
        ("A & B", "A--and--B"),
        ("a  b", "a--b"),
        ("1- Test", "1--Test"),
        ("Ölçü\t%?#/", "Ölçü--percent"),
        ("İş (1)", "İş-(1)"),
    ] {
        assert_eq!(sluggify(s), w)
    }
    for (s, w) in [
        ("/a/_index.md/", "a/index"),
        ("_index.html", "index"),
        ("a_index.md", "a_index"),
        ("I\u{307}s\u{327}.docx", "İş.docx"),
        ("Ö A.png", "Ö-A.png"),
        ("a.b/c.pdf", "a.b/c.pdf"),
        ("a.mp4", "a.mp4"),
        ("x.t-1", "x.t-1"),
    ] {
        assert_eq!(slugify_file_path(s, false), w)
    }
    assert_eq!(slugify_file_path("A.jpeg", true), "A");
    assert_eq!(slug_tag("A B/Ö & Ü"), "A-B/Ö--and--Ü");
    assert_eq!(simplify_slug("index"), "/");
    assert_eq!(simplify_slug("/A/index"), "A");
}

#[test]
fn turkish_sort() {
    for p in [
        "c", "Ç", "d", "g", "Ğ", "h", "I", "İ", "j", "o", "Ö", "p", "s", "Ş", "t", "u", "Ü", "v",
    ]
    .windows(2)
    {
        assert!(cmp_turkish_natural(p[0], p[1]).is_lt())
    }
    assert!(cmp_turkish_natural("ders-2", "Ders-10").is_lt());
    assert_eq!(tr_ascii("ÇĞİIîŞÜûÖâ"), "cgiiisuuoa");
    assert_eq!(tr_lower("İIıiI\u{307}i\u{307}"), "iııiii");
}
#[test]
fn headings() {
    assert_eq!(
        clean_heading_text("### [[Kurt Lewin]] (Erime, Değişim, Donma)"),
        "Kurt Lewin (Erime, Değişim, Donma)"
    );
    assert_eq!(
        clean_heading_text("## [[Paranın Fonksiyonları]]"),
        "Paranın Fonksiyonları"
    );
    assert_eq!(
        clean_heading_text("[[abc|Z]] **B** __B__ *I* _I_ ~~S~~ ==H== `C` $x^2$"),
        "Z B B I I S H C x^2"
    );
    assert_eq!(slug_heading("İktisat: (A) – '?' 1.2/_"), "iktisat-a---12_");
    let n = parse("# İktisat\n## İktisat\n# İktisat\n# İktisat-1");
    assert_eq!(
        n.headings
            .iter()
            .map(|h| h.slug.as_str())
            .collect::<Vec<_>>(),
        ["iktisat", "iktisat-1", "iktisat-2", "iktisat-1-1"]
    );
    assert_eq!(n.headings[1].legacy_slug, "i\u{307}ktisat-1");
}
#[test]
fn yaml() {
    let s = "---\nBaşlık: I\u{307}ş\nTAGS: ['#ders', null, akademi/İş]\nalias: [İş 1, null, A]\nslug: deneme\ndraft: 'True'\npublish: false\nDers: CS1003\nKonu: giriş\ntarih: ' 2026-07-14'\nlastmod: '2026-12-4'\ncssclass: [one,two]\netkilesim: 'evet'\naudio: a.mp3\nprerequisites: [A,B]\nrecommended_order: 7\ncustom: {a: [1, true, null]}\n---\nGörev";
    let n = parse(&s.replace('\n', "\r\n"));
    let fm = n.frontmatter;
    assert_eq!(n.title, "İş");
    assert_eq!(fm.tags, ["ders", "akademi/İş"]);
    assert_eq!(fm.aliases, ["İş 1", "A"]);
    assert_eq!(fm.permalink.as_deref(), Some("deneme"));
    assert!(fm.draft && fm.etkilesim);
    assert_eq!(fm.publish, Some(false));
    assert_eq!(fm.konu.as_deref(), Some("giriş"));
    assert_eq!(fm.created.as_deref(), Some("2026-07-14"));
    assert_eq!(fm.updated.as_deref(), Some("2026-12-04"));
    assert_eq!(fm.cssclasses, ["one", "two"]);
    assert_eq!(fm.prerequisites, ["A", "B"]);
    assert_eq!(fm.audio.as_deref(), Some("a.mp3"));
    assert_eq!(fm.recommended_order, Some(7));
    assert_eq!(n.course_codes, ["CS 1003"]);
    let json: serde_json::Value = serde_json::from_str(&fm.extra_json).unwrap();
    assert_eq!(json["custom"]["a"], serde_json::json!([1, true, null]));
    assert_eq!(json["tarih"], " 2026-07-14");
    assert_eq!(n.plain_text.raw_plain, "Görev");
}
#[test]
fn dates() {
    for s in ["2025-11-7", "7.11.2025", "2025.11.7", "[[2025/11/07]]"] {
        assert_eq!(
            frontmatter::normalize_date(s).as_deref(),
            Some("2025-11-07")
        )
    }
    for s in [" 2026-17-09", " 2026-23-09", " 2026-30-09", "2026-1-32"] {
        let n = parse(&format!("---\ndate: '{s}'\ntag: 'A, B #C'\n---\nİçerik"));
        assert_eq!(n.frontmatter.created.as_deref(), Some(s));
        assert!(matches!(
            &n.warnings[..],
            [BuildWarning::InvalidFrontmatterDate { .. }]
        ));
        assert_eq!(n.tags, ["A", "B", "C"]);
    }
    let n = parse("---\ntitle: [bad\n---\n# Body");
    assert_eq!(n.headings[0].text, "Body");
    assert!(matches!(
        n.warnings[0],
        BuildWarning::FrontmatterParseError { .. }
    ));
    assert_eq!(parse("prose\n\n---\ntitle: later").title, "A");
}
#[test]
fn masking() {
    let n = parse(
        "`[[code]] #no $x$` %%[[hidden]] #tag $x$%% <!-- [[html]] --> \\[[skip]] \\\\[[yes]]\n\n~~~md\n[[fenced]] $x$ #tag\n~~~\n\n````\n```\n[[no]]\n````",
    );
    assert_eq!(n.outgoing_links.len(), 1);
    assert_eq!(n.outgoing_links[0].target_path, "yes");
    assert!(n.math_blocks.is_empty() && n.tags.is_empty());
}
#[test]
fn currency() {
    let n = parse(
        "| Dollar | Lira |\n|---|---|\n| $150,000 | 150.000 $ |\n\n10.000 $ sipariş -> ... **8.000 $**\n\n\\$fake$ $ x$ $a $ $a$9\n\n$x\n\nend$",
    );
    assert!(n.math_blocks.is_empty(), "{:?}", n.math_blocks);
    let n = parse(
        "$\\text{İKO} \\ge \\text{Finansman Oranı}$ ve $x^2 + y^2 = r^2$\n\n$$a = b$$\n\n$$\nc=d\n$$",
    );
    assert_eq!(
        n.math_blocks,
        [
            "\\text{İKO} \\ge \\text{Finansman Oranı}",
            "x^2 + y^2 = r^2",
            "a = b",
            "c=d"
        ]
    );
    assert!(matches!(n.blocks[1], NoteBlock::MathBlock { .. }));
}
#[test]
fn styles() {
    let n = parse(
        "**A *B* ==C==** ~~D~~ `x` <u>U</u> <br> <yani> <dil>\n\n#kısaltma #nested/tag #fff #ffaa22 foo#bar [#ignore](https:\u{2f}\u{2f}a.b/#heading) [[a#head]]",
    );
    let NoteBlock::Paragraph { spans, .. } = &n.blocks[0] else {
        panic!()
    };
    for (label, b, i, h, d) in [
        ("B", true, true, false, false),
        ("C", true, false, true, false),
        ("D", false, false, false, true),
    ] {
        assert!(spans.iter().any(|s|matches!(s,InlineSpan::Text{text,style} if text==label&&(style.bold,style.italic,style.highlight,style.strikethrough)==(b,i,h,d))),"{spans:?}");
    }
    assert!(
        spans
            .iter()
            .any(|s| matches!(s,InlineSpan::RawInlineHtml{html} if html=="<yani>"))
    );
    assert!(
        spans
            .iter()
            .any(|s| matches!(s,InlineSpan::Code{text,..} if text=="x"))
    );
    assert_eq!(n.tags, ["kısaltma", "nested/tag"]);
    assert_eq!(n.outgoing_links.len(), 1);
}
#[test]
fn table_task_and_footnote() {
    let n = parse(
        "| link | Q |\n|---|---|\n| [[D\\|alt]] | $x$ |\n\n- [x] ready ^done\n- [ ] waiting\n\n[Manchester bilgisayarındaki deney](Manchester bilgisayarındaki deney.md) [^1]\n\n[^1]: note",
    );
    assert_eq!(n.outgoing_links[0].display_alias.as_deref(), Some("alt"));
    assert_eq!(
        n.outgoing_links[1].target_path,
        "Manchester bilgisayarındaki deney.md"
    );
    assert!(matches!(&n.blocks[0],NoteBlock::Table{table,..} if table.rows[1].cells.len()==2));
    assert!(
        matches!(&n.blocks[1],NoteBlock::List{items,..} if items[0].checked==Some(true)&&items[0].block_id.as_deref()==Some("done")&&items[1].checked==Some(false))
    );
    assert!(matches!(n.blocks.last(),Some(NoteBlock::FootnoteDef{label,..}) if label=="1"));
}
#[test]
fn columns_and_custom() {
    let n = parse(
        "````col\n```col-md\nid=one\nflexGrow=1.2\n===\n**[[A]]** $x$\n```\n```col-md\n[[B]]\n\n$$y$$\n```\n````",
    );
    assert_eq!(n.outgoing_links.len(), 2);
    assert_eq!(n.math_blocks, ["x", "y"]);
    assert!(
        matches!(&n.blocks[0],NoteBlock::Columns{columns,..} if columns.len()==2&&columns[0].id.as_deref()==Some("one")&&columns[0].flex_grow==Some(1.2)&&columns[1].items.len()==2)
    );
    for k in ["quiz", "puzzle", "dataview", "dataviewjs"] {
        let n = parse(&format!("~~~{k}\n[[A]] $x$\n~~~"));
        assert!(n.outgoing_links.is_empty());
        assert!(
            matches!(&n.blocks[0],NoteBlock::CustomBlock{kind,raw,..} if kind==k&&raw=="[[A]] $x$\n")
        );
    }
}
#[test]
fn mermaid() {
    for k in [
        "flowchart",
        "graph",
        "mindmap",
        "erDiagram",
        "xychart-beta",
        "ishikawa-beta",
        "sequenceDiagram",
        "gantt",
        "stateDiagram-v2",
        "classDiagram",
        "timeline",
        "quadrantChart",
    ] {
        let n = parse(&format!(
            "```mermaid\n%% comment\n\n{k} LR\nA[1. title]\n```"
        ));
        assert!(matches!(&n.blocks[0],NoteBlock::MermaidBlock{diagram_type,..} if diagram_type==k))
    }
    assert_eq!(
        sanitize_mermaid_source("%% ignore\nflowchart LR\nA[1. Item] --> B[\"- Foo\"]"),
        "flowchart LR\nA[1.\u{a0}Item] --> B[\"•\u{a0}Foo\"]"
    );
}
#[test]
fn callouts() {
    for kind in [
        "important",
        "tip",
        "question",
        "note",
        "info",
        "warning",
        "cite",
        "example",
        "danger",
        "quote",
        "faq",
        "critical",
        "hocamonemli",
        "warn",
        "industry",
        "check",
        "abstract",
        "paperclip",
        "information",
        "summary",
        "onemli",
        "bilgi",
        "baglamsaglayici",
        "milestone",
        "bug",
        "Nedir ki bu?",
        "video",
    ] {
        let n = parse(&format!(
            "> [!{kind}]- **Title** [[A]]\n> content\n>\n> - item\n>\n> > [!TIP]+ nested\n> > text"
        ));
        let NoteBlock::Callout {
            callout_type,
            fold,
            items,
            title,
            ..
        } = &n.blocks[0]
        else {
            panic!("{:?}", n.blocks)
        };
        assert_eq!(
            callout_type,
            &tr_lower(kind.split_whitespace().next().unwrap())
        );
        assert_eq!(*fold, CalloutFold::Collapsed);
        assert!(matches!(&title[0],InlineSpan::Text{style,..} if style.bold));
        assert!(matches!(items[0], CalloutItem::Paragraph { .. }));
        assert!(matches!(items[1], CalloutItem::List { .. }));
        assert!(matches!(
            items[2],
            CalloutItem::Callout {
                depth: 2,
                fold: CalloutFold::Expanded,
                ..
            }
        ));
    }
}

#[test]
fn adjacent_embeds() {
    let n = parse(
        "![[pic.png]]\n![[film.mp4]]\n![[sound.mp3]]\n![[Doc.pdf#page=1&selection=4,10,4,12|p]]\n![[B#^item]]",
    );
    assert!(matches!(
        n.blocks.as_slice(),
        [
            NoteBlock::Image { .. },
            NoteBlock::Video { .. },
            NoteBlock::Audio { .. },
            NoteBlock::Embed { .. },
            NoteBlock::Embed { .. }
        ]
    ));
    assert_eq!(
        n.outgoing_links[3].fragment,
        LinkFragment::PdfFragment("page=1&selection=4,10,4,12".into())
    );
    for (i, l) in n.outgoing_links.iter().enumerate() {
        assert_eq!(l.block_index, i as u32)
    }
}

#[test]
fn unbordered_table_and_raw_html() {
    let n = parse("A | B\n---|---\n$a | b$\n\n<div data-a=\"raw\">[[raw]] $x$ ==abc==</div>");
    assert!(n.math_blocks.is_empty());
    assert!(
        matches!(&n.blocks[1],NoteBlock::RawHtml{html,..} if html.contains("[[raw]] $x$ ==abc=="))
    );
}

#[test]
fn list_children_stay_inside_their_item_in_source_order() {
    let n = parse(
        "intro\n\n- önce\n  ~~~js\n  a()\n  ~~~\n\n  $$x=y$$\n\n  > alıntı [[H]]\n\n  sonra\n- iki\n\nson",
    );
    let [
        NoteBlock::Paragraph { .. },
        NoteBlock::List { items, content, .. },
        NoteBlock::Paragraph { .. },
    ] = n.blocks.as_slice()
    else {
        panic!("{:?}", n.blocks)
    };
    assert_eq!(items.len(), 2);
    assert_eq!(items[0].content_count, 5);
    assert_eq!(items[1].content_count, 0);
    assert!(matches!(
        content.as_slice(),
        [
            CalloutItem::CodeBlock { .. },
            CalloutItem::MathBlock { .. },
            CalloutItem::BlockQuote { item_count: 1, .. },
            CalloutItem::Paragraph { .. },
            CalloutItem::Paragraph { .. }
        ]
    ));
    assert_eq!(n.outgoing_links[0].block_index, 1);
    assert_eq!(
        n.plain_text.raw_plain,
        "intro\nönce\na()\nx=y\nalıntı H\nsonra\niki\nson"
    );
}
#[test]
fn nested_lists_and_callouts() {
    let n = parse(
        "> [!NOTE] Title\n>\n> - outer\n>   - child\n>     ~~~js\n>     run()\n>     ~~~\n> - two",
    );
    assert_eq!(n.plain_text.raw_plain, "Title\nouter\nchild\nrun()\ntwo");
}
#[test]
fn mermaid_directive_breaks_and_theme() {
    let init = "%%{init: { 'theme': 'base' }}%%";
    let raw = format!(
        "  %% comment\n{init}\nflowchart LR\nA[foo (bar)<br>- baz<br/>+ q<br />2. two] --> B[ok]\nclassDef x fill:#1e1e2e,stroke:#fff\nclassDef n fill:#181825\nclassDef p fill:#313244\nclassDef y fill:#ffeedd"
    );
    let cleaned = sanitize_mermaid_source(&raw);
    assert_eq!(
        cleaned,
        format!(
            "{init}\nflowchart LR\nA[foo (bar)<br>•\u{a0}baz<br/>•\u{a0}q<br />2.\u{a0}two] --> B[ok]\nclassDef y fill:#ffeedd"
        )
    );
    assert_eq!(sanitize_mermaid_source(&cleaned), cleaned);
}
#[test]
fn callout_metadata_and_math() {
    let n = parse("> [!Nedir ki bu?]\n> $$\n> a = b\n> c > d\n> $$");
    let NoteBlock::Callout {
        callout_type,
        metadata,
        title,
        items,
        ..
    } = &n.blocks[0]
    else {
        panic!()
    };
    assert_eq!(callout_type, "nedir");
    assert_eq!(metadata, "ki bu?");
    assert!(matches!(&title[..],[InlineSpan::Text{text,..}] if text=="Nedir"));
    assert_eq!(n.math_blocks, ["a = b\nc > d"]);
    assert!(matches!(&items[..], [CalloutItem::MathBlock { .. }]));
    assert_eq!(parse("> > $$\n> > x > y\n> > $$").math_blocks, ["x > y"]);
}
#[test]
fn only_actual_html_attributes_mask_tokens() {
    let n = parse("a <b ... [[link]] $x$ ... > c <span title='[[no]] $y$'>ok</span>");
    assert_eq!(n.outgoing_links.len(), 1);
    assert_eq!(n.outgoing_links[0].target_path, "link");
    assert_eq!(n.math_blocks, ["x"]);
}
#[test]
fn table_header_distinct() {
    let n = parse("|A|B|\n|---|---|\n|x|y|");
    let NoteBlock::Table { table, .. } = &n.blocks[0] else {
        panic!()
    };
    assert!(table.rows[0].is_header);
    assert!(!table.rows[1].is_header);
}
#[test]
fn rich_link_runs_and_nested_emphasis() {
    let n = parse(
        "**baş __iç__ son** *bir _iki_ üç* [**kalın** link](https:\u{2f}\u{2f}example.org) [*vurgu* son](X.md) **[[İletişim]]**dir",
    );
    let NoteBlock::Paragraph { spans, .. } = &n.blocks[0] else {
        panic!()
    };
    assert!(
        spans.iter().any(
            |s| matches!(s,InlineSpan::Text{text,style} if text.ends_with(" son")&&style.bold)
        )
    );
    assert!(
        spans.iter().any(
            |s| matches!(s,InlineSpan::Text{text,style} if text.ends_with(" üç")&&style.italic)
        )
    );
    assert!(spans.iter().any(
        |s| matches!(s,InlineSpan::ExternalLink{label,style,..} if label=="kalın"&&style.bold)
    ));
    assert!(spans.iter().any(
        |s| matches!(s,InlineSpan::ExternalLink{label,style,..} if label==" link"&&!style.bold)
    ));
    assert!(
        spans.iter().any(
            |s| matches!(s,InlineSpan::Wikilink{label,style,..} if label=="vurgu"&&style.italic)
        )
    );
    assert!(spans.iter().any(
        |s| matches!(s,InlineSpan::Wikilink{label,style,..} if label=="İletişim"&&style.bold)
    ));
    assert_eq!(n.outgoing_links.len(), 2);
}
#[test]
fn footnote_boundaries() {
    let n = parse("body[^1]\n\n[^1]: İlk\n\n    Son");
    assert!(
        n.plain_text.raw_plain.contains("İlk\nSon"),
        "{:?}",
        n.blocks
    );
}

#[test]
fn callout_ordered_list_with_nested_sublist_stays_intact() {
    let n = parse(
        "> [!danger] Proje\n> 1. Aşama 1\n> 2. Aşama 2\n>    - Train/Test\n>    - max_depth\n> 3. Aşama 3",
    );
    let NoteBlock::Callout { items, .. } = &n.blocks[0] else {
        panic!("{:?}", n.blocks)
    };
    let [
        CalloutItem::List {
            items: outer,
            content_count,
            ..
        },
        CalloutItem::List { items: inner, .. },
    ] = items.as_slice()
    else {
        panic!("{items:?}")
    };
    assert_eq!(outer.len(), 3);
    assert_eq!(*content_count, 1);
    assert_eq!(outer[0].ordered_start, Some(1));
    assert_eq!(outer[1].content_count, 1);
    assert_eq!(inner.len(), 2);
    assert_eq!(
        n.plain_text.raw_plain,
        "Proje\nAşama 1\nAşama 2\nTrain/Test\nmax_depth\nAşama 3"
    );
}

#[test]
fn mermaid_strips_class_assignments_quotes_and_hash_gt() {
    let raw = "flowchart TD\nA[\"a)<br>- alt<br># başlık<br>> alıntı\"] --> B[ok]\nclass Satis_Pazarlama dep;\nCLASS Stok_Ambar doc\nCLASSDEF x fill:#1e1e2e\nclass KeepMe custom;";
    let cleaned = sanitize_mermaid_source(raw);
    assert_eq!(
        cleaned,
        "flowchart TD\nA[\"a)<br>•\u{a0}alt<br>&#35;\u{a0}başlık<br>&gt;\u{a0}alıntı\"] --> B[ok]\nclass KeepMe custom;"
    );
}

#[test]
fn callout_ordered_list_with_tab_sublist_stays_intact_without_affecting_quotes() {
    let n = parse(
        "> [!danger] Proje\n>1. **Aşama 1**\n>2. **Aşama 2**\n>\t- Train/Test\n>\t- max_depth\n>3. **Aşama 3**\n\n>\t\"Normal alıntı paragrafı\"",
    );
    let NoteBlock::Callout { items, .. } = &n.blocks[0] else {
        panic!("{:?}", n.blocks)
    };
    let [
        CalloutItem::List {
            items: outer,
            content_count,
            ..
        },
        CalloutItem::List { items: inner, .. },
    ] = items.as_slice()
    else {
        panic!("{items:?}")
    };
    assert_eq!(outer.len(), 3);
    assert_eq!(*content_count, 1);
    assert_eq!(outer[1].content_count, 1);
    assert_eq!(inner.len(), 2);
    let NoteBlock::BlockQuote { items: qitems, .. } = &n.blocks[1] else {
        panic!("{:?}", n.blocks)
    };
    assert!(matches!(qitems.as_slice(), [CalloutItem::Paragraph { .. }]));
}

#[test]
fn link_preserves_code_and_math_flags() {
    let n = parse("[see `code` and $x^2$](https:\u{2f}\u{2f}example.org)");
    let NoteBlock::Paragraph { spans, .. } = &n.blocks[0] else {
        panic!()
    };
    assert!(spans.iter().any(
        |s| matches!(s, InlineSpan::ExternalLink { label, style, .. } if label == "code" && style.code)
    ));
    assert!(spans.iter().any(
        |s| matches!(s, InlineSpan::ExternalLink { label, style, .. } if label == "x^2" && style.math)
    ));
}

#[test]
fn wikilink_alias_parses_italic_bold_and_code() {
    let n = parse(
        "[[Akreditif|akreditif (*letter of credit*)]] ve [[MES|Üretim Yürütme Sistemleri (MES - *Manufacturing Execution Systems*)]]",
    );
    let NoteBlock::Paragraph { spans, .. } = &n.blocks[0] else {
        panic!()
    };
    assert!(spans.iter().any(
        |s| matches!(s, InlineSpan::Wikilink { label, style, .. } if label == "letter of credit" && style.italic)
    ));
    assert!(spans.iter().any(
        |s| matches!(s, InlineSpan::Wikilink { label, style, .. } if label == "Manufacturing Execution Systems" && style.italic)
    ));
    assert!(
        !spans
            .iter()
            .any(|s| matches!(s, InlineSpan::Wikilink { label, .. } if label.contains('*')))
    );
}

#[test]
fn markdown_links_after_plain_text_preserve_their_labels_in_lists_and_paragraphs() {
    let n = parse(
        "- **Profile**: [handle.dev](https:\u{2f}\u{2f}example.org/handle)\n\nSee [docs](https:\u{2f}\u{2f}example.org/docs) and <https:\u{2f}\u{2f}example.org/auto> now.",
    );
    let NoteBlock::List { items, .. } = &n.blocks[0] else {
        panic!("expected list: {:?}", n.blocks)
    };
    let list_spans = &items[0].spans;
    assert!(list_spans.iter().any(
        |s| matches!(s, InlineSpan::ExternalLink { url, label, .. } if url == "https:\u{2f}\u{2f}example.org/handle" && label == "handle.dev")
    ));
    assert!(
        !list_spans
            .iter()
            .any(|s| matches!(s, InlineSpan::Text { text, .. } if text.contains("handle.dev")))
    );

    let NoteBlock::Paragraph { spans, .. } = &n.blocks[1] else {
        panic!("expected paragraph: {:?}", n.blocks)
    };
    assert!(spans.iter().any(
        |s| matches!(s, InlineSpan::ExternalLink { url, label, .. } if url == "https:\u{2f}\u{2f}example.org/docs" && label == "docs")
    ));
    assert!(spans.iter().any(
        |s| matches!(s, InlineSpan::ExternalLink { url, label, .. } if url == "https:\u{2f}\u{2f}example.org/auto" && label == "https:\u{2f}\u{2f}example.org/auto")
    ));
    assert!(
        !spans
            .iter()
            .any(|s| matches!(s, InlineSpan::Text { text, .. } if text.contains("docs")))
    );
}
