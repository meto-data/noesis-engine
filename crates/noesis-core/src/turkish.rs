#![forbid(unsafe_code)]

use std::{borrow::Cow, cmp::Ordering};
use unicode_normalization::{
    IsNormalized, UnicodeNormalization, char::is_combining_mark, is_nfc_quick,
};

pub(crate) fn normalized(s: &str) -> Cow<'_, str> {
    if s.is_ascii() || is_nfc_quick(s.chars()) == IsNormalized::Yes {
        Cow::Borrowed(s)
    } else {
        Cow::Owned(s.nfc().collect())
    }
}
pub fn nfc(s: &str) -> String {
    normalized(s).into_owned()
}

pub(crate) fn lower(c: char) -> char {
    match c {
        'İ' => 'i',
        'I' => 'ı',
        c if c.is_ascii() => c.to_ascii_lowercase(),
        _ => c.to_lowercase().next().unwrap_or(c),
    }
}
pub(crate) fn fold(c: char) -> char {
    match c {
        'ı' | 'î' => 'i',
        'ç' => 'c',
        'ğ' => 'g',
        'ö' => 'o',
        'ş' => 's',
        'ü' | 'û' => 'u',
        'â' => 'a',
        _ => c,
    }
}
pub fn tr_lower(s: &str) -> String {
    let norm = normalized(s);
    let mut out = String::with_capacity(norm.len());
    if norm.is_ascii() {
        for &b in norm.as_bytes() {
            if b == b'I' {
                out.push('ı');
            } else {
                out.push(b.to_ascii_lowercase() as char);
            }
        }
        return out;
    }
    for c in norm.chars() {
        if c != '\u{307}' {
            out.push(lower(c));
        }
    }
    out
}
pub fn tr_ascii(s: &str) -> String {
    let norm = normalized(s);
    let mut out = String::with_capacity(norm.len());
    if norm.is_ascii() {
        for &b in norm.as_bytes() {
            out.push(if b == b'I' {
                'i'
            } else {
                b.to_ascii_lowercase() as char
            });
        }
        return out;
    }
    for c in norm.chars() {
        if c != '\u{307}' {
            out.push(fold(lower(c)));
        }
    }
    out
}
pub(crate) fn tr_lower_and_ascii(s: &str) -> (String, String) {
    let norm = normalized(s);
    let mut lo = String::with_capacity(norm.len());
    let mut asc = String::with_capacity(norm.len());
    if norm.is_ascii() {
        for &b in norm.as_bytes() {
            if b == b'I' {
                lo.push('ı');
                asc.push('i');
            } else {
                let lc = b.to_ascii_lowercase() as char;
                lo.push(lc);
                asc.push(lc);
            }
        }
        return (lo, asc);
    }
    for c in norm.chars() {
        if c != '\u{307}' {
            let lc = lower(c);
            lo.push(lc);
            asc.push(fold(lc));
        }
    }
    (lo, asc)
}
pub(crate) fn collapse_ws_nfc(s: &str) -> String {
    let norm = normalized(s);
    let mut out = String::with_capacity(norm.len());
    let mut need_space = false;
    for c in norm.chars() {
        if c.is_whitespace() {
            if !out.is_empty() {
                need_space = true;
            }
        } else {
            if need_space {
                out.push(' ');
                need_space = false;
            }
            out.push(c);
        }
    }
    out
}

