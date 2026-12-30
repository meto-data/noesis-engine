#![forbid(unsafe_code)]

use crate::{BuildWarning, Frontmatter, nfc, tr_ascii};
use serde::Serialize;
use serde::ser::SerializeMap;
use std::borrow::Cow;
use yaml_rust2::{Yaml, YamlLoader};

struct YamlAsJson<'a>(&'a Yaml);

impl Serialize for YamlAsJson<'_> {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self.0 {
            Yaml::String(s) => serializer.serialize_str(s),
            Yaml::Boolean(b) => serializer.serialize_bool(*b),
            Yaml::Integer(i) => serializer.serialize_i64(*i),
            Yaml::Real(s) => {
                if let Ok(n) = s.parse::<f64>()
                    && n.is_finite()
                {
                    serializer.serialize_f64(n)
                } else {
                    serializer.serialize_str(s)
                }
            }
            Yaml::Array(a) => serializer.collect_seq(a.iter().map(YamlAsJson)),
            Yaml::Hash(h) => {
                let mut entries: Vec<(Cow<'_, str>, &Yaml)> = Vec::with_capacity(h.len());
                for (k, v) in h {
                    let key = match k.as_str() {
                        Some(ks) => Cow::Borrowed(ks),
                        None => Cow::Owned(
                            serde_json::to_string(&YamlAsJson(k))
                                .unwrap_or_else(|_| "null".to_owned()),
                        ),
                    };
                    entries.push((key, v));
                }
                entries.sort_by(|a, b| a.0.cmp(&b.0));
                let mut map = serializer.serialize_map(Some(entries.len()))?;
                for (k, v) in entries {
                    map.serialize_entry(&k, &YamlAsJson(v))?;
                }
                map.end()
            }
            _ => serializer.serialize_none(),
        }
    }
}

pub fn normalize_date(s: &str) -> Option<String> {
    let s = s.trim();
    let s = s
        .strip_prefix("[[")
        .and_then(|s| s.strip_suffix("]]"))
        .unwrap_or(s)
        .trim();
    let sep = s.chars().find(|c| matches!(c, '/' | '.' | '-'))?;
    let mut it = s.split(sep);
    let (mut y, m, mut d) = (it.next()?, it.next()?, it.next()?);
    if sep == '.' && d.len() == 4 {
        std::mem::swap(&mut y, &mut d);
    }
    if it.next().is_some()
        || y.len() != 4
        || m.len() > 2
        || d.len() > 2
        || ![y, m, d]
            .iter()
            .all(|s| s.bytes().all(|b| b.is_ascii_digit()))
    {
        return None;
    }
    let (m, d) = (m.parse::<u8>().ok()?, d.parse::<u8>().ok()?);
    ((1..=12).contains(&m) && (1..=31).contains(&d)).then(|| format!("{y}-{m:02}-{d:02}"))
}

fn scalar(y: &Yaml) -> Option<String> {
    match y {
        Yaml::String(s) if !s.trim().is_empty() => Some(nfc(s.trim())),
        Yaml::Real(s) => Some(s.clone()),
        Yaml::Integer(i) => Some(i.to_string()),
        Yaml::Boolean(b) => Some(b.to_string()),
        Yaml::Array(a) if a.len() == 1 => scalar(a.first()?),
        _ => None,
    }
}
fn values(y: &Yaml) -> Vec<String> {
    if let Yaml::Array(a) = y {
        a.iter().filter_map(scalar).collect()
    } else {
        scalar(y).into_iter().collect()
    }
}

pub fn parse_frontmatter<'a>(
    markdown: &'a str,
    path: &str,
    warnings: &mut Vec<BuildWarning>,
) -> (Frontmatter, &'a str) {
    let mut fm = Frontmatter {
        extra_json: "{}".into(),
        ..Default::default()
    };
    let md = markdown.trim_start_matches('\u{feff}');
    let Some(rest) = md
        .strip_prefix("---\n")
        .or_else(|| md.strip_prefix("---\r\n"))
    else {
        return (fm, md);
    };
    let mut offset = 0;
    for line in rest.split_inclusive('\n') {
        if line.trim_end() == "---" {
            break;
        }
        offset += line.len();
    }
    let error = |message: String| BuildWarning::FrontmatterParseError {
        source_path: path.into(),
        message,
    };
    if offset == rest.len() {
        warnings.push(error("Unclosed YAML header".into()));
        return (fm, md);
    }
    let body = rest[offset..].split_once('\n').map_or("", |(_, b)| b);
    let raw = &rest[..offset];
    if raw.trim().is_empty() {
        return (fm, body);
    }
    let docs = match YamlLoader::load_from_str(raw) {
        Ok(v) => v,
        Err(e) => {
            warnings.push(error(e.to_string()));
            return (fm, body);
        }
    };
    let Some(root @ Yaml::Hash(fields)) = docs.first() else {
        warnings.push(error("Expected a YAML mapping".into()));
        return (fm, body);
    };
    fm.extra_json = serde_json::to_string(&YamlAsJson(root)).unwrap_or_else(|_| "{}".to_owned());
    for (key, y) in fields {
        let key = tr_ascii(key.as_str().unwrap_or_default());
        let boolean = || scalar(y).and_then(|s| s.to_ascii_lowercase().parse().ok());
        match key.as_str() {
            "title" | "baslik" | "bslk" => fm.title = scalar(y),
            "tags" | "tag" => {
                for value in values(y) {
                    for tag in value.split(|c: char| c == ',' || c.is_whitespace()) {
                        let tag = tag.trim_start_matches('#');
                        if !tag.is_empty() {
                            fm.tags.push(tag.into())
                        }
                    }
                }
            }
            "aliases" | "alias" => fm.aliases.extend(values(y)),
            "permalink" | "slug" => fm.permalink = scalar(y),
            "is_concept" => fm.is_concept = boolean().unwrap_or(false),
            "draft" => fm.draft = boolean().unwrap_or(false),
            "publish" => fm.publish = boolean(),
            "course_code" | "course_codes" | "ders_kodu" => fm.course_codes.extend(values(y)),
            "ders" | "course" => {
                fm.ders = scalar(y);
                fm.course_codes.extend(values(y))
            }
            "konu" => fm.konu = scalar(y),
            "created" | "date" | "tarih" | "updated" | "modified" | "lastmod" => {
                let date = scalar(y).map(|s| {
                    normalize_date(&s).unwrap_or_else(|| {
                        let raw = y.as_str().unwrap_or(&s).to_owned();
                        warnings.push(BuildWarning::InvalidFrontmatterDate {
                            source_path: path.into(),
                            raw: raw.clone(),
                        });
                        raw
                    })
                });
                if matches!(key.as_str(), "created" | "date" | "tarih") {
                    fm.created = date
                } else {
                    fm.updated = date
                }
            }
            "cssclasses" | "cssclass" => fm.cssclasses.extend(values(y)),
            "etkilesim" | "interactive" => {
                fm.etkilesim = scalar(y)
                    .is_some_and(|s| matches!(tr_ascii(&s).as_str(), "true" | "evet" | "1"))
            }
            "audio" => fm.audio = scalar(y),
            "prerequisites" => fm.prerequisites = values(y),
            "recommended_order" => fm.recommended_order = scalar(y).and_then(|s| s.parse().ok()),
            _ => {}
        }
    }
    (fm, body)
}
