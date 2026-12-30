#![forbid(unsafe_code)]

mod events;
mod tokens;
use crate::turkish::collapse_ws_nfc;
use crate::*;
use pulldown_cmark::{Options, Parser};
use std::collections::HashMap;

use tokens::{END, MARK, Token};

fn contains_no_ws_icase(hay: &[u8], needle: &[u8]) -> bool {
    let mut i = 0;
    while i < hay.len() {
        if hay[i].to_ascii_lowercase() == needle[0] {
            let mut hi = i + 1;
            let mut ni = 1;
            while ni < needle.len() && hi < hay.len() {
                let b = hay[hi];
                if b == b' ' || b == b'\t' {
                    hi += 1;
                    continue;
                }
                if b.to_ascii_lowercase() != needle[ni] {
                    break;
                }
                hi += 1;
                ni += 1;
            }
            if ni == needle.len() {
                return true;
            }
        }
        i += 1;
    }
    false
}

fn is_catppuccin_class_def(trimmed: &str) -> bool {
    let mut parts = trimmed.split_whitespace();
    if !parts
        .next()
        .is_some_and(|w| w.eq_ignore_ascii_case("classdef"))
    {
        return false;
    }
    let bytes = trimmed.as_bytes();
    [b"fill:#1e1e2e", b"fill:#181825", b"fill:#313244"]
        .iter()
        .any(|color| contains_no_ws_icase(bytes, *color))
}

fn is_stripped_class_assignment(trimmed: &str) -> bool {
    let clean = trimmed.trim_end().trim_end_matches(';').trim_end();
    let mut parts = clean.split_whitespace();
    let Some(kw) = parts.next() else {
        return false;
    };
    let Some(node) = parts.next() else {
        return false;
    };
    let Some(cls) = parts.next() else {
        return false;
    };
    if parts.next().is_some() || !kw.eq_ignore_ascii_case("class") {
        return false;
    }
    let valid_node = node
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b','));
    valid_node
        && ["dep", "doc", "money", "default"]
            .iter()
            .any(|name| cls.eq_ignore_ascii_case(name))
}

pub fn sanitize_mermaid_source(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut depth = 0usize;
    let mut in_quote: Option<char> = None;
    for line in s.lines() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("%%{") {
            if !out.is_empty() {
                out.push('\n');
            }
            out.push_str(line);
            continue;
        }
        if trimmed.starts_with("%%") {
            continue;
        }
        if is_catppuccin_class_def(trimmed) || is_stripped_class_assignment(trimmed) {
            continue;
        }
        let line_start = out.len();
        if !out.is_empty() {
            out.push('\n');
        }
        let content_start = out.len();
        let mut rest = line;
        let mut prefix = depth > 0 || in_quote.is_some();
        while let Some(ch) = rest.chars().next() {
            let inside = depth > 0 || in_quote.is_some();
            if rest.starts_with("%%") && !inside {
                break;
            }
            if inside
                && let Some(tag) = ["<br>", "<br/>", "<br />"].into_iter().find(|tag| {
                    rest.get(..tag.len())
                        .is_some_and(|s| s.eq_ignore_ascii_case(tag))
                })
            {
                out.push_str(&rest[..tag.len()]);
                rest = &rest[tag.len()..];
                prefix = true;
                continue;
            }
            if inside && prefix {
                let n = rest.bytes().take_while(u8::is_ascii_digit).count();
                if n > 0 && (rest[n..].starts_with(". ") || rest[n..].starts_with(") ")) {
                    out.push_str(&rest[..n + 1]);
                    out.push('\u{a0}');
                    rest = &rest[n + 2..];
                    prefix = false;
                    continue;
                }
                if matches!(ch, '-' | '+' | '*') && rest[1..].starts_with(' ') {
                    out.push_str("•\u{a0}");
                    rest = &rest[2..];
                    prefix = false;
                    continue;
                }
                if ch == '#' && rest[1..].starts_with(' ') {
                    out.push_str("&#35;\u{a0}");
                    rest = &rest[2..];
                    prefix = false;
                    continue;
                }
                if ch == '>' && rest[1..].starts_with(' ') {
                    out.push_str("&gt;\u{a0}");
                    rest = &rest[2..];
                    prefix = false;
                    continue;
                }
            }
            if let Some(q) = in_quote {
                if ch == q {
                    in_quote = None;
                    prefix = false;
                } else if !ch.is_whitespace() {
                    prefix = false;
                }
            } else {
                match ch {
                    '"' if depth > 0 => {
                        in_quote = Some('"');
                        prefix = true;
                    }
                    '[' | '(' | '{' => {
                        depth += 1;
                        prefix = true
                    }
                    ']' | ')' | '}' => {
                        depth = depth.saturating_sub(1);
                        prefix = false
                    }
                    _ if !ch.is_whitespace() => prefix = false,
                    _ => {}
                }
            }
            out.push(ch);
            rest = &rest[ch.len_utf8()..];
        }
        let trimmed_len = content_start + out[content_start..].trim_end().len();
        if trimmed_len == content_start {
            out.truncate(line_start);
        } else {
            out.truncate(trimmed_len);
        }
    }
    out
}