pub fn sluggify(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in normalized(s).chars() {
        match c {
            '&' => out.push_str("-and-"),
            '%' => out.push_str("-percent"),
            '?' | '#' => {}
            c if c.is_whitespace() || c == '\u{feff}' => out.push('-'),
            _ => out.push(c),
        }
    }
    if out.ends_with('/') {
        out.pop();
    }
    out
}
pub fn slug_tag(s: &str) -> String {
    s.split('/').map(sluggify).collect::<Vec<_>>().join("/")
}
pub fn slugify_file_path(fp: &str, exclude_ext: bool) -> String {
    let fp = fp.trim_matches('/');
    let (stem, ext) = fp
        .rsplit_once('.')
        .filter(|(_, e)| !e.is_empty() && e.bytes().all(|c| c.is_ascii_alphanumeric()))
        .unwrap_or((fp, ""));
    let mut slug = sluggify(stem);
    if slug == "_index" || slug.ends_with("/_index") {
        slug.remove(slug.len() - 6);
    }
    if !exclude_ext && !matches!(ext, "" | "md" | "html") {
        slug.push('.');
        slug.push_str(ext);
    }
    slug
}
pub fn simplify_slug(s: &str) -> String {
    let s = s.trim_start_matches('/');
    match s {
        "" | "index" => "/".into(),
        _ => nfc(s.strip_suffix("/index").unwrap_or(s)),
    }
}
pub fn clean_heading_text(s: &str) -> String {
    let s = s.trim();
    let stripped = s.trim_start_matches('#');
    let s = if stripped.starts_with(char::is_whitespace) {
        stripped.trim_start()
    } else {
        s
    };
    if s.contains(['[', '*', '_', '~', '=', '\x60', '$', '<', '\\', '&', '%']) {
        let clean = crate::parser::heading_text(s);
        collapse_ws_nfc(&clean)
    } else {
        collapse_ws_nfc(s)
    }
}
fn anchor(s: &str, legacy: bool) -> String {
    let mut out = String::with_capacity(s.len());
    if s.is_ascii() {
        for &b in s.as_bytes() {
            match b {
                b' ' => out.push('-'),
                b'-' | b'_' => out.push(b as char),
                b if b.is_ascii_alphanumeric() => out.push(b as char),
                _ => {}
            }
        }
        return out;
    }
    for c in s.chars() {
        match c {
            ' ' => out.push('-'),
            '-' | '_' => out.push(c),
            c if c.is_alphanumeric() || (legacy && is_combining_mark(c)) => out.push(c),
            _ => {}
        }
    }
    out
}
pub fn slug_heading(s: &str) -> String {
    anchor(&tr_lower(s), false)
}
pub fn legacy_github_slug(s: &str) -> String {
    anchor(&normalized(s).to_lowercase(), true)
}

fn weight(c: char) -> u32 {
    match c {
        'a' => 97,
        'b' => 98,
        'c' => 99,
        'ç' => 100,
        'd' => 101,
        'e' => 102,
        'f' => 103,
        'g' => 104,
        'ğ' => 105,
        'h' => 106,
        'ı' => 107,
        'i' => 108,
        'j' => 109,
        'k' => 110,
        'l' => 111,
        'm' => 112,
        'n' => 113,
        'o' => 114,
        'ö' => 115,
        'p' => 116,
        'r' => 117,
        's' => 118,
        'ş' => 119,
        't' => 120,
        'u' => 121,
        'ü' => 122,
        'v' => 123,
        'y' => 124,
        'z' => 125,
        _ if c < 'a' => c as u32,
        _ => 256 + c as u32,
    }
}

struct TrLowerChars<'a> {
    iter: std::str::Chars<'a>,
    peeked: Option<Option<char>>,
}
impl<'a> TrLowerChars<'a> {
    fn new(s: &'a str) -> Self {
        Self {
            iter: s.chars(),
            peeked: None,
        }
    }
    fn fetch(&mut self) -> Option<char> {
        for c in self.iter.by_ref() {
            if c != '\u{307}' {
                return Some(lower(c));
            }
        }
        None
    }
    fn peek(&mut self) -> Option<char> {
        if let Some(p) = self.peeked {
            p
        } else {
            let p = self.fetch();
            self.peeked = Some(p);
            p
        }
    }
    fn next_char(&mut self) -> Option<char> {
        if let Some(p) = self.peeked.take() {
            p
        } else {
            self.fetch()
        }
    }
}

pub fn cmp_turkish_natural(a: &str, b: &str) -> Ordering {
    let (na, nb) = (normalized(a), normalized(b));
    let (mut ia, mut ib) = (TrLowerChars::new(&na), TrLowerChars::new(&nb));
    loop {
        match (ia.peek(), ib.peek()) {
            (Some(c), Some(d)) => {
                let order = if c.is_ascii_digit() && d.is_ascii_digit() {
                    while ia.peek() == Some('0') {
                        ia.next_char();
                    }
                    while ib.peek() == Some('0') {
                        ib.next_char();
                    }
                    let mut first_diff = Ordering::Equal;
                    loop {
                        match (ia.peek(), ib.peek()) {
                            (Some(ac), Some(bc)) if ac.is_ascii_digit() && bc.is_ascii_digit() => {
                                if first_diff.is_eq() {
                                    first_diff = ac.cmp(&bc);
                                }
                                ia.next_char();
                                ib.next_char();
                            }
                            (Some(ac), _) if ac.is_ascii_digit() => {
                                return Ordering::Greater;
                            }
                            (_, Some(bc)) if bc.is_ascii_digit() => {
                                return Ordering::Less;
                            }
                            _ => break first_diff,
                        }
                    }
                } else {
                    ia.next_char();
                    ib.next_char();
                    weight(c).cmp(&weight(d))
                };
                if !order.is_eq() {
                    return order;
                }
            }
            (Some(_), None) => return Ordering::Greater,
            (None, Some(_)) => return Ordering::Less,
            (None, None) => return Ordering::Equal,
        }
    }
}
