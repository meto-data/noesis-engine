#![forbid(unsafe_code)]

use crate::turkish::{collapse_ws_nfc, tr_lower_and_ascii};
use crate::*;
use std::borrow::Cow;
use std::collections::HashMap;

pub(crate) fn parent(s: &str) -> &str {
    s.rsplit_once('/').map_or("", |(p, _)| p)
}
fn basename(s: &str) -> &str {
    s.rsplit('/').next().unwrap_or(s)
}
fn without_ext(s: &str) -> &str {
    s.strip_suffix(".md")
        .or_else(|| s.strip_suffix(".html"))
        .unwrap_or(s)
}
pub(crate) fn stem(s: &str) -> &str {
    without_ext(basename(s))
}

fn decode(s: &str) -> String {
    if !s.contains('%') {
        return nfc(s);
    }
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(s.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%'
            && let Some(hex) = s.get(i + 1..i + 3)
            && hex.bytes().all(|b| b.is_ascii_hexdigit())
            && let Ok(code) = u8::from_str_radix(hex, 16)
        {
            let prev_is_pct_context = i == 0
                || matches!(bytes[i - 1], b'(' | b'[' | b' ' | b'\t' | b'-' | b'+')
                || (i > 0 && bytes[i - 1].is_ascii_digit());
            if code >= 0x80 {
                let mut seq = vec![code];
                let mut j = i + 3;
                while j + 2 < bytes.len()
                    && bytes[j] == b'%'
                    && let Some(h) = s.get(j + 1..j + 3)
                    && h.bytes().all(|b| b.is_ascii_hexdigit())
                    && let Ok(c) = u8::from_str_radix(h, 16)
                    && c >= 0x80
                {
                    seq.push(c);
                    j += 3;
                }
                if std::str::from_utf8(&seq).is_ok() {
                    out.extend_from_slice(&seq);
                    i = j;
                    continue;
                }
                out.extend_from_slice(&bytes[i..i + 3]);
                i += 3;
                continue;
            }
            if code == b' ' && !prev_is_pct_context {
                out.push(b' ');
                i += 3;
                continue;
            }
            out.extend_from_slice(&bytes[i..i + 3]);
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1
        }
    }
    nfc(std::str::from_utf8(&out).unwrap_or(s))
}

pub fn parse_link(raw_inner: &str, is_embed: bool, config: &VaultConfig) -> NoteLink {
    let unescaped = if raw_inner.contains("\\|") {
        Cow::Owned(raw_inner.replace("\\|", "|"))
    } else {
        Cow::Borrowed(raw_inner)
    };
    let (dest, mut alias) = unescaped
        .split_once('|')
        .map_or((unescaped.as_ref(), None), |(d, a)| (d, Some(a.trim())));
    let mut width = None;
    let mut height = None;
    if is_embed && let Some(label) = alias {
        let (alt, size) = label
            .rsplit_once('|')
            .map_or((None, label), |(a, b)| (Some(a.trim()), b.trim()));
        let (w, h) = size
            .split_once(['x', 'X'])
            .map_or((size, None), |(w, h)| (w, Some(h)));
        if let Ok(n) = w.parse::<u32>()
            && n > 0
            && h.is_none_or(|v| v.parse::<u32>().is_ok_and(|k| k > 0))
        {
            width = Some(n);
            height = h.and_then(|v| v.parse().ok());
            alias = alt;
        }
    }
    let alias = alias.filter(|s| !s.is_empty()).map(nfc);
    let decoded = decode(dest.trim());
    let (target, anchor) = decoded.split_once('#').unwrap_or((&decoded, ""));
    let mut path = target.trim().trim_start_matches('/');
    for pre in &config.strip_link_prefixes {
        if path
            .get(..pre.len())
            .is_some_and(|s| s.eq_ignore_ascii_case(pre))
        {
            path = &path[pre.len()..];
            break;
        }
    }
    let anchor = anchor.trim();
    let fragment = if anchor.is_empty() {
        LinkFragment::None
    } else {
        let ext = path.rsplit_once('.').map_or("", |(_, e)| e);
        if ext.eq_ignore_ascii_case("pdf") {
            LinkFragment::PdfFragment(anchor.into())
        } else if matches!(ext.len(), 3 | 4)
            && [
                "png", "svg", "jpg", "jpeg", "gif", "webp", "avif", "bmp", "mp4", "mp3",
            ]
            .iter()
            .any(|m| ext.eq_ignore_ascii_case(m))
        {
            LinkFragment::CssFragment(anchor.into())
        } else if let Some(id) = anchor.strip_prefix('^') {
            LinkFragment::BlockId(id.into())
        } else {
            LinkFragment::HeadingPath(
                anchor
                    .split('#')
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .map(String::from)
                    .collect(),
            )
        }
    };
    NoteLink {
        width,
        height,
        raw_inner: raw_inner.into(),
        target_path: path.into(),
        fragment,
        display_alias: alias,
        is_embed,
        ..Default::default()
    }
}

