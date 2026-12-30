#![forbid(unsafe_code)]

use crate::config::ImageAssetMeta;
use crate::highlight::highlight_code;
use base64::Engine as _;
use noesis_core::{
    CalloutFold, CalloutItem, EmbedDecision, HeadingEntry, InlineSpan, InlineStyle, LinkFragment,
    LinkStatus, ListItem, NoteBlock, NoteLink, ParsedNote, TableData, extract_section,
    resolver::check_embed, sanitize_mermaid_source, slug_tag,
};
use serde_json::Value;
use std::collections::{BTreeMap, HashMap};

pub struct RenderContext<'a> {
    pub notes_by_id: &'a HashMap<String, &'a ParsedNote>,
    pub base_prefix: &'a str,
    pub image_assets: &'a BTreeMap<String, ImageAssetMeta>,
}

pub fn escape_html(s: &str, out: &mut String) {
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(c),
        }
    }
}

pub fn escape_attr(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    escape_html(s, &mut out);
    out
}

pub fn href_for_slug(base_prefix: &str, slug: &str) -> String {
    let clean = slug.trim_start_matches('/');
    if clean.is_empty() || clean == "index" {
        if base_prefix.is_empty() {
            "/".into()
        } else {
            format!("{base_prefix}/")
        }
    } else if let Some(prefix) = clean.strip_suffix("/index") {
        format!("{base_prefix}/{prefix}/")
    } else {
        format!("{base_prefix}/{clean}")
    }
}

pub fn render_note_article(note: &ParsedNote, ctx: &RenderContext<'_>) -> String {
    let mut out = String::with_capacity(note.plain_text.raw_plain.len() * 2 + 512);
    if note.frontmatter.etkilesim {
        out.push_str("<div class=\"interactive-lexicon-page-marker\" data-active=\"true\"></div>");
    }
    let mut chain = vec![note.note_id.clone()];
    let mut expansions = 0u32;
    let heading_map = build_heading_lookup(&note.headings);
    for (idx, block) in note.blocks.iter().enumerate() {
        render_block(
            block,
            idx as u32,
            note,
            ctx,
            &heading_map,
            &mut chain,
            &mut expansions,
            &mut out,
        );
    }
    out
}

fn build_heading_lookup(
    headings: &[HeadingEntry],
) -> HashMap<(u32, Option<u32>, Option<u32>), &HeadingEntry> {
    let mut map = HashMap::with_capacity(headings.len());
    for h in headings {
        map.insert((h.block_index, h.column_index, h.item_index), h);
    }
    map
}

#[allow(clippy::too_many_arguments)]
fn render_block(
    block: &NoteBlock,
    block_idx: u32,
    note: &ParsedNote,
    ctx: &RenderContext<'_>,
    headings: &HashMap<(u32, Option<u32>, Option<u32>), &HeadingEntry>,
    chain: &mut Vec<String>,
    expansions: &mut u32,
    out: &mut String,
) {
    match block {
        NoteBlock::Heading {
            level,
            spans,
            block_id,
        } => {
            let entry = headings.get(&(block_idx, None, None)).copied();
            render_heading(*level, spans, block_id.as_deref(), entry, note, ctx, out);
        }
        NoteBlock::Paragraph { spans, block_id } => {
            out.push_str("<p");
            write_block_id(block_id.as_deref(), out);
            out.push('>');
            render_spans(spans, note, ctx, out);
            out.push_str("</p>");
        }
        NoteBlock::List {
            items,
            content,
            block_id,
        } => {
            render_list(
                items,
                content,
                block_idx,
                None,
                0,
                block_id.as_deref(),
                note,
                ctx,
                headings,
                chain,
                expansions,
                out,
            );
        }
        NoteBlock::BlockQuote {
            items, block_id, ..
        } => {
            out.push_str("<blockquote");
            write_block_id(block_id.as_deref(), out);
            out.push('>');
            render_callout_items(
                items, block_idx, None, 0, note, ctx, headings, chain, expansions, out,
            );
            out.push_str("</blockquote>");
        }
        NoteBlock::Callout {
            callout_type,
            metadata,
            title,
            fold,
            items,
            block_id,
            ..
        } => {
            render_callout(
                callout_type,
                metadata,
                title,
                *fold,
                items,
                block_idx,
                None,
                0,
                block_id.as_deref(),
                note,
                ctx,
                headings,
                chain,
                expansions,
                out,
            );
        }
        NoteBlock::Columns { columns, block_id } => {
            out.push_str("<div class=\"obsidian-cols\"");
            write_block_id(block_id.as_deref(), out);
            out.push('>');
            for (cidx, col) in columns.iter().enumerate() {
                out.push_str("<div class=\"obsidian-col\"");
                if let Some(id) = &col.id {
                    out.push_str(" data-col-id=\"");
                    escape_html(id, out);
                    out.push('"');
                }
                let flex = col.flex_grow.unwrap_or(1.0);
                out.push_str(&format!(
                    " data-flex-grow=\"{flex}\" style=\"flex-grow: {flex};\">"
                ));
                render_callout_items(
                    &col.items,
                    block_idx,
                    Some(cidx as u32),
                    0,
                    note,
                    ctx,
                    headings,
                    chain,
                    expansions,
                    out,
                );
                out.push_str("</div>");
            }
            out.push_str("</div>");
        }
        NoteBlock::CodeBlock {
            language,
            raw,
            block_id,
        } => {
            render_code_block(language, raw, block_id.as_deref(), out);
        }
        NoteBlock::MathBlock { tex, block_id } => {
            out.push_str("<div class=\"math-display\"");
            write_block_id(block_id.as_deref(), out);
            out.push_str(">$$");
            escape_html(tex, out);
            out.push_str("$$</div>");
        }
        NoteBlock::MermaidBlock {
            diagram_type,
            raw,
            block_id,
        } => {
            render_mermaid(diagram_type, raw, block_id.as_deref(), out);
        }
        NoteBlock::Table { table, block_id } => {
            render_table(table, block_id.as_deref(), note, ctx, out);
        }
        NoteBlock::Image {
            link_index,
            block_id,
        } => {
            render_image_embed(*link_index, block_id.as_deref(), note, ctx, out);
        }
        NoteBlock::Video {
            link_index,
            block_id,
        } => {
            render_media_embed("video", *link_index, block_id.as_deref(), note, ctx, out);
        }
        NoteBlock::Audio {
            link_index,
            block_id,
        } => {
            render_media_embed("audio", *link_index, block_id.as_deref(), note, ctx, out);
        }
        NoteBlock::Embed {
            link_index,
            block_id,
        } => {
            render_note_embed(
                *link_index,
                block_id.as_deref(),
                note,
                ctx,
                chain,
                expansions,
                out,
            );
        }
        NoteBlock::FootnoteDef {
            label,
            spans,
            block_id,
        } => {
            out.push_str("<div class=\"footnote-def\" id=\"fn-");
            escape_html(label, out);
            out.push('"');
            write_block_id(block_id.as_deref(), out);
            out.push_str("><span class=\"footnote-label\">[");
            escape_html(label, out);
            out.push_str("]</span> ");
            render_spans(spans, note, ctx, out);
            out.push_str("</div>");
        }
        NoteBlock::ThematicBreak { block_id } => {
            out.push_str("<hr");
            write_block_id(block_id.as_deref(), out);
            out.push('>');
        }
        NoteBlock::RawHtml { html, .. } => {
            sanitize_raw_html(html, out);
        }
        NoteBlock::CustomBlock {
            kind,
            raw,
            block_id,
        } => {
            render_custom_block(kind, raw, block_id.as_deref(), out);
        }
    }
}