pub(crate) struct Context<'a> {
    pub config: &'a VaultConfig,
    pub links: Vec<NoteLink>,
    pub math: Vec<String>,
    pub tags: Vec<String>,
}
impl<'a> Context<'a> {
    fn new(config: &'a VaultConfig) -> Self {
        Self {
            config,
            links: vec![],
            math: vec![],
            tags: vec![],
        }
    }
    fn wiki(&mut self, text: &str, embed: bool, style: InlineStyle) -> InlineSpan {
        let link = parse_link(text, embed, self.config);
        let label = link.display_alias.clone().unwrap_or_else(|| {
            let (dest, fragment) = text.trim().split_once('#').unwrap_or((text.trim(), ""));
            if dest.contains('/') || link.target_path != dest {
                let base = resolver::stem(&link.target_path);
                if fragment.is_empty() {
                    base.to_owned()
                } else if base.is_empty() {
                    fragment.into()
                } else {
                    format!("{base}#{fragment}")
                }
            } else {
                nfc(text.trim().trim_start_matches('#'))
            }
        });
        let link_index = self.links.len() as u32;
        self.links.push(link);
        InlineSpan::Wikilink {
            link_index,
            label,
            style,
        }
    }

    fn blocks(&mut self, md: &str, depth: u8) -> Vec<NoteBlock> {
        let (source, tokens) = tokens::tokenize(md);
        let options = Options::ENABLE_TABLES
            | Options::ENABLE_TASKLISTS
            | Options::ENABLE_STRIKETHROUGH
            | Options::ENABLE_FOOTNOTES;
        let mut builder = events::Builder::default();
        for event in Parser::new_ext(&source, options) {
            builder.event(self, event, &tokens, depth);
        }
        builder.finish(self)
    }

    fn fence(&mut self, info: &str, raw: String, depth: u8) -> NoteBlock {
        let kind = info
            .split_whitespace()
            .next()
            .unwrap_or_default()
            .to_ascii_lowercase();
        let block_id = None;
        match kind.as_str() {
            "mermaid" => {
                let diagram_type = raw
                    .lines()
                    .map(str::trim)
                    .find(|l| !l.is_empty() && !l.starts_with("%%"))
                    .and_then(|l| l.split_whitespace().next())
                    .unwrap_or_default()
                    .trim_end_matches(';')
                    .into();
                NoteBlock::MermaidBlock {
                    diagram_type,
                    raw,
                    block_id,
                }
            }
            "quiz" | "puzzle" | "dataview" | "dataviewjs" => NoteBlock::CustomBlock {
                kind,
                raw,
                block_id,
            },
            "col" | "col-md" if depth < 24 => {
                let mut columns = Vec::new();
                if kind == "col" {
                    for block in Parser::new(&raw)
                        .into_offset_iter()
                        .filter_map(|(e, r)| match e {
                            pulldown_cmark::Event::Start(pulldown_cmark::Tag::CodeBlock(
                                pulldown_cmark::CodeBlockKind::Fenced(i),
                            )) if i.split_whitespace().next() == Some("col-md") => Some(r),
                            _ => None,
                        })
                    {
                        let part = &raw[block];
                        let inner = part.split_once('\n').map_or("", |(_, v)| v);
                        let body = inner
                            .trim_end()
                            .rsplit_once('\n')
                            .filter(|(_, last)| last.trim().trim_matches(['\x60', '~']).is_empty())
                            .map_or(inner, |(body, _)| body);
                        columns.push(self.column(body, depth));
                    }
                }
                if columns.is_empty() {
                    columns.push(self.column(&raw, depth))
                }
                NoteBlock::Columns { columns, block_id }
            }
            _ => NoteBlock::CodeBlock {
                language: info.into(),
                raw,
                block_id,
            },
        }
    }

