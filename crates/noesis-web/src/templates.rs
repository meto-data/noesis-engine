#![forbid(unsafe_code)]

use crate::config::{ModuleDef, SiteConfig};
use crate::html::{RenderContext, escape_attr, escape_html, href_for_slug, render_note_article};
use noesis_core::{ParsedNote, cmp_turkish_natural, simplify_slug, slug_tag, tr_lower};
use regex::Regex;
use std::collections::BTreeMap;
use std::sync::OnceLock;

pub const STYLE_CSS: &str = include_str!("../assets/style.css");
pub const EARLY_JS: &str = include_str!("../assets/early.js");
pub const APP_JS: &str = include_str!("../assets/app.js");

pub struct ShellData<'a> {
    pub modules_json: &'a str,
    pub modules_meta_json: &'a str,
    pub secrets_json: &'a str,
    pub modules_visible: bool,
}

pub struct PageMeta<'a> {
    pub slug: &'a str,
    pub title: &'a str,
    pub description: &'a str,
    pub body_html: &'a str,
    pub breadcrumbs: Vec<(String, String)>,
    pub tags: &'a [String],
    pub created: Option<&'a str>,
    pub word_count: u32,
    pub headings_html: String,
    pub backlinks_html: String,
    pub module_banner_html: String,
    pub prereq_html: String,
    pub audio_src: Option<&'a str>,
    pub cssclasses: &'a [String],
    pub is_index: bool,
    pub has_math: bool,
    pub has_mermaid: bool,
    pub has_code: bool,
}

pub fn compile_modules(modules: &[ModuleDef]) -> Vec<(Regex, &ModuleDef)> {
    modules
        .iter()
        .filter_map(|m| {
            Regex::new(&format!("(?i){}", m.slug_pattern))
                .ok()
                .map(|re| (re, m))
        })
        .collect()
}

fn normalize_course_code(raw: &str) -> String {
    raw.chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .flat_map(char::to_uppercase)
        .collect()
}

pub fn match_module<'a>(
    slug: &str,
    modules: &'a [(Regex, &'a ModuleDef)],
) -> Option<&'a ModuleDef> {
    match_module_for_note(slug, &[], modules)
}

pub fn match_module_for_note<'a>(
    slug: &str,
    course_codes: &[String],
    modules: &'a [(Regex, &'a ModuleDef)],
) -> Option<&'a ModuleDef> {
    if !course_codes.is_empty() {
        for code in course_codes {
            let norm_code = normalize_course_code(code);
            if norm_code.is_empty() {
                continue;
            }
            for (_, m) in modules {
                if !m.course_code.is_empty() && normalize_course_code(&m.course_code) == norm_code {
                    return Some(*m);
                }
            }
        }
    }
    let lower = tr_lower(slug);
    for (re, m) in modules {
        if re.is_match(slug) || re.is_match(&lower) {
            return Some(*m);
        }
    }
    None
}

fn safe_script_json(raw: &str) -> String {
    raw.replace("</", "<\\/")
}

pub fn asset_fingerprint() -> &'static str {
    static FINGERPRINT: OnceLock<String> = OnceLock::new();
    FINGERPRINT.get_or_init(|| {
        let mut h: u64 = 0xcbf2_9ce4_8422_2325;
        for chunk in [
            STYLE_CSS.as_bytes(),
            EARLY_JS.as_bytes(),
            APP_JS.as_bytes(),
            crate::quiz::QUIZ_CSS.as_bytes(),
            crate::quiz::QUIZ_JS.as_bytes(),
        ] {
            for &b in chunk {
                h ^= u64::from(b);
                h = h.wrapping_mul(0x0100_0000_01b3);
            }
        }
        format!("{h:016x}")
    })
}

pub fn build_breadcrumbs(
    vault_path: &str,
    title: &str,
    base_prefix: &str,
) -> Vec<(String, String)> {
    let mut crumbs = vec![("Ana Sayfa".into(), href_for_slug(base_prefix, "index"))];
    let parts: Vec<&str> = vault_path.split('/').collect();
    if parts.len() <= 1 {
        return crumbs;
    }
    let mut slug_parts = Vec::new();
    for seg in &parts[..parts.len() - 1] {
        slug_parts.push(noesis_core::sluggify(seg));
        let folder_slug = slug_parts.join("/");
        crumbs.push(((*seg).into(), format!("{base_prefix}/{folder_slug}/")));
    }
    if !parts
        .last()
        .is_some_and(|f| f.eq_ignore_ascii_case("index.md"))
    {
        crumbs.push((title.into(), String::new()));
    }
    crumbs
}

pub struct SubfolderEntry {
    pub slug: String,
    pub title: String,
    pub total_notes: usize,
}

#[derive(Default)]
pub struct FolderListing<'a> {
    pub subfolders: Vec<SubfolderEntry>,
    pub direct_notes: Vec<&'a ParsedNote>,
}

impl FolderListing<'_> {
    pub fn is_empty(&self) -> bool {
        self.subfolders.is_empty() && self.direct_notes.is_empty()
    }
}

pub fn render_content_page(
    note: &ParsedNote,
    ctx: &RenderContext<'_>,
    cfg: &SiteConfig,
    compiled_modules: &[(Regex, &ModuleDef)],
    listing: &FolderListing<'_>,
    shell: &ShellData<'_>,
) -> String {
    let mut article_html = render_note_article(note, ctx);
    if !listing.is_empty() {
        article_html.push_str(&render_folder_listing_html(listing, &cfg.base_path));
    }
    let mut toc_html = String::new();
    if !note.headings.is_empty() {
        toc_html.push_str("<ul class=\"toc-content\">");
        for h in &note.headings {
            toc_html.push_str(&format!("<li class=\"toc-depth-{}\"><a href=\"#", h.level));
            escape_html(&h.slug, &mut toc_html);
            toc_html.push_str("\" data-for=\"");
            escape_html(&h.slug, &mut toc_html);
            toc_html.push_str("\">");
            escape_html(&h.text, &mut toc_html);
            toc_html.push_str("</a></li>");
        }
        toc_html.push_str("</ul>");
    }
    let mut backlinks_html = String::new();
    if !note.backlinks.is_empty() {
        backlinks_html.push_str("<ul class=\"backlinks-list\">");
        for bl in &note.backlinks {
            let mut href = href_for_slug(ctx.base_prefix, &bl.source_slug);
            if let Some(h) = &bl.target_heading_slug {
                href.push('#');
                href.push_str(h);
            }
            backlinks_html.push_str("<li><a class=\"internal\" href=\"");
            escape_html(&href, &mut backlinks_html);
            backlinks_html.push_str("\" data-slug=\"");
            escape_html(&bl.source_slug, &mut backlinks_html);
            backlinks_html.push_str("\">");
            escape_html(&bl.source_title, &mut backlinks_html);
            backlinks_html.push_str("</a></li>");
        }
        backlinks_html.push_str("</ul>");
    }
    let module_banner_html =
        match_module_for_note(&note.slug, &note.course_codes, compiled_modules)
            .map(|m| render_module_banner(m, ctx.base_prefix))
            .unwrap_or_default();
    let prereq_html = if note.frontmatter.prerequisites.is_empty() {
        String::new()
    } else {
        let mut s =
            String::from("<aside class=\"prerequisite-banner glass-surface\" data-prereqs=\"");
        escape_html(&note.frontmatter.prerequisites.join(","), &mut s);
        s.push_str("\"><strong>Önkoşul Notlar:</strong> ");
        for (idx, p) in note.frontmatter.prerequisites.iter().enumerate() {
            if idx > 0 {
                s.push_str(", ");
            }
            s.push_str("<span class=\"prereq-pill\">");
            escape_html(p, &mut s);
            s.push_str("</span>");
        }
        s.push_str("</aside>");
        s
    };
    let description: String = note
        .plain_text
        .raw_plain
        .chars()
        .take(160)
        .collect::<String>()
        .replace('\n', " ");
    let has_mermaid = note.blocks.iter().any(has_mermaid_block);
    let has_code = article_html.contains("<code")
        || article_html.contains("code-figure")
        || article_html.contains("interactive-puzzle-widget");
    let meta = PageMeta {
        slug: &note.slug,
        title: &note.title,
        description: &description,
        body_html: &article_html,
        breadcrumbs: build_breadcrumbs(&note.vault_path, &note.title, ctx.base_prefix),
        tags: &note.tags,
        created: note.frontmatter.created.as_deref(),
        word_count: note.stats.word_count,
        headings_html: toc_html,
        backlinks_html,
        module_banner_html,
        prereq_html,
        audio_src: note.frontmatter.audio.as_deref(),
        cssclasses: &note.frontmatter.cssclasses,
        is_index: note.slug == "index",
        has_math: !note.math_blocks.is_empty(),
        has_mermaid,
        has_code,
    };
    render_shell(&meta, cfg, shell)
}