fn callout_icon_svg(kind: &str) -> &'static str {
    match kind {
        "tip" | "hint" | "check" | "done" | "success" => {
            "<svg width=\"15\" height=\"15\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2.2\" stroke-linecap=\"round\" stroke-linejoin=\"round\"><path d=\"M15 14c.2-1 .7-1.7 1.5-2.5 1-.9 1.5-2.2 1.5-3.5A6 6 0 0 0 6 8c0 1 .2 2.2 1.5 3.5.7.7 1.3 1.5 1.5 2.5\"/><path d=\"M9 18h6\"/><path d=\"M10 22h4\"/></svg>"
        }
        "warning" | "warn" | "caution" | "attention" => {
            "<svg width=\"15\" height=\"15\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2.2\" stroke-linecap=\"round\" stroke-linejoin=\"round\"><path d=\"m21.73 18-8-14a2 2 0 0 0-3.48 0l-8 14A2 2 0 0 0 4 21h16a2 2 0 0 0 1.73-3Z\"/><path d=\"M12 9v4\"/><path d=\"M12 17h.01\"/></svg>"
        }
        "danger" | "error" | "critical" | "fail" | "failure" | "missing" => {
            "<svg width=\"15\" height=\"15\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2.2\" stroke-linecap=\"round\" stroke-linejoin=\"round\"><polygon points=\"7.86 2 16.14 2 22 7.86 22 16.14 16.14 22 7.86 22 2 16.14 2 7.86 7.86 2\"/><path d=\"M12 8v4\"/><path d=\"M12 16h.01\"/></svg>"
        }
        "bug" => {
            "<svg width=\"15\" height=\"15\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2.1\" stroke-linecap=\"round\" stroke-linejoin=\"round\"><path d=\"m8 2 1.88 1.88\"/><path d=\"M14.12 3.88 16 2\"/><path d=\"M9 7.13v-1a3.003 3.003 0 1 1 6 0v1\"/><path d=\"M12 20c-3.3 0-6-2.7-6-6v-3a4 4 0 0 1 4-4h4a4 4 0 0 1 4 4v3c0 3.3-2.7 6-6 6\"/><path d=\"M12 20v-9\"/><path d=\"M6.53 9C4.6 8.8 3 7.1 3 5\"/><path d=\"M6 13H2\"/><path d=\"M3 21c0-2.1 1.7-3.9 3.8-4\"/><path d=\"M20.97 5c0 2.1-1.6 3.8-3.5 4\"/><path d=\"M22 13h-4\"/><path d=\"M17.2 17c2.1.1 3.8 1.9 3.8 4\"/></svg>"
        }
        "important" | "onemli" | "hocamonemli" => {
            "<svg width=\"15\" height=\"15\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2.2\" stroke-linecap=\"round\" stroke-linejoin=\"round\"><path d=\"m19 21-7-4-7 4V5a2 2 0 0 1 2-2h10a2 2 0 0 1 2 2v16z\"/><path d=\"M12 7v4\"/><path d=\"M12 14h.01\"/></svg>"
        }
        "question" | "help" | "faq" | "nedir" => {
            "<svg width=\"15\" height=\"15\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2.2\" stroke-linecap=\"round\" stroke-linejoin=\"round\"><circle cx=\"12\" cy=\"12\" r=\"10\"/><path d=\"M9.09 9a3 3 0 0 1 5.83 1c0 2-3 3-3 3\"/><path d=\"M12 17h.01\"/></svg>"
        }
        "example" | "ornek" => {
            "<svg width=\"15\" height=\"15\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2.2\" stroke-linecap=\"round\" stroke-linejoin=\"round\"><line x1=\"8\" y1=\"6\" x2=\"21\" y2=\"6\"/><line x1=\"8\" y1=\"12\" x2=\"21\" y2=\"12\"/><line x1=\"8\" y1=\"18\" x2=\"21\" y2=\"18\"/><circle cx=\"4\" cy=\"6\" r=\"1\" fill=\"currentColor\"/><circle cx=\"4\" cy=\"12\" r=\"1\" fill=\"currentColor\"/><circle cx=\"4\" cy=\"18\" r=\"1\" fill=\"currentColor\"/></svg>"
        }
        "quote" | "cite" | "alinti" => {
            "<svg width=\"15\" height=\"15\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2.2\" stroke-linecap=\"round\" stroke-linejoin=\"round\"><path d=\"M3 21c3 0 7-1 7-8V5c0-1.25-.756-2.017-2-2H4c-1.25 0-2 .75-2 1.972V11c0 1.25.75 2 2 2 1 0 1 0 1 1v1c0 1-1 2-2 2s-1 .008-1 1.031V20c0 1 0 1 1 1z\"/><path d=\"M15 21c3 0 7-1 7-8V5c0-1.25-.757-2.017-2-2h-4c-1.25 0-2 .75-2 1.972V11c0 1.25.75 2 2 2h.75c0 2.25.25 4-2.75 4v3c0 1 0 1 1 1z\"/></svg>"
        }
        "abstract" | "summary" | "tldr" | "ozet" => {
            "<svg width=\"15\" height=\"15\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2.2\" stroke-linecap=\"round\" stroke-linejoin=\"round\"><rect x=\"8\" y=\"2\" width=\"8\" height=\"4\" rx=\"1\" ry=\"1\"/><path d=\"M16 4h2a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2V6a2 2 0 0 1 2-2h2\"/><path d=\"M9 12h6\"/><path d=\"M9 16h4\"/></svg>"
        }
        "todo" => {
            "<svg width=\"15\" height=\"15\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2.2\" stroke-linecap=\"round\" stroke-linejoin=\"round\"><rect x=\"3\" y=\"5\" width=\"6\" height=\"6\" rx=\"1\"/><path d=\"m3 17 2 2 4-4\"/><path d=\"M13 6h8\"/><path d=\"M13 12h8\"/><path d=\"M13 18h8\"/></svg>"
        }
        "note" | "not" => {
            "<svg width=\"15\" height=\"15\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2.2\" stroke-linecap=\"round\" stroke-linejoin=\"round\"><path d=\"M12 20h9\"/><path d=\"M16.5 3.5a2.12 2.12 0 0 1 3 3L7 19l-4 1 1-4Z\"/></svg>"
        }
        _ => {
            "<svg width=\"15\" height=\"15\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2.2\" stroke-linecap=\"round\" stroke-linejoin=\"round\"><circle cx=\"12\" cy=\"12\" r=\"10\"/><path d=\"M12 16v-4\"/><path d=\"M12 8h.01\"/></svg>"
        }
    }
}

