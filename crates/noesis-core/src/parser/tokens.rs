#![forbid(unsafe_code)]

use std::borrow::Cow;
use std::fmt::Write;

pub(super) enum Token<'a> {
    Wiki(&'a str, bool),
    Math(&'a str, bool),
    Highlight,
    Literal(&'a str),
}

pub(super) const MARK: char = '\u{e000}';
pub(super) const END: char = '\u{e001}';

fn escaped(b: &[u8], i: usize) -> bool {
    b[..i].iter().rev().take_while(|&&x| x == b'\\').count() % 2 == 1
}

fn fence_end(s: &str) -> Option<usize> {
    let first = s.split_inclusive('\n').next()?;
    let line = first.trim_start_matches([' ', '\t', '>']);
    let ch = line.chars().next()?;
    if !matches!(ch, '~' | '\x60') {
        return None;
    }
    let len = line.len() - line.trim_start_matches(ch).len();
    if len < 3 || (ch == '\x60' && line[len..].contains(ch)) {
        return None;
    }
    let mut pos = first.len();
    for line in s[pos..].split_inclusive('\n') {
        pos += line.len();
        let t = line.trim_start_matches([' ', '\t', '>']).trim_end();
        if t.len() >= len && t.trim_matches(ch).is_empty() {
            return Some(pos);
        }
    }
    Some(s.len())
}

fn code_end(s: &str) -> usize {
    let n = s.len() - s.trim_start_matches('\x60').len();
    let mut i = n;
    while let Some(k) = s[i..].find('\x60') {
        i += k;
        let run = s[i..].bytes().take_while(|&x| x == 96).count();
        i += run;
        if run == n {
            return i;
        }
    }
    n
}

fn math(s: &str, table: bool) -> Option<(Token<'_>, usize)> {
    let display = s.starts_with("$$");
    let start = if display { 2 } else { 1 };
    let text = &s[start..];
    if !display && text.starts_with(char::is_whitespace) {
        return None;
    }
    let b = text.as_bytes();
    for (i, &c) in b.iter().enumerate() {
        if !display
            && ((c == b'|' && table && !escaped(b, i))
                || (c == b'\n'
                    && text[i + 1..]
                        .trim_start_matches([' ', '\t', '\r'])
                        .starts_with('\n'))
                || c == 96)
        {
            return None;
        }
        if c != b'$' || escaped(b, i) {
            continue;
        }
        if display && b.get(i + 1) != Some(&b'$') {
            continue;
        }
        if i == 0
            || (!display
                && (text[..i].ends_with(char::is_whitespace)
                    || b.get(i + 1).is_some_and(u8::is_ascii_digit)))
        {
            return None;
        }
        return Some((Token::Math(&text[..i], display), i + 2 * start));
    }
    None
}

fn wiki(s: &str, embed: bool) -> Option<(Token<'_>, usize)> {
    let start = 2 + usize::from(embed);
    let inner = &s[start..];
    let end = inner.find([']', '\n', '['])?;
    if !inner[end..].starts_with("]]") || inner[..end].trim().is_empty() {
        return None;
    }
    Some((Token::Wiki(&inner[..end], embed), start + end + 2))
}

fn is_list_marker(s: &str) -> bool {
    let b = s.as_bytes();
    if b.len() >= 2 && matches!(b[0], b'-' | b'*' | b'+') && matches!(b[1], b' ' | b'\t') {
        return true;
    }
    let digits = b.iter().take_while(|c| c.is_ascii_digit()).count();
    digits > 0
        && digits <= 9
        && b.get(digits).is_some_and(|c| matches!(c, b'.' | b')'))
        && b.get(digits + 1).is_some_and(|c| matches!(c, b' ' | b'\t'))
}

fn quote_tab_prefix(line: &str) -> Option<(usize, usize)> {
    let b = line.as_bytes();
    let mut p = 0;
    let mut quotes = 0;
    while p < b.len() {
        while p < b.len() && b[p] == b' ' {
            p += 1;
        }
        if p < b.len() && b[p] == b'>' {
            quotes += 1;
            p += 1;
        } else {
            break;
        }
    }
    if quotes == 0 || b.get(p) != Some(&b'\t') {
        return None;
    }
    let tab_start = p;
    while p < b.len() && b[p] == b'\t' {
        p += 1;
    }
    let tabs = p - tab_start;
    is_list_marker(&line[p..]).then_some((tab_start, tabs))
}

pub(super) fn tokenize(s: &str) -> (Cow<'_, str>, Vec<Token<'_>>) {
    let mut buf = String::new();
    let mut tokens = Vec::new();
    let mut copied = 0;
    let mut i = 0;
    let b = s.as_bytes();
    let mut table = false;
    let mut pipe_table = false;
    let mut highlight = false;
    let mut quote_list = false;
    while i < b.len() {
        if i == 0 || b[i - 1] == b'\n' {
            if let Some(n) = fence_end(&s[i..]) {
                quote_list = false;
                i += n;
                continue;
            }
            let (raw_line, after_line) = match s[i..].split_once('\n') {
                Some((l, rest)) => (l, rest),
                None => (&s[i..], ""),
            };
            if quote_list && let Some((tab_start, tabs)) = quote_tab_prefix(raw_line) {
                if buf.capacity() == 0 {
                    buf.reserve(s.len());
                }
                buf.push_str(&s[copied..i + tab_start]);
                buf.push(' ');
                for _ in 0..tabs {
                    buf.push_str("    ");
                }
                copied = i + tab_start + tabs;
            }
            let in_quote = raw_line.trim_start_matches(' ').starts_with('>');
            let line = raw_line.trim_start_matches(['>', ' ', '\t']);
            if !in_quote || line.trim().is_empty() {
                quote_list = false;
            } else if is_list_marker(line) {
                quote_list = true;
            }
            pipe_table = line.contains('|')
                && (pipe_table
                    || (line.contains('-')
                        && line
                            .bytes()
                            .all(|c| matches!(c, b'-' | b'|' | b':' | b' ' | b'\t' | b'\r'))));
            table = pipe_table
                || line.starts_with('|')
                || line.trim_end().ends_with('|')
                || (line.contains('|')
                    && !after_line.is_empty()
                    && after_line.split('\n').next().is_some_and(|next| {
                        next.contains('-')
                            && next.contains('|')
                            && next
                                .trim_matches(['>', '|', '-', ':', ' ', '\t', '\r'])
                                .is_empty()
                    }));
            if line.trim().is_empty() {
                highlight = false;
            }
        }
        let c = b[i];
        if !matches!(c, 36 | 96 | b'[' | b'!' | b'%' | b'<' | b'=' | b']' | 0xee) {
            i += 1;
            continue;
        }
        let rest = &s[i..];
        if escaped(b, i) {
            i += 1;
            continue;
        }
        let hit = match c {
            96 => {
                i += code_end(rest);
                continue;
            }
            b'<' if rest.starts_with("<!--") => {
                i += rest.find("-->").map_or(rest.len(), |n| n + 3);
                continue;
            }
            b'<' if rest.as_bytes().get(1).is_some_and(u8::is_ascii_alphabetic) => {
                if let Some(len) = html_open(rest) {
                    i += len;
                    continue;
                }
                None
            }
            b'%' if rest.starts_with("%%") => {
                if let Some(n) = rest[2..].find("%%") {
                    if buf.capacity() == 0 {
                        buf.reserve(s.len());
                    }
                    buf.push_str(&s[copied..i]);
                    i += n + 4;
                    copied = i;
                    continue;
                } else {
                    None
                }
            }
            b'!' if rest.starts_with("![[") => wiki(rest, true),
            b'[' if rest.starts_with("[[") => wiki(rest, false),
            36 => math(rest, table),
            b'=' if rest.starts_with("==")
                && !rest.starts_with("===")
                && (highlight
                    || rest[2..]
                        .split("\n\n")
                        .next()
                        .is_some_and(|l| l.contains("=="))) =>
            {
                highlight = !highlight;
                Some((Token::Highlight, 2))
            }
            b']' if rest.starts_with("](") => {
                if let Some(n) = rest.find([')', '\n'])
                    && rest.as_bytes()[n] == b')'
                {
                    let dest = &rest[2..n];
                    if dest.contains(' ') && !dest.starts_with('<') && !dest.contains(['"', '\'']) {
                        if buf.capacity() == 0 {
                            buf.reserve(s.len());
                        }
                        buf.push_str(&s[copied..i + 2]);
                        buf.push('<');
                        buf.push_str(dest);
                        buf.push('>');
                        copied = i + n;
                    }
                    i += n + 1;
                    continue;
                }
                None
            }
            0xee if rest.starts_with(MARK) => {
                Some((Token::Literal(&rest[..MARK.len_utf8()]), MARK.len_utf8()))
            }
            _ => None,
        };
        if let Some((token, len)) = hit {
            if buf.capacity() == 0 {
                buf.reserve(s.len());
            }
            buf.push_str(&s[copied..i]);
            let _ = write!(buf, "{MARK}{}{END}", tokens.len());
            tokens.push(token);
            i += len;
            copied = i;
        } else {
            i += 1
        }
    }
    if copied == 0 {
        return (Cow::Borrowed(s), tokens);
    }
    buf.push_str(&s[copied..]);
    (Cow::Owned(buf), tokens)
}

pub(super) fn restore_into(s: &str, tokens: &[Token], out: &mut String) {
    if tokens.is_empty() || !s.contains(MARK) {
        out.push_str(s);
        return;
    }
    let mut tail = s;
    while let Some((before, after)) = tail.split_once(MARK) {
        out.push_str(before);
        let Some((id, rest)) = after.split_once(END) else {
            out.push(MARK);
            tail = after;
            break;
        };
        match id.parse::<usize>().ok().and_then(|i| tokens.get(i)) {
            Some(Token::Wiki(name, embed)) => {
                if *embed {
                    out.push('!')
                }
                out.push_str("[[");
                out.push_str(name);
                out.push_str("]]")
            }
            Some(Token::Math(tex, display)) => {
                let delim = if *display { "$$" } else { "$" };
                out.push_str(delim);
                out.push_str(tex);
                out.push_str(delim)
            }
            Some(Token::Highlight) => out.push_str("=="),
            Some(Token::Literal(literal)) => out.push_str(literal),
            None => {
                out.push(MARK);
                out.push_str(id);
                out.push(END)
            }
        }
        tail = rest;
    }
    out.push_str(tail);
}

fn html_open(s: &str) -> Option<usize> {
    let mut tail = s[1..].trim_start_matches(|c: char| c.is_ascii_alphanumeric() || c == '-');
    loop {
        let next = tail.trim_start_matches([' ', '\t']);
        if next.starts_with('>') {
            return Some(s.len() - next.len() + 1);
        }
        if next.starts_with("/>") {
            return Some(s.len() - next.len() + 2);
        }
        if next == tail
            || !next.starts_with(|c: char| c.is_ascii_alphabetic() || matches!(c, '_' | ':'))
        {
            return None;
        }
        tail = next.trim_start_matches(|c: char| {
            c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.' | ':')
        });
        if let Some(value) = tail.trim_start_matches([' ', '\t']).strip_prefix('=') {
            let value = value.trim_start_matches([' ', '\t']);
            let quote = value.chars().next()?;
            if matches!(quote, '\'' | '"') {
                let end = value[1..].find([quote, '\n'])? + 1;
                if value.as_bytes()[end] == b'\n' {
                    return None;
                }
                tail = &value[end + 1..];
            } else {
                tail = value.trim_start_matches(|c: char| {
                    !c.is_whitespace() && !matches!(c, '<' | '>' | '"' | '\'' | '=' | '\x60')
                });
                if value == tail {
                    return None;
                }
            }
        }
    }
}
