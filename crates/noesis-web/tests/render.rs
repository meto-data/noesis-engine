#![forbid(unsafe_code)]

use noesis_core::{NoesisEngine, RawNoteInput, VaultConfig};
use noesis_web::{ImageAssetMeta, ImageVariant, ModulesUiConfig, SiteConfig, render_site};

fn raw(path: &str, md: &str) -> RawNoteInput {
    RawNoteInput {
        vault_path: path.into(),
        markdown: md.into(),
    }
}

#[test]
fn renders_liquid_glass_site_and_hides_modules_when_empty() {
    let vault = NoesisEngine::build_vault(
        vec![
            raw(
                "index.md",
                "---\ntitle: Ana Sayfa\n---\nHoş geldiniz [[CS1003/ders-5#Lojistik|Lojistik]] ve **[[İletişim]]**dir ve [[Olmayan Not]].\n\n![[olmayan-gorsel.png]]",
            ),
            raw(
                "courses/CS1003-systems/ders-5.md",
                "---\ntitle: Ders 5\ntags: [akademi/dersler/cs1003]\netkilesim: true\n---\n## Lojistik\n$x^2$ ve $$a=b$$\n\n> [!danger]- Proje\n> 1. Aşama 1\n> 2. Aşama 2\n>    - Alt madde\n> 3. Aşama 3\n\n```mermaid\nflowchart TD\nA[\"a)<br>- alt\"] --> B[ok]\nclass Satis dep;\n```\n\n```puzzle\n{\"title\":\"W1\",\"grid\":[[\"A\",\"\"]],\"words\":[{\"word\":\"A\",\"path\":[[0,0]]}]}\n```\n\n| A | B |\n|---|---|\n| 1 | 2 |",
            ),
            raw(
                "courses/CS3005-research/ders-5.md",
                "---\ntitle: Ders 5 Araştırma\n---\n## Nominal Ölçek\nİçerik",
            ),
            raw(
                "Depo/Kavramlar/İletişim.md",
                "---\ntitle: İletişim\n---\nTanım",
            ),
        ],
        vec![],
        &VaultConfig::default(),
    );

    let output = render_site(&vault, &SiteConfig::default()).unwrap();
    assert_eq!(output.page_count, 4);
    assert!(output.files.contains_key(".nojekyll"));
    assert!(output.files.contains_key("static/style.css"));
    assert!(output.files.contains_key("static/early.js"));
    assert!(output.files.contains_key("static/app.js"));
    assert!(output.files.contains_key("static/contentIndex.json"));
    assert!(output.files.contains_key("static/searchIndex.json"));
    assert!(output.files.contains_key("static/explorerTree.json"));
    assert!(output.files.contains_key("manifest.webmanifest"));
    assert!(output.files.contains_key("sw.js"));
    assert!(output.files.contains_key("404.html"));
    assert!(output.files.contains_key("offline.html"));

    let index_html = String::from_utf8(output.files["index.html"].clone()).unwrap();
    assert!(index_html.contains("saved-theme=\"liquid-light\""));
    assert!(index_html.contains("Plus+Jakarta+Sans"));
    assert!(index_html.contains("<strong>İletişim</strong></a>dir"));
    assert!(!index_html.contains("**<a"));
    assert!(index_html.contains("<span class=\"internal broken\" data-no-popover=\"true\""));
    assert!(index_html.contains("rel=\"icon\" type=\"image/svg+xml\""));
    assert!(
        !index_html
            .contains("<img class=\"embed-img\" loading=\"lazy\" src=\"olmayan-gorsel.png\"")
    );
    assert!(index_html.contains("title=\"Eksik görsel\""));
    assert!(!index_html.contains("data-open-modules"));
    assert!(!index_html.contains("id=\"modules-dialog\""));

    let ders5_html =
        String::from_utf8(output.files["courses/CS1003-systems/ders-5.html"].clone()).unwrap();
    assert!(ders5_html.contains("interactive-lexicon-page-marker"));
    assert!(ders5_html.contains("interactive-puzzle-widget"));
    assert!(ders5_html.contains("<thead><tr><th>A</th><th>B</th></tr></thead>"));
    assert!(ders5_html.contains("<tbody><tr><td>1</td><td>2</td></tr></tbody>"));
    assert!(ders5_html.contains("data-callout=\"danger\""));
    assert!(ders5_html.contains("is-collapsed"));
    assert!(ders5_html.contains(
        "<ol><li>Aşama 1</li><li>Aşama 2<ul><li>Alt madde</li></ul></li><li>Aşama 3</li></ol>"
    ));
    assert!(!ders5_html.contains("class Satis dep"));
    assert!(!ders5_html.contains("Modülü Aç"));

    let style_css = String::from_utf8(output.files["static/style.css"].clone()).unwrap();
    assert!(style_css.contains("#EFF5FB"));
    assert!(style_css.contains("#07101C"));
    assert!(style_css.contains("backdrop-filter: blur(22px)"));
    assert!(!index_html.contains("cloudflareinsights"));

    assert!(output.files.contains_key("_headers"));
    let headers = String::from_utf8(output.files["_headers"].clone()).unwrap();
    assert!(headers.contains("X-Frame-Options: SAMEORIGIN"));
    assert!(headers.contains("Referrer-Policy"));
    assert!(headers.contains("Permissions-Policy"));
    assert!(headers.contains("immutable"));
    assert!(headers.contains("no-cache"));
}