fn write_block_id(id: Option<&str>, out: &mut String) {
    if let Some(id) = id {
        out.push_str(" id=\"");
        escape_html(id, out);
        out.push('"');
    }
}

fn render_heading(
    level: u8,
    spans: &[InlineSpan],
    block_id: Option<&str>,
    entry: Option<&HeadingEntry>,
    note: &ParsedNote,
    ctx: &RenderContext<'_>,
    out: &mut String,
) {
    let tag = level.clamp(1, 6);
    out.push_str(&format!("<h{tag}"));
    if let Some(h) = entry {
        out.push_str(" id=\"");
        escape_html(&h.slug, out);
        out.push('"');
        if h.legacy_slug != h.slug {
            out.push_str(" data-legacy-id=\"");
            escape_html(&h.legacy_slug, out);
            out.push('"');
        }
    } else {
        write_block_id(block_id, out);
    }
    out.push('>');
    render_spans(spans, note, ctx, out);
    if let Some(h) = entry {
        out.push_str("<a class=\"heading-anchor\" role=\"anchor\" aria-hidden=\"true\" tabindex=\"-1\" data-no-popover=\"true\" href=\"#");
        escape_html(&h.slug, out);
        out.push_str("\">#</a>");
    }
    out.push_str(&format!("</h{tag}>"));
}

#[allow(clippy::too_many_arguments)]
fn render_list(
    items: &[ListItem],
    content: &[CalloutItem],
    block_idx: u32,
    col_idx: Option<u32>,
    base_item_idx: usize,
    block_id: Option<&str>,
    note: &ParsedNote,
    ctx: &RenderContext<'_>,
    headings: &HashMap<(u32, Option<u32>, Option<u32>), &HeadingEntry>,
    chain: &mut Vec<String>,
    expansions: &mut u32,
    out: &mut String,
) {
    let ordered = items.first().and_then(|it| it.ordered_start);
    let tag = if ordered.is_some() { "ol" } else { "ul" };
    out.push('<');
    out.push_str(tag);
    if let Some(start) = ordered
        && start != 1
    {
        out.push_str(&format!(" start=\"{start}\""));
    }
    write_block_id(block_id, out);
    out.push('>');
    let mut offset = 0usize;
    for item in items {
        out.push_str("<li");
        write_block_id(item.block_id.as_deref(), out);
        if item.checked.is_some() {
            out.push_str(" class=\"task-item\"");
        }
        out.push('>');
        if let Some(checked) = item.checked {
            out.push_str(if checked {
                "<input type=\"checkbox\" checked disabled> "
            } else {
                "<input type=\"checkbox\" disabled> "
            });
        }
        render_spans(&item.spans, note, ctx, out);
        let take = item.content_count as usize;
        if take > 0 && offset < content.len() {
            let end = (offset + take).min(content.len());
            render_callout_items(
                &content[offset..end],
                block_idx,
                col_idx,
                base_item_idx + offset,
                note,
                ctx,
                headings,
                chain,
                expansions,
                out,
            );
            offset = end;
        }
        out.push_str("</li>");
    }
    out.push_str("</");
    out.push_str(tag);
    out.push('>');
}

#[allow(clippy::too_many_arguments)]
fn render_callout(
    callout_type: &str,
    metadata: &str,
    title: &[InlineSpan],
    fold: CalloutFold,
    items: &[CalloutItem],
    block_idx: u32,
    col_idx: Option<u32>,
    base_item_idx: usize,
    block_id: Option<&str>,
    note: &ParsedNote,
    ctx: &RenderContext<'_>,
    headings: &HashMap<(u32, Option<u32>, Option<u32>), &HeadingEntry>,
    chain: &mut Vec<String>,
    expansions: &mut u32,
    out: &mut String,
) {
    let collapsible = !matches!(fold, CalloutFold::None);
    let collapsed = matches!(fold, CalloutFold::Collapsed);
    out.push_str("<blockquote class=\"callout");
    if collapsible {
        out.push_str(" is-collapsible");
    }
    if collapsed {
        out.push_str(" is-collapsed");
    }
    out.push('"');
    write_block_id(block_id, out);
    out.push_str(" data-callout=\"");
    escape_html(callout_type, out);
    out.push('"');
    if !metadata.is_empty() {
        out.push_str(" data-callout-metadata=\"");
        escape_html(metadata, out);
        out.push('"');
    }
    out.push_str(" data-callout-fold=\"");
    out.push_str(match fold {
        CalloutFold::None => "",
        CalloutFold::Expanded => "+",
        CalloutFold::Collapsed => "-",
    });
    out.push_str("\"><div class=\"callout-title\"");
    if collapsible {
        out.push_str(" role=\"button\" tabindex=\"0\"");
    }
    out.push_str("><span class=\"callout-icon\" aria-hidden=\"true\">");
    out.push_str(callout_icon_svg(callout_type));
    out.push_str("</span><div class=\"callout-title-inner\">");
    render_spans(title, note, ctx, out);
    out.push_str("</div>");
    if collapsible {
        out.push_str("<span class=\"fold-callout-icon\" aria-hidden=\"true\"></span>");
    }
    out.push_str("</div><div class=\"callout-content\"><div class=\"callout-content-inner\">");
    render_callout_items(
        items,
        block_idx,
        col_idx,
        base_item_idx,
        note,
        ctx,
        headings,
        chain,
        expansions,
        out,
    );
    out.push_str("</div></div></blockquote>");
}