fn heading<'a>(entries: &'a [HeadingEntry], parts: &[String]) -> Option<&'a HeadingEntry> {
    let (part, rest) = parts.split_first()?;
    let mut clean = clean_heading_text(part);
    if clean.contains("**") {
        clean = collapse_ws_nfc(&clean.replace("**", ""));
    }
    let exact = tr_lower(&clean);
    let slug = slug_heading(&clean);
    let ascii = tr_ascii(&clean);
    let flat = tr_ascii(&slug);
    let mut best = None;
    let mut rank = 5;
    for (i, h) in entries.iter().enumerate() {
        let r = if tr_lower(&h.text) == exact {
            0
        } else if !slug.is_empty() && h.slug == slug {
            1
        } else if tr_ascii(&h.text) == ascii {
            2
        } else if !flat.is_empty() && tr_ascii(&h.slug) == flat {
            3
        } else {
            continue;
        };
        if r >= rank {
            continue;
        }
        let found = if rest.is_empty() {
            Some(h)
        } else {
            let tail = &entries[i + 1..];
            let end = tail
                .iter()
                .position(|other| {
                    other.level <= h.level
                        || (h.item_index.is_some()
                            && (other.block_index != h.block_index
                                || other.column_index != h.column_index))
                })
                .unwrap_or(tail.len());
            heading(&tail[..end], rest)
        };
        if found.is_some() {
            rank = r;
            best = found;
            if rank == 0 {
                break;
            }
        }
    }
    best
}

fn tagged(block: &NoteBlock, id: &str) -> bool {
    let items = |v: &[CalloutItem]| {
        v.iter().any(|b|b.block_id()==Some(id)||matches!(b,CalloutItem::List{items,..} if items.iter().any(|it|it.block_id.as_deref()==Some(id))))
    };
    block.block_id() == Some(id)
        || match block {
            NoteBlock::List {
                items: entries,
                content,
                ..
            } => entries.iter().any(|it| it.block_id.as_deref() == Some(id)) || items(content),
            NoteBlock::BlockQuote { items: v, .. } | NoteBlock::Callout { items: v, .. } => {
                items(v)
            }
            NoteBlock::Columns { columns, .. } => columns.iter().any(|c| items(&c.items)),
            _ => false,
        }
}

fn locate(note: &ParsedNote, f: &LinkFragment) -> Option<(usize, usize, Option<String>)> {
    match f {
        LinkFragment::None => Some((0, note.blocks.len(), None)),
        LinkFragment::HeadingPath(parts) => {
            let h = heading(&note.headings, parts)?;
            let start = h.block_index as usize;
            if h.item_index.is_some() {
                return Some((start, start + 1, Some(h.slug.clone())));
            }
            let tail = note.blocks.get(start + 1..)?;
            let stop = tail
                .iter()
                .position(|b| matches!(b,NoteBlock::Heading{level,..} if *level<=h.level))
                .map_or(note.blocks.len(), |n| start + 1 + n);
            Some((start, stop, Some(h.slug.clone())))
        }
        LinkFragment::BlockId(id) => note
            .blocks
            .iter()
            .position(|b| tagged(b, id))
            .map(|i| (i, i + 1, None)),
        _ => None,
    }
}
fn child_span(item: &CalloutItem) -> usize {
    match item {
        CalloutItem::List { content_count, .. } => *content_count as usize,
        CalloutItem::BlockQuote { item_count, .. }
        | CalloutItem::Callout { item_count, .. }
        | CalloutItem::Column { item_count, .. } => *item_count as usize,
        _ => 0,
    }
}

fn scope_end(items: &[CalloutItem], target: usize) -> usize {
    let mut bound = items.len();
    for (idx, item) in items.iter().enumerate() {
        if idx >= target {
            break;
        }
        let span = child_span(item);
        if span > 0 {
            let end = (idx + 1 + span).min(items.len());
            if target < end && end < bound {
                bound = end;
            }
        }
    }
    bound
}

