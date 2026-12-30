#![forbid(unsafe_code)]

use crate::config::SiteConfig;
use crate::html::{escape_attr, escape_html, href_for_slug};
use crate::templates::FAVICON_LINK;
use noesis_quiz::QuizModule;

pub const QUIZ_CSS: &str = include_str!("../assets/quiz.css");
pub const QUIZ_JS: &str = include_str!("../assets/quiz.js");

const THEME_BOOTSTRAP_JS: &str = r##"(()=>{const t={"liquid-light":"#EFF5FB","liquid-dark":"#07101C","light":"#F1F5F9","dark":"#0B1120","linen-light":"#F7F3EB","olive-light":"#F8FAFC","library-light":"#FBF6EC","nord-light":"#ECEFF4","amoled":"#000000","carbon-black":"#090A0D","midnight-ink":"#0C111E","espresso-night":"#14100D","deep-sea":"#020D1A","plum-dusk":"#140F17"};const s=document.currentScript;const dl=s?.dataset.defaultLight||"liquid-light";const dd=s?.dataset.defaultDark||"liquid-dark";const r=localStorage.getItem("noesis-theme");const m=r==="pine-night"?"midnight-ink":r==="chamomile-light"?"liquid-light":r;if(m&&m!==r)localStorage.setItem("noesis-theme",m);const th=m&&t[m]?m:window.matchMedia("(prefers-color-scheme: dark)").matches?dd:dl;document.documentElement.setAttribute("saved-theme",th);const mt=document.querySelector('meta[name="theme-color"]');if(mt&&t[th])mt.setAttribute("content",t[th]);const fs=localStorage.getItem("noesis-font-size");if(fs)document.documentElement.style.setProperty("--base-font-size",fs);const lfs=localStorage.getItem("noesis-left-font-size");if(lfs)document.documentElement.style.setProperty("--left-font-size",lfs);const rfs=localStorage.getItem("noesis-right-font-size");if(rfs)document.documentElement.style.setProperty("--right-font-size",rfs);const lh=localStorage.getItem("noesis-line-height");if(lh)document.documentElement.style.setProperty("--line-height",lh);const ff=localStorage.getItem("noesis-font-family");const fm={"plus jakarta sans":['"Plus Jakarta Sans", "Adwaita Sans", "Inter", system-ui, -apple-system, "Segoe UI", sans-serif',"0em","0em"],"inter":['"Inter", "Plus Jakarta Sans", system-ui, -apple-system, "Segoe UI", sans-serif',"0em","0em"],"source sans 3":['"Source Sans 3", "Open Sans", "Cantarell", "Noto Sans", "Segoe UI", sans-serif',"0em","0em"],"lexend":['"Lexend", "DejaVu Sans", "Verdana", sans-serif',"0.01em","0.02em"],"lora":['"Lora", "Noto Serif", Georgia, "Droid Serif", serif',"0em","0em"],"literata":['"Literata", "Bookerly", "Charter", "Palatino Linotype", Georgia, serif',"0em","0em"],"poppins":['"Poppins", "Montserrat", "Avenir Next", "Segoe UI", sans-serif',"0em","0em"],"lato":['"Lato", "Open Sans", "Source Sans 3", "Segoe UI", sans-serif',"0em","0em"],"roboto":['"Roboto", "Inter", system-ui, -apple-system, "Segoe UI", sans-serif',"0em","0em"],"open sans":['"Open Sans", "Cantarell", "Source Sans 3", "Noto Sans", "Segoe UI", sans-serif',"0em","0em"],"quicksand":['"Quicksand", "Montserrat", "Avenir Next", "Trebuchet MS", sans-serif',"0.005em","0em"],"montserrat":['"Montserrat", "URW Gothic", "Avenir Next", "Century Gothic", "Trebuchet MS", sans-serif',"0.005em","0em"],"merriweather":['"Merriweather", "DejaVu Serif", "Bookman Old Style", Georgia, serif',"0.005em","0.01em"],"atkinson hyperlegible":['"Atkinson Hyperlegible", "DejaVu Sans", "Verdana", "Geneva", sans-serif',"0.015em","0.03em"],"system-sans":['system-ui, -apple-system, "Segoe UI", "Adwaita Sans", "Noto Sans", sans-serif',"0em","0em"],"dejavu-sans":['"DejaVu Sans", "Verdana", "Geneva", "Atkinson Hyperlegible", sans-serif',"0.025em","0.06em"],"bookerly":['"Bookerly", "Literata", "Charter", "Palatino Linotype", "P052", Georgia, serif',"0em","0em"],"noto-serif":['"Noto Serif", "Lora", Georgia, "Droid Serif", serif',"0em","0em"],"liberation-sans":['"Liberation Sans", "Nimbus Sans", "Helvetica Neue", Arial, sans-serif',"0em","0em"],"liberation-serif":['"Liberation Serif", "Nimbus Roman", "Times New Roman", Times, serif',"0em","0em"],"dejavu-serif":['"DejaVu Serif", "URW Bookman", "Bookman Old Style", Georgia, serif',"0.008em","0.015em"],"jetbrains-mono":['"JetBrains Mono", "Fira Code", "Source Code Pro", "Liberation Mono", "DejaVu Sans Mono", "SFMono-Regular", Consolas, monospace',"-0.015em","0em"]};const fa={"system":"system-sans","open-sans":"open sans","serif":"noto-serif","mono":"jetbrains-mono"};if(ff){const k=ff.trim().toLowerCase();const e=fm[k]||fm[fa[k]];if(e){document.documentElement.style.setProperty("--font-sans",e[0]);document.documentElement.style.setProperty("--font-letter-spacing",e[1]);document.documentElement.style.setProperty("--font-word-spacing",e[2]);}}const qw=localStorage.getItem("noesis-quiz-width");if(qw==="narrow"||qw==="balanced"||qw==="wide"||qw==="full")document.documentElement.setAttribute("data-quiz-width",qw);})();"##;