#[allow(clippy::too_many_arguments)]
fn render_callout_items(
    items: &[CalloutItem],
    block_idx: u32,
    col_idx: Option<u32>,
    base_item_idx: usize,
    note: &ParsedNote,
    ctx: &RenderContext<'_>,
    headings: &HashMap<(u32, Option<u32>, Option<u32>), &HeadingEntry>,
    chain: &mut Vec<String>,
    expansions: &mut u32,
    out: &mut String,
) {
    let mut i = 0;
    while i < items.len() {
        let abs_idx = base_item_idx + i;
        match &items[i] {
            CalloutItem::Heading {
                level,
                spans,
                block_id,
            } => {
                let entry = headings
                    .get(&(block_idx, col_idx, Some(abs_idx as u32)))
                    .copied();
                render_heading(*level, spans, block_id.as_deref(), entry, note, ctx, out);
                i += 1;
            }
            CalloutItem::Paragraph { spans, block_id } => {
                out.push_str("<p");
                write_block_id(block_id.as_deref(), out);
                out.push('>');
                render_spans(spans, note, ctx, out);
                out.push_str("</p>");
                i += 1;
            }
            CalloutItem::List {
                items: entries,
                content_count,
                block_id,
            } => {
                let child_end = (i + 1 + *content_count as usize).min(items.len());
                render_list(
                    entries,
                    &items[i + 1..child_end],
                    block_idx,
                    col_idx,
                    abs_idx + 1,
                    block_id.as_deref(),
                    note,
                    ctx,
                    headings,
                    chain,
                    expansions,
                    out,
                );
                i = child_end;
            }
            CalloutItem::BlockQuote {
                item_count,
                block_id,
                ..
            } => {
                let child_end = (i + 1 + *item_count as usize).min(items.len());
                out.push_str("<blockquote");
                write_block_id(block_id.as_deref(), out);
                out.push('>');
                render_callout_items(
                    &items[i + 1..child_end],
                    block_idx,
                    col_idx,
                    abs_idx + 1,
                    note,
                    ctx,
                    headings,
                    chain,
                    expansions,
                    out,
                );
                out.push_str("</blockquote>");
                i = child_end;
            }
            CalloutItem::Callout {
                callout_type,
                metadata,
                title,
                fold,
                item_count,
                block_id,
                ..
            } => {
                let child_end = (i + 1 + *item_count as usize).min(items.len());
                render_callout(
                    callout_type,
                    metadata,
                    title,
                    *fold,
                    &items[i + 1..child_end],
                    block_idx,
                    col_idx,
                    abs_idx + 1,
                    block_id.as_deref(),
                    note,
                    ctx,
                    headings,
                    chain,
                    expansions,
                    out,
                );
                i = child_end;
            }
            CalloutItem::Column {
                id,
                flex_grow,
                item_count,
                block_id,
            } => {
                let child_end = (i + 1 + *item_count as usize).min(items.len());
                let flex = flex_grow.unwrap_or(1.0);
                out.push_str("<div class=\"obsidian-col\"");
                write_block_id(block_id.as_deref(), out);
                if let Some(cid) = id {
                    out.push_str(" data-col-id=\"");
                    escape_html(cid, out);
                    out.push('"');
                }
                out.push_str(&format!(
                    " data-flex-grow=\"{flex}\" style=\"flex-grow: {flex};\">"
                ));
                render_callout_items(
                    &items[i + 1..child_end],
                    block_idx,
                    col_idx,
                    abs_idx + 1,
                    note,
                    ctx,
                    headings,
                    chain,
                    expansions,
                    out,
                );
                out.push_str("</div>");
                i = child_end;
            }
            CalloutItem::CodeBlock {
                language,
                raw,
                block_id,
            } => {
                render_code_block(language, raw, block_id.as_deref(), out);
                i += 1;
            }
            CalloutItem::MathBlock { tex, block_id } => {
                out.push_str("<div class=\"math-display\"");
                write_block_id(block_id.as_deref(), out);
                out.push_str(">$$");
                escape_html(tex, out);
                out.push_str("$$</div>");
                i += 1;
            }
            CalloutItem::MermaidBlock {
                diagram_type,
                raw,
                block_id,
            } => {
                render_mermaid(diagram_type, raw, block_id.as_deref(), out);
                i += 1;
            }
            CalloutItem::Table { table, block_id } => {
                render_table(table, block_id.as_deref(), note, ctx, out);
                i += 1;
            }
            CalloutItem::Image {
                link_index,
                block_id,
            } => {
                render_image_embed(*link_index, block_id.as_deref(), note, ctx, out);
                i += 1;
            }
            CalloutItem::Video {
                link_index,
                block_id,
            } => {
                render_media_embed("video", *link_index, block_id.as_deref(), note, ctx, out);
                i += 1;
            }
            CalloutItem::Audio {
                link_index,
                block_id,
            } => {
                render_media_embed("audio", *link_index, block_id.as_deref(), note, ctx, out);
                i += 1;
            }
            CalloutItem::Embed {
                link_index,
                block_id,
            } => {
                render_note_embed(
                    *link_index,
                    block_id.as_deref(),
                    note,
                    ctx,
                    chain,
                    expansions,
                    out,
                );
                i += 1;
            }
            CalloutItem::FootnoteDef {
                label,
                spans,
                block_id,
            } => {
                out.push_str("<div class=\"footnote-def\"");
                write_block_id(block_id.as_deref(), out);
                out.push_str(">[");
                escape_html(label, out);
                out.push_str("] ");
                render_spans(spans, note, ctx, out);
                out.push_str("</div>");
                i += 1;
            }
            CalloutItem::ThematicBreak { block_id } => {
                out.push_str("<hr");
                write_block_id(block_id.as_deref(), out);
                out.push('>');
                i += 1;
            }
            CalloutItem::RawHtml { html, .. } => {
                out.push_str(html);
                i += 1;
            }
            CalloutItem::CustomBlock {
                kind,
                raw,
                block_id,
            } => {
                render_custom_block(kind, raw, block_id.as_deref(), out);
                i += 1;
            }
        }
    }
}