#[test]
fn renders_responsive_picture_aspect_ratio_and_beacon() {
    let vault = NoesisEngine::build_vault(
        vec![raw(
            "index.md",
            "---\ntitle: Görsel\n---\n![[photo.png]]\n\n![[photo.png|400]]\n",
        )],
        vec!["images/photo.png".into()],
        &VaultConfig::default(),
    );

    let mut image_assets = std::collections::BTreeMap::new();
    image_assets.insert(
        "images/photo.png".into(),
        ImageAssetMeta {
            width: 1600,
            height: 1000,
            webp_variants: vec![
                ImageVariant {
                    slug: "images/photo-800.webp".into(),
                    width: 800,
                },
                ImageVariant {
                    slug: "images/photo-1600.webp".into(),
                    width: 1600,
                },
            ],
            fallback_slug: Some("images/photo-fallback.jpg".into()),
            lightbox_slug: Some("images/photo-1600.webp".into()),
        },
    );
    let cfg = SiteConfig {
        image_assets,
        cloudflare_beacon_token: Some("tok123".into()),
        ..SiteConfig::default()
    };

    let output = render_site(&vault, &cfg).unwrap();
    let html = String::from_utf8(output.files["index.html"].clone()).unwrap();
    assert!(html.contains("<picture>"));
    assert!(html.contains(
        "<source type=\"image/webp\" srcset=\"/images/photo-800.webp 800w, /images/photo-1600.webp 1600w\" sizes=\"(max-width: 860px) 100vw, 800px\">"
    ));
    assert!(html.contains("decoding=\"async\""));
    assert!(html.contains("src=\"/images/photo-fallback.jpg\""));
    assert!(html.contains("width=\"1600\" height=\"1000\""));
    assert!(html.contains("data-lightbox-src=\"/images/photo-1600.webp\""));
    assert!(html.contains("width=\"400\" height=\"250\""));
    assert!(html.contains(
        "<script defer src=\"https://static.cloudflareinsights.com/beacon.min.js\" data-cf-beacon='{\"token\":\"tok123\"}'></script>"
    ));
}

#[test]
fn emits_dynamic_modules_and_offline_quiz_engine() {
    use noesis_quiz::{
        QuizModule, QuizOption, QuizQuestion, QuizSection, QuizSectionGroup, QuizSimulationConfig,
    };
    use std::collections::BTreeMap;

    assert!(noesis_web::default_modules().is_empty());

    let mut tooltips = BTreeMap::new();
    tooltips.insert("Verim".into(), "Çıktının girdiye oranı.".into());

    let qm = QuizModule {
        id: "systems-101".into(),
        course_code: "CS 1003".into(),
        title: "Systems Engineering".into(),
        period_label: "2. Sınıf • Güz".into(),
        subtitle: "Soru bankası".into(),
        icon_type: "cpu".into(),
        sections: vec![QuizSection {
            id: "vize-1".into(),
            title: "1. Hafta".into(),
            short_title: "Hafta 1".into(),
            group: QuizSectionGroup::Vize,
            question_count: 1,
        }],
        questions: vec![QuizQuestion {
            id: "q1".into(),
            section_id: "vize-1".into(),
            domain_name: "Temel Kavramlar".into(),
            stem: "**Verim** nedir?".into(),
            options: vec![
                QuizOption {
                    key: "A".into(),
                    text: "Çıktı / Girdi".into(),
                    is_correct: true,
                    explanation: "Doğru tanım.".into(),
                },
                QuizOption {
                    key: "B".into(),
                    text: "Girdi / Çıktı".into(),
                    is_correct: false,
                    explanation: "Ters oran.".into(),
                },
            ],
            correct_key: "A".into(),
            overall_explanation: "Verimlilik çıktının girdiye oranıdır.".into(),
            tooltips,
            highlighted: true,
        }],
        simulation: Some(QuizSimulationConfig {
            total_questions: 10,
            core_question_count: 5,
            core_section_ids: vec!["vize-1".into()],
            advanced_section_ids: vec![],
        }),
        source_schema: "test".into(),
    };

    let vault = NoesisEngine::build_vault(
        vec![raw(
            "Notlar/cs1003-ozet.md",
            "---\ntitle: Özet\ncourse_code: CS 1003\n---\nİçerik",
        )],
        vec![],
        &VaultConfig::default(),
    );
    let cfg = SiteConfig {
        quiz_modules: vec![qm],
        modules_ui: ModulesUiConfig {
            title: "Practice Modules".into(),
            subtitle: "Interactive Bank".into(),
            institution: "Open Lab".into(),
            enabled: true,
        },
        ..SiteConfig::default()
    };

    let output = render_site(&vault, &cfg).unwrap();
    let note_html = String::from_utf8(output.files["Notlar/cs1003-ozet.html"].clone()).unwrap();
    assert!(note_html.contains("data-course=\"CS 1003\""));
    assert!(note_html.contains("data-open-modules"));
    assert!(note_html.contains("id=\"modules-dialog\""));
    assert!(note_html.contains("Practice Modules"));
    assert!(note_html.contains("Open Lab"));
    assert!(note_html.contains("Modülü Aç"));

    for key in [
        "static/quiz-engine/quiz.css",
        "static/quiz-engine/quiz.js",
        "static/systems-101-module/index.html",
        "static/systems-101-module/data.json",
    ] {
        assert!(output.files.contains_key(key), "missing {key}");
        if key != "static/systems-101-module/data.json" {
            let text = String::from_utf8(output.files[key].clone()).unwrap();
            assert!(!text.contains("googleusercontent"), "external url in {key}");
            assert!(!text.contains("fonts.googleapis"), "external url in {key}");
            assert!(!text.contains("cdn."), "external url in {key}");
        }
    }
    let quiz_js = String::from_utf8(output.files["static/quiz-engine/quiz.js"].clone()).unwrap();
    assert!(!quiz_js.contains("innerHTML"));
}