    fn column(&mut self, body: &str, depth: u8) -> Column {
        let mut col = Column::default();
        let mut offset = 0;
        for line in body.split_inclusive('\n') {
            let text = line.trim();
            if text == "===" {
                offset += line.len();
                break;
            }
            if let Some(n) = text.strip_prefix("flexGrow=") {
                col.flex_grow = n.trim().parse::<f64>().ok().filter(|n| n.is_finite());
            } else if let Some(id) = text.strip_prefix("id=") {
                col.id = Some(id.trim().into())
            } else if !text.is_empty() {
                break;
            }
            offset += line.len();
        }
        for b in self.blocks(&body[offset..], depth + 1) {
            b.flatten(&mut col.items)
        }
        col
    }
}

pub(crate) fn heading_text(s: &str) -> String {
    let config = VaultConfig::default();
    let mut ctx = Context::new(&config);
    let blocks = ctx.blocks(&format!("# {s}"), 0);
    let mut text = String::new();
    for block in &blocks {
        block.write_plain(&mut text, &ctx.links)
    }
    text
}

pub(crate) fn parse(input: RawNoteInput, config: &VaultConfig) -> ParsedNote {
    use sha2::{Digest, Sha256};
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let vault_path = nfc(input.vault_path.trim_matches('/'));
    let slug = slugify_file_path(&vault_path, false);
    let digest = Sha256::digest(vault_path.as_bytes());
    let mut note_id = String::with_capacity(18);
    note_id.push_str("n-");
    for &b in &digest[..8] {
        note_id.push(HEX[(b >> 4) as usize] as char);
        note_id.push(HEX[(b & 0x0f) as usize] as char);
    }
    let mut note = ParsedNote {
        note_id,
        simple_slug: simplify_slug(&slug),
        slug,
        vault_path,
        ..Default::default()
    };
    let (mut fm, body) =
        frontmatter::parse_frontmatter(&input.markdown, &note.vault_path, &mut note.warnings);
    fm.is_concept |= note.vault_path.starts_with("Depo/Kavramlar/");
    let mut seen = std::collections::HashSet::new();
    fm.tags.retain(|t| seen.insert(tr_lower(t)));
    seen.clear();
    note.title = fm
        .title
        .clone()
        .unwrap_or_else(|| resolver::stem(&note.vault_path).to_owned());
    let mut ctx = Context::new(config);
    ctx.tags = fm.tags.clone();
    note.frontmatter = fm;
    note.blocks = ctx.blocks(body, 0);
    note.outgoing_links = ctx.links;
    note.math_blocks = ctx.math;
    ctx.tags.retain(|t| seen.insert(tr_lower(t)));
    ctx.tags.sort();
    note.tags = ctx.tags;
    note
}

