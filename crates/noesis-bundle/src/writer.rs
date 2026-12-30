#![forbid(unsafe_code)]

use crate::contract::{
    BUNDLE_SCHEMA_VERSION, BundleError, BundleErrorCode, BundleIndex, BundleLimits, BundleManifest,
    BundleNoteMeta, ExternalMediaEntry, ManifestFileEntry, SigningKeyPair, TrustStore,
    digest_to_hex, sha256_hex, sha256_reader, validate_quiz_module_id, validate_utc_timestamp,
};
use crate::verifier::verify_bundle_streaming_file;
use noesis_core::{VaultBuildOutput, nfc, slugify_file_path};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fs;
use std::io::{BufReader, BufWriter, Cursor, Read, Seek, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, DateTime, ZipWriter};

static TMP_SEQ: AtomicU64 = AtomicU64::new(1);

#[derive(Debug, Clone)]
pub enum BundleMediaSource {
    Bytes(Vec<u8>),
    File(PathBuf),
}

#[derive(Debug, Clone)]
pub struct BundleMediaInput {
    pub vault_path: String,
    pub source: BundleMediaSource,
}

impl BundleMediaInput {
    pub fn from_bytes(vault_path: impl Into<String>, bytes: Vec<u8>) -> Self {
        Self {
            vault_path: vault_path.into(),
            source: BundleMediaSource::Bytes(bytes),
        }
    }

    pub fn from_file(vault_path: impl Into<String>, path: impl Into<PathBuf>) -> Self {
        Self {
            vault_path: vault_path.into(),
            source: BundleMediaSource::File(path.into()),
        }
    }
}

#[derive(Debug, Clone)]
pub struct BundleQuizInput {
    pub module_id: String,
    pub course_code: String,
    pub source: BundleMediaSource,
}

impl BundleQuizInput {
    pub fn from_bytes(
        module_id: impl Into<String>,
        course_code: impl Into<String>,
        bytes: Vec<u8>,
    ) -> Self {
        Self {
            module_id: module_id.into(),
            course_code: course_code.into(),
            source: BundleMediaSource::Bytes(bytes),
        }
    }

    pub fn from_file(
        module_id: impl Into<String>,
        course_code: impl Into<String>,
        path: impl Into<PathBuf>,
    ) -> Self {
        Self {
            module_id: module_id.into(),
            course_code: course_code.into(),
            source: BundleMediaSource::File(path.into()),
        }
    }
}

pub struct BundleWriteInput<'a> {
    pub bundle_id: String,
    pub version_code: u64,
    pub created_utc: String,
    pub vault: &'a VaultBuildOutput,
    pub raw_markdown_by_path: &'a BTreeMap<String, String>,
    pub media: &'a [BundleMediaInput],
    pub quizzes: &'a [BundleQuizInput],
    pub external_media: &'a [ExternalMediaEntry],
    pub signing_key: &'a SigningKeyPair,
}

enum PayloadItem<'a> {
    Index,
    Note(&'a str),
    Media {
        source: &'a BundleMediaSource,
        expected_sha: String,
        expected_size: u64,
    },
    Quiz {
        source: &'a BundleMediaSource,
        expected_sha: String,
        expected_size: u64,
    },
}

fn fixed_zip_options(method: CompressionMethod) -> SimpleFileOptions {
    let opts = SimpleFileOptions::default()
        .compression_method(method)
        .last_modified_time(DateTime::from_date_and_time(2026, 1, 1, 0, 0, 0).unwrap_or_default())
        .unix_permissions(0o644);
    if method == CompressionMethod::Deflated {
        opts.compression_level(Some(6))
    } else {
        opts
    }
}

fn is_precompressed(path: &str) -> bool {
    let Some((_, ext)) = path.rsplit_once('.') else {
        return false;
    };
    [
        "webp", "avif", "png", "jpg", "jpeg", "gif", "mp4", "webm", "mp3", "ogg", "opus", "m4a",
        "woff2", "zip", "gz", "zst", "pdf",
    ]
    .iter()
    .any(|e| ext.eq_ignore_ascii_case(e))
}