pub fn render_quiz_module_html(
    module: &QuizModule,
    cfg: &SiteConfig,
    notes_url: &str,
    asset_ver: &str,
) -> String {
    let bp = cfg.base_path.trim_end_matches('/');
    let bp_attr = escape_attr(bp);
    let default_theme = escape_attr(&cfg.default_theme);
    let default_dark = escape_attr(&cfg.default_dark_theme);
    let build_id = escape_attr(&format!("{}-{asset_ver}", cfg.build_id));
    let notes_href = if notes_url.trim().is_empty() {
        href_for_slug(&cfg.base_path, "index")
    } else if notes_url.split_once(':').is_some_and(|(scheme, rest)| {
        matches!(scheme, "http" | "https") && rest.as_bytes().get(0..2) == Some([47, 47].as_slice())
    }) {
        notes_url.to_string()
    } else {
        format!("{bp}/{}", notes_url.trim_start_matches('/'))
    };
    let mut title_text = String::new();
    escape_html(&module.title, &mut title_text);
    let mut site_title_text = String::new();
    escape_html(&cfg.title, &mut site_title_text);
    let mut course_text = String::new();
    escape_html(&module.course_code, &mut course_text);
    let desc = escape_attr(&module.subtitle);
    let course_badge = if module.course_code.trim().is_empty() {
        String::new()
    } else {
        format!("<span class=\"quiz-course-badge\">{course_text}</span>")
    };

    format!(
        "<!doctype html>\
<html lang=\"tr\" dir=\"ltr\" saved-theme=\"{default_theme}\">\
<head>\
<meta charset=\"utf-8\">\
<meta name=\"viewport\" content=\"width=device-width,initial-scale=1\">\
<meta name=\"color-scheme\" content=\"light dark\">\
<meta name=\"theme-color\" content=\"#102F52\">\
<meta name=\"description\" content=\"{desc}\">\
<title>{title_text} | {site_title_text}</title>\
{FAVICON_LINK}\
<link rel=\"stylesheet\" href=\"{bp_attr}/static/style.css?v={asset_ver}\">\
<link rel=\"stylesheet\" href=\"{bp_attr}/static/quiz-engine/quiz.css?v={asset_ver}\">\
<script data-default-light=\"{default_theme}\" data-default-dark=\"{default_dark}\">{THEME_BOOTSTRAP_JS}</script>\
</head>\
<body class=\"quiz-body\" data-module-id=\"{module_id}\" data-course=\"{course_attr}\" data-base-path=\"{bp_attr}\" data-notes-url=\"{notes_attr}\" data-data-url=\"./data.json?v={build_id}\" data-build-id=\"{build_id}\">\
<header class=\"quiz-topbar\">\
<div class=\"quiz-topbar-left\">\
<button type=\"button\" class=\"quiz-icon-ghost quiz-drawer-toggle\" id=\"quiz-drawer-btn\" aria-label=\"Bölümler\" title=\"Bölümler\"><svg width=\"18\" height=\"18\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2.1\" stroke-linecap=\"round\" aria-hidden=\"true\"><line x1=\"4\" y1=\"7\" x2=\"20\" y2=\"7\"/><line x1=\"4\" y1=\"12\" x2=\"16\" y2=\"12\"/><line x1=\"4\" y1=\"17\" x2=\"20\" y2=\"17\"/></svg></button>\
<div class=\"quiz-title-wrap\"><h1>{title_text}</h1>{course_badge}</div>\
</div>\
<nav class=\"quiz-topbar-actions\" aria-label=\"Quiz Araçları\">\
<button type=\"button\" class=\"quiz-icon-ghost quiz-tablet-only\" id=\"quiz-map-toggle-btn\" aria-label=\"Soru Haritası ve Analiz\" title=\"Soru Haritası ve Analiz\"><svg width=\"17\" height=\"17\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2\" stroke-linecap=\"round\" stroke-linejoin=\"round\" aria-hidden=\"true\"><rect x=\"3\" y=\"3\" width=\"7\" height=\"7\" rx=\"1.5\"/><rect x=\"14\" y=\"3\" width=\"7\" height=\"7\" rx=\"1.5\"/><rect x=\"3\" y=\"14\" width=\"7\" height=\"7\" rx=\"1.5\"/><rect x=\"14\" y=\"14\" width=\"7\" height=\"7\" rx=\"1.5\"/></svg></button>\
<button type=\"button\" class=\"quiz-pill-ghost\" id=\"quiz-sim-btn\" title=\"Sınav Simülasyonu\"><svg width=\"16\" height=\"16\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2\" stroke-linecap=\"round\" stroke-linejoin=\"round\" aria-hidden=\"true\"><circle cx=\"12\" cy=\"12\" r=\"9\"/><polyline points=\"12 7 12 12 15 15\"/></svg><span class=\"quiz-desktop-label\">Simülasyon</span></button>\
<button type=\"button\" class=\"quiz-pill-ghost quiz-focus-toggle\" id=\"quiz-focus-btn\" aria-label=\"Odak Modu\" title=\"Odak Modu\" aria-pressed=\"false\"><svg width=\"16\" height=\"16\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2\" stroke-linecap=\"round\" stroke-linejoin=\"round\" aria-hidden=\"true\"><path d=\"M8 3H5a2 2 0 0 0-2 2v3\"/><path d=\"M21 8V5a2 2 0 0 0-2-2h-3\"/><path d=\"M3 16v3a2 2 0 0 0 2 2h3\"/><path d=\"M16 21h3a2 2 0 0 0 2-2v-3\"/></svg><span class=\"quiz-desktop-label\">Odak</span></button>\
<button type=\"button\" class=\"quiz-icon-ghost\" id=\"quiz-theme-btn\" aria-label=\"Tema Değiştir\" title=\"Hızlı Tema Değiştir\"><svg width=\"17\" height=\"17\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2\" stroke-linecap=\"round\" stroke-linejoin=\"round\" aria-hidden=\"true\"><path d=\"M21 12.79A9 9 0 1 1 11.21 3 7 7 0 0 0 21 12.79z\"/></svg></button>\
<button type=\"button\" class=\"quiz-icon-ghost\" id=\"quiz-settings-btn\" aria-label=\"Ayarlar\" title=\"Ayarlar\"><svg width=\"17\" height=\"17\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2\" stroke-linecap=\"round\" stroke-linejoin=\"round\" aria-hidden=\"true\"><circle cx=\"12\" cy=\"12\" r=\"3\"/><path d=\"M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 1 1-4 0v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 1 1 0-4h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 1 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9a1.65 1.65 0 0 0 1.51 1H21a2 2 0 1 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1z\"/></svg></button>\
</nav>\
</header>\
<div class=\"quiz-workspace\" id=\"quiz-workspace\">\
<aside class=\"quiz-sidebar\" id=\"quiz-sidebar\" aria-label=\"Bölümler\">\
<div class=\"quiz-rail-head\"><h2>Bölümler</h2><span class=\"quiz-count-pill\" id=\"quiz-sidebar-total\">0</span></div>\
<div class=\"quiz-sidebar-scroll\" id=\"quiz-sections-list\"></div>\
<div class=\"quiz-sidebar-footer\"><a class=\"quiz-nav-return-btn\" id=\"quiz-return-link\" href=\"{notes_attr}\"><svg width=\"15\" height=\"15\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2.1\" stroke-linecap=\"round\" stroke-linejoin=\"round\" aria-hidden=\"true\"><path d=\"M19 12H5\"/><path d=\"m12 19-7-7 7-7\"/></svg><span>{site_title_text}</span></a><button type=\"button\" class=\"quiz-mistakes-footer-btn\" id=\"quiz-mistakes-btn\"><span>Yanlışlardan Test Oluştur</span><span class=\"quiz-count-pill\" id=\"quiz-mistakes-count\">0</span></button></div>\
</aside>\
<div class=\"quiz-center-col\">\
<main class=\"quiz-stage\" id=\"quiz-stage\" aria-live=\"polite\">\
<div class=\"quiz-empty-state glass-panel\"><p>Soru bankası yükleniyor...</p></div>\
</main>\
<div class=\"quiz-bottom-dock-wrap\"><nav class=\"quiz-bottom-dock glass-shell\" id=\"quiz-bottom-dock\" aria-label=\"Soru Gezintisi\">\
<button type=\"button\" class=\"quiz-dock-icon-btn\" id=\"quiz-prev-btn\" aria-label=\"Önceki Soru\" title=\"Önceki Soru\"><svg width=\"20\" height=\"20\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2.2\" stroke-linecap=\"round\" stroke-linejoin=\"round\" aria-hidden=\"true\"><path d=\"m15 18-6-6 6-6\"/></svg></button>\
<button type=\"button\" class=\"quiz-dock-progress\" id=\"quiz-dock-progress\" title=\"Soru Haritası ve Analiz\"><span class=\"quiz-dock-kicker\">İLERLEME</span><span class=\"quiz-dock-dots\" id=\"quiz-dock-dots\" aria-hidden=\"true\"></span><span class=\"quiz-dock-counter\" id=\"quiz-dock-counter\">0 / 0</span></button>\
<button type=\"button\" class=\"quiz-dock-icon-btn is-next\" id=\"quiz-next-btn\" aria-label=\"Sonraki Soru\" title=\"Sonraki Soru\"><svg width=\"20\" height=\"20\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2.2\" stroke-linecap=\"round\" stroke-linejoin=\"round\" aria-hidden=\"true\"><path d=\"m9 18 6-6-6-6\"/></svg></button>\
</nav></div>\
</div>\
<aside class=\"quiz-right-rail\" id=\"quiz-right-rail\" aria-label=\"Soru Haritası\"><div class=\"quiz-right-scroll\" id=\"quiz-right-content\"></div></aside>\
</div>\
<button type=\"button\" class=\"quiz-analytics-fab glass-shell\" id=\"quiz-analytics-fab\" aria-expanded=\"false\" aria-controls=\"quiz-analytics-drawer\" title=\"Performans ve Analiz\"><svg width=\"16\" height=\"16\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2\" stroke-linecap=\"round\" stroke-linejoin=\"round\" aria-hidden=\"true\"><path d=\"M3 3v18h18\"/><path d=\"m19 9-5 5-4-4-3 3\"/></svg><span>Performans &amp; Analiz</span></button>\
<aside class=\"quiz-analytics-drawer\" id=\"quiz-analytics-drawer\" aria-label=\"Performans ve Analiz\" aria-hidden=\"true\">\
<div class=\"quiz-analytics-drawer-head\"><h2>Performans &amp; Analiz</h2><button type=\"button\" class=\"icon-orb small\" id=\"quiz-analytics-close\" aria-label=\"Kapat\"><svg width=\"15\" height=\"15\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2.2\" stroke-linecap=\"round\" aria-hidden=\"true\"><path d=\"M18 6 6 18\"/><path d=\"m6 6 12 12\"/></svg></button></div>\
<div class=\"quiz-analytics-drawer-body\" id=\"quiz-analytics-drawer-body\"></div>\
</aside>\
<div class=\"quiz-tip-backdrop\" id=\"quiz-tip-backdrop\" aria-hidden=\"true\"></div>\
<div class=\"quiz-tip-popover\" id=\"quiz-tip-popover\" role=\"tooltip\" aria-hidden=\"true\">\
<div class=\"quiz-tip-grip\" aria-hidden=\"true\"></div>\
<div class=\"quiz-tip-head\"><span class=\"quiz-tip-term\" id=\"quiz-tip-term\"></span><button type=\"button\" class=\"icon-orb tiny\" id=\"quiz-tip-close\" aria-label=\"Kapat\"><svg width=\"13\" height=\"13\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2.2\" stroke-linecap=\"round\" aria-hidden=\"true\"><path d=\"M18 6 6 18\"/><path d=\"m6 6 12 12\"/></svg></button></div>\
<div class=\"quiz-tip-def\" id=\"quiz-tip-def\"></div>\
</div>\
<dialog class=\"liquid-dialog quiz-nav-dialog\" id=\"quiz-drawer-dialog\" closedby=\"any\" aria-labelledby=\"quiz-drawer-title\">\
<div class=\"dialog-shell full\">\
<div class=\"dialog-head\"><h2 id=\"quiz-drawer-title\">Bölümler</h2><button type=\"button\" class=\"icon-orb small\" data-close-quiz-dialog aria-label=\"Kapat\"><svg width=\"16\" height=\"16\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2.2\" stroke-linecap=\"round\" aria-hidden=\"true\"><path d=\"M18 6 6 18\"/><path d=\"m6 6 12 12\"/></svg></button></div>\
<div class=\"quiz-sidebar-scroll\" id=\"quiz-drawer-sections\"></div>\
<div class=\"quiz-sidebar-footer\"><a class=\"quiz-nav-return-btn\" id=\"quiz-drawer-return-link\" href=\"{notes_attr}\"><svg width=\"15\" height=\"15\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2.1\" stroke-linecap=\"round\" stroke-linejoin=\"round\" aria-hidden=\"true\"><path d=\"M19 12H5\"/><path d=\"m12 19-7-7 7-7\"/></svg><span>{site_title_text}</span></a><button type=\"button\" class=\"quiz-mistakes-footer-btn\" id=\"quiz-drawer-mistakes-btn\"><span>Yanlışlardan Test Oluştur</span><span class=\"quiz-count-pill\" id=\"quiz-drawer-mistakes-count\">0</span></button></div>\
</div>\
</dialog>\
<dialog class=\"liquid-dialog quiz-nav-dialog\" id=\"quiz-map-dialog\" closedby=\"any\" aria-labelledby=\"quiz-map-dialog-title\">\
<div class=\"dialog-shell full\">\
<div class=\"dialog-head\"><h2 id=\"quiz-map-dialog-title\">Soru Haritası &amp; Analiz</h2><button type=\"button\" class=\"icon-orb small\" data-close-quiz-dialog aria-label=\"Kapat\"><svg width=\"16\" height=\"16\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2.2\" stroke-linecap=\"round\" aria-hidden=\"true\"><path d=\"M18 6 6 18\"/><path d=\"m6 6 12 12\"/></svg></button></div>\
<div class=\"segmented-tabs is-two\" id=\"quiz-map-tabs\" style=\"--seg-idx:0\" role=\"tablist\"><span class=\"seg-thumb\" aria-hidden=\"true\"></span><button type=\"button\" class=\"seg-tab is-active\" role=\"tab\" aria-selected=\"true\" data-qmtab=\"0\">Soru Haritası</button><button type=\"button\" class=\"seg-tab\" role=\"tab\" aria-selected=\"false\" data-qmtab=\"1\">Performans &amp; Analiz</button></div>\
<div class=\"settings-body\" id=\"quiz-map-drawer-content\"></div>\
</div>\
</dialog>\
<dialog class=\"liquid-dialog quiz-sim-dialog\" id=\"quiz-sim-dialog\" closedby=\"any\" aria-labelledby=\"quiz-sim-title\">\
<div class=\"dialog-shell\">\
<div class=\"dialog-head\"><h2 id=\"quiz-sim-title\">Sınav Simülasyonu</h2><button type=\"button\" class=\"icon-orb small\" data-close-quiz-dialog aria-label=\"Kapat\"><svg width=\"16\" height=\"16\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2.2\" stroke-linecap=\"round\" aria-hidden=\"true\"><path d=\"M18 6 6 18\"/><path d=\"m6 6 12 12\"/></svg></button></div>\
<div class=\"settings-body\" id=\"quiz-sim-body\"></div>\
</div>\
</dialog>\
<dialog class=\"liquid-dialog settings-dialog\" id=\"quiz-settings-dialog\" closedby=\"any\" aria-labelledby=\"quiz-settings-title\">\
<div class=\"dialog-shell\">\
<div class=\"dialog-head\"><h2 id=\"quiz-settings-title\">Görünüm &amp; Ayarlar</h2><button type=\"button\" class=\"icon-orb small\" data-close-quiz-dialog aria-label=\"Kapat\"><svg width=\"16\" height=\"16\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2.2\" stroke-linecap=\"round\" aria-hidden=\"true\"><path d=\"M18 6 6 18\"/><path d=\"m6 6 12 12\"/></svg></button></div>\
<div class=\"segmented-tabs\" id=\"quiz-settings-tabs\" style=\"--seg-idx:0\" role=\"tablist\"><span class=\"seg-thumb\" aria-hidden=\"true\"></span><button type=\"button\" class=\"seg-tab is-active\" role=\"tab\" aria-selected=\"true\" data-qstab=\"0\">Testler</button><button type=\"button\" class=\"seg-tab\" role=\"tab\" aria-selected=\"false\" data-qstab=\"1\">Temalar</button><button type=\"button\" class=\"seg-tab\" role=\"tab\" aria-selected=\"false\" data-qstab=\"2\">Tipografi</button></div>\
<div class=\"settings-body\" id=\"quiz-settings-body\"></div>\
</div>\
</dialog>\
<dialog class=\"liquid-dialog quiz-confirm-dialog\" id=\"quiz-confirm-dialog\" closedby=\"any\" aria-labelledby=\"quiz-confirm-title\">\
<div class=\"dialog-shell\">\
<div class=\"dialog-head\"><h2 id=\"quiz-confirm-title\">Onay</h2><button type=\"button\" class=\"icon-orb small\" data-close-quiz-dialog aria-label=\"Kapat\"><svg width=\"16\" height=\"16\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2.2\" stroke-linecap=\"round\" aria-hidden=\"true\"><path d=\"M18 6 6 18\"/><path d=\"m6 6 12 12\"/></svg></button></div>\
<div class=\"settings-body\"><p class=\"quiz-confirm-text\" id=\"quiz-confirm-body\"></p><div class=\"quiz-confirm-actions\"><button type=\"button\" class=\"liquid-btn secondary\" id=\"quiz-confirm-cancel\">Vazgeç</button><button type=\"button\" class=\"liquid-btn primary\" id=\"quiz-confirm-ok\">Onayla</button></div></div>\
</div>\
</dialog>\
<script type=\"module\" src=\"{bp_attr}/static/quiz-engine/quiz.js?v={asset_ver}\"></script>\
</body>\
</html>",
        module_id = escape_attr(&module.id),
        course_attr = escape_attr(&module.course_code),
        notes_attr = escape_attr(&notes_href),
    )
}