fn clamp_counts(slice: &mut [CalloutItem]) {
    let len = slice.len();
    for (i, item) in slice.iter_mut().enumerate() {
        let max_children = (len - 1 - i) as u32;
        match item {
            CalloutItem::List { content_count, .. } => {
                *content_count = (*content_count).min(max_children);
            }
            CalloutItem::BlockQuote { item_count, .. }
            | CalloutItem::Callout { item_count, .. }
            | CalloutItem::Column { item_count, .. } => {
                *item_count = (*item_count).min(max_children);
            }
            _ => {}
        }
    }
}

fn slice_callout_items(
    items: &[CalloutItem],
    idx: usize,
    limit: usize,
    h_level: u8,
) -> Option<Vec<CalloutItem>> {
    let tail = items.get(idx..limit)?;
    let stop = tail
        .iter()
        .skip(1)
        .position(|item| matches!(item, CalloutItem::Heading { level, .. } if *level <= h_level))
        .map_or(tail.len(), |n| n + 1);
    let mut sliced = tail[..stop].to_vec();
    clamp_counts(&mut sliced);
    Some(sliced)
}

pub fn extract_section(note: &ParsedNote, fragment: &LinkFragment) -> Option<SectionSlice> {
    let (start, end, heading_slug) = locate(note, fragment)?;
    let blocks = if let Some(slug) = &heading_slug
        && let Some(h) = note.headings.iter().find(|h| h.slug == *slug)
        && let Some(index) = h.item_index
    {
        let idx = index as usize;
        let block = note.blocks.get(start)?;
        let sliced_block = match block {
            NoteBlock::Columns { columns, block_id } => {
                let c = columns.get(h.column_index? as usize)?;
                let limit = scope_end(&c.items, idx);
                let items = slice_callout_items(&c.items, idx, limit, h.level)?;
                NoteBlock::Columns {
                    columns: vec![Column {
                        id: c.id.clone(),
                        flex_grow: c.flex_grow,
                        items,
                    }],
                    block_id: block_id.clone(),
                }
            }
            NoteBlock::Callout {
                callout_type,
                metadata,
                title,
                fold,
                depth,
                items,
                block_id,
            } => {
                let limit = scope_end(items, idx);
                let sliced = slice_callout_items(items, idx, limit, h.level)?;
                NoteBlock::Callout {
                    callout_type: callout_type.clone(),
                    metadata: metadata.clone(),
                    title: title.clone(),
                    fold: *fold,
                    depth: *depth,
                    items: sliced,
                    block_id: block_id.clone(),
                }
            }
            NoteBlock::BlockQuote {
                depth,
                items,
                block_id,
            } => {
                let limit = scope_end(items, idx);
                let sliced = slice_callout_items(items, idx, limit, h.level)?;
                NoteBlock::BlockQuote {
                    depth: *depth,
                    items: sliced,
                    block_id: block_id.clone(),
                }
            }
            NoteBlock::List {
                items,
                content,
                block_id,
            } => {
                let mut offset = 0usize;
                let mut owner = None;
                let mut owner_end = content.len();
                for item in items.iter() {
                    let next = (offset + item.content_count as usize).min(content.len());
                    if idx >= offset && idx < next {
                        owner = Some(item.clone());
                        owner_end = next;
                        break;
                    }
                    offset = next;
                }
                let limit = scope_end(content, idx).min(owner_end);
                let sliced = slice_callout_items(content, idx, limit, h.level)?;
                let mut kept = owner.unwrap_or(ListItem {
                    depth: 1,
                    ..Default::default()
                });
                kept.content_count = sliced.len() as u32;
                NoteBlock::List {
                    items: vec![kept],
                    content: sliced,
                    block_id: block_id.clone(),
                }
            }
            _ => return None,
        };
        vec![sliced_block]
    } else {
        note.blocks.get(start..end)?.to_vec()
    };
    let mut plain = String::new();
    for b in &blocks {
        b.write_plain(&mut plain, &note.outgoing_links)
    }
    Some(SectionSlice {
        note_id: note.note_id.clone(),
        slug: note.slug.clone(),
        title: note.title.clone(),
        heading_slug,
        block_id: if let LinkFragment::BlockId(id) = fragment {
            Some(id.clone())
        } else {
            None
        },
        start_block_index: start as u32,
        end_block_index: end as u32,
        blocks,
        plain_excerpt: plain.trim().into(),
    })
}