fn has_mermaid_block(block: &noesis_core::NoteBlock) -> bool {
    match block {
        noesis_core::NoteBlock::MermaidBlock { .. } => true,
        noesis_core::NoteBlock::Callout { items, .. }
        | noesis_core::NoteBlock::BlockQuote { items, .. }
        | noesis_core::NoteBlock::List { content: items, .. } => items
            .iter()
            .any(|it| matches!(it, noesis_core::CalloutItem::MermaidBlock { .. })),
        noesis_core::NoteBlock::Columns { columns, .. } => columns.iter().any(|c| {
            c.items
                .iter()
                .any(|it| matches!(it, noesis_core::CalloutItem::MermaidBlock { .. }))
        }),
        _ => false,
    }
}

fn module_icon_svg(icon_type: &str) -> &'static str {
    match icon_type {
        "oop" => {
            "<svg width=\"20\" height=\"20\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2\" stroke-linecap=\"round\" stroke-linejoin=\"round\"><polygon points=\"12 2 2 7 12 12 22 7 12 2\"/><polyline points=\"2 17 12 22 22 17\"/><polyline points=\"2 12 12 17 22 12\"/></svg>"
        }
        "language" => {
            "<svg width=\"20\" height=\"20\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2\" stroke-linecap=\"round\" stroke-linejoin=\"round\"><path d=\"M4 19.5A2.5 2.5 0 0 1 6.5 17H20\"/><path d=\"M6.5 2H20v20H6.5A2.5 2.5 0 0 1 4 19.5v-15A2.5 2.5 0 0 1 6.5 2z\"/></svg>"
        }
        "finance" => {
            "<svg width=\"20\" height=\"20\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2\" stroke-linecap=\"round\" stroke-linejoin=\"round\"><line x1=\"12\" y1=\"1\" x2=\"12\" y2=\"23\"/><path d=\"M17 5H9.5a3.5 3.5 0 0 0 0 7h5a3.5 3.5 0 0 1 0 7H6\"/></svg>"
        }
        "web" => {
            "<svg width=\"20\" height=\"20\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2\" stroke-linecap=\"round\" stroke-linejoin=\"round\"><circle cx=\"12\" cy=\"12\" r=\"9\"/><path d=\"M3 12h18\"/><path d=\"M12 3c2.5 2.7 4 5.7 4 9s-1.5 6.3-4 9c-2.5-2.7-4-5.7-4-9s1.5-6.3 4-9Z\"/></svg>"
        }
        "ethics" => {
            "<svg width=\"20\" height=\"20\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2\" stroke-linecap=\"round\" stroke-linejoin=\"round\"><path d=\"m16 16 3-8 3 8c-.87.2-1.93.3-3 .3s-2.13-.1-3-.3Z\"/><path d=\"m2 16 3-8 3 8c-.87.2-1.93.3-3 .3s-2.13-.1-3-.3Z\"/><path d=\"M7 21h10\"/><path d=\"M12 3v18\"/><path d=\"M3 7h18\"/></svg>"
        }
        "cpu" => {
            "<svg width=\"20\" height=\"20\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2\" stroke-linecap=\"round\" stroke-linejoin=\"round\"><rect x=\"4\" y=\"4\" width=\"16\" height=\"16\" rx=\"2\"/><rect x=\"9\" y=\"9\" width=\"6\" height=\"6\"/><path d=\"M15 2v2M15 20v2M2 15h2M2 9h2M20 15h2M20 9h2M9 2v2M9 20v2\"/></svg>"
        }
        "briefcase" => {
            "<svg width=\"20\" height=\"20\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2\" stroke-linecap=\"round\" stroke-linejoin=\"round\"><rect x=\"2\" y=\"7\" width=\"20\" height=\"14\" rx=\"2\" ry=\"2\"/><path d=\"M16 21V5a2 2 0 0 0-2-2h-4a2 2 0 0 0-2 2v16\"/></svg>"
        }
        "research" => {
            "<svg width=\"20\" height=\"20\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2\" stroke-linecap=\"round\" stroke-linejoin=\"round\"><circle cx=\"12\" cy=\"12\" r=\"10\"/><polygon points=\"16.24 7.76 14.12 14.12 7.76 16.24 9.88 9.88 16.24 7.76\"/></svg>"
        }
        _ => {
            "<svg width=\"20\" height=\"20\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2\" stroke-linecap=\"round\" stroke-linejoin=\"round\"><rect x=\"2\" y=\"3\" width=\"20\" height=\"14\" rx=\"2\" ry=\"2\"/><line x1=\"8\" y1=\"21\" x2=\"16\" y2=\"21\"/><line x1=\"12\" y1=\"17\" x2=\"12\" y2=\"21\"/></svg>"
        }
    }
}

fn render_module_banner(m: &ModuleDef, base_prefix: &str) -> String {
    let url = format!("{base_prefix}/{}", m.module_url.trim_start_matches('/'));
    let icon = module_icon_svg(&m.icon_type);
    format!(
        "<div class=\"module-banner glass-surface\" data-course=\"{}\"><div class=\"module-banner-lead\"><span class=\"module-banner-icon\" aria-hidden=\"true\">{icon}</span><div class=\"module-banner-info\"><div class=\"module-banner-title-row\"><strong>{}</strong><span class=\"module-period\">{}</span></div><p>{}</p></div></div><a class=\"module-cta\" href=\"{}\" data-router-ignore=\"true\" data-no-popover=\"true\" target=\"_blank\" rel=\"noopener\"><span>Modülü Aç</span><svg width=\"15\" height=\"15\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2.2\" stroke-linecap=\"round\" stroke-linejoin=\"round\" aria-hidden=\"true\"><path d=\"M7 17 17 7\"/><path d=\"M7 7h10v10\"/></svg></a></div>",
        escape_attr(&m.course_code),
        escape_attr(&m.title),
        escape_attr(&m.period_label),
        escape_attr(&m.subtitle),
        escape_attr(&url),
    )
}

fn render_folder_listing_html(listing: &FolderListing<'_>, base_path: &str) -> String {
    let mut sorted_folders: Vec<&SubfolderEntry> = listing.subfolders.iter().collect();
    sorted_folders.sort_by(|a, b| cmp_turkish_natural(&a.title, &b.title));
    let mut sorted_notes = listing.direct_notes.clone();
    sorted_notes.sort_by(|a, b| cmp_turkish_natural(&a.title, &b.title));

    let count_text = match (sorted_folders.len(), sorted_notes.len()) {
        (f, 0) if f > 0 => format!("Bu klasörde {f} alt klasör bulunuyor."),
        (0, n) => format!("Bu klasörde {n} not bulunuyor."),
        (f, n) => format!("Bu klasörde {f} alt klasör ve {n} not bulunuyor."),
    };

    let mut body = String::from("<div class=\"folder-summary\"><p class=\"folder-count\">");
    body.push_str(&count_text);
    body.push_str("</p><ul class=\"section-ul\">");

    for sf in sorted_folders {
        let href = format!(
            "{}/{}/",
            base_path.trim_end_matches('/'),
            sf.slug.trim_matches('/')
        );
        body.push_str(
            "<li class=\"section-li glass-row is-folder\"><a class=\"internal section-link folder-link\" data-no-popover=\"true\" href=\"",
        );
        escape_html(&href, &mut body);
        body.push_str("\" data-slug=\"");
        escape_html(&format!("{}/index", sf.slug), &mut body);
        body.push_str("\"><svg class=\"folder-row-icon\" width=\"17\" height=\"17\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2\" stroke-linecap=\"round\" stroke-linejoin=\"round\" aria-hidden=\"true\"><path d=\"M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z\"/></svg><span>");
        escape_html(&sf.title, &mut body);
        body.push_str("</span></a><span class=\"section-meta folder-badge\">");
        body.push_str(&format!("{} not", sf.total_notes));
        body.push_str("</span></li>");
    }

    for n in sorted_notes {
        let href = href_for_slug(base_path, &n.slug);
        body.push_str(
            "<li class=\"section-li glass-row\"><a class=\"internal section-link\" data-no-popover=\"true\" href=\"",
        );
        escape_html(&href, &mut body);
        body.push_str("\" data-slug=\"");
        escape_html(&n.slug, &mut body);
        body.push_str("\">");
        escape_html(&n.title, &mut body);
        body.push_str("</a>");
        if let Some(created) = &n.frontmatter.created {
            body.push_str("<span class=\"section-meta\">");
            escape_html(created, &mut body);
            body.push_str("</span>");
        }
        body.push_str("</li>");
    }
    body.push_str("</ul></div>");
    body
}

