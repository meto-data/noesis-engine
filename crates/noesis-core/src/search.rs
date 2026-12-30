#![forbid(unsafe_code)]

use crate::turkish::{fold, lower, normalized};
use crate::*;
use unicode_normalization::char::is_combining_mark;

pub fn channels(s: &str) -> (String, String) {
    let mut tr = String::with_capacity(s.len());
    let mut ascii = String::with_capacity(s.len());
    let mut gap = false;
    for c in normalized(s).chars() {
        if c == '\u{307}' {
            continue;
        }
        if !c.is_alphanumeric() {
            gap = true;
            continue;
        }
        if gap && !tr.is_empty() {
            tr.push(' ');
            ascii.push(' ')
        }
        gap = false;
        let c = lower(c);
        tr.push(c);
        ascii.push(fold(c));
    }
    (tr, ascii)
}

pub(crate) fn index(note: &mut ParsedNote) {
    let mut raw_plain = String::with_capacity(note.blocks.len().saturating_mul(64).max(256));
    for b in &note.blocks {
        b.write_plain(&mut raw_plain, &note.outgoing_links)
    }
    raw_plain.truncate(raw_plain.trim_end().len());
    let (title_tr, title_ascii) = channels(&note.title);
    let (body_tr, body_ascii) = channels(&raw_plain);
    note.stats = NoteStats {
        block_count: note.blocks.len() as u32,
        link_count: note.outgoing_links.len() as u32,
        word_count: if body_tr.is_empty() {
            0
        } else {
            1 + body_tr.bytes().filter(|c| *c == b' ').count() as u32
        },
    };
    note.plain_text = PlainTextIndex {
        title_tr,
        title_ascii,
        body_tr,
        body_ascii,
        raw_plain,
    }
}

pub fn fts5_query(raw: &str, prefix_last: bool) -> Fts5Query {
    let (mut tr_match, mut ascii_match) = channels(raw);
    if prefix_last
        && tr_match
            .rsplit(' ')
            .next()
            .is_some_and(|w| w.chars().count() >= 2)
    {
        tr_match.push('*');
        ascii_match.push('*')
    }
    Fts5Query {
        tr_match,
        ascii_match,
    }
}
pub fn build_fts5_match_query(raw: &str) -> Fts5Query {
    fts5_query(raw, true)
}

pub fn find_highlight_ranges(original_text: &str, query: &str) -> Vec<HighlightRange> {
    let (_, needle) = channels(query);
    find_highlight_ranges_with_needle(original_text, &needle)
}

fn find_highlight_ranges_with_needle(original_text: &str, needle: &str) -> Vec<HighlightRange> {
    if needle.is_empty() {
        return vec![];
    }
    let mut hay = String::with_capacity(original_text.len());
    let mut byte_map = Vec::with_capacity(original_text.len());
    let mut iter = original_text.char_indices().peekable();
    while let Some((start, c)) = iter.next() {
        let mut end = start + c.len_utf8();
        let mut has_combining = false;
        while let Some(&(i, ch)) = iter.peek()
            && is_combining_mark(ch)
        {
            has_combining = true;
            iter.next();
            end = i + ch.len_utf8()
        }
        if c.is_ascii() && !has_combining {
            let ch = if c.is_ascii_alphanumeric() {
                if c == 'I' {
                    'i'
                } else {
                    c.to_ascii_lowercase()
                }
            } else {
                ' '
            };
            if ch == ' ' && hay.ends_with(' ') {
                continue;
            }
            hay.push(ch);
            byte_map.push((start as u32, end as u32));
            continue;
        }
        for ch in normalized(&original_text[start..end]).chars() {
            if ch == '\u{307}' {
                continue;
            }
            let ch = if ch.is_alphanumeric() {
                fold(lower(ch))
            } else {
                ' '
            };
            if ch == ' ' && hay.ends_with(' ') {
                continue;
            }
            hay.push(ch);
            byte_map.extend(std::iter::repeat_n(
                (start as u32, end as u32),
                ch.len_utf8(),
            ));
        }
    }
    let mut ranges = Vec::new();
    for token in needle.split_whitespace() {
        for (i, _) in hay.match_indices(token) {
            ranges.push(HighlightRange {
                start: byte_map[i].0,
                end: byte_map[i + token.len() - 1].1,
            })
        }
    }
    ranges.sort_by_key(|r| (r.start, r.end));
    let mut merged: Vec<HighlightRange> = Vec::with_capacity(ranges.len());
    for r in ranges {
        if let Some(last) = merged.last_mut()
            && r.start < last.end
        {
            last.end = last.end.max(r.end)
        } else {
            merged.push(r)
        }
    }
    merged
}