#[derive(Default)]
struct Keys {
    lower: HashMap<String, Vec<usize>>,
    ascii: HashMap<String, Vec<usize>>,
}
impl Keys {
    fn add(&mut self, s: &str, id: usize) {
        let (lo, asc) = tr_lower_and_ascii(s);
        for (map, k) in [(&mut self.lower, lo), (&mut self.ascii, asc)] {
            let v = map.entry(k).or_default();
            if v.last() != Some(&id) {
                v.push(id)
            }
        }
    }
    fn get_folded(&self, lo: &str, asc: &str) -> Option<&[usize]> {
        self.lower
            .get(lo)
            .or_else(|| self.ascii.get(asc))
            .map(Vec::as_slice)
    }
}
#[derive(Default)]
struct Catalog {
    paths: Keys,
    names: Keys,
    aliases: Keys,
    exact: HashMap<String, Vec<usize>>,
}
fn joined(dir: &str, path: &str) -> Option<String> {
    let mut segments = vec![];
    for s in dir.split('/').chain(path.split('/')) {
        match s {
            "" | "." => {}
            ".." => {
                segments.pop()?;
            }
            _ => segments.push(s),
        }
    }
    Some(segments.join("/"))
}
impl Catalog {
    fn is_empty(&self) -> bool {
        self.exact.is_empty() && self.aliases.lower.is_empty()
    }
    fn insert(&mut self, path: &str, id: usize) {
        self.exact.entry(path.into()).or_default().push(id);
        self.paths.add(path, id);
        self.names.add(basename(path), id);
    }
    fn lookup(&self, src: &str, path: &str) -> Option<&[usize]> {
        if path.contains('/') {
            let src_parent = parent(src);
            if !src_parent.is_empty()
                && let Some(p) = joined(src_parent, path)
            {
                if let Some(ids) = self.exact.get(&p).map(Vec::as_slice) {
                    return Some(ids);
                }
                let (plo, pasc) = tr_lower_and_ascii(&p);
                if let Some(ids) = self.paths.get_folded(&plo, &pasc) {
                    return Some(ids);
                }
            }
            if let Some(p) = joined("", path) {
                if let Some(ids) = self.exact.get(&p).map(Vec::as_slice) {
                    return Some(ids);
                }
                let (plo, pasc) = tr_lower_and_ascii(&p);
                if let Some(ids) = self.paths.get_folded(&plo, &pasc) {
                    return Some(ids);
                }
            }
            let (lo, asc) = tr_lower_and_ascii(path);
            return self.aliases.get_folded(&lo, &asc);
        }
        let (lo, asc) = tr_lower_and_ascii(path);
        self.names
            .get_folded(&lo, &asc)
            .or_else(|| self.aliases.get_folded(&lo, &asc))
    }
}

fn preference(src: &str, dest: &str, want: &str) -> (bool, std::cmp::Reverse<usize>, usize, bool) {
    let (a, b) = (parent(src), parent(dest));
    let common = a
        .split('/')
        .zip(b.split('/'))
        .take_while(|(x, y)| x == y && !x.is_empty())
        .count();
    let distance = a.split_terminator('/').count() + b.split_terminator('/').count() - 2 * common;
    (
        a != b,
        std::cmp::Reverse(common),
        distance,
        stem(dest) != stem(want),
    )
}