fn source_sha256_and_size(source: &BundleMediaSource) -> Result<(String, u64), BundleError> {
    match source {
        BundleMediaSource::Bytes(bytes) => Ok((sha256_hex(bytes), bytes.len() as u64)),
        BundleMediaSource::File(path) => sha256_reader(BufReader::new(fs::File::open(path)?)),
    }
}

fn stream_file_to_writer<W: Write>(
    archive_path: &str,
    file_path: &Path,
    writer: &mut W,
    expected_sha: &str,
    expected_size: u64,
) -> Result<(), BundleError> {
    let mut reader = BufReader::new(fs::File::open(file_path)?);
    let mut buf = [0u8; 32 * 1024];
    let mut hasher = Sha256::new();
    let mut total = 0u64;
    loop {
        let n = match reader.read(&mut buf) {
            Ok(n) => n,
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(e.into()),
        };
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
        total = total.saturating_add(n as u64);
        writer.write_all(&buf[..n])?;
    }
    if total != expected_size {
        return Err(BundleError::new(
            BundleErrorCode::SizeMismatch,
            format!(
                "size mismatch while writing {archive_path}: expected {expected_size}, got {total}"
            ),
        ));
    }
    let actual_sha = digest_to_hex(&hasher.finalize());
    if actual_sha != expected_sha {
        return Err(BundleError::new(
            BundleErrorCode::HashMismatch,
            format!("hash mismatch while writing {archive_path}"),
        ));
    }
    Ok(())
}