#[derive(Default)]
struct Slugs(HashMap<String, u32>);
impl Slugs {
    fn unique(&mut self, base: String) -> String {
        if !self.0.contains_key(&base) {
            self.0.insert(base.clone(), 0);
            return base;
        }
        loop {
            let counter = self.0.entry(base.clone()).or_default();
            *counter += 1;
            let slug = format!("{base}-{counter}");
            if !self.0.contains_key(&slug) {
                self.0.insert(slug.clone(), 0);
                return slug;
            }
        }
    }
}
pub(crate) fn index_headings(note: &mut ParsedNote) {
    let (mut clean, mut legacy) = (Slugs::default(), Slugs::default());
    note.headings.clear();
    for (i, b) in note.blocks.iter().enumerate() {
        let mut push = |level: u8,
                        spans: &[InlineSpan],
                        column_index: Option<u32>,
                        item_index: Option<u32>| {
            let mut text = String::new();
            write_spans(spans, &mut text, &note.outgoing_links);
            let text = collapse_ws_nfc(&text);
            note.headings.push(HeadingEntry {
                level,
                text: text.clone(),
                slug: clean.unique(slug_heading(&text)),
                legacy_slug: legacy.unique(legacy_github_slug(&text)),
                block_index: i as u32,
                column_index,
                item_index,
            });
        };
        let mut nested = |items: &[CalloutItem], column| {
            for (j, item) in items.iter().enumerate() {
                if let CalloutItem::Heading { level, spans, .. } = item {
                    push(*level, spans, column, Some(j as u32))
                }
            }
        };
        match b {
            NoteBlock::Heading { level, spans, .. } => push(*level, spans, None, None),
            NoteBlock::Callout { items, .. }
            | NoteBlock::BlockQuote { items, .. }
            | NoteBlock::List { content: items, .. } => nested(items, None),
            NoteBlock::Columns { columns, .. } => {
                for (j, c) in columns.iter().enumerate() {
                    nested(&c.items, Some(j as u32))
                }
            }
            _ => {}
        }
    }
}

pub(crate) fn write_spans(spans: &[InlineSpan], out: &mut String, links: &[NoteLink]) {
    for span in spans {
        match span {
            InlineSpan::Text { text, .. } | InlineSpan::Code { text, .. } => out.push_str(text),
            InlineSpan::InlineMath { tex, .. } => out.push_str(tex),
            InlineSpan::Wikilink {
                link_index, label, ..
            } => {
                if links
                    .get(*link_index as usize)
                    .is_some_and(|l| l.status != LinkStatus::Forbidden)
                {
                    out.push_str(label)
                }
            }
            InlineSpan::ExternalLink { label, .. } => out.push_str(label),
            InlineSpan::Tag { tag, .. } => out.push_str(tag),
            InlineSpan::LineBreak { .. } => out.push('\n'),
            InlineSpan::RawInlineHtml { html } if html.starts_with("<br") => out.push(' '),
            _ => {}
        }
    }
}
fn items_plain(items: &[CalloutItem], out: &mut String, links: &[NoteLink]) {
    let mut i = 0;
    while i < items.len() {
        if let CalloutItem::List {
            items: entries,
            content_count,
            ..
        } = &items[i]
        {
            let child_end = (i + 1 + *content_count as usize).min(items.len());
            let children = &items[i + 1..child_end];
            let mut offset = 0;
            for entry in entries {
                write_spans(&entry.spans, out, links);
                out.push('\n');
                let take = entry.content_count as usize;
                let end = (offset + take).min(children.len());
                items_plain(&children[offset..end], out, links);
                offset = end;
            }
            if offset < children.len() {
                items_plain(&children[offset..], out, links);
            }
            i = child_end;
        } else {
            items[i].write_plain(out, links);
            i += 1;
        }
    }
}
macro_rules! plain {
 ($kind:ident,$($pat:pat=> $expr:expr),*; $out:ident,$links:ident)=>{
 impl $kind{
 pub(crate) fn write_plain(&self,$out:&mut String,$links:&[NoteLink]){
 let before=$out.len();
 match self{
 Self::Heading{spans,..}|Self::Paragraph{spans,..}|Self::FootnoteDef{spans,..}=>write_spans(spans,$out,$links),

 Self::Table{table,..}=>for row in &table.rows{for cell in &row.cells{write_spans(&cell.spans,$out,$links);$out.push(' ')}$out.push('\n')},
 Self::MathBlock{tex,..}=>$out.push_str(tex),
 Self::CodeBlock{raw,..}=>$out.push_str(raw),
 Self::Image{link_index,..}|Self::Video{link_index,..}|Self::Audio{link_index,..}|Self::Embed{link_index,..}=>{
 if let Some(l)=$links.get(*link_index as usize)&&l.status!=LinkStatus::Forbidden&&(l.width.is_none()||l.display_alias.is_some()){$out.push_str(l.display_alias.as_ref().unwrap_or(&l.target_path))}
 }
 Self::RawHtml{html,..}=>{
 let mut tag=false;
 for c in html.chars(){match c{'<'=>tag=true,'>'=>tag=false,_ if !tag=>$out.push(c),_=>{}}}
 }
 $($pat=>$expr,)*
 _=>{}
 }
 if $out.len()>before&&!$out.ends_with('\n'){$out.push('\n')}
 }
 }
 }
}
plain!(NoteBlock,Self::List{items,content,..}=>{
 let mut content=content.iter();
 for item in items{
 write_spans(&item.spans,out,links);out.push('\n');
 for child in content.by_ref().take(item.content_count as usize){child.write_plain(out,links)}
 }
},Self::BlockQuote{items,..}=>items_plain(items,out,links),
Self::Callout{title,items,..}=>{write_spans(title,out,links);out.push('\n');items_plain(items,out,links)},
Self::Columns{columns,..}=>for c in columns{items_plain(&c.items,out,links)};out,links);
plain!(CalloutItem,Self::List{items,..}=>for item in items{write_spans(&item.spans,out,links);out.push('\n')},Self::Callout{title,..}=>write_spans(title,out,links);out,links);

