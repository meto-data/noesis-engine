#![forbid(unsafe_code)]

use super::*;
use pulldown_cmark::{CodeBlockKind, Event, Tag, TagEnd};
use std::mem::take;

#[derive(Default)]
struct ListFrame {
    ordered_start: Option<u64>,
    items: Vec<ListItem>,
    content: Vec<CalloutItem>,
    start: usize,
}
#[derive(Default)]
pub(super) struct Builder {
    blocks: Vec<NoteBlock>,
    spans: Vec<InlineSpan>,
    style: InlineStyle,
    code: Option<(String, String)>,
    html: String,
    quotes: Vec<usize>,
    lists: Vec<ListFrame>,
    styles: Vec<InlineStyle>,
    table: TableData,
    footnote: Option<String>,
    link: Option<(String, bool, usize)>,
}

fn block_id(s: &str) -> Option<&str> {
    let (prefix, id) = s.trim_end().rsplit_once('^')?;
    ((!id.is_empty())
        && (prefix.is_empty() || prefix.ends_with(char::is_whitespace))
        && id
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'_' | b'-')))
    .then_some(id)
}
fn expand_alias_emphasis(link_index: u32, label: &str, base: &InlineStyle) -> Vec<InlineSpan> {
    let mut out = Vec::new();
    let mut buf = String::new();
    let mut style = base.clone();
    let bytes = label.as_bytes();
    let mut i = 0;
    let flush = |out: &mut Vec<InlineSpan>, buf: &mut String, st: &InlineStyle| {
        if !buf.is_empty() {
            out.push(InlineSpan::Wikilink {
                link_index,
                label: std::mem::take(buf),
                style: st.clone(),
            });
        }
    };
    while i < bytes.len() {
        if bytes[i] == b'\\' && i + 1 < bytes.len() && matches!(bytes[i + 1], b'*' | b'`' | b'\\') {
            buf.push(bytes[i + 1] as char);
            i += 2;
            continue;
        }
        if bytes[i] == b'`'
            && let Some(end) = label[i + 1..].find('`')
            && end > 0
        {
            flush(&mut out, &mut buf, &style);
            let mut code_st = style.clone();
            code_st.code = true;
            out.push(InlineSpan::Wikilink {
                link_index,
                label: label[i + 1..i + 1 + end].to_owned(),
                style: code_st,
            });
            i += end + 2;
            continue;
        }
        if label[i..].starts_with("***") {
            let rest = &label[i + 3..];
            if style.bold && style.italic || rest.contains("***") {
                flush(&mut out, &mut buf, &style);
                style.bold = !style.bold;
                style.italic = !style.italic;
                i += 3;
                continue;
            }
        }
        if label[i..].starts_with("**") {
            let rest = &label[i + 2..];
            if style.bold || rest.contains("**") {
                flush(&mut out, &mut buf, &style);
                style.bold = !style.bold;
                i += 2;
                continue;
            }
        }
        if bytes[i] == b'*' {
            let rest = &label[i + 1..];
            let can_open = rest
                .chars()
                .next()
                .is_some_and(|ch| !ch.is_whitespace() && ch != '*');
            let can_close = style.italic && !buf.ends_with(char::is_whitespace);
            if can_close || (can_open && has_closing_single_star(rest)) {
                flush(&mut out, &mut buf, &style);
                style.italic = !style.italic;
                i += 1;
                continue;
            }
        }
        let ch = label[i..].chars().next().unwrap_or_default();
        buf.push(ch);
        i += ch.len_utf8();
    }
    flush(&mut out, &mut buf, &style);
    if out.is_empty() {
        out.push(InlineSpan::Wikilink {
            link_index,
            label: label.to_owned(),
            style: base.clone(),
        });
    }
    out
}

fn has_closing_single_star(s: &str) -> bool {
    let b = s.as_bytes();
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'\\' {
            i += 2;
            continue;
        }
        if b[i] == b'*' {
            if b.get(i + 1) == Some(&b'*') {
                i += 2;
                continue;
            }
            if i > 0 && !s[..i].ends_with(char::is_whitespace) {
                return true;
            }
        }
        i += 1;
    }
    false
}

fn strip_id(spans: &mut Vec<InlineSpan>) -> Option<String> {
    let InlineSpan::Text { text, .. } = spans.last_mut()? else {
        return None;
    };
    let id = block_id(text)?.to_owned();
    text.truncate(text.trim_end().len() - id.len() - 1);
    text.truncate(text.trim_end().len());
    if text.is_empty() {
        spans.pop();
    }
    if matches!(spans.last(), Some(InlineSpan::LineBreak { .. })) {
        spans.pop();
    }
    Some(id)
}