pub fn write_bundle_to_writer<W: Write + Seek>(
    writer: W,
    input: &BundleWriteInput<'_>,
) -> Result<BundleManifest, BundleError> {
    validate_utc_timestamp(&input.created_utc)?;
    if input.bundle_id.trim().is_empty() {
        return Err(BundleError::new(
            BundleErrorCode::InvalidManifest,
            "bundle_id must not be empty",
        ));
    }

    let mut published_notes: Vec<_> = input
        .vault
        .notes
        .iter()
        .filter(|n| n.frontmatter.published())
        .collect();
    published_notes.sort_by(|a, b| a.note_id.cmp(&b.note_id));

    let mut payload_plan: BTreeMap<String, PayloadItem<'_>> = BTreeMap::new();
    let mut files: Vec<ManifestFileEntry> = Vec::new();
    let mut note_metas = Vec::with_capacity(published_notes.len());
    let mut course_index: BTreeMap<String, Vec<String>> = BTreeMap::new();

    for note in &published_notes {
        let raw_md = input
            .raw_markdown_by_path
            .get(&note.vault_path)
            .or_else(|| input.raw_markdown_by_path.get(&note.note_id))
            .ok_or_else(|| {
                BundleError::new(
                    BundleErrorCode::MissingEntry,
                    format!("missing raw markdown for {}", note.vault_path),
                )
            })?;
        let rel = format!("notes/{}.md", note.note_id);
        if payload_plan
            .insert(rel.clone(), PayloadItem::Note(raw_md.as_str()))
            .is_some()
        {
            return Err(BundleError::new(
                BundleErrorCode::DuplicateEntry,
                format!("duplicate note entry: {rel}"),
            ));
        }

        let md_bytes = nfc(raw_md).into_bytes();
        let md_sha256 = sha256_hex(&md_bytes);
        let size_bytes = md_bytes.len() as u64;
        drop(md_bytes);

        files.push(ManifestFileEntry {
            path: rel,
            sha256: md_sha256.clone(),
            size_bytes,
        });

        for code in &note.course_codes {
            course_index
                .entry(code.clone())
                .or_default()
                .push(note.note_id.clone());
        }

        note_metas.push(BundleNoteMeta {
            note_id: note.note_id.clone(),
            vault_path: note.vault_path.clone(),
            slug: note.slug.clone(),
            simple_slug: note.simple_slug.clone(),
            title: note.title.clone(),
            course_codes: note.course_codes.clone(),
            tags: note.tags.clone(),
            aliases: note.frontmatter.aliases.clone(),
            headings: note.headings.clone(),
            outgoing_links: note.outgoing_links.clone(),
            backlinks: note.backlinks.clone(),
            word_count: note.stats.word_count,
            md_sha256,
            updated: note
                .frontmatter
                .updated
                .clone()
                .or_else(|| note.frontmatter.created.clone()),
        });
    }

    for ids in course_index.values_mut() {
        ids.sort();
        ids.dedup();
    }

    let mut media_map: BTreeMap<String, &BundleMediaSource> = BTreeMap::new();
    for media in input.media {
        let slug = slugify_file_path(&media.vault_path, false);
        if slug.is_empty() {
            continue;
        }
        let rel = format!("media/{slug}");
        media_map.insert(rel, &media.source);
    }

    let mut quiz_map: BTreeMap<String, &BundleQuizInput> = BTreeMap::new();
    for quiz in input.quizzes {
        validate_quiz_module_id(&quiz.module_id)?;
        let rel = format!("quizzes/{}.json", quiz.module_id);
        quiz_map.insert(rel, quiz);
    }

    let media_count = u32::try_from(media_map.len()).map_err(|_| {
        BundleError::new(
            BundleErrorCode::LimitsExceeded,
            "media count exceeds u32::MAX",
        )
    })?;
    let quiz_count = u32::try_from(quiz_map.len()).map_err(|_| {
        BundleError::new(
            BundleErrorCode::LimitsExceeded,
            "quiz count exceeds u32::MAX",
        )
    })?;
    let note_count = u32::try_from(published_notes.len()).map_err(|_| {
        BundleError::new(
            BundleErrorCode::LimitsExceeded,
            "note count exceeds u32::MAX",
        )
    })?;

    for (rel, source) in media_map {
        let (sha256, size_bytes) = source_sha256_and_size(source)?;
        files.push(ManifestFileEntry {
            path: rel.clone(),
            sha256: sha256.clone(),
            size_bytes,
        });
        payload_plan.insert(
            rel,
            PayloadItem::Media {
                source,
                expected_sha: sha256,
                expected_size: size_bytes,
            },
        );
    }

    let mut quiz_index: BTreeMap<String, String> = BTreeMap::new();
    for (rel, quiz) in quiz_map {
        let (sha256, size_bytes) = source_sha256_and_size(&quiz.source)?;
        let code = quiz.course_code.trim();
        if !code.is_empty() {
            quiz_index.insert(code.to_owned(), quiz.module_id.clone());
        }
        files.push(ManifestFileEntry {
            path: rel.clone(),
            sha256: sha256.clone(),
            size_bytes,
        });
        payload_plan.insert(
            rel,
            PayloadItem::Quiz {
                source: &quiz.source,
                expected_sha: sha256,
                expected_size: size_bytes,
            },
        );
    }

    let index = BundleIndex {
        schema_version: BUNDLE_SCHEMA_VERSION,
        notes: note_metas,
        graph: input.vault.graph.clone(),
    };
    let index_bytes = serde_json::to_vec(&index)
        .map_err(|e| BundleError::new(BundleErrorCode::InvalidManifest, e.to_string()))?;
    files.push(ManifestFileEntry {
        path: "index.json".into(),
        sha256: sha256_hex(&index_bytes),
        size_bytes: index_bytes.len() as u64,
    });
    payload_plan.insert("index.json".into(), PayloadItem::Index);

    files.sort_by(|a, b| a.path.cmp(&b.path));
    let mut external_media = input.external_media.to_vec();
    external_media.sort_by(|a, b| a.path.cmp(&b.path));

    let manifest = BundleManifest {
        schema_version: BUNDLE_SCHEMA_VERSION,
        bundle_id: input.bundle_id.clone(),
        version_code: input.version_code,
        created_utc: input.created_utc.clone(),
        key_id: input.signing_key.key_id.clone(),
        note_count,
        media_count,
        quiz_count,
        course_index,
        quiz_index,
        files,
        external_media,
    };
    let manifest_bytes = serde_json::to_vec(&manifest)
        .map_err(|e| BundleError::new(BundleErrorCode::InvalidManifest, e.to_string()))?;
    let sig_bytes = input.signing_key.sign_bytes(&manifest_bytes);

    let mut zip = ZipWriter::new(writer);
    let deflate_opts = fixed_zip_options(CompressionMethod::Deflated);
    let stored_opts = fixed_zip_options(CompressionMethod::Stored);

    zip.start_file("manifest.json", deflate_opts)
        .map_err(|e| BundleError::new(BundleErrorCode::InvalidArchive, e.to_string()))?;
    zip.write_all(&manifest_bytes)?;

    zip.start_file("manifest.sig", stored_opts)
        .map_err(|e| BundleError::new(BundleErrorCode::InvalidArchive, e.to_string()))?;
    zip.write_all(&sig_bytes)?;

    for (path, item) in &payload_plan {
        let opts = if matches!(item, PayloadItem::Media { .. }) && is_precompressed(path) {
            stored_opts
        } else {
            deflate_opts
        };
        zip.start_file(path, opts)
            .map_err(|e| BundleError::new(BundleErrorCode::InvalidArchive, e.to_string()))?;
        match item {
            PayloadItem::Index => {
                zip.write_all(&index_bytes)?;
            }
            PayloadItem::Note(raw_md) => {
                let md_bytes = nfc(raw_md).into_bytes();
                zip.write_all(&md_bytes)?;
            }
            PayloadItem::Media {
                source: BundleMediaSource::Bytes(bytes),
                ..
            }
            | PayloadItem::Quiz {
                source: BundleMediaSource::Bytes(bytes),
                ..
            } => {
                zip.write_all(bytes)?;
            }
            PayloadItem::Media {
                source: BundleMediaSource::File(file_path),
                expected_sha,
                expected_size,
            }
            | PayloadItem::Quiz {
                source: BundleMediaSource::File(file_path),
                expected_sha,
                expected_size,
            } => {
                stream_file_to_writer(path, file_path, &mut zip, expected_sha, *expected_size)?;
            }
        }
    }

    zip.finish()
        .map_err(|e| BundleError::new(BundleErrorCode::InvalidArchive, e.to_string()))?;
    Ok(manifest)
}