struct BlockLinks<'a> {
    links: &'a mut [NoteLink],
    block_index: u32,
}
impl BlockLinks<'_> {
    fn visit(&mut self, index: u32) -> bool {
        if let Some(l) = self.links.get_mut(index as usize) {
            l.block_index = self.block_index;
            return l.status == LinkStatus::Forbidden;
        }
        false
    }
    fn spans(&mut self, spans: &mut [InlineSpan]) {
        for span in spans {
            if let InlineSpan::Wikilink {
                link_index, label, ..
            } = span
                && self.visit(*link_index)
            {
                label.clear()
            }
        }
    }
}

macro_rules! visit_content {
    ($block:expr, $refs:expr) => {
        match $block {
            Self::Heading { spans, .. }
            | Self::Paragraph { spans, .. }
            | Self::FootnoteDef { spans, .. }
            | Self::Callout { title: spans, .. } => $refs.spans(spans),
            Self::List { items, .. } => {
                for item in items {
                    $refs.spans(&mut item.spans)
                }
            }
            Self::Table { table, .. } => {
                for row in &mut table.rows {
                    for cell in &mut row.cells {
                        $refs.spans(&mut cell.spans)
                    }
                }
            }
            Self::Embed { link_index, .. }
            | Self::Image { link_index, .. }
            | Self::Video { link_index, .. }
            | Self::Audio { link_index, .. } => {
                $refs.visit(*link_index);
            }
            _ => {}
        }
    };
}
impl CalloutItem {
    fn visit(&mut self, refs: &mut BlockLinks) {
        visit_content!(self, refs)
    }
}
impl NoteBlock {
    pub(crate) fn bind_links(&mut self, links: &mut [NoteLink], block_index: u32) {
        let mut refs = BlockLinks { links, block_index };
        visit_content!(&mut *self, refs);
        match self {
            Self::List { content: items, .. }
            | Self::BlockQuote { items, .. }
            | Self::Callout { items, .. } => {
                for item in items {
                    item.visit(&mut refs)
                }
            }
            Self::Columns { columns, .. } => {
                for c in columns {
                    for item in &mut c.items {
                        item.visit(&mut refs)
                    }
                }
            }
            _ => {}
        }
    }
}