fn quote(mut blocks: Vec<NoteBlock>, depth: u8) -> NoteBlock {
    let mut callout = None;
    if let Some(NoteBlock::Paragraph { spans, .. }) = blocks.first_mut()
        && let Some(InlineSpan::Text { text, .. }) = spans.first_mut()
        && let Some((kind, rest)) = text.strip_prefix("[!").and_then(|s| s.split_once(']'))
    {
        let fold = match rest.chars().next() {
            Some('+') => CalloutFold::Expanded,
            Some('-') => CalloutFold::Collapsed,
            _ => CalloutFold::None,
        };
        let (name, metadata) = kind
            .trim()
            .split_once(|c: char| c.is_whitespace() || c == '|')
            .unwrap_or((kind.trim(), ""));
        let metadata = nfc(metadata.trim());
        let kind = tr_ascii_case(name);
        let default_title = kind
            .chars()
            .next()
            .map(|ch| {
                let first = if !kind.is_ascii() && ch == 'i' {
                    "İ".to_owned()
                } else if !kind.is_ascii() && ch == 'ı' {
                    "I".to_owned()
                } else {
                    ch.to_uppercase().to_string()
                };
                format!("{first}{}", &kind[ch.len_utf8()..])
            })
            .unwrap_or_default();
        *text = rest.trim_start_matches(['+', '-']).trim_start().into();
        if text.is_empty() {
            spans.remove(0);
        }
        let mut title = take(spans);
        if let Some(end) = title
            .iter()
            .position(|s| matches!(s, InlineSpan::LineBreak { .. }))
        {
            *spans = title.split_off(end + 1);
            title.pop();
        }
        if title.is_empty() {
            title.push(InlineSpan::Text {
                text: default_title,
                style: InlineStyle::default(),
            })
        }
        callout = Some((kind, metadata, fold, title));
        if spans.is_empty() {
            blocks.remove(0);
        }
    }
    let mut items = vec![];
    for block in blocks {
        block.flatten(&mut items)
    }
    if let Some((callout_type, metadata, fold, title)) = callout {
        NoteBlock::Callout {
            callout_type,
            metadata,
            fold,
            title,
            depth,
            items,
            block_id: None,
        }
    } else {
        NoteBlock::BlockQuote {
            depth,
            items,
            block_id: None,
        }
    }
}
fn tr_ascii_case(s: &str) -> String {
    if s.is_ascii() {
        s.to_ascii_lowercase()
    } else {
        tr_lower(s)
    }
}

