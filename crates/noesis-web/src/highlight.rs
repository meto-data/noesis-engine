#![forbid(unsafe_code)]

use crate::html::escape_html;

pub fn highlight_code(lang: &str, code: &str) -> String {
    let lang = lang
        .split_whitespace()
        .next()
        .unwrap_or_default()
        .to_ascii_lowercase();
    let trimmed = code.trim_end_matches('\n');
    let mut out = String::with_capacity(trimmed.len() * 2);
    for (idx, line) in trimmed.split('\n').enumerate() {
        if idx > 0 {
            out.push('\n');
        }
        out.push_str("<span class=\"code-line\" data-line=\"");
        out.push_str(&(idx + 1).to_string());
        out.push_str("\">");
        highlight_line(&lang, line, &mut out);
        out.push_str("</span>");
    }
    out
}

fn is_keyword(lang: &str, word: &str) -> bool {
    match lang {
        "js" | "javascript" | "ts" | "typescript" => matches!(
            word,
            "const"
                | "let"
                | "var"
                | "function"
                | "return"
                | "if"
                | "else"
                | "for"
                | "while"
                | "class"
                | "new"
                | "import"
                | "export"
                | "from"
                | "async"
                | "await"
                | "try"
                | "catch"
                | "throw"
                | "true"
                | "false"
                | "null"
                | "undefined"
                | "typeof"
                | "switch"
                | "case"
                | "default"
                | "break"
                | "continue"
                | "this"
                | "super"
                | "extends"
        ),
        "py" | "python" => matches!(
            word,
            "def"
                | "class"
                | "return"
                | "if"
                | "elif"
                | "else"
                | "for"
                | "while"
                | "in"
                | "not"
                | "and"
                | "or"
                | "import"
                | "from"
                | "as"
                | "with"
                | "try"
                | "except"
                | "finally"
                | "raise"
                | "True"
                | "False"
                | "None"
                | "lambda"
                | "yield"
                | "pass"
                | "break"
                | "continue"
                | "self"
                | "async"
                | "await"
        ),
        "rs" | "rust" => matches!(
            word,
            "fn" | "let"
                | "mut"
                | "pub"
                | "struct"
                | "enum"
                | "impl"
                | "trait"
                | "match"
                | "if"
                | "else"
                | "for"
                | "while"
                | "loop"
                | "in"
                | "return"
                | "use"
                | "mod"
                | "crate"
                | "self"
                | "Self"
                | "true"
                | "false"
                | "where"
                | "const"
                | "static"
                | "type"
                | "async"
                | "await"
        ),
        "sql" => matches!(
            word.to_ascii_uppercase().as_str(),
            "SELECT"
                | "FROM"
                | "WHERE"
                | "INSERT"
                | "INTO"
                | "UPDATE"
                | "DELETE"
                | "CREATE"
                | "TABLE"
                | "JOIN"
                | "LEFT"
                | "INNER"
                | "ON"
                | "GROUP"
                | "BY"
                | "ORDER"
                | "HAVING"
                | "AS"
                | "AND"
                | "OR"
                | "NOT"
                | "NULL"
                | "PRIMARY"
                | "KEY"
                | "FOREIGN"
                | "REFERENCES"
                | "VALUES"
                | "DISTINCT"
                | "LIMIT"
        ),
        "css" | "scss" => matches!(
            word,
            "import" | "media" | "supports" | "keyframes" | "mixin" | "include" | "important"
        ),
        "json" => matches!(word, "true" | "false" | "null"),
        _ => false,
    }
}

fn push_tok(out: &mut String, cls: &str, text: &str) {
    out.push_str("<span class=\"hl-");
    out.push_str(cls);
    out.push_str("\">");
    escape_html(text, out);
    out.push_str("</span>");
}

fn highlight_line(lang: &str, line: &str, out: &mut String) {
    if matches!(lang, "html" | "xml" | "svg") {
        highlight_html_line(line, out);
        return;
    }
    let bytes = line.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        let rest = &line[i..];
        let hash_comment = matches!(lang, "py" | "python" | "sh" | "bash" | "yaml" | "toml");
        let slash_comment = matches!(
            lang,
            "js" | "javascript"
                | "ts"
                | "typescript"
                | "rs"
                | "rust"
                | "css"
                | "scss"
                | "c"
                | "java"
        );
        let dash_comment = lang == "sql";
        if (hash_comment && rest.starts_with('#'))
            || (slash_comment && rest.starts_with("/\u{2f}"))
            || (dash_comment && rest.starts_with("--"))
        {
            push_tok(out, "cm", rest);
            return;
        }
        if matches!(bytes[i], b'"' | b'\'' | b'`') {
            let quote = bytes[i];
            let mut j = i + 1;
            while j < bytes.len() {
                if bytes[j] == b'\\' && j + 1 < bytes.len() {
                    j += 2;
                    continue;
                }
                if bytes[j] == quote {
                    j += 1;
                    break;
                }
                j += 1;
            }
            push_tok(out, "str", &line[i..j]);
            i = j;
            continue;
        }
        if bytes[i].is_ascii_digit() {
            let mut j = i + 1;
            while j < bytes.len()
                && (bytes[j].is_ascii_alphanumeric() || matches!(bytes[j], b'.' | b'_'))
            {
                j += 1;
            }
            push_tok(out, "num", &line[i..j]);
            i = j;
            continue;
        }
        if bytes[i].is_ascii_alphabetic() || bytes[i] == b'_' || bytes[i] == b'$' {
            let mut j = i + 1;
            while j < bytes.len()
                && (bytes[j].is_ascii_alphanumeric() || matches!(bytes[j], b'_' | b'-'))
            {
                j += 1;
            }
            let word = &line[i..j];
            if is_keyword(lang, word) {
                push_tok(out, "kw", word);
            } else if bytes.get(j) == Some(&b'(') {
                push_tok(out, "fn", word);
            } else {
                escape_html(word, out);
            }
            i = j;
            continue;
        }
        let ch = rest.chars().next().unwrap_or(' ');
        escape_html(&line[i..i + ch.len_utf8()], out);
        i += ch.len_utf8();
    }
}

fn highlight_html_line(line: &str, out: &mut String) {
    let mut rest = line;
    while !rest.is_empty() {
        if rest.starts_with("<!--") {
            let end = rest.find("-->").map_or(rest.len(), |n| n + 3);
            push_tok(out, "cm", &rest[..end]);
            rest = &rest[end..];
            continue;
        }
        if let Some(lt) = rest.find('<') {
            if lt > 0 {
                escape_html(&rest[..lt], out);
                rest = &rest[lt..];
                continue;
            }
            if let Some(gt) = rest.find('>') {
                let tag = &rest[..=gt];
                let inner = &tag[1..tag.len() - 1];
                escape_html("<", out);
                let mut parts = inner.splitn(2, char::is_whitespace);
                if let Some(name) = parts.next() {
                    push_tok(out, "tag", name);
                }
                if let Some(attrs) = parts.next() {
                    out.push(' ');
                    highlight_line("js", attrs, out);
                }
                escape_html(">", out);
                rest = &rest[gt + 1..];
                continue;
            }
        }
        escape_html(rest, out);
        break;
    }
}