fn render_code_block(language: &str, raw: &str, block_id: Option<&str>, out: &mut String) {
    let lang = language.split_whitespace().next().unwrap_or("text");
    let line_count = raw.trim_end_matches('\n').lines().count().max(1);
    let collapsible = line_count > 18;
    out.push_str("<figure class=\"code-figure\"");
    write_block_id(block_id, out);
    out.push_str(" data-language=\"");
    escape_html(lang, out);
    out.push_str(&format!("\" data-lines=\"{line_count}\">"));
    out.push_str("<div class=\"code-toolbar\"><span class=\"code-lang-badge\">");
    escape_html(lang, out);
    out.push_str("</span><button type=\"button\" class=\"clipboard-button\" aria-label=\"Kodu kopyala\">Kopyala</button></div><pre class=\"code-pre");
    if collapsible {
        out.push_str(" is-long-code");
    }
    out.push_str("\"><code>");
    out.push_str(&highlight_code(lang, raw));
    out.push_str("</code></pre>");
    if collapsible {
        out.push_str("<button type=\"button\" class=\"code-expand-btn\">Tüm kodu göster</button>");
    }
    out.push_str("</figure>");
}

fn render_mermaid(diagram_type: &str, raw: &str, block_id: Option<&str>, out: &mut String) {
    let clean = sanitize_mermaid_source(raw);
    out.push_str("<div class=\"mermaid-wrap\"");
    write_block_id(block_id, out);
    out.push_str(" data-diagram-type=\"");
    escape_html(diagram_type, out);
    out.push_str("\"><pre class=\"mermaid\">");
    escape_html(&clean, out);
    out.push_str("</pre><button type=\"button\" class=\"expand-button\" aria-label=\"Diyagramı tam ekran yap\" title=\"Diyagramı tam ekran yap\">⤢</button></div>");
}

fn render_table(
    table: &TableData,
    block_id: Option<&str>,
    note: &ParsedNote,
    ctx: &RenderContext<'_>,
    out: &mut String,
) {
    out.push_str("<div class=\"table-container\"");
    write_block_id(block_id, out);
    out.push_str("><table>");
    let mut in_head = false;
    let mut in_body = false;
    for row in &table.rows {
        if row.is_header {
            if !in_head {
                out.push_str("<thead>");
                in_head = true;
            }
        } else {
            if in_head {
                out.push_str("</thead>");
                in_head = false;
            }
            if !in_body {
                out.push_str("<tbody>");
                in_body = true;
            }
        }
        out.push_str("<tr>");
        let cell_tag = if row.is_header { "th" } else { "td" };
        for (cidx, cell) in row.cells.iter().enumerate() {
            out.push('<');
            out.push_str(cell_tag);
            if let Some(align) = table.alignments.get(cidx)
                && matches!(align.as_str(), "left" | "center" | "right")
            {
                out.push_str(" style=\"text-align:");
                out.push_str(align);
                out.push('"');
            }
            out.push('>');
            render_spans(&cell.spans, note, ctx, out);
            out.push_str("</");
            out.push_str(cell_tag);
            out.push('>');
        }
        out.push_str("</tr>");
    }
    if in_head {
        out.push_str("</thead>");
    }
    if in_body {
        out.push_str("</tbody>");
    }
    out.push_str("</table></div>");
}