impl Builder {
    fn text(&mut self, s: &str) {
        if s.is_empty() {
            return;
        }
        let can_merge = self
            .link
            .as_ref()
            .is_none_or(|(_, _, start)| self.spans.len() > *start);
        if can_merge
            && let Some(InlineSpan::Text { text, style }) = self.spans.last_mut()
            && *style == self.style
        {
            text.push_str(s)
        } else {
            self.spans.push(InlineSpan::Text {
                text: s.into(),
                style: self.style.clone(),
            })
        }
    }
    fn tags(&mut self, ctx: &mut Context, s: &str) {
        if !s.contains('#') || self.link.is_some() {
            self.text(s);
            return;
        }
        let mut pos = 0;
        for (i, _) in s.match_indices('#') {
            if i > 0 && !s[..i].ends_with(char::is_whitespace) {
                continue;
            }
            if i == 0
                && !matches!(self.spans.last(), None | Some(InlineSpan::LineBreak { .. }))
                && !matches!(self.spans.last(),Some(InlineSpan::Text{text,..}) if text.ends_with(char::is_whitespace))
            {
                continue;
            }
            let tail = &s[i + 1..];
            let end = tail
                .find(|c: char| {
                    !c.is_alphanumeric()
                        && !matches!(c, '/' | '_' | '-')
                        && !unicode_normalization::char::is_combining_mark(c)
                })
                .unwrap_or(tail.len());
            let raw = tail[..end].trim_end_matches('/');
            if !raw.chars().any(char::is_alphabetic)
                || (matches!(raw.len(), 3 | 4 | 6 | 8)
                    && raw.bytes().all(|c| c.is_ascii_hexdigit()))
            {
                continue;
            }
            self.text(&s[pos..i]);
            pos = i + 1 + raw.len();
            let tag = nfc(raw);
            ctx.tags.push(tag.clone());
            self.spans.push(InlineSpan::Tag {
                tag,
                style: self.style.clone(),
            });
        }
        self.text(&s[pos..]);
    }
    fn inline(&mut self, ctx: &mut Context, mut s: &str, tokens: &[Token], cell: bool) {
        while let Some((before, rest)) = s.split_once(MARK) {
            self.tags(ctx, before);
            let Some((index, tail)) = rest.split_once(END) else {
                self.text(rest);
                return;
            };
            s = tail;
            let Some(token) = index.parse::<usize>().ok().and_then(|i| tokens.get(i)) else {
                continue;
            };
            match token {
                Token::Highlight => self.style.highlight = !self.style.highlight,
                Token::Literal(t) => self.text(t),
                Token::Wiki(t, embed) => {
                    let span = ctx.wiki(t, *embed, self.style.clone());
                    if !*embed
                        && let InlineSpan::Wikilink {
                            link_index,
                            label,
                            style,
                        } = &span
                        && (label.contains('*') || label.contains('`'))
                    {
                        self.spans
                            .extend(expand_alias_emphasis(*link_index, label, style));
                    } else {
                        self.spans.push(span);
                    }
                }
                Token::Math(t, display) => {
                    let tex = if !self.quotes.is_empty() && t.contains('\n') {
                        t.split('\n')
                            .enumerate()
                            .map(|(i, mut line)| {
                                if i != 0 {
                                    for _ in &self.quotes {
                                        if let Some(rest) = line.trim_start().strip_prefix('>') {
                                            line = rest.strip_prefix(' ').unwrap_or(rest)
                                        } else {
                                            break;
                                        }
                                    }
                                }
                                line
                            })
                            .collect::<Vec<_>>()
                            .join("\n")
                            .trim()
                            .into()
                    } else {
                        t.trim().to_owned()
                    };
                    ctx.math.push(tex.clone());
                    if *display && !cell {
                        self.flush(ctx);
                        self.blocks.push(NoteBlock::MathBlock {
                            tex,
                            block_id: None,
                        });
                    } else {
                        self.spans.push(InlineSpan::InlineMath {
                            tex,
                            style: self.style.clone(),
                        })
                    }
                }
            }
        }
        self.tags(ctx, s);
    }
    fn flush(&mut self, ctx: &Context) {
        if self.spans.is_empty() {
            return;
        }
        if self.footnote.is_some() {
            return;
        }
        let mut spans = take(&mut self.spans);
        if spans.iter().any(|s|matches!(s,InlineSpan::LineBreak{..}))&&spans.iter().any(|s|matches!(s,InlineSpan::Wikilink{link_index,..} if ctx.links.get(*link_index as usize).is_some_and(|l|l.is_embed))){
 let mut line=vec![];
 for span in spans{
 if matches!(span,InlineSpan::LineBreak{..}){
 self.spans=line;
 self.flush(ctx);
 line=vec![];
 }else{line.push(span)}
 }
 self.spans=line;
 self.flush(ctx);
 return
 }
        while matches!(spans.first(), Some(InlineSpan::LineBreak { .. })) {
            spans.remove(0);
        }
        while matches!(spans.last(), Some(InlineSpan::LineBreak { .. })) {
            spans.pop();
        }
        let block_id = strip_id(&mut spans);
        if spans.is_empty() {
            if block_id.is_some()
                && let Some(last) = self.blocks.last_mut()
            {
                *last.id_mut() = block_id;
            }
            return;
        }
        if let [InlineSpan::Wikilink { link_index, .. }] = spans.as_slice()
            && let Some(l) = ctx.links.get(*link_index as usize)
            && l.is_embed
        {
            let link_index = *link_index;
            self.blocks.push(
                match l
                    .target_path
                    .rsplit('.')
                    .next()
                    .unwrap_or_default()
                    .to_ascii_lowercase()
                    .as_str()
                {
                    "png" | "jpg" | "jpeg" | "gif" | "webp" | "svg" | "avif" | "bmp" => {
                        NoteBlock::Image {
                            link_index,
                            block_id,
                        }
                    }
                    "mp4" | "mov" | "webm" | "mkv" => NoteBlock::Video {
                        link_index,
                        block_id,
                    },
                    "mp3" | "wav" | "ogg" | "m4a" | "flac" => NoteBlock::Audio {
                        link_index,
                        block_id,
                    },
                    _ => NoteBlock::Embed {
                        link_index,
                        block_id,
                    },
                },
            );
            return;
        }
        self.blocks.push(NoteBlock::Paragraph { spans, block_id })
    }

