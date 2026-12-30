#![forbid(unsafe_code)]

use crate::turkish::{fold, lower, normalized};
use crate::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

fn codes(s: &str) -> Vec<String> {
    if !s.bytes().any(|b| b.is_ascii_digit()) {
        return Vec::new();
    }
    let original = normalized(s);
    let s = tr_ascii(&original);
    let mut codes = vec![];
    let mut it = s
        .split(|c: char| !c.is_alphanumeric())
        .filter(|s| !s.is_empty())
        .peekable();
    while let Some(word) = it.next() {
        let n = word.bytes().take_while(|c| c.is_ascii_alphabetic()).count();
        if !(2..=6).contains(&n) {
            continue;
        }
        let (prefix, mut digits) = word.split_at(n);
        let separated = digits.is_empty();
        if separated {
            digits = it.peek().copied().unwrap_or_default()
        }
        if digits
            .parse::<u16>()
            .is_ok_and(|year| (1800..=2199).contains(&year))
        {
            let calendar_word = matches!(
                prefix,
                "ocak"
                    | "subat"
                    | "mart"
                    | "nisan"
                    | "mayis"
                    | "haziran"
                    | "temmuz"
                    | "agustos"
                    | "eylul"
                    | "ekim"
                    | "kasim"
                    | "aralik"
                    | "bahar"
                    | "guz"
                    | "yaz"
                    | "kis"
                    | "final"
                    | "vize"
                    | "donem"
                    | "tarih"
                    | "yil"
            );
            if calendar_word {
                continue;
            }
            if separated
                && !original.split(|c: char| !c.is_alphanumeric()).any(|token| {
                    let acronym = token.chars().all(char::is_uppercase);
                    let short_code = n <= 3 && token.chars().all(char::is_lowercase);
                    (acronym || short_code) && tr_ascii(token) == prefix
                })
            {
                continue;
            }
        }
        if digits.len() == 4
            && digits.bytes().all(|c| c.is_ascii_digit())
            && !matches!(prefix, "ders" | "utf" | "sha" | "http" | "html" | "week")
        {
            let code = format!("{} {digits}", prefix.to_ascii_uppercase());
            if !codes.contains(&code) {
                codes.push(code)
            }
        }
    }
    codes
}
fn key(s: &str) -> String {
    let norm = normalized(s);
    let mut out = String::with_capacity(norm.len());
    let mut gap = false;
    for c in norm.chars() {
        if c == '\u{307}' {
            continue;
        }
        if !c.is_alphanumeric() {
            gap = true;
            continue;
        }
        if gap && !out.is_empty() {
            out.push(' ');
        }
        gap = false;
        out.push(fold(lower(c)));
    }
    out
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CourseCodeResolver {
    aliases: BTreeMap<String, String>,
}
impl CourseCodeResolver {
    pub fn new(config: &VaultConfig) -> Self {
        let mut aliases = BTreeMap::new();
        for (name, code) in config.course_aliases.iter().chain(
            config
                .runtime_courses
                .iter()
                .map(|c| (&c.course_name, &c.code)),
        ) {
            if let Some(code) = codes(code).into_iter().next() {
                aliases.insert(key(name), code);
            }
        }
        Self { aliases }
    }
    pub fn resolve(&self, note: &ParsedNote) -> Vec<String> {
        let fm = &note.frontmatter;
        let mut result = vec![];
        for v in fm.course_codes.iter().chain(&fm.ders) {
            for c in codes(v) {
                if !result.contains(&c) {
                    result.push(c)
                }
            }
        }
        if !result.is_empty() {
            return result;
        }
        let dir = resolver::parent(&note.vault_path);
        let stem = resolver::stem(&note.vault_path);
        for segment in dir
            .rsplit('/')
            .chain([stem])
            .chain(note.tags.iter().map(String::as_str))
        {
            let found = codes(segment);
            if !found.is_empty() {
                return found;
            }
        }
        if !self.aliases.is_empty() {
            for s in fm
                .course_codes
                .iter()
                .chain(&fm.ders)
                .map(String::as_str)
                .chain(dir.rsplit('/'))
                .chain([stem, &note.title])
                .chain(note.tags.iter().flat_map(|s| s.rsplit('/')))
            {
                if let Some(code) = self.aliases.get(&key(s)) {
                    return vec![code.clone()];
                }
            }
        }
        vec![]
    }
}