pub fn render_folder_page(
    folder_slug: &str,
    folder_title: &str,
    listing: &FolderListing<'_>,
    cfg: &SiteConfig,
    compiled_modules: &[(Regex, &ModuleDef)],
    shell: &ShellData<'_>,
) -> String {
    let body = render_folder_listing_html(listing, &cfg.base_path);
    let module_banner_html = match_module(folder_slug, compiled_modules)
        .map(|m| render_module_banner(m, &cfg.base_path))
        .unwrap_or_default();
    let meta = PageMeta {
        slug: folder_slug,
        title: folder_title,
        description: folder_title,
        body_html: &body,
        breadcrumbs: build_breadcrumbs(
            &format!("{folder_slug}/index.md"),
            folder_title,
            &cfg.base_path,
        ),
        tags: &[],
        created: None,
        word_count: 0,
        headings_html: String::new(),
        backlinks_html: String::new(),
        module_banner_html,
        prereq_html: String::new(),
        audio_src: None,
        cssclasses: &[],
        is_index: false,
        has_math: false,
        has_mermaid: false,
        has_code: false,
    };
    render_shell(&meta, cfg, shell)
}

pub fn render_tag_index_page(
    tag_map: &BTreeMap<String, Vec<&ParsedNote>>,
    cfg: &SiteConfig,
    shell: &ShellData<'_>,
) -> String {
    let mut body = String::from("<div class=\"tag-index-grid\">");
    for (tag, notes) in tag_map {
        let href = href_for_slug(&cfg.base_path, &format!("tags/{}", slug_tag(tag)));
        body.push_str("<a class=\"internal glass-pill tag-card\" data-no-popover=\"true\" href=\"");
        escape_html(&href, &mut body);
        body.push_str("\"><span>#");
        escape_html(tag, &mut body);
        body.push_str("</span><span class=\"tag-count\">");
        body.push_str(&notes.len().to_string());
        body.push_str("</span></a>");
    }
    body.push_str("</div>");
    let meta = PageMeta {
        slug: "tags/index",
        title: "Etiketler",
        description: "Tüm not etiketleri",
        body_html: &body,
        breadcrumbs: vec![
            ("Ana Sayfa".into(), href_for_slug(&cfg.base_path, "index")),
            ("Etiketler".into(), String::new()),
        ],
        tags: &[],
        created: None,
        word_count: 0,
        headings_html: String::new(),
        backlinks_html: String::new(),
        module_banner_html: String::new(),
        prereq_html: String::new(),
        audio_src: None,
        cssclasses: &[],
        is_index: false,
        has_math: false,
        has_mermaid: false,
        has_code: false,
    };
    render_shell(&meta, cfg, shell)
}

pub fn render_tag_page(
    tag: &str,
    notes: &[&ParsedNote],
    cfg: &SiteConfig,
    shell: &ShellData<'_>,
) -> String {
    let mut sorted = notes.to_vec();
    sorted.sort_by(|a, b| cmp_turkish_natural(&a.title, &b.title));
    let mut body = format!(
        "<p class=\"folder-count\">#{} etiketinde {} not bulunuyor.</p><ul class=\"section-ul\">",
        escape_attr(tag),
        sorted.len()
    );
    for n in sorted {
        let href = href_for_slug(&cfg.base_path, &n.slug);
        body.push_str(
            "<li class=\"section-li glass-row\"><a class=\"internal section-link\" data-no-popover=\"true\" href=\"",
        );
        escape_html(&href, &mut body);
        body.push_str("\" data-slug=\"");
        escape_html(&n.slug, &mut body);
        body.push_str("\">");
        escape_html(&n.title, &mut body);
        body.push_str("</a></li>");
    }
    body.push_str("</ul>");
    let title = format!("#{tag}");
    let slug = format!("tags/{}", slug_tag(tag));
    let meta = PageMeta {
        slug: &slug,
        title: &title,
        description: &title,
        body_html: &body,
        breadcrumbs: vec![
            ("Ana Sayfa".into(), href_for_slug(&cfg.base_path, "index")),
            (
                "Etiketler".into(),
                href_for_slug(&cfg.base_path, "tags/index"),
            ),
            (title.clone(), String::new()),
        ],
        tags: &[],
        created: None,
        word_count: 0,
        headings_html: String::new(),
        backlinks_html: String::new(),
        module_banner_html: String::new(),
        prereq_html: String::new(),
        audio_src: None,
        cssclasses: &[],
        is_index: false,
        has_math: false,
        has_mermaid: false,
        has_code: false,
    };
    render_shell(&meta, cfg, shell)
}

pub fn render_not_found_page(cfg: &SiteConfig, shell: &ShellData<'_>) -> String {
    let home = href_for_slug(&cfg.base_path, "index");
    let body = format!(
        "<div class=\"error-state-card\"><div class=\"error-state-icon\" aria-hidden=\"true\"><svg width=\"32\" height=\"32\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.8\" stroke-linecap=\"round\" stroke-linejoin=\"round\"><circle cx=\"12\" cy=\"12\" r=\"10\"/><polygon points=\"16.24 7.76 14.12 14.12 7.76 16.24 9.88 9.88 16.24 7.76\"/></svg></div><span class=\"error-state-code\">404</span><h2>Bu sayfa bulunamadı</h2><p>Aradığınız not taşınmış, gizlenmiş ya da henüz yazılmamış olabilir. Ana sayfaya dönebilir veya aramada arayabilirsiniz.</p><div class=\"error-state-actions\"><a class=\"liquid-btn primary\" href=\"{}\">Ana Sayfaya Dön</a><button type=\"button\" class=\"liquid-btn secondary\" data-open-search>Notlarda Ara</button></div></div>",
        escape_attr(&home)
    );
    let meta = PageMeta {
        slug: "404",
        title: "Sayfa Bulunamadı",
        description: "404",
        body_html: &body,
        breadcrumbs: vec![],
        tags: &[],
        created: None,
        word_count: 0,
        headings_html: String::new(),
        backlinks_html: String::new(),
        module_banner_html: String::new(),
        prereq_html: String::new(),
        audio_src: None,
        cssclasses: &[],
        is_index: false,
        has_math: false,
        has_mermaid: false,
        has_code: false,
    };
    render_shell(&meta, cfg, shell)
}

pub const FAVICON_LINK: &str = "<link rel=\"icon\" type=\"image/svg+xml\" href=\"data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 64 64'%3E%3Cdefs%3E%3ClinearGradient id='g' x1='0' y1='0' x2='1' y2='1'%3E%3Cstop offset='0' stop-color='%23102F52'/%3E%3Cstop offset='1' stop-color='%231E5EA8'/%3E%3C/linearGradient%3E%3C/defs%3E%3Crect width='64' height='64' rx='16' fill='url(%23g)'/%3E%3Ctext x='32' y='44' text-anchor='middle' font-family='sans-serif' font-weight='800' font-size='34' fill='%23F4F9FF'%3EN%3C/text%3E%3C/svg%3E\">";