    fn end_link(&mut self, ctx: &mut Context) {
        let Some((url, is_image, start)) = self.link.take() else {
            return;
        };
        let mut parts = self.spans.split_off(start.min(self.spans.len()));
        let external = url.split_once(':').is_some_and(|(scheme, _)| {
            scheme.starts_with(|c: char| c.is_ascii_alphabetic())
                && scheme
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '.' | '+'))
        }) || url.starts_with("/\u{2f}");
        let mut label = String::new();
        write_spans(&parts, &mut label, &ctx.links);
        let index = if external {
            None
        } else {
            let i = ctx.links.len() as u32;
            ctx.links
                .push(parse_link(&format!("{url}|{label}"), is_image, ctx.config));
            Some(i)
        };
        let mut run = |label: String, style: InlineStyle| {
            self.spans.push(if let Some(link_index) = index {
                InlineSpan::Wikilink {
                    link_index,
                    label,
                    style,
                }
            } else {
                InlineSpan::ExternalLink {
                    url: url.clone(),
                    is_image,
                    label,
                    style,
                }
            })
        };
        if parts.is_empty() || is_image {
            let fallback = if !is_image && label.is_empty() {
                url.clone()
            } else {
                label
            };
            run(fallback, self.style.clone());
            return;
        }
        if parts.len() == 1 {
            let part = parts.pop().unwrap();
            let style = match part {
                InlineSpan::Text { style, .. } => style,
                InlineSpan::Code { style, .. } => InlineStyle {
                    code: true,
                    ..style
                },
                InlineSpan::InlineMath { style, .. } => InlineStyle {
                    math: true,
                    ..style
                },
                _ => self.style.clone(),
            };
            run(label, style);
            return;
        }
        for part in parts {
            let style = match &part {
                InlineSpan::Text { style, .. } => style.clone(),
                InlineSpan::Code { style, .. } => InlineStyle {
                    code: true,
                    ..style.clone()
                },
                InlineSpan::InlineMath { style, .. } => InlineStyle {
                    math: true,
                    ..style.clone()
                },
                _ => self.style.clone(),
            };
            let mut label = String::new();
            write_spans(&[part], &mut label, &ctx.links);
            run(label, style);
        }
    }
    pub(super) fn event(&mut self, ctx: &mut Context, e: Event, tokens: &[Token], depth: u8) {
        let block_id = None;
        match e {
            Event::Text(t) => {
                if let Some((_, s)) = &mut self.code {
                    tokens::restore_into(&t, tokens, s)
                } else {
                    self.inline(ctx, &t, tokens, !self.table.rows.is_empty())
                }
            }
            Event::Code(t) => self.spans.push(InlineSpan::Code {
                text: t.into_string(),
                style: self.style.clone(),
            }),
            Event::SoftBreak | Event::HardBreak => self.spans.push(InlineSpan::LineBreak {
                hard: matches!(e, Event::HardBreak),
            }),
            Event::InlineHtml(t) => self.spans.push(InlineSpan::RawInlineHtml {
                html: t.into_string(),
            }),
            Event::Html(t) => tokens::restore_into(&t, tokens, &mut self.html),
            Event::Rule => {
                self.flush(ctx);
                self.blocks.push(NoteBlock::ThematicBreak { block_id })
            }
            Event::FootnoteReference(label) => self.spans.push(InlineSpan::FootnoteRef {
                label: label.into_string(),
            }),
            Event::TaskListMarker(v) => {
                if let Some(item) = self
                    .lists
                    .last_mut()
                    .and_then(|frame| frame.items.last_mut())
                {
                    item.checked = Some(v)
                }
            }
            Event::Start(tag) => match tag {
                Tag::Strong | Tag::Emphasis | Tag::Strikethrough => {
                    self.styles.push(self.style.clone());
                    match tag {
                        Tag::Strong => self.style.bold = true,
                        Tag::Emphasis => self.style.italic = true,
                        _ => self.style.strikethrough = true,
                    }
                }
                Tag::Link { dest_url, .. } => {
                    self.link = Some((dest_url.into_string(), false, self.spans.len()))
                }
                Tag::Image { dest_url, .. } => {
                    self.link = Some((dest_url.into_string(), true, self.spans.len()))
                }
                Tag::BlockQuote(_) => {
                    self.flush(ctx);
                    self.quotes.push(self.blocks.len())
                }
                Tag::CodeBlock(kind) => {
                    self.flush(ctx);
                    self.code = Some((
                        match kind {
                            CodeBlockKind::Fenced(info) => info.into_string(),
                            _ => String::new(),
                        },
                        String::new(),
                    ))
                }
                Tag::FootnoteDefinition(label) => self.footnote = Some(label.into_string()),
                Tag::List(n) => {
                    self.flush(ctx);
                    self.lists.push(ListFrame {
                        ordered_start: n,
                        ..Default::default()
                    })
                }
                Tag::Item => {
                    let depth = self.lists.len().min(255) as u8;
                    if let Some(frame) = self.lists.last_mut() {
                        frame.start = self.blocks.len();
                        frame.items.push(ListItem {
                            depth,
                            ordered_start: frame.ordered_start,
                            ..Default::default()
                        });
                    }
                }
                Tag::Heading { .. } => self.flush(ctx),
                Tag::Table(a) => {
                    self.flush(ctx);
                    self.table.alignments = a
                        .into_iter()
                        .map(|v| {
                            match v {
                                pulldown_cmark::Alignment::None => "none",
                                pulldown_cmark::Alignment::Left => "left",
                                pulldown_cmark::Alignment::Center => "center",
                                pulldown_cmark::Alignment::Right => "right",
                            }
                            .to_owned()
                        })
                        .collect()
                }
                Tag::TableHead | Tag::TableRow => self.table.rows.push(TableRow {
                    is_header: matches!(tag, Tag::TableHead),
                    ..Default::default()
                }),
                _ => {}
            },
            Event::End(tag) => match tag {
                TagEnd::Strong | TagEnd::Emphasis | TagEnd::Strikethrough => {
                    if let Some(mut style) = self.styles.pop() {
                        style.highlight = self.style.highlight;
                        self.style = style;
                    }
                }
                TagEnd::Link | TagEnd::Image => self.end_link(ctx),
                TagEnd::Item => {
                    self.flush(ctx);
                    if let Some(frame) = self.lists.last_mut()
                        && let Some(item) = frame.items.last_mut()
                    {
                        let mut blocks = self.blocks.drain(frame.start..).peekable();
                        if matches!(blocks.peek(), Some(NoteBlock::Paragraph { .. }))
                            && let Some(NoteBlock::Paragraph { spans, block_id }) = blocks.next()
                        {
                            item.spans = spans;
                            item.block_id = block_id;
                        }
                        let before = frame.content.len();
                        for b in blocks {
                            b.flatten(&mut frame.content)
                        }
                        item.content_count = (frame.content.len() - before) as u32;
                    }
                    self.style.highlight = false;
                }
                TagEnd::Paragraph if self.footnote.is_some() => {
                    self.spans.push(InlineSpan::LineBreak { hard: true });
                }
                TagEnd::Paragraph => {
                    self.flush(ctx);
                    self.style.highlight = false
                }
                TagEnd::Heading(level) => {
                    if !self.spans.is_empty() {
                        let block_id = strip_id(&mut self.spans);
                        self.blocks.push(NoteBlock::Heading {
                            level: level as u8,
                            spans: take(&mut self.spans),
                            block_id,
                        })
                    }
                }
                TagEnd::BlockQuote(_) => {
                    self.flush(ctx);
                    if let Some(start) = self.quotes.pop() {
                        let blocks = self.blocks.split_off(start);
                        self.blocks
                            .push(quote(blocks, (self.quotes.len() + 1).min(255) as u8))
                    }
                }
                TagEnd::List(_) => {
                    if let Some(frame) = self.lists.pop() {
                        self.blocks.push(NoteBlock::List {
                            items: frame.items,
                            content: frame.content,
                            block_id,
                        });
                    }
                }
                TagEnd::CodeBlock => {
                    if let Some((info, raw)) = self.code.take() {
                        self.blocks.push(ctx.fence(&info, raw, depth))
                    }
                }
                TagEnd::HtmlBlock => self.blocks.push(NoteBlock::RawHtml {
                    html: take(&mut self.html),
                    block_id,
                }),
                TagEnd::TableCell => {
                    if let Some(row) = self.table.rows.last_mut() {
                        row.cells.push(TableCell {
                            spans: take(&mut self.spans),
                        })
                    }
                }
                TagEnd::Table => self.blocks.push(NoteBlock::Table {
                    table: take(&mut self.table),
                    block_id,
                }),
                TagEnd::FootnoteDefinition => {
                    if matches!(
                        self.spans.last(),
                        Some(InlineSpan::LineBreak { hard: true })
                    ) {
                        self.spans.pop();
                    }
                    self.blocks.push(NoteBlock::FootnoteDef {
                        label: self.footnote.take().unwrap_or_default(),
                        spans: take(&mut self.spans),
                        block_id,
                    })
                }
                _ => {}
            },
            _ => {}
        }
    }
    pub(super) fn finish(mut self, ctx: &Context) -> Vec<NoteBlock> {
        self.flush(ctx);
        self.blocks
    }
}