pub fn write_bundle_bytes(input: &BundleWriteInput<'_>) -> Result<Vec<u8>, BundleError> {
    let mut cursor = Cursor::new(Vec::new());
    write_bundle_to_writer(&mut cursor, input)?;
    Ok(cursor.into_inner())
}

pub fn write_bundle_atomic(
    dest: &Path,
    input: &BundleWriteInput<'_>,
    trust_store: &TrustStore,
    limits: &BundleLimits,
) -> Result<BundleManifest, BundleError> {
    if let Some(parent) = dest.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)?;
    }
    let seq = TMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let tmp_name = format!(
        "{}.tmp.{}.{}",
        dest.file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("bundle.noesis"),
        std::process::id(),
        seq
    );
    let tmp_path = dest.with_file_name(tmp_name);
    {
        let file = fs::File::create(&tmp_path)?;
        let mut writer = BufWriter::new(file);
        if let Err(err) = write_bundle_to_writer(&mut writer, input) {
            drop(writer);
            let _ = fs::remove_file(&tmp_path);
            return Err(err);
        }
        if let Err(err) = writer.flush().and_then(|()| writer.get_ref().sync_all()) {
            drop(writer);
            let _ = fs::remove_file(&tmp_path);
            return Err(err.into());
        }
    }
    let verified = match verify_bundle_streaming_file(&tmp_path, trust_store, limits, None) {
        Ok(v) => v,
        Err(err) => {
            let _ = fs::remove_file(&tmp_path);
            return Err(err);
        }
    };
    if let Err(err) = fs::rename(&tmp_path, dest) {
        let _ = fs::remove_file(&tmp_path);
        return Err(err.into());
    }
    Ok(verified.manifest)
}