#[test]
fn unchanged_html_pages_stay_byte_identical_across_build_ids_while_sw_updates() {
    let vault = NoesisEngine::build_vault(
        vec![
            raw("index.md", "---\ntitle: Ana\n---\n[[not-a]]"),
            raw(
                "not-a.md",
                "---\ntitle: Not A\ncreated: 2025-10-01\n---\nSabit icerik",
            ),
        ],
        vec![],
        &VaultConfig::default(),
    );
    let cfg_a = SiteConfig {
        build_id: "aaaaaaaaaaaa".into(),
        ..SiteConfig::default()
    };
    let cfg_b = SiteConfig {
        build_id: "bbbbbbbbbbbb".into(),
        ..SiteConfig::default()
    };
    let out_a = render_site(&vault, &cfg_a).unwrap();
    let out_b = render_site(&vault, &cfg_b).unwrap();
    assert_eq!(out_a.files["not-a.html"], out_b.files["not-a.html"]);
    assert_ne!(out_a.files["sw.js"], out_b.files["sw.js"]);
    let sw_b = String::from_utf8(out_b.files["sw.js"].clone()).unwrap();
    assert!(sw_b.contains("noesis-bbbbbbbbbbbb-"));
    assert!(sw_b.contains("BASE+'/static/contentIndex.json'"));
}

#[test]
fn folder_pages_list_immediate_subfolders_instead_of_flattening_descendants() {
    let vault = NoesisEngine::build_vault(
        vec![
            raw("index.md", "---\ntitle: Ana Sayfa\n---\nGiriş"),
            raw(
                "dersler/algoritma/hafta-1.md",
                "---\ntitle: Hafta 1\n---\nA",
            ),
            raw(
                "dersler/algoritma/hafta-2.md",
                "---\ntitle: Hafta 2\n---\nB",
            ),
            raw(
                "dersler/veritabani/sql-giris.md",
                "---\ntitle: SQL Giriş\n---\nC",
            ),
            raw("dersler/genel.md", "---\ntitle: Genel Bakış\n---\nD"),
        ],
        vec![],
        &VaultConfig::default(),
    );
    let out = render_site(&vault, &SiteConfig::default()).unwrap();
    let root_folder = String::from_utf8(out.files["dersler/index.html"].clone()).unwrap();
    assert!(root_folder.contains("2 alt klasör ve 1 not bulunuyor"));
    assert!(root_folder.contains("href=\"/dersler/algoritma/\""));
    assert!(root_folder.contains("href=\"/dersler/veritabani/\""));
    assert!(root_folder.contains("2 not"));
    assert!(root_folder.contains("Genel Bakış"));
    assert!(!root_folder.contains("Hafta 1"));
    assert!(!root_folder.contains("SQL Giriş"));

    let sub_folder = String::from_utf8(out.files["dersler/algoritma/index.html"].clone()).unwrap();
    assert!(sub_folder.contains("2 not bulunuyor"));
    assert!(sub_folder.contains("Hafta 1"));
    assert!(sub_folder.contains("Hafta 2"));
}