fn render_image_embed(
    link_index: u32,
    block_id: Option<&str>,
    note: &ParsedNote,
    ctx: &RenderContext<'_>,
    out: &mut String,
) {
    let Some(link) = note.outgoing_links.get(link_index as usize) else {
        return;
    };
    if link.status == LinkStatus::Forbidden {
        return;
    }
    if link.status != LinkStatus::MediaResolved {
        out.push_str("<p class=\"embed-missing\"");
        write_block_id(block_id, out);
        out.push_str(
            "><span class=\"internal broken\" data-no-popover=\"true\" title=\"Eksik görsel\">",
        );
        escape_html(
            link.display_alias.as_deref().unwrap_or(&link.target_path),
            out,
        );
        out.push_str("</span></p>");
        return;
    }
    let Some(slug) = link.target_slug.as_deref() else {
        return;
    };
    let meta = ctx.image_assets.get(slug);
    let (attr_w, attr_h) = match (link.width, link.height) {
        (Some(w), Some(h)) => (Some(w), Some(h)),
        (Some(w), None) => match meta {
            Some(m) if m.width > 0 && m.height > 0 => {
                let h = ((u64::from(w) * u64::from(m.height) + u64::from(m.width) / 2)
                    / u64::from(m.width))
                .clamp(1, u64::from(u32::MAX)) as u32;
                (Some(w), Some(h))
            }
            _ => (Some(w), None),
        },
        (None, Some(h)) => match meta {
            Some(m) if m.width > 0 && m.height > 0 => {
                let w = ((u64::from(h) * u64::from(m.width) + u64::from(m.height) / 2)
                    / u64::from(m.height))
                .clamp(1, u64::from(u32::MAX)) as u32;
                (Some(w), Some(h))
            }
            _ => (None, Some(h)),
        },
        (None, None) => match meta {
            Some(m) if m.width > 0 && m.height > 0 => (Some(m.width), Some(m.height)),
            _ => (None, None),
        },
    };
    let img_src = meta
        .and_then(|m| m.fallback_slug.as_deref())
        .map(|fb| href_for_slug(ctx.base_prefix, fb))
        .unwrap_or_else(|| href_for_slug(ctx.base_prefix, slug));
    let lightbox_src = meta
        .and_then(|m| m.lightbox_slug.as_deref())
        .map(|s| href_for_slug(ctx.base_prefix, s));
    let variants = meta.map(|m| m.webp_variants.as_slice()).unwrap_or(&[]);
    let alt = link.display_alias.as_deref().unwrap_or("");
    let centered =
        matches!(&link.fragment, LinkFragment::CssFragment(f) if f.eq_ignore_ascii_case("center"));
    out.push_str("<figure class=\"embed-figure");
    if centered {
        out.push_str(" is-centered");
    }
    out.push('"');
    write_block_id(block_id, out);
    out.push('>');
    if !variants.is_empty() {
        out.push_str("<picture><source type=\"image/webp\" srcset=\"");
        for (idx, v) in variants.iter().enumerate() {
            if idx > 0 {
                out.push_str(", ");
            }
            let vsrc = href_for_slug(ctx.base_prefix, &v.slug);
            escape_html(&vsrc, out);
            out.push_str(&format!(" {}w", v.width));
        }
        out.push_str("\" sizes=\"(max-width: 860px) 100vw, 800px\">");
    }
    out.push_str("<img class=\"embed-img\" loading=\"lazy\" decoding=\"async\" src=\"");
    escape_html(&img_src, out);
    out.push_str("\" alt=\"");
    escape_html(alt, out);
    out.push('"');
    if let Some(w) = attr_w {
        out.push_str(&format!(" width=\"{w}\""));
    }
    if let Some(h) = attr_h {
        out.push_str(&format!(" height=\"{h}\""));
    }
    if let Some(lb) = &lightbox_src {
        out.push_str(" data-lightbox-src=\"");
        escape_html(lb, out);
        out.push('"');
    }
    out.push('>');
    if !variants.is_empty() {
        out.push_str("</picture>");
    }
    out.push_str("</figure>");
}

fn render_media_embed(
    tag: &str,
    link_index: u32,
    block_id: Option<&str>,
    note: &ParsedNote,
    ctx: &RenderContext<'_>,
    out: &mut String,
) {
    let Some(link) = note.outgoing_links.get(link_index as usize) else {
        return;
    };
    if link.status == LinkStatus::Forbidden {
        return;
    }
    if link.status != LinkStatus::MediaResolved {
        out.push_str("<p class=\"embed-missing\"");
        write_block_id(block_id, out);
        out.push_str(
            "><span class=\"internal broken\" data-no-popover=\"true\" title=\"Eksik medya\">",
        );
        escape_html(
            link.display_alias.as_deref().unwrap_or(&link.target_path),
            out,
        );
        out.push_str("</span></p>");
        return;
    }
    let Some(slug) = link.target_slug.as_deref() else {
        return;
    };
    let src = href_for_slug(ctx.base_prefix, slug);
    out.push('<');
    out.push_str(tag);
    out.push_str(" controls preload=\"metadata\" class=\"embed-media\"");
    write_block_id(block_id, out);
    out.push_str(" src=\"");
    escape_html(&src, out);
    out.push_str("\"></");
    out.push_str(tag);
    out.push('>');
}

fn render_note_embed(
    link_index: u32,
    block_id: Option<&str>,
    note: &ParsedNote,
    ctx: &RenderContext<'_>,
    chain: &mut Vec<String>,
    expansions: &mut u32,
    out: &mut String,
) {
    let Some(link) = note.outgoing_links.get(link_index as usize) else {
        return;
    };
    if link.status == LinkStatus::Forbidden {
        return;
    }
    if link.status == LinkStatus::MediaResolved
        && link.target_path.to_ascii_lowercase().ends_with(".pdf")
        && let Some(slug) = &link.target_slug
    {
        let mut src = href_for_slug(ctx.base_prefix, slug);
        if let LinkFragment::PdfFragment(frag) = &link.fragment {
            src.push('#');
            src.push_str(frag);
        }
        out.push_str("<iframe class=\"pdf-embed\" loading=\"lazy\"");
        write_block_id(block_id, out);
        out.push_str(" src=\"");
        escape_html(&src, out);
        out.push_str("\"></iframe>");
        return;
    }
    let Some(target_id) = &link.target_note_id else {
        out.push_str("<blockquote class=\"transclude is-broken\"><span class=\"internal broken\">");
        escape_html(
            link.display_alias.as_deref().unwrap_or(&link.target_path),
            out,
        );
        out.push_str("</span></blockquote>");
        return;
    };
    let Some(target) = ctx.notes_by_id.get(target_id).copied() else {
        return;
    };
    let decision = check_embed(target_id, chain, *expansions, 4, 32);
    if !matches!(decision, EmbedDecision::Expand) {
        return;
    }
    *expansions += 1;
    chain.push(target_id.clone());
    let href = link_href(link, ctx.base_prefix);
    out.push_str("<blockquote class=\"transclude\"");
    write_block_id(block_id, out);
    out.push_str(" data-url=\"");
    escape_html(&target.slug, out);
    out.push_str("\"><div class=\"transclude-body\">");
    if let Some(slice) = extract_section(target, &link.fragment) {
        let heading_map = build_heading_lookup(&target.headings);
        for (i, b) in slice.blocks.iter().enumerate() {
            render_block(
                b,
                slice.start_block_index + i as u32,
                target,
                ctx,
                &heading_map,
                chain,
                expansions,
                out,
            );
        }
    }
    out.push_str("</div><a class=\"internal transclude-src\" href=\"");
    escape_html(&href, out);
    out.push_str("\" data-slug=\"");
    escape_html(&target.slug, out);
    out.push_str("\">Orijinal bağlantı →</a></blockquote>");
    chain.pop();
}