pub(crate) fn resolve(notes: &mut [ParsedNote], mut media: Vec<String>) {
    let mut public = Catalog::default();
    let mut drafts = Catalog::default();
    let mut assets = Catalog::default();
    for (i, n) in notes.iter().enumerate() {
        let index = if !n.frontmatter.published() {
            &mut drafts
        } else {
            &mut public
        };
        index.insert(without_ext(&n.vault_path), i);
        for a in n.frontmatter.aliases.iter().chain(&n.frontmatter.permalink) {
            index.aliases.add(a.trim_matches('/'), i)
        }
    }
    for path in &mut media {
        *path = nfc(path.trim_matches('/'))
    }
    media.sort();
    media.dedup();
    for (i, p) in media.iter().enumerate() {
        assets.insert(p, i)
    }
    let has_drafts = !drafts.is_empty();
    for n in notes.iter_mut() {
        if has_drafts {
            for l in &mut n.outgoing_links {
                let p = without_ext(&l.target_path);
                if !p.is_empty()
                    && drafts.lookup(&n.vault_path, p).is_some()
                    && public.lookup(&n.vault_path, p).is_none()
                {
                    *l = NoteLink {
                        status: LinkStatus::Forbidden,
                        block_index: l.block_index,
                        is_embed: l.is_embed,
                        ..Default::default()
                    }
                }
            }
        }
        for (i, block) in n.blocks.iter_mut().enumerate() {
            block.bind_links(&mut n.outgoing_links, i as u32);
        }
        crate::parser::index_headings(n);
    }
    for i in 0..notes.len() {
        let mut links = std::mem::take(&mut notes[i].outgoing_links);
        let mut warnings = vec![];
        let src = &notes[i].vault_path;
        for l in &mut links {
            if l.status == LinkStatus::Forbidden {
                continue;
            }
            let path = without_ext(&l.target_path);
            let ids = if path.is_empty() {
                Some(std::slice::from_ref(&i))
            } else {
                public.lookup(src, path)
            };
            let Some(ids) = ids else {
                if let Some(id) = assets.lookup(src, &l.target_path).and_then(|ids| {
                    ids.iter()
                        .min_by_key(|&&j| preference(src, &media[j], path))
                }) {
                    l.status = LinkStatus::MediaResolved;
                    l.target_slug = Some(slugify_file_path(&media[*id], false));
                } else {
                    warnings.push(BuildWarning::BrokenLink {
                        source_path: src.clone(),
                        raw_link: l.raw_inner.clone(),
                    });
                }
                continue;
            };
            if ids.len() == 1 {
                let chosen = &notes[ids[0]];
                let location = locate(chosen, &l.fragment);
                l.target_note_id = Some(chosen.note_id.clone());
                l.target_slug = Some(chosen.slug.clone());
                if let Some((_, _, hslug)) = location {
                    l.target_heading_slug = hslug;
                    l.status = LinkStatus::Resolved;
                } else {
                    l.target_heading_slug = None;
                    l.status = LinkStatus::HeadingMissing;
                    warnings.push(BuildWarning::HeadingMissing {
                        source_path: src.clone(),
                        raw_link: l.raw_inner.clone(),
                    });
                }
                continue;
            }
            let mut candidates: Vec<_> = ids
                .iter()
                .map(|&id| (&notes[id], locate(&notes[id], &l.fragment)))
                .collect();
            let missing = candidates.iter().all(|(_, location)| location.is_none());
            if !missing {
                candidates.retain(|(_, location)| location.is_some())
            }
            candidates.sort_by_key(|(n, _)| preference(src, &n.vault_path, path));
            let Some((chosen, location)) = candidates.first() else {
                continue;
            };
            let tied: Vec<_> = candidates
                .iter()
                .skip(1)
                .take_while(|(n, _)| {
                    preference(src, &n.vault_path, path)
                        == preference(src, &chosen.vault_path, path)
                })
                .map(|(n, _)| n.vault_path.clone())
                .collect();
            l.target_note_id = Some(chosen.note_id.clone());
            l.target_slug = Some(chosen.slug.clone());
            l.target_heading_slug = location.as_ref().and_then(|(_, _, s)| s.clone());
            l.status = if missing {
                warnings.push(BuildWarning::HeadingMissing {
                    source_path: src.clone(),
                    raw_link: l.raw_inner.clone(),
                });
                LinkStatus::HeadingMissing
            } else if !tied.is_empty() {
                LinkStatus::AmbiguousTieBroken
            } else {
                LinkStatus::Resolved
            };
            if !tied.is_empty() {
                warnings.push(BuildWarning::AmbiguousTieBroken {
                    source_path: src.clone(),
                    raw_link: l.raw_inner.clone(),
                    chosen_path: chosen.vault_path.clone(),
                    alternatives: tied,
                });
            }
        }
        notes[i].warnings.extend(warnings);
        notes[i].outgoing_links = links;
    }
}

pub fn check_embed(
    target: &str,
    active_chain: &[String],
    current_expansions: u32,
    max_depth: u32,
    max_expansions: u32,
) -> EmbedDecision {
    if active_chain.iter().any(|id| id == target) {
        let mut chain_note_ids = active_chain.to_vec();
        chain_note_ids.push(target.into());
        EmbedDecision::CycleDetected { chain_note_ids }
    } else if active_chain.len() >= max_depth as usize {
        EmbedDecision::DepthExceeded { max_depth }
    } else if current_expansions >= max_expansions {
        EmbedDecision::BudgetExceeded { max_expansions }
    } else {
        EmbedDecision::Expand
    }
}