pub fn render_offline_page(cfg: &SiteConfig) -> String {
    let home = href_for_slug(&cfg.base_path, "index");
    let asset_ver = asset_fingerprint();
    let bp = escape_attr(&cfg.base_path);
    let default_theme = escape_attr(&cfg.default_theme);
    let default_dark = escape_attr(&cfg.default_dark_theme);
    format!(
        "<!doctype html><html lang=\"tr\" saved-theme=\"{default_theme}\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width,initial-scale=1\"><meta name=\"color-scheme\" content=\"light dark\">{FAVICON_LINK}<title>Çevrim dışı | {}</title><link rel=\"preconnect\" href=\"https://fonts.googleapis.com\"><link rel=\"preconnect\" href=\"https://fonts.gstatic.com\" crossorigin><link rel=\"stylesheet\" href=\"https://fonts.googleapis.com/css2?family=Plus+Jakarta+Sans:wght@400;500;600;700;800&display=swap\"><link rel=\"stylesheet\" href=\"{bp}/static/style.css?v={asset_ver}\"><script src=\"{bp}/static/early.js?v={asset_ver}\" data-default-light=\"{default_theme}\" data-default-dark=\"{default_dark}\"></script></head><body class=\"offline-body\"><main class=\"error-state-card is-standalone\"><div class=\"error-state-icon\" aria-hidden=\"true\"><svg width=\"34\" height=\"34\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.8\" stroke-linecap=\"round\" stroke-linejoin=\"round\"><path d=\"m2 2 20 20\"/><path d=\"M5.782 5.782A7 7 0 0 0 9 19h8.5a4.5 4.5 0 0 0 1.307-.193\"/><path d=\"M21.532 16.5A4.5 4.5 0 0 0 17.5 10h-1.79A7.008 7.008 0 0 0 10 5.07\"/></svg></div><span class=\"error-state-code\">ÇEVRİM DIŞI</span><h1>Bağlantı Yok</h1><p>Bu not cihaz önbelleğinde bulunmuyor. İnternet bağlantısı geri geldiğinde tekrar deneyebilir veya ana sayfaya dönebilirsiniz.</p><div class=\"error-state-actions\"><button type=\"button\" class=\"liquid-btn primary\" onclick=\"location.reload()\">Tekrar Dene</button><a class=\"liquid-btn secondary\" href=\"{}\">Ana Sayfaya Dön</a></div></main></body></html>",
        escape_attr(&cfg.title),
        escape_attr(&home)
    )
}

pub fn render_redirect_page(target_url: &str) -> String {
    let esc = escape_attr(target_url);
    format!(
        "<!doctype html><html lang=\"tr\"><head><meta charset=\"utf-8\"><link rel=\"canonical\" href=\"{esc}\"><meta http-equiv=\"refresh\" content=\"0; url={esc}\"><title>Yönlendiriliyor...</title></head><body><a href=\"{esc}\">Yönlendiriliyor...</a></body></html>"
    )
}

pub fn render_sitemap_xml(notes: &[ParsedNote], cfg: &SiteConfig) -> String {
    let base = cfg.base_url.trim_end_matches('/');
    let mut xml = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?><urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">",
    );
    for n in notes {
        let simple = simplify_slug(&n.slug);
        let loc = if simple == "/" {
            format!("{base}/")
        } else {
            format!("{base}/{}", simple.trim_start_matches('/'))
        };
        xml.push_str("<url><loc>");
        escape_html(&loc, &mut xml);
        xml.push_str("</loc>");
        if let Some(d) = n
            .frontmatter
            .updated
            .as_deref()
            .or(n.frontmatter.created.as_deref())
        {
            xml.push_str("<lastmod>");
            escape_html(d, &mut xml);
            xml.push_str("</lastmod>");
        }
        xml.push_str("</url>");
    }
    xml.push_str("</urlset>");
    xml
}

pub fn render_rss_xml(notes: &[ParsedNote], cfg: &SiteConfig) -> String {
    let base = cfg.base_url.trim_end_matches('/');
    let mut recent: Vec<&ParsedNote> = notes.iter().collect();
    recent.sort_by(|a, b| {
        let da = a.frontmatter.created.as_deref().unwrap_or("");
        let db = b.frontmatter.created.as_deref().unwrap_or("");
        db.cmp(da).then_with(|| a.slug.cmp(&b.slug))
    });
    let mut xml = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?><rss version=\"2.0\"><channel><title>{}</title><link>{}/</link><description>{}</description>",
        escape_attr(&cfg.title),
        escape_attr(base),
        escape_attr(&cfg.title)
    );
    for n in recent.into_iter().take(15) {
        let loc = format!("{base}/{}", simplify_slug(&n.slug).trim_start_matches('/'));
        let desc: String = n.plain_text.raw_plain.chars().take(240).collect();
        xml.push_str("<item><title>");
        escape_html(&n.title, &mut xml);
        xml.push_str("</title><link>");
        escape_html(&loc, &mut xml);
        xml.push_str("</link><description>");
        escape_html(&desc, &mut xml);
        xml.push_str("</description></item>");
    }
    xml.push_str("</channel></rss>");
    xml
}

pub fn render_manifest_webmanifest(cfg: &SiteConfig) -> String {
    let start_url = if cfg.base_path.is_empty() {
        "/".into()
    } else {
        format!("{}/", cfg.base_path)
    };
    serde_json::json!({
        "name": cfg.title,
        "short_name": cfg.title,
        "start_url": start_url,
        "display": "standalone",
        "background_color": "#EFF5FB",
        "theme_color": "#102F52",
        "lang": "tr",
        "icons": []
    })
    .to_string()
}

pub fn render_edge_headers(cfg: &SiteConfig) -> String {
    let bp = cfg.base_path.trim_end_matches('/');
    let static_prefix = if bp.is_empty() {
        "/static".to_string()
    } else {
        format!("{bp}/static")
    };
    let root_prefix = if bp.is_empty() { "" } else { bp };
    format!(
        "/*\n\
  X-Content-Type-Options: nosniff\n\
  X-Frame-Options: SAMEORIGIN\n\
  Referrer-Policy: strict-origin-when-cross-origin\n\
  Permissions-Policy: camera=(), microphone=(), geolocation=()\n\
\n\
{static_prefix}/*\n\
  Cache-Control: public, max-age=31536000, immutable\n\
\n\
{static_prefix}/contentIndex.json\n\
  Cache-Control: no-cache\n\
\n\
{static_prefix}/searchIndex.json\n\
  Cache-Control: no-cache\n\
\n\
{static_prefix}/explorerTree.json\n\
  Cache-Control: no-cache\n\
\n\
{root_prefix}/sw.js\n\
  Cache-Control: no-cache\n\
\n\
{root_prefix}/\n\
  Cache-Control: no-cache\n\
\n\
{root_prefix}/*.html\n\
  Cache-Control: no-cache\n"
    )
}

pub fn render_sw_js(cfg: &SiteConfig) -> String {
    let bp = &cfg.base_path;
    let asset_ver = asset_fingerprint();
    let build_id = escape_attr(&format!("{}-{asset_ver}", cfg.build_id));
    format!(
        "const CACHE='noesis-{build_id}';const BASE='{}';const SHELL=[BASE+'/',BASE+'/static/style.css?v={asset_ver}',BASE+'/static/early.js?v={asset_ver}',BASE+'/static/app.js?v={asset_ver}',BASE+'/static/contentIndex.json',BASE+'/static/explorerTree.json',BASE+'/offline.html'];self.addEventListener('install',e=>{{e.waitUntil(caches.open(CACHE).then(c=>c.addAll(SHELL)).then(()=>self.skipWaiting()));}});self.addEventListener('activate',e=>{{e.waitUntil(caches.keys().then(ks=>Promise.all(ks.filter(k=>k!==CACHE).map(k=>caches.delete(k)))).then(()=>self.clients.claim()));}});self.addEventListener('fetch',e=>{{if(e.request.method!=='GET')return;const url=new URL(e.request.url);if(url.origin!==location.origin)return;if(e.request.mode==='navigate'){{e.respondWith(fetch(e.request).then(r=>{{if(r.ok){{const cp=r.clone();e.waitUntil(caches.open(CACHE).then(c=>c.put(e.request,cp)));}}return r;}}).catch(()=>caches.match(e.request).then(m=>m||caches.match(BASE+'/offline.html'))));return;}}if(url.pathname.startsWith(BASE+'/static/')){{if(url.searchParams.has('v')){{e.respondWith(caches.open(CACHE).then(c=>c.match(e.request).then(m=>m||fetch(e.request).then(r=>{{if(r.ok)c.put(e.request,r.clone());return r;}}))));return;}}e.respondWith(caches.open(CACHE).then(c=>c.match(e.request).then(m=>{{const net=fetch(e.request).then(r=>{{if(r.ok)c.put(e.request,r.clone());return r;}}).catch(()=>m);if(m){{e.waitUntil(net);return m;}}return net;}})));return;}}e.respondWith(caches.match(e.request).then(m=>m||fetch(e.request).then(r=>{{if(r.ok){{const cp=r.clone();e.waitUntil(caches.open(CACHE).then(c=>c.put(e.request,cp)));}}return r;}})));}});",
        escape_attr(bp),
    )
}