fn clean_trailing_commas(raw: &str) -> String {
    let bytes = raw.as_bytes();
    let mut out = String::with_capacity(raw.len());
    let mut in_str = false;
    let mut esc = false;
    let mut i = 0;
    while i < bytes.len() {
        let ch = raw[i..].chars().next().unwrap_or(' ');
        if in_str {
            out.push(ch);
            if esc {
                esc = false;
            } else if ch == '\\' {
                esc = true;
            } else if ch == '"' {
                in_str = false;
            }
            i += ch.len_utf8();
            continue;
        }
        if ch == '"' {
            in_str = true;
            out.push(ch);
            i += 1;
            continue;
        }
        if ch == ',' {
            let next = raw[i + 1..].trim_start().chars().next();
            if matches!(next, Some(']' | '}')) {
                i += 1;
                continue;
            }
        }
        out.push(ch);
        i += ch.len_utf8();
    }
    out
}

fn fill_puzzle_distractors(data: &mut Value) {
    let is_crossword = data
        .get("type")
        .and_then(Value::as_str)
        .is_some_and(|t| t == "crossword");
    if is_crossword {
        return;
    }
    let total_words = data
        .get("words")
        .and_then(Value::as_array)
        .map_or(1, Vec::len) as f64;
    let alphabet = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ";
    if let Some(grid) = data.get_mut("grid").and_then(Value::as_array_mut) {
        for (r, row) in grid.iter_mut().enumerate() {
            if let Some(cells) = row.as_array_mut() {
                for (c, cell) in cells.iter_mut().enumerate() {
                    let empty = cell.as_str().is_none_or(|s| s.trim().is_empty());
                    if empty {
                        let seed =
                            ((r + 1) as f64 * 997.0 + (c + 1) as f64 * 313.0 + total_words * 17.0)
                                .sin()
                                .abs()
                                * 10000.0;
                        let letter = alphabet[(seed.floor() as usize) % alphabet.len()] as char;
                        *cell = Value::String(letter.to_string());
                    }
                }
            }
        }
    }
}

fn render_custom_block(kind: &str, raw: &str, block_id: Option<&str>, out: &mut String) {
    if matches!(kind, "quiz" | "puzzle") {
        let cleaned = clean_trailing_commas(raw.trim());
        match serde_json::from_str::<Value>(&cleaned) {
            Ok(mut data) => {
                if kind == "puzzle" {
                    fill_puzzle_distractors(&mut data);
                }
                if let Ok(json_str) = serde_json::to_string(&data) {
                    let payload =
                        base64::engine::general_purpose::STANDARD.encode(json_str.as_bytes());
                    out.push_str("<div class=\"interactive-");
                    out.push_str(kind);
                    out.push_str("-widget\" data-widget-type=\"");
                    out.push_str(kind);
                    out.push_str("\" data-payload=\"");
                    out.push_str(&payload);
                    out.push('"');
                    write_block_id(block_id, out);
                    out.push_str("></div>");
                    return;
                }
            }
            Err(err) => {
                out.push_str("<div class=\"interactive-error-box\"><strong>");
                escape_html(&kind.to_ascii_uppercase(), out);
                out.push_str(" Şablon Hatası:</strong> ");
                escape_html(&err.to_string(), out);
                out.push_str("</div>");
                return;
            }
        }
    }
    render_code_block(kind, raw, block_id, out);
}

fn link_href(link: &NoteLink, base_prefix: &str) -> String {
    let mut href = link
        .target_slug
        .as_deref()
        .map(|s| href_for_slug(base_prefix, s))
        .unwrap_or_default();
    if let Some(h) = &link.target_heading_slug {
        href.push('#');
        href.push_str(h);
    } else if let LinkFragment::BlockId(id) = &link.fragment {
        href.push('#');
        href.push_str(id);
    } else if let LinkFragment::PdfFragment(frag) = &link.fragment {
        href.push('#');
        href.push_str(frag);
    }
    href
}

fn render_styled_inner(text: &str, style: &InlineStyle, out: &mut String) {
    if style.bold {
        out.push_str("<strong>");
    }
    if style.italic {
        out.push_str("<em>");
    }
    if style.strikethrough {
        out.push_str("<del>");
    }
    if style.highlight {
        out.push_str("<mark>");
    }
    if style.code {
        out.push_str("<code>");
        escape_html(text, out);
        out.push_str("</code>");
    } else if style.math {
        out.push_str("<span class=\"math-inline\">$");
        escape_html(text, out);
        out.push_str("$</span>");
    } else {
        escape_html(text, out);
    }
    if style.highlight {
        out.push_str("</mark>");
    }
    if style.strikethrough {
        out.push_str("</del>");
    }
    if style.italic {
        out.push_str("</em>");
    }
    if style.bold {
        out.push_str("</strong>");
    }
}