fn score_field(
    tr: &str,
    ascii: &str,
    t: &str,
    a: &str,
    prefix: bool,
    weights: (u32, u32, u32),
) -> u32 {
    if !ascii.contains(a) {
        return 0;
    }
    let (strong, weak, bonus) = weights;
    if tr.split(' ').any(|w| w == t) {
        return strong;
    }
    let mut has_prefix = false;
    for w in ascii.split(' ') {
        if w == a {
            return weak;
        }
        if prefix && !has_prefix && w.starts_with(a) {
            has_prefix = true;
        }
    }
    if has_prefix { bonus } else { 0 }
}

pub fn search(vault: &VaultBuildOutput, query: &str, limit: u32) -> Vec<SearchHit> {
    let mut tags = vec![];
    let mut words = vec![];
    for word in query.split_whitespace() {
        if let Some(tag) = word.strip_prefix('#') {
            if !tag.is_empty() {
                tags.push(tr_ascii(tag.trim_end_matches('/')))
            }
        } else {
            words.push(word)
        }
    }
    let query = words.join(" ");
    let (tr, ascii) = channels(&query);
    if (tr.is_empty() && tags.is_empty()) || limit == 0 {
        return vec![];
    }
    let terms: Vec<_> = tr
        .split_whitespace()
        .zip(ascii.split_whitespace())
        .collect();
    let mut hits = Vec::new();
    'notes: for note in &vault.notes {
        if !note.frontmatter.published()
            || !tags.iter().all(|q| {
                note.tags.iter().any(|tag| {
                    let tag = tr_ascii(tag);
                    tag == *q
                        || tag
                            .strip_prefix(q)
                            .is_some_and(|tail| tail.starts_with('/'))
                })
            })
        {
            continue;
        }
        let p = &note.plain_text;
        let mut score = 0u32;
        let mut title_match = false;
        for (i, &(t, a)) in terms.iter().enumerate() {
            let prefix = i + 1 == terms.len() && t.chars().count() > 1;
            let title = score_field(&p.title_tr, &p.title_ascii, t, a, prefix, (100, 60, 10));
            title_match |= title > 0;
            let points = title + score_field(&p.body_tr, &p.body_ascii, t, a, prefix, (25, 15, 5));
            if points == 0 {
                continue 'notes;
            }
            score = score.saturating_add(points)
        }
        let boosted = title_match && note.frontmatter.is_concept;
        if boosted {
            score = score.saturating_add(40)
        }
        hits.push((score, boosted, note))
    }
    hits.sort_by(|(x, xa, a), (y, yb, b)| {
        y.cmp(x)
            .then_with(|| yb.cmp(xa))
            .then_with(|| a.plain_text.title_tr.cmp(&b.plain_text.title_tr))
            .then_with(|| a.note_id.cmp(&b.note_id))
    });
    hits.into_iter()
        .take(limit as usize)
        .map(|(score, _, n)| SearchHit {
            note_id: n.note_id.clone(),
            slug: n.slug.clone(),
            title: n.title.clone(),
            score,
            title_ranges: find_highlight_ranges_with_needle(&n.title, &ascii),
            body_ranges: find_highlight_ranges_with_needle(&n.plain_text.raw_plain, &ascii),
        })
        .collect()
}