fn render_shell(meta: &PageMeta<'_>, cfg: &SiteConfig, shell: &ShellData<'_>) -> String {
    let bp = &cfg.base_path;
    let home_href = href_for_slug(bp, "index");
    let read_mins = ((meta.word_count as f64) / 200.0).ceil().max(1.0) as u32;
    let mut crumbs_html = String::new();
    if !meta.is_index && !meta.breadcrumbs.is_empty() {
        crumbs_html.push_str("<nav class=\"breadcrumb-container\" aria-label=\"Konum\">");
        for (idx, (label, href)) in meta.breadcrumbs.iter().enumerate() {
            if idx > 0 {
                crumbs_html.push_str("<span class=\"crumb-sep\" aria-hidden=\"true\">❯</span>");
            }
            if href.is_empty() {
                crumbs_html.push_str("<span class=\"crumb-current\">");
                escape_html(label, &mut crumbs_html);
                crumbs_html.push_str("</span>");
            } else {
                crumbs_html.push_str("<a class=\"internal crumb-link\" href=\"");
                escape_html(href, &mut crumbs_html);
                crumbs_html.push_str("\">");
                escape_html(label, &mut crumbs_html);
                crumbs_html.push_str("</a>");
            }
        }
        crumbs_html.push_str("</nav>");
    }
    let mut meta_bar = String::new();
    if meta.created.is_some() || meta.word_count > 0 {
        meta_bar.push_str("<p class=\"content-meta\">");
        if let Some(d) = meta.created {
            meta_bar.push_str("<span class=\"meta-chip\"><svg width=\"14\" height=\"14\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2\"><rect x=\"3\" y=\"4\" width=\"18\" height=\"18\" rx=\"2\"/><line x1=\"16\" y1=\"2\" x2=\"16\" y2=\"6\"/><line x1=\"8\" y1=\"2\" x2=\"8\" y2=\"6\"/><line x1=\"3\" y1=\"10\" x2=\"21\" y2=\"10\"/></svg><time>");
            escape_html(d, &mut meta_bar);
            meta_bar.push_str("</time></span>");
        }
        if meta.word_count > 0 {
            meta_bar.push_str(&format!(
                "<span class=\"meta-chip\"><svg width=\"14\" height=\"14\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2\"><circle cx=\"12\" cy=\"12\" r=\"10\"/><polyline points=\"12 6 12 12 16 14\"/></svg>{read_mins} dk okuma • {} kelime</span>",
                meta.word_count
            ));
        }
        meta_bar.push_str("</p>");
    }
    let tags_html = String::new();
    let _ = meta.tags;
    let audio_html = meta
        .audio_src
        .map(|src| {
            format!(
                "<div class=\"noesis-audio-player glass-surface\" data-audio-src=\"{}\"><button type=\"button\" class=\"audio-play-btn liquid-btn primary\">▶ Dinle</button><span class=\"audio-title\">Sesli Özet</span><audio preload=\"metadata\" src=\"{}\"></audio></div>",
                escape_attr(src),
                escape_attr(src),
            )
        })
        .unwrap_or_default();
    let mut article_classes = String::from("popover-hint");
    for cls in meta.cssclasses {
        article_classes.push(' ');
        escape_html(cls, &mut article_classes);
    }
    let mut footer_html = String::from("<ul class=\"footer-links\">");
    for (label, url) in &cfg.footer_links {
        footer_html.push_str("<li><a href=\"");
        escape_html(url, &mut footer_html);
        footer_html.push_str("\" target=\"_blank\" rel=\"noopener\">");
        escape_html(label, &mut footer_html);
        footer_html.push_str("</a></li>");
    }
    footer_html.push_str("</ul>");

    let asset_ver = asset_fingerprint();
    let build_id = escape_attr(asset_ver);
    let code_font_link = if meta.has_code {
        "<link rel=\"stylesheet\" href=\"https://fonts.googleapis.com/css2?family=JetBrains+Mono:wght@400;500;600&display=swap\" data-noesis-code-font=\"true\">"
    } else {
        ""
    };
    let katex_head = if meta.has_math {
        "<link rel=\"preconnect\" href=\"https://cdn.jsdelivr.net\" crossorigin><link rel=\"stylesheet\" href=\"https://cdn.jsdelivr.net/npm/katex@0.16.11/dist/katex.min.css\" crossorigin=\"anonymous\" data-noesis-katex-css=\"true\">"
    } else {
        ""
    };
    let katex_scripts = if meta.has_math {
        "<script defer src=\"https://cdn.jsdelivr.net/npm/katex@0.16.11/dist/katex.min.js\" crossorigin=\"anonymous\" data-noesis-katex-js=\"true\"></script><script defer src=\"https://cdn.jsdelivr.net/npm/katex@0.16.11/dist/contrib/auto-render.min.js\" crossorigin=\"anonymous\" data-noesis-katex-auto=\"true\"></script>"
    } else {
        ""
    };
    let beacon_script = cfg
        .cloudflare_beacon_token
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|token| {
            format!(
                "<script defer src=\"https://static.cloudflareinsights.com/beacon.min.js\" data-cf-beacon='{{\"token\":\"{}\"}}'></script>",
                escape_attr(token)
            )
        })
        .unwrap_or_default();

    let mod_title_esc = escape_attr(&cfg.modules_ui.title);
    let mod_sub_esc = escape_attr(&cfg.modules_ui.subtitle);
    let mod_inst_esc = escape_attr(&cfg.modules_ui.institution);
    let site_title_esc = escape_attr(&cfg.title);
    let mobile_modules_btn = if shell.modules_visible {
        format!(
            "<button type=\"button\" class=\"icon-orb\" data-open-modules aria-label=\"{mod_title_esc}\"><svg width=\"17\" height=\"17\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2\" stroke-linecap=\"round\" stroke-linejoin=\"round\" aria-hidden=\"true\"><rect x=\"3\" y=\"3\" width=\"7\" height=\"7\" rx=\"1.5\"/><rect x=\"14\" y=\"3\" width=\"7\" height=\"7\" rx=\"1.5\"/><rect x=\"3\" y=\"14\" width=\"7\" height=\"7\" rx=\"1.5\"/><rect x=\"14\" y=\"14\" width=\"7\" height=\"7\" rx=\"1.5\"/></svg></button>"
        )
    } else {
        String::new()
    };
    let desktop_modules_btn = if shell.modules_visible {
        format!(
            "<button type=\"button\" class=\"icon-orb\" data-open-modules aria-label=\"{mod_title_esc}\" title=\"{mod_title_esc}\"><svg width=\"17\" height=\"17\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2\" stroke-linecap=\"round\" stroke-linejoin=\"round\" aria-hidden=\"true\"><rect x=\"3\" y=\"3\" width=\"7\" height=\"7\" rx=\"1.5\"/><rect x=\"14\" y=\"3\" width=\"7\" height=\"7\" rx=\"1.5\"/><rect x=\"3\" y=\"14\" width=\"7\" height=\"7\" rx=\"1.5\"/><rect x=\"14\" y=\"14\" width=\"7\" height=\"7\" rx=\"1.5\"/></svg></button>"
        )
    } else {
        String::new()
    };
    let modules_dialog_html = if shell.modules_visible {
        format!(
            "<dialog id=\"modules-dialog\" class=\"liquid-dialog modules-dialog\" closedby=\"any\" aria-labelledby=\"modules-dialog-title\">\
<div class=\"modules-portal\">\
<aside class=\"modules-sidebar\">\
<div class=\"modules-sidebar-head\">\
<div class=\"modules-brand-badge\" aria-hidden=\"true\"><svg width=\"18\" height=\"18\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2\" stroke-linecap=\"round\" stroke-linejoin=\"round\"><path d=\"M4 19.5v-15A2.5 2.5 0 0 1 6.5 2H20v20H6.5a2.5 2.5 0 0 1-2.5-2.5Z\"/><path d=\"M6 6h10\"/><path d=\"M6 10h10\"/></svg></div>\
<div class=\"modules-brand-titles\"><span id=\"modules-dialog-title\" class=\"modules-brand-title\">{mod_title_esc}</span><span class=\"modules-brand-sub\">{mod_inst_esc}</span></div>\
</div>\
<div class=\"modules-grade-section\" id=\"modules-grade-section\">\
<div class=\"modules-section-label\">FİLTRE</div>\
<nav class=\"modules-grade-nav\" id=\"modules-grade-nav\" aria-label=\"Kategori Filtreleri\"></nav>\
</div>\
<div class=\"modules-sidebar-foot\"><strong>{site_title_esc}</strong><span>{mod_sub_esc}</span></div>\
</aside>\
<div class=\"modules-main\">\
<div class=\"modules-desktop-bar\">\
<div class=\"modules-desktop-titles\"><strong id=\"modules-univ-heading\">{mod_inst_esc}</strong><span id=\"modules-grade-heading\">{mod_sub_esc}</span></div>\
<button type=\"button\" class=\"icon-orb small\" data-close-dialog aria-label=\"Kapat\"><svg width=\"16\" height=\"16\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2.2\" stroke-linecap=\"round\" aria-hidden=\"true\"><path d=\"M18 6 6 18\"/><path d=\"m6 6 12 12\"/></svg></button>\
</div>\
<div class=\"modules-mobile-bar\">\
<button type=\"button\" class=\"icon-orb small\" data-close-dialog aria-label=\"Geri\"><svg width=\"16\" height=\"16\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2.2\" stroke-linecap=\"round\" stroke-linejoin=\"round\" aria-hidden=\"true\"><path d=\"m15 18-6-6 6-6\"/></svg></button>\
<strong>{mod_title_esc}</strong>\
</div>\
<div class=\"modules-mobile-selects\" id=\"modules-mobile-selects\" style=\"grid-template-columns:1fr\">\
<div class=\"modules-select-field\"><span>Kategori</span><div id=\"modules-mobile-grade-slot\" class=\"cj-mm-picker-slot\"></div></div>\
</div>\
<div class=\"modules-scroll\" id=\"modules-grid\"></div>\
</div>\
</div>\
</dialog>"
        )
    } else {
        String::new()
    };

    format!(
        "<!doctype html>\
<html lang=\"tr\" dir=\"ltr\" saved-theme=\"{default_theme}\">\
<head>\
<meta charset=\"utf-8\">\
<meta name=\"viewport\" content=\"width=device-width,initial-scale=1\">\
<meta name=\"color-scheme\" content=\"light dark\">\
<meta name=\"description\" content=\"{desc}\">\
<meta name=\"theme-color\" content=\"#102F52\">\
<title>{title} | {site_title}</title>\
{favicon_link}\
<link rel=\"manifest\" href=\"{bp}/manifest.webmanifest\">\
<link rel=\"preconnect\" href=\"https://fonts.googleapis.com\">\
<link rel=\"preconnect\" href=\"https://fonts.gstatic.com\" crossorigin>\
<link rel=\"stylesheet\" href=\"https://fonts.googleapis.com/css2?family=Plus+Jakarta+Sans:wght@400;500;600;700;800&display=swap\">\
{code_font_link}\
{katex_head}\
<link rel=\"stylesheet\" href=\"{bp}/static/style.css?v={asset_ver}\">\
<script src=\"{bp}/static/early.js?v={asset_ver}\" data-default-light=\"{default_theme}\" data-default-dark=\"{default_dark}\"></script>\
</head>\
<body data-slug=\"{slug}\" data-base-path=\"{bp}\" data-has-math=\"{has_math}\" data-has-mermaid=\"{has_mermaid}\" data-has-code=\"{has_code}\" data-build-id=\"{build_id}\">\
<a href=\"#quartz-body\" class=\"skip-to-content\">İçeriğe Atla</a>\
<div class=\"navigation-progress\" aria-hidden=\"true\"></div>\
<canvas id=\"theme-canvas\" aria-hidden=\"true\"></canvas>\
<header class=\"mobile-topbar glass-surface\">\
<button type=\"button\" class=\"icon-orb\" id=\"mobile-menu-btn\" aria-label=\"Menüyü Aç\" aria-expanded=\"false\" aria-controls=\"left-sidebar\"><svg width=\"18\" height=\"18\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2.2\" stroke-linecap=\"round\" aria-hidden=\"true\"><line x1=\"4\" y1=\"6\" x2=\"20\" y2=\"6\"/><line x1=\"4\" y1=\"12\" x2=\"20\" y2=\"12\"/><line x1=\"4\" y1=\"18\" x2=\"20\" y2=\"18\"/></svg></button>\
<a class=\"internal mobile-brand\" href=\"{home_href}\" data-no-popover=\"true\">{site_title}</a>\
<div class=\"mobile-actions\">\
{mobile_modules_btn}\
<button type=\"button\" class=\"icon-orb\" data-open-search aria-label=\"Arama\"><svg width=\"17\" height=\"17\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2.2\" stroke-linecap=\"round\" stroke-linejoin=\"round\" aria-hidden=\"true\"><circle cx=\"11\" cy=\"11\" r=\"7\"/><path d=\"m20 20-3.5-3.5\"/></svg></button>\
<button type=\"button\" class=\"icon-orb\" data-open-settings aria-label=\"Ayarlar\"><svg width=\"17\" height=\"17\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2\" stroke-linecap=\"round\" stroke-linejoin=\"round\" aria-hidden=\"true\"><circle cx=\"12\" cy=\"12\" r=\"3\"/><path d=\"M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 1 1-4 0v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 1 1 0-4h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 1 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9a1.65 1.65 0 0 0 1.51 1H21a2 2 0 1 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1z\"/></svg></button>\
</div>\
</header>\
<button type=\"button\" class=\"rail-expand-pill left-expand\" id=\"expand-left-btn\" aria-label=\"Sol paneli aç\" title=\"Not Gezgini\"><svg width=\"16\" height=\"16\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2\" stroke-linecap=\"round\" stroke-linejoin=\"round\" aria-hidden=\"true\"><rect x=\"3\" y=\"3\" width=\"18\" height=\"18\" rx=\"3\"/><path d=\"M9 3v18\"/><path d=\"m14 9 3 3-3 3\"/></svg></button>\
<button type=\"button\" class=\"rail-expand-pill right-expand\" id=\"expand-right-btn\" aria-label=\"Sağ paneli aç\" title=\"Grafik &amp; İçindekiler\"><svg width=\"16\" height=\"16\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2\" stroke-linecap=\"round\" stroke-linejoin=\"round\" aria-hidden=\"true\"><rect x=\"3\" y=\"3\" width=\"18\" height=\"18\" rx=\"3\"/><path d=\"M15 3v18\"/><path d=\"m10 9-3 3 3 3\"/></svg></button>\
<div class=\"mobile-scrim\" id=\"mobile-scrim\"></div>\
<div id=\"quartz-root\" class=\"page\">\
<aside class=\"left sidebar\" id=\"left-sidebar\">\
<div class=\"sidebar-card\">\
<div class=\"sidebar-brand-row\">\
<div class=\"page-title\"><a class=\"internal\" href=\"{home_href}\" data-no-popover=\"true\">{site_title}</a></div>\
<button type=\"button\" class=\"icon-orb tiny desktop-collapse-btn\" id=\"collapse-left-btn\" aria-label=\"Sol paneli kapat\" title=\"Sol paneli kapat\"><svg width=\"16\" height=\"16\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2\" stroke-linecap=\"round\" stroke-linejoin=\"round\" aria-hidden=\"true\"><rect x=\"3\" y=\"3\" width=\"18\" height=\"18\" rx=\"3\"/><path d=\"M9 3v18\"/><path d=\"m16 9-3 3 3 3\"/></svg></button>\
<button type=\"button\" class=\"icon-orb mobile-only\" id=\"mobile-menu-close\" aria-label=\"Kapat\"><svg width=\"18\" height=\"18\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2.2\" stroke-linecap=\"round\" aria-hidden=\"true\"><path d=\"M18 6 6 18\"/><path d=\"m6 6 12 12\"/></svg></button>\
</div>\
<div class=\"toolbar-row\">\
<button type=\"button\" class=\"search-button glass-pill\" data-open-search aria-label=\"Arama (Ctrl+K)\"><span class=\"search-button-lead\"><svg width=\"15\" height=\"15\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2.2\" stroke-linecap=\"round\" stroke-linejoin=\"round\" aria-hidden=\"true\"><circle cx=\"11\" cy=\"11\" r=\"7\"/><path d=\"m20 20-3.5-3.5\"/></svg><span>Ara</span></span><kbd>Ctrl K</kbd></button>\
{desktop_modules_btn}\
<button type=\"button\" class=\"icon-orb\" data-open-settings aria-label=\"Temalar ve Ayarlar\" title=\"Temalar ve Ayarlar\"><svg width=\"17\" height=\"17\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2\" stroke-linecap=\"round\" stroke-linejoin=\"round\" aria-hidden=\"true\"><circle cx=\"12\" cy=\"12\" r=\"3\"/><path d=\"M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 1 1-4 0v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 1 1 0-4h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 1 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9a1.65 1.65 0 0 0 1.51 1H21a2 2 0 1 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1z\"/></svg></button>\
</div>\
<nav class=\"explorer\" id=\"explorer-nav\" data-persist=\"explorer\" aria-label=\"Not Gezgini\">\
<div class=\"explorer-head\"><span>NOTLAR</span></div>\
<div class=\"explorer-content\" id=\"explorer-tree\"></div>\
</nav>\
</div>\
</aside>\
<main class=\"center\" id=\"quartz-body\">\
<div class=\"article-shell\">\
<header class=\"page-header\">\
{crumbs_html}\
<h1 class=\"article-title\">{title}</h1>\
<div class=\"module-banner-slot\">{module_banner_html}</div>\
{meta_bar}\
{tags_html}\
{prereq_html}\
{audio_html}\
</header>\
<article class=\"{article_classes}\">{body_html}</article>\
<footer class=\"page-footer\">{footer_html}</footer>\
</div>\
</main>\
<aside class=\"right sidebar\">\
<div class=\"sidebar-stack\">\
<section class=\"side-card graph-card\">\
<div class=\"side-card-head\"><h3>Grafik Görünümü</h3><div class=\"graph-head-actions\"><button type=\"button\" class=\"icon-orb tiny\" id=\"local-graph-zoom-out\" aria-label=\"Küçült\" title=\"Küçült\"><svg width=\"13\" height=\"13\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2.2\" stroke-linecap=\"round\" aria-hidden=\"true\"><line x1=\"5\" y1=\"12\" x2=\"19\" y2=\"12\"/></svg></button><button type=\"button\" class=\"icon-orb tiny\" id=\"local-graph-zoom-in\" aria-label=\"Büyüt\" title=\"Büyüt\"><svg width=\"13\" height=\"13\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2.2\" stroke-linecap=\"round\" aria-hidden=\"true\"><line x1=\"12\" y1=\"5\" x2=\"12\" y2=\"19\"/><line x1=\"5\" y1=\"12\" x2=\"19\" y2=\"12\"/></svg></button><button type=\"button\" class=\"icon-orb tiny\" id=\"local-graph-reset\" aria-label=\"Grafiği Ortala\" title=\"Grafiği Ortala\"><svg width=\"13\" height=\"13\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2.2\" stroke-linecap=\"round\" stroke-linejoin=\"round\" aria-hidden=\"true\"><path d=\"M3 12a9 9 0 1 0 9-9 9.75 9.75 0 0 0-6.74 2.74L3 8\"/><path d=\"M3 3v5h5\"/></svg></button><button type=\"button\" class=\"icon-orb tiny\" id=\"global-graph-btn\" aria-label=\"Global Grafik (Ctrl+G)\" title=\"Global Grafik (Ctrl+G)\"><svg width=\"13\" height=\"13\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2.2\" stroke-linecap=\"round\" stroke-linejoin=\"round\" aria-hidden=\"true\"><path d=\"M15 3h6v6\"/><path d=\"M9 21H3v-6\"/><path d=\"M21 3l-7 7\"/><path d=\"M3 21l7-7\"/></svg></button><button type=\"button\" class=\"icon-orb tiny desktop-collapse-btn\" id=\"collapse-right-btn\" aria-label=\"Sağ paneli kapat\" title=\"Sağ paneli kapat\"><svg width=\"15\" height=\"15\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2\" stroke-linecap=\"round\" stroke-linejoin=\"round\" aria-hidden=\"true\"><rect x=\"3\" y=\"3\" width=\"18\" height=\"18\" rx=\"3\"/><path d=\"M15 3v18\"/><path d=\"m8 9 3 3-3 3\"/></svg></button></div></div>\
<div class=\"graph-container\" id=\"local-graph-container\"><canvas id=\"local-graph-canvas\"></canvas></div>\
</section>\
{toc_card}\
{backlinks_card}\
</div>\
</aside>\
</div>\
<div id=\"noesis-popover\" class=\"popover\" role=\"tooltip\" hidden></div>\
<div id=\"noesis-toast-container\" aria-live=\"polite\"></div>\
<dialog id=\"search-dialog\" class=\"liquid-dialog search-dialog\" closedby=\"any\" aria-labelledby=\"search-dialog-title\">\
<div class=\"dialog-shell\">\
<div class=\"search-bar-row\"><h2 id=\"search-dialog-title\" class=\"sr-only\">Arama</h2><div class=\"input-wrap\"><svg class=\"input-icon\" width=\"16\" height=\"16\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2.2\" stroke-linecap=\"round\" stroke-linejoin=\"round\" aria-hidden=\"true\"><circle cx=\"11\" cy=\"11\" r=\"7\"/><path d=\"m20 20-3.5-3.5\"/></svg><input id=\"search-input\" class=\"liquid-input\" type=\"search\" placeholder=\"Notlarda ara veya #etiket yaz...\" autocomplete=\"off\" autofocus></div><button type=\"button\" class=\"icon-orb small\" data-close-dialog aria-label=\"Kapat\"><svg width=\"16\" height=\"16\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2.2\" stroke-linecap=\"round\" aria-hidden=\"true\"><path d=\"M18 6 6 18\"/><path d=\"m6 6 12 12\"/></svg></button></div>\
<div class=\"search-layout\"><div id=\"search-results\" class=\"search-results\"></div><div id=\"search-preview\" class=\"search-preview\"></div></div>\
</div>\
</dialog>\
<dialog id=\"settings-dialog\" class=\"liquid-dialog settings-dialog\" closedby=\"any\" aria-labelledby=\"settings-dialog-title\">\
<div class=\"dialog-shell\">\
<div class=\"dialog-head\"><h2 id=\"settings-dialog-title\">Görünüm &amp; Ayarlar</h2><button type=\"button\" class=\"icon-orb small\" data-close-dialog aria-label=\"Kapat\"><svg width=\"16\" height=\"16\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2.2\" stroke-linecap=\"round\" aria-hidden=\"true\"><path d=\"M18 6 6 18\"/><path d=\"m6 6 12 12\"/></svg></button></div>\
<div class=\"segmented-tabs\" role=\"tablist\">\
<span class=\"seg-thumb\" aria-hidden=\"true\"></span>\
<button type=\"button\" class=\"seg-tab is-active\" data-tab=\"themes\" role=\"tab\" aria-selected=\"true\" aria-controls=\"settings-body\">Temalar</button>\
<button type=\"button\" class=\"seg-tab\" data-tab=\"typo\" role=\"tab\" aria-selected=\"false\" aria-controls=\"settings-body\">Tipografi</button>\
<button type=\"button\" class=\"seg-tab\" data-tab=\"prefs\" role=\"tab\" aria-selected=\"false\" aria-controls=\"settings-body\">Tercihler</button>\
</div>\
<div class=\"settings-body\" id=\"settings-body\" role=\"tabpanel\"></div>\
</div>\
</dialog>\
{modules_dialog_html}\
<dialog id=\"global-graph-dialog\" class=\"liquid-dialog graph-dialog\" closedby=\"any\" aria-labelledby=\"global-graph-title\">\
<div class=\"dialog-shell full\">\
<div class=\"dialog-head\"><h2 id=\"global-graph-title\">Global Bilgi Grafı</h2><div class=\"graph-modal-controls\"><div id=\"global-graph-scope-slot\" class=\"cj-mm-picker-slot\"></div><input id=\"global-graph-filter\" class=\"liquid-input compact\" type=\"search\" placeholder=\"Düğüm ara...\" aria-label=\"Düğüm ara\" autocomplete=\"off\"><button type=\"button\" class=\"icon-orb small\" id=\"global-graph-zoom-out\" aria-label=\"Küçült\" title=\"Küçült\"><svg width=\"16\" height=\"16\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2.2\" stroke-linecap=\"round\" aria-hidden=\"true\"><line x1=\"5\" y1=\"12\" x2=\"19\" y2=\"12\"/></svg></button><button type=\"button\" class=\"icon-orb small\" id=\"global-graph-reset\" aria-label=\"Sıfırla\" title=\"Sıfırla\"><svg width=\"15\" height=\"15\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2.2\" stroke-linecap=\"round\" stroke-linejoin=\"round\" aria-hidden=\"true\"><path d=\"M3 12a9 9 0 1 0 9-9 9.75 9.75 0 0 0-6.74 2.74L3 8\"/><path d=\"M3 3v5h5\"/></svg></button><button type=\"button\" class=\"icon-orb small\" id=\"global-graph-zoom-in\" aria-label=\"Büyüt\" title=\"Büyüt\"><svg width=\"16\" height=\"16\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2.2\" stroke-linecap=\"round\" aria-hidden=\"true\"><line x1=\"12\" y1=\"5\" x2=\"12\" y2=\"19\"/><line x1=\"5\" y1=\"12\" x2=\"19\" y2=\"12\"/></svg></button><button type=\"button\" class=\"icon-orb small\" data-close-dialog aria-label=\"Kapat\"><svg width=\"16\" height=\"16\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2.2\" stroke-linecap=\"round\" aria-hidden=\"true\"><path d=\"M18 6 6 18\"/><path d=\"m6 6 12 12\"/></svg></button></div></div>\
<div class=\"graph-legend-bar\" id=\"global-graph-legend\"></div>\
<div class=\"global-graph-stage\"><canvas id=\"global-graph-canvas\"></canvas></div>\
</div>\
</dialog>\
<dialog id=\"mermaid-dialog\" class=\"liquid-dialog mermaid-dialog\" closedby=\"any\" aria-labelledby=\"mermaid-dialog-title\">\
<div class=\"dialog-shell full\">\
<div class=\"dialog-head\"><h2 id=\"mermaid-dialog-title\">Diyagram Görünümü</h2><div class=\"mermaid-controls\"><button type=\"button\" class=\"icon-orb small\" id=\"mermaid-zoom-out\" aria-label=\"Küçült\" title=\"Küçült\"><svg width=\"16\" height=\"16\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2.2\" stroke-linecap=\"round\" aria-hidden=\"true\"><line x1=\"5\" y1=\"12\" x2=\"19\" y2=\"12\"/></svg></button><button type=\"button\" class=\"icon-orb small\" id=\"mermaid-zoom-reset\" aria-label=\"Sıfırla\" title=\"Sıfırla\"><svg width=\"15\" height=\"15\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2.2\" stroke-linecap=\"round\" stroke-linejoin=\"round\" aria-hidden=\"true\"><path d=\"M3 12a9 9 0 1 0 9-9 9.75 9.75 0 0 0-6.74 2.74L3 8\"/><path d=\"M3 3v5h5\"/></svg></button><button type=\"button\" class=\"icon-orb small\" id=\"mermaid-zoom-in\" aria-label=\"Büyüt\" title=\"Büyüt\"><svg width=\"16\" height=\"16\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2.2\" stroke-linecap=\"round\" aria-hidden=\"true\"><line x1=\"12\" y1=\"5\" x2=\"12\" y2=\"19\"/><line x1=\"5\" y1=\"12\" x2=\"19\" y2=\"12\"/></svg></button><button type=\"button\" class=\"icon-orb small\" data-close-dialog aria-label=\"Kapat\"><svg width=\"16\" height=\"16\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2.2\" stroke-linecap=\"round\" aria-hidden=\"true\"><path d=\"M18 6 6 18\"/><path d=\"m6 6 12 12\"/></svg></button></div></div>\
<div class=\"mermaid-stage\" id=\"mermaid-stage\"></div>\
</div>\
</dialog>\
<dialog id=\"lightbox-dialog\" class=\"liquid-dialog lightbox-dialog\" closedby=\"any\" aria-label=\"Görsel Önizleme\">\
<div class=\"lightbox-shell\"><button type=\"button\" class=\"icon-orb small lightbox-close\" data-close-dialog aria-label=\"Kapat\"><svg width=\"16\" height=\"16\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2.2\" stroke-linecap=\"round\" aria-hidden=\"true\"><path d=\"M18 6 6 18\"/><path d=\"m6 6 12 12\"/></svg></button><img id=\"lightbox-img\" alt=\"\"></div>\
</dialog>\
<script id=\"noesis-modules-data\" type=\"application/json\">{modules_json}</script>\
<script id=\"noesis-modules-meta\" type=\"application/json\">{modules_meta_json}</script>\
<script id=\"noesis-secrets-data\" type=\"application/json\">{secrets_json}</script>\
{katex_scripts}\
<script type=\"module\" src=\"{bp}/static/app.js?v={asset_ver}\"></script>\
{beacon_script}\
</body>\
</html>",
        default_theme = escape_attr(&cfg.default_theme),
        default_dark = escape_attr(&cfg.default_dark_theme),
        desc = escape_attr(meta.description),
        title = escape_attr(meta.title),
        site_title = site_title_esc,
        favicon_link = FAVICON_LINK,
        bp = escape_attr(bp),
        asset_ver = asset_ver,
        build_id = build_id,
        code_font_link = code_font_link,
        katex_head = katex_head,
        katex_scripts = katex_scripts,
        beacon_script = beacon_script,
        slug = escape_attr(meta.slug),
        has_math = meta.has_math,
        has_mermaid = meta.has_mermaid,
        has_code = meta.has_code,
        home_href = escape_attr(&home_href),
        mobile_modules_btn = mobile_modules_btn,
        desktop_modules_btn = desktop_modules_btn,
        modules_dialog_html = modules_dialog_html,
        crumbs_html = crumbs_html,
        module_banner_html = meta.module_banner_html,
        meta_bar = meta_bar,
        tags_html = tags_html,
        prereq_html = meta.prereq_html,
        audio_html = audio_html,
        article_classes = article_classes,
        body_html = meta.body_html,
        footer_html = footer_html,
        toc_card = if meta.headings_html.is_empty() {
            String::new()
        } else {
            format!(
                "<section class=\"side-card toc desktop-only\"><div class=\"side-card-head\"><h3>İçindekiler</h3></div>{}</section>",
                meta.headings_html
            )
        },
        backlinks_card = if meta.backlinks_html.is_empty() {
            String::new()
        } else {
            format!(
                "<section class=\"side-card backlinks\"><div class=\"side-card-head\"><h3>Backlinkler</h3></div>{}</section>",
                meta.backlinks_html
            )
        },
        modules_json = safe_script_json(shell.modules_json),
        modules_meta_json = safe_script_json(shell.modules_meta_json),
        secrets_json = safe_script_json(shell.secrets_json),
    )
}