pub fn render_spans(
    spans: &[InlineSpan],
    note: &ParsedNote,
    ctx: &RenderContext<'_>,
    out: &mut String,
) {
    let mut i = 0;
    while i < spans.len() {
        match &spans[i] {
            InlineSpan::Text { text, style } => {
                render_styled_inner(text, style, out);
                i += 1;
            }
            InlineSpan::Code { text, style } => {
                let s = InlineStyle {
                    code: true,
                    ..style.clone()
                };
                render_styled_inner(text, &s, out);
                i += 1;
            }
            InlineSpan::InlineMath { tex, style } => {
                let s = InlineStyle {
                    math: true,
                    ..style.clone()
                };
                render_styled_inner(tex, &s, out);
                i += 1;
            }
            InlineSpan::Wikilink { link_index, .. } => {
                let idx = *link_index;
                let mut end = i + 1;
                while end < spans.len()
                    && matches!(spans[end], InlineSpan::Wikilink { link_index: next, .. } if next == idx)
                {
                    end += 1;
                }
                let Some(link) = note.outgoing_links.get(idx as usize) else {
                    i = end;
                    continue;
                };
                if link.status == LinkStatus::Forbidden {
                    i = end;
                    continue;
                }
                if matches!(link.status, LinkStatus::Broken) {
                    out.push_str("<span class=\"internal broken\" data-no-popover=\"true\" title=\"Henüz oluşturulmamış not\">");
                    for sp in &spans[i..end] {
                        if let InlineSpan::Wikilink { label, style, .. } = sp {
                            render_styled_inner(label, style, out);
                        }
                    }
                    out.push_str("</span>");
                } else {
                    let href = link_href(link, ctx.base_prefix);
                    let is_media = link.status == LinkStatus::MediaResolved;
                    out.push_str("<a class=\"internal");
                    if link.display_alias.is_some() {
                        out.push_str(" alias");
                    }
                    if is_media {
                        out.push_str(" media-link");
                    }
                    out.push_str("\" href=\"");
                    escape_html(&href, out);
                    out.push('"');
                    if let Some(slug) = &link.target_slug {
                        out.push_str(" data-slug=\"");
                        escape_html(slug, out);
                        out.push('"');
                    }
                    if let Some(h) = &link.target_heading_slug {
                        out.push_str(" data-heading=\"");
                        escape_html(h, out);
                        out.push('"');
                    } else if let LinkFragment::BlockId(bid) = &link.fragment {
                        out.push_str(" data-block-id=\"");
                        escape_html(bid, out);
                        out.push('"');
                    }
                    if is_media {
                        out.push_str(
                            " data-router-ignore=\"true\" target=\"_blank\" rel=\"noopener\"",
                        );
                    }
                    out.push('>');
                    for sp in &spans[i..end] {
                        if let InlineSpan::Wikilink { label, style, .. } = sp {
                            render_styled_inner(label, style, out);
                        }
                    }
                    out.push_str("</a>");
                }
                i = end;
            }
            InlineSpan::ExternalLink {
                url,
                label,
                style: _,
                is_image,
            } => {
                if *is_image {
                    if !is_safe_url(url) {
                        i += 1;
                        continue;
                    }
                    out.push_str(
                        "<img class=\"embed-img\" loading=\"lazy\" decoding=\"async\" src=\"",
                    );
                    escape_html(url, out);
                    out.push_str("\" alt=\"");
                    escape_html(label, out);
                    out.push_str("\">");
                    i += 1;
                    continue;
                }
                let mut end = i + 1;
                while end < spans.len()
                    && matches!(&spans[end], InlineSpan::ExternalLink { url: next, is_image: false, .. } if next == url)
                {
                    end += 1;
                }
                if !is_safe_url(url) {
                    for sp in &spans[i..end] {
                        if let InlineSpan::ExternalLink { label, style, .. } = sp {
                            render_styled_inner(label, style, out);
                        }
                    }
                    i = end;
                    continue;
                }
                out.push_str("<a class=\"external\" href=\"");
                escape_html(url, out);
                out.push_str("\" target=\"_blank\" rel=\"noopener noreferrer\">");
                for sp in &spans[i..end] {
                    if let InlineSpan::ExternalLink { label, style, .. } = sp {
                        render_styled_inner(label, style, out);
                    }
                }
                out.push_str("</a>");
                i = end;
            }
            InlineSpan::Tag { tag, style } => {
                let slug = slug_tag(tag);
                let href = href_for_slug(ctx.base_prefix, &format!("tags/{slug}"));
                out.push_str("<a class=\"internal tag-link\" href=\"");
                escape_html(&href, out);
                out.push_str("\">#");
                render_styled_inner(tag, style, out);
                out.push_str("</a>");
                i += 1;
            }
            InlineSpan::FootnoteRef { label } => {
                out.push_str("<sup class=\"footnote-ref\"><a href=\"#fn-");
                escape_html(label, out);
                out.push_str("\" data-no-popover=\"true\">[");
                escape_html(label, out);
                out.push_str("]</a></sup>");
                i += 1;
            }
            InlineSpan::LineBreak { hard } => {
                out.push_str(if *hard { "<br>" } else { " " });
                i += 1;
            }
            InlineSpan::RawInlineHtml { html } => {
                sanitize_raw_html(html, out);
                i += 1;
            }
        }
    }
}

fn is_safe_url(url: &str) -> bool {
    let trimmed = url.trim();
    if trimmed.is_empty()
        || trimmed.starts_with('#')
        || trimmed.starts_with('/')
        || trimmed.starts_with("./")
        || trimmed.starts_with("../")
    {
        return true;
    }
    let lower = trimmed.to_ascii_lowercase();
    if let Some((scheme, _)) = lower.split_once(':') {
        let is_scheme = scheme
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'+' | b'-' | b'.'));
        if is_scheme {
            return matches!(scheme, "http" | "https" | "mailto" | "tel");
        }
    }
    true
}

fn sanitize_raw_html(html: &str, out: &mut String) {
    let bytes = html.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] != b'<' {
            let next = html[i..].find('<').map_or(html.len(), |off| i + off);
            out.push_str(&html[i..next]);
            i = next;
            continue;
        }
        let Some(rel_end) = html[i..].find('>') else {
            escape_html(&html[i..], out);
            break;
        };
        let end = i + rel_end + 1;
        let inner = html[i + 1..end - 1].trim();
        let closing = inner.starts_with('/');
        let name_part = if closing {
            inner[1..].trim_start()
        } else {
            inner
        };
        let tag_len = name_part
            .find(|c: char| c.is_ascii_whitespace() || c == '/')
            .unwrap_or(name_part.len());
        let tag_name = name_part[..tag_len].to_ascii_lowercase();
        let blocked = matches!(
            tag_name.as_str(),
            "script" | "iframe" | "object" | "embed" | "form" | "link" | "meta" | "style" | "base"
        );
        if blocked {
            if !closing && matches!(tag_name.as_str(), "script" | "style") {
                let close_pat = format!("</{tag_name}");
                let rest_lower = html[end..].to_ascii_lowercase();
                if let Some(c_off) = rest_lower.find(&close_pat)
                    && let Some(gt) = html[end + c_off..].find('>')
                {
                    i = end + c_off + gt + 1;
                    continue;
                }
            }
            i = end;
            continue;
        }
        let raw_tag = &html[i..end];
        let lower_tag = raw_tag.to_ascii_lowercase();
        if lower_tag.contains(" on")
            || lower_tag.contains("\ton")
            || lower_tag.contains("\non")
            || lower_tag.contains("javascript:")
            || lower_tag.contains("vbscript:")
            || lower_tag.contains("data:text/html")
        {
            escape_html(raw_tag, out);
        } else {
            out.push_str(raw_tag);
        }
        i = end;
    }
}
