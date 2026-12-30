#![forbid(unsafe_code)]

use crate::contract::{
    BUNDLE_SCHEMA_VERSION, BundleError, BundleErrorCode, BundleIndex, BundleLimits, BundleManifest,
    DeltaPlan, ManifestFileEntry, TrustStore, compute_delta_from_index, digest_to_hex,
    validate_quiz_module_id, validate_utc_timestamp,
};
use base64::Engine as _;
use ed25519_compact::Signature;
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::{BufReader, Cursor, Read, Seek, Write};
use std::path::Path;
use zip::ZipArchive;

const SYMLINK_MODE_MASK: u32 = 0o170000;
const SYMLINK_MODE_VALUE: u32 = 0o120000;
const ZIP_BOMB_RATIO_THRESHOLD: u64 = 1024 * 1024;

#[derive(Debug, Clone)]
pub struct VerifiedBundle {
    pub manifest: BundleManifest,
    entries: BTreeMap<String, Vec<u8>>,
}

impl VerifiedBundle {
    pub fn read_index(&self) -> Result<BundleIndex, BundleError> {
        let bytes = self
            .entries
            .get("index.json")
            .ok_or_else(|| BundleError::new(BundleErrorCode::MissingEntry, "missing index.json"))?;
        serde_json::from_slice(bytes)
            .map_err(|e| BundleError::new(BundleErrorCode::InvalidManifest, e.to_string()))
    }

    pub fn read_note_markdown(&self, note_id: &str) -> Result<String, BundleError> {
        let key = format!("notes/{note_id}.md");
        let bytes = self.entries.get(&key).ok_or_else(|| {
            BundleError::new(BundleErrorCode::MissingEntry, format!("missing {key}"))
        })?;
        String::from_utf8(bytes.clone())
            .map_err(|e| BundleError::new(BundleErrorCode::InvalidArchive, e.to_string()))
    }

    pub fn read_media(&self, path: &str) -> Option<&[u8]> {
        self.entries.get(path).map(Vec::as_slice)
    }

    pub fn read_quiz_json(&self, module_id: &str) -> Result<String, BundleError> {
        validate_quiz_module_id(module_id)?;
        let key = format!("quizzes/{module_id}.json");
        let bytes = self.entries.get(&key).ok_or_else(|| {
            BundleError::new(BundleErrorCode::MissingEntry, format!("missing {key}"))
        })?;
        String::from_utf8(bytes.clone())
            .map_err(|e| BundleError::new(BundleErrorCode::InvalidArchive, e.to_string()))
    }

    pub fn compute_delta(
        &self,
        local_hashes: &BTreeMap<String, String>,
    ) -> Result<DeltaPlan, BundleError> {
        let index = self.read_index()?;
        Ok(compute_delta_from_index(&index, local_hashes))
    }
}

pub struct StreamingVerifiedBundle {
    pub manifest: BundleManifest,
    archive: ZipArchive<BufReader<fs::File>>,
    name_to_index: BTreeMap<String, usize>,
    limits: BundleLimits,
}

impl StreamingVerifiedBundle {
    fn find_manifest_entry(&self, archive_path: &str) -> Result<&ManifestFileEntry, BundleError> {
        self.manifest
            .files
            .iter()
            .find(|e| e.path == archive_path)
            .ok_or_else(|| {
                BundleError::new(
                    BundleErrorCode::MissingEntry,
                    format!("missing manifested entry: {archive_path}"),
                )
            })
    }

    fn read_verified_entry(&mut self, archive_path: &str) -> Result<Vec<u8>, BundleError> {
        let mut buf = Vec::new();
        self.copy_entry_to_writer(archive_path, &mut buf)?;
        Ok(buf)
    }

    pub fn read_index(&mut self) -> Result<BundleIndex, BundleError> {
        let bytes = self.read_verified_entry("index.json")?;
        serde_json::from_slice(&bytes)
            .map_err(|e| BundleError::new(BundleErrorCode::InvalidManifest, e.to_string()))
    }

    pub fn read_note_markdown(&mut self, note_id: &str) -> Result<String, BundleError> {
        let key = format!("notes/{note_id}.md");
        let bytes = self.read_verified_entry(&key)?;
        String::from_utf8(bytes)
            .map_err(|e| BundleError::new(BundleErrorCode::InvalidArchive, e.to_string()))
    }

    pub fn read_quiz_json(&mut self, module_id: &str) -> Result<String, BundleError> {
        validate_quiz_module_id(module_id)?;
        let key = format!("quizzes/{module_id}.json");
        let bytes = self.read_verified_entry(&key)?;
        String::from_utf8(bytes)
            .map_err(|e| BundleError::new(BundleErrorCode::InvalidArchive, e.to_string()))
    }

    pub fn copy_entry_to_writer<W: Write>(
        &mut self,
        archive_path: &str,
        writer: &mut W,
    ) -> Result<u64, BundleError> {
        validate_entry_path(archive_path)?;
        let expected = self.find_manifest_entry(archive_path)?;
        let expected_size = expected.size_bytes;
        let expected_sha = expected.sha256.clone();
        let idx = *self.name_to_index.get(archive_path).ok_or_else(|| {
            BundleError::new(
                BundleErrorCode::MissingEntry,
                format!("missing archive entry: {archive_path}"),
            )
        })?;
        let entry = self
            .archive
            .by_index(idx)
            .map_err(|e| BundleError::new(BundleErrorCode::InvalidArchive, e.to_string()))?;
        let comp = entry.compressed_size();
        let (actual_size, actual_sha) = stream_entry_checked(
            entry,
            writer,
            self.limits.max_entry_bytes,
            comp,
            self.limits.max_compression_ratio,
        )?;
        verify_size_and_hash(
            archive_path,
            expected_size,
            &expected_sha,
            actual_size,
            &actual_sha,
        )?;
        Ok(actual_size)
    }

    pub fn compute_delta(
        &mut self,
        local_hashes: &BTreeMap<String, String>,
    ) -> Result<DeltaPlan, BundleError> {
        let index = self.read_index()?;
        Ok(compute_delta_from_index(&index, local_hashes))
    }
}

fn validate_entry_path(name: &str) -> Result<(), BundleError> {
    if name.is_empty()
        || name.starts_with('/')
        || name.contains('\\')
        || name.contains('\0')
        || name.ends_with('/')
    {
        return Err(BundleError::new(
            BundleErrorCode::PathTraversal,
            format!("invalid archive path: {name}"),
        ));
    }
    let bytes = name.as_bytes();
    if bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' {
        return Err(BundleError::new(
            BundleErrorCode::PathTraversal,
            format!("drive prefix rejected: {name}"),
        ));
    }
    for seg in name.split('/') {
        if seg.is_empty() || seg == "." || seg == ".." {
            return Err(BundleError::new(
                BundleErrorCode::PathTraversal,
                format!("unsafe path segment in: {name}"),
            ));
        }
    }
    Ok(())
}

fn read_bounded<R: Read>(
    mut reader: R,
    size_hint: u64,
    max_bytes: u64,
    compressed_size: u64,
    max_ratio: u32,
    compute_hash: bool,
) -> Result<(Vec<u8>, String), BundleError> {
    let prealloc_cap = max_bytes.min(
        compressed_size
            .saturating_mul(u64::from(max_ratio))
            .max(4096),
    );
    let mut buf = Vec::with_capacity(size_hint.min(prealloc_cap) as usize);
    let mut chunk = [0u8; 32 * 1024];
    let mut total = 0u64;
    let mut hasher = compute_hash.then(Sha256::new);
    loop {
        let n = match reader.read(&mut chunk) {
            Ok(n) => n,
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(e.into()),
        };
        if n == 0 {
            break;
        }
        total = total.saturating_add(n as u64);
        if total > max_bytes {
            return Err(BundleError::new(
                BundleErrorCode::LimitsExceeded,
                format!("entry exceeded max_entry_bytes ({max_bytes})"),
            ));
        }
        if total > ZIP_BOMB_RATIO_THRESHOLD {
            let denom = compressed_size.max(1);
            if total / denom > u64::from(max_ratio) {
                return Err(BundleError::new(
                    BundleErrorCode::ZipBombDetected,
                    format!("compression ratio exceeded {max_ratio}x"),
                ));
            }
        }
        if let Some(h) = &mut hasher {
            h.update(&chunk[..n]);
        }
        buf.extend_from_slice(&chunk[..n]);
    }
    let hex = hasher
        .map(|h| digest_to_hex(&h.finalize()))
        .unwrap_or_default();
    Ok((buf, hex))
}

fn stream_entry_checked<R: Read, W: Write>(
    mut reader: R,
    writer: &mut W,
    max_bytes: u64,
    compressed_size: u64,
    max_ratio: u32,
) -> Result<(u64, String), BundleError> {
    let mut chunk = [0u8; 32 * 1024];
    let mut total = 0u64;
    let mut hasher = Sha256::new();
    loop {
        let n = match reader.read(&mut chunk) {
            Ok(n) => n,
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(e.into()),
        };
        if n == 0 {
            break;
        }
        total = total.saturating_add(n as u64);
        if total > max_bytes {
            return Err(BundleError::new(
                BundleErrorCode::LimitsExceeded,
                format!("entry exceeded max_entry_bytes ({max_bytes})"),
            ));
        }
        if total > ZIP_BOMB_RATIO_THRESHOLD {
            let denom = compressed_size.max(1);
            if total / denom > u64::from(max_ratio) {
                return Err(BundleError::new(
                    BundleErrorCode::ZipBombDetected,
                    format!("compression ratio exceeded {max_ratio}x"),
                ));
            }
        }
        hasher.update(&chunk[..n]);
        writer.write_all(&chunk[..n])?;
    }
    Ok((total, digest_to_hex(&hasher.finalize())))
}

fn verify_size_and_hash(
    path: &str,
    expected_size: u64,
    expected_sha: &str,
    actual_size: u64,
    actual_sha: &str,
) -> Result<(), BundleError> {
    if actual_size != expected_size {
        return Err(BundleError::new(
            BundleErrorCode::SizeMismatch,
            format!("size mismatch for {path}: expected {expected_size}, got {actual_size}"),
        ));
    }
    if actual_sha != expected_sha {
        return Err(BundleError::new(
            BundleErrorCode::HashMismatch,
            format!("hash mismatch for {path}"),
        ));
    }
    Ok(())
}

fn decode_signature(raw: &[u8]) -> Result<Signature, BundleError> {
    if raw.len() == 64 {
        return Signature::from_slice(raw)
            .map_err(|e| BundleError::new(BundleErrorCode::InvalidSignature, e.to_string()));
    }
    let text = std::str::from_utf8(raw)
        .map_err(|e| BundleError::new(BundleErrorCode::InvalidSignature, e.to_string()))?;
    let decoded = base64::engine::general_purpose::STANDARD
        .decode(text.trim())
        .map_err(|e| BundleError::new(BundleErrorCode::InvalidSignature, e.to_string()))?;
    Signature::from_slice(&decoded)
        .map_err(|e| BundleError::new(BundleErrorCode::InvalidSignature, e.to_string()))
}

fn validate_archive_header<R: Read + Seek>(
    archive: &mut ZipArchive<R>,
    trust_store: &TrustStore,
    limits: &BundleLimits,
    current_version_code: Option<u64>,
) -> Result<(BundleManifest, BTreeMap<String, usize>, u64), BundleError> {
    let count = archive.len();
    if count as u64 > u64::from(limits.max_entry_count) {
        return Err(BundleError::new(
            BundleErrorCode::LimitsExceeded,
            format!(
                "archive entry count {count} exceeds limit {}",
                limits.max_entry_count
            ),
        ));
    }

    let mut name_to_index: BTreeMap<String, usize> = BTreeMap::new();
    for i in 0..count {
        let entry = archive
            .by_index_raw(i)
            .map_err(|e| BundleError::new(BundleErrorCode::InvalidArchive, e.to_string()))?;
        let name = entry.name().to_owned();
        validate_entry_path(&name)?;
        if let Some(mode) = entry.unix_mode()
            && (mode & SYMLINK_MODE_MASK) == SYMLINK_MODE_VALUE
        {
            return Err(BundleError::new(
                BundleErrorCode::SymlinkRejected,
                format!("symlink entry rejected: {name}"),
            ));
        }
        if name_to_index.insert(name.clone(), i).is_some() {
            return Err(BundleError::new(
                BundleErrorCode::DuplicateEntry,
                format!("duplicate entry: {name}"),
            ));
        }
    }

    let manifest_idx = *name_to_index.get("manifest.json").ok_or_else(|| {
        BundleError::new(BundleErrorCode::MissingManifest, "missing manifest.json")
    })?;
    let sig_idx = *name_to_index.get("manifest.sig").ok_or_else(|| {
        BundleError::new(BundleErrorCode::MissingSignature, "missing manifest.sig")
    })?;

    let (manifest_bytes, _) = {
        let entry = archive
            .by_index(manifest_idx)
            .map_err(|e| BundleError::new(BundleErrorCode::InvalidArchive, e.to_string()))?;
        let comp = entry.compressed_size();
        let size = entry.size();
        read_bounded(
            entry,
            size,
            limits.max_manifest_bytes,
            comp,
            limits.max_compression_ratio,
            false,
        )?
    };

    let (sig_bytes, _) = {
        let entry = archive
            .by_index(sig_idx)
            .map_err(|e| BundleError::new(BundleErrorCode::InvalidArchive, e.to_string()))?;
        let comp = entry.compressed_size();
        let size = entry.size();
        read_bounded(entry, size, 1024, comp, limits.max_compression_ratio, false)?
    };

    let manifest: BundleManifest = serde_json::from_slice(&manifest_bytes)
        .map_err(|e| BundleError::new(BundleErrorCode::InvalidManifest, e.to_string()))?;
    if manifest.schema_version != BUNDLE_SCHEMA_VERSION {
        return Err(BundleError::new(
            BundleErrorCode::InvalidManifest,
            format!("unsupported schema_version: {}", manifest.schema_version),
        ));
    }
    validate_utc_timestamp(&manifest.created_utc)?;

    let pk = trust_store.get(&manifest.key_id).ok_or_else(|| {
        BundleError::new(
            BundleErrorCode::UntrustedKey,
            format!("untrusted key_id: {}", manifest.key_id),
        )
    })?;
    let sig = decode_signature(&sig_bytes)?;
    pk.verify(&manifest_bytes, &sig)
        .map_err(|e| BundleError::new(BundleErrorCode::InvalidSignature, e.to_string()))?;

    if let Some(current) = current_version_code
        && manifest.version_code <= current
    {
        return Err(BundleError::new(
            BundleErrorCode::DowngradeRejected,
            format!(
                "version_code {} <= current {}",
                manifest.version_code, current
            ),
        ));
    }

    let mut manifested_paths = BTreeSet::new();
    for entry in &manifest.files {
        validate_entry_path(&entry.path)?;
        if entry.path == "manifest.json" || entry.path == "manifest.sig" {
            return Err(BundleError::new(
                BundleErrorCode::InvalidManifest,
                "manifest must not list manifest.json or manifest.sig",
            ));
        }
        if !manifested_paths.insert(entry.path.as_str()) {
            return Err(BundleError::new(
                BundleErrorCode::DuplicateEntry,
                format!("duplicate manifest entry: {}", entry.path),
            ));
        }
    }

    for name in name_to_index.keys() {
        if name == "manifest.json" || name == "manifest.sig" {
            continue;
        }
        if !manifested_paths.contains(name.as_str()) {
            return Err(BundleError::new(
                BundleErrorCode::UnlistedEntry,
                format!("unlisted archive entry: {name}"),
            ));
        }
    }

    let header_bytes = (manifest_bytes.len() + sig_bytes.len()) as u64;
    Ok((manifest, name_to_index, header_bytes))
}

fn check_manifest_counts(
    manifest: &BundleManifest,
    actual_notes: u32,
    actual_media: u32,
    actual_quizzes: u32,
) -> Result<(), BundleError> {
    if actual_notes != manifest.note_count
        || actual_media != manifest.media_count
        || actual_quizzes != manifest.quiz_count
    {
        return Err(BundleError::new(
            BundleErrorCode::InvalidManifest,
            format!(
                "manifest counts mismatch: expected notes={} media={} quizzes={}, got notes={actual_notes} media={actual_media} quizzes={actual_quizzes}",
                manifest.note_count, manifest.media_count, manifest.quiz_count
            ),
        ));
    }
    Ok(())
}

pub fn verify_bundle_streaming_file(
    path: &Path,
    trust_store: &TrustStore,
    limits: &BundleLimits,
    current_version_code: Option<u64>,
) -> Result<StreamingVerifiedBundle, BundleError> {
    let file = fs::File::open(path)?;
    let file_len = file.metadata()?.len();
    if file_len > limits.max_archive_bytes {
        return Err(BundleError::new(
            BundleErrorCode::LimitsExceeded,
            format!(
                "archive exceeds max_archive_bytes ({})",
                limits.max_archive_bytes
            ),
        ));
    }
    let mut archive = ZipArchive::new(BufReader::new(file))
        .map_err(|e| BundleError::new(BundleErrorCode::InvalidArchive, e.to_string()))?;
    let (manifest, name_to_index, header_bytes) =
        validate_archive_header(&mut archive, trust_store, limits, current_version_code)?;

    let mut total_uncompressed = header_bytes;
    let mut actual_notes = 0u32;
    let mut actual_media = 0u32;
    let mut actual_quizzes = 0u32;
    let mut sink = std::io::sink();

    for expected in &manifest.files {
        let Some(&idx) = name_to_index.get(&expected.path) else {
            return Err(BundleError::new(
                BundleErrorCode::MissingEntry,
                format!("missing manifested entry: {}", expected.path),
            ));
        };
        let entry = archive
            .by_index(idx)
            .map_err(|e| BundleError::new(BundleErrorCode::InvalidArchive, e.to_string()))?;
        let comp = entry.compressed_size();
        let remaining = limits
            .max_total_uncompressed_bytes
            .saturating_sub(total_uncompressed);
        let cap = limits.max_entry_bytes.min(remaining);
        let (actual_size, actual_sha) =
            stream_entry_checked(entry, &mut sink, cap, comp, limits.max_compression_ratio)?;
        total_uncompressed = total_uncompressed.saturating_add(actual_size);
        verify_size_and_hash(
            &expected.path,
            expected.size_bytes,
            &expected.sha256,
            actual_size,
            &actual_sha,
        )?;
        if expected.path.starts_with("notes/") && expected.path.ends_with(".md") {
            actual_notes += 1;
        } else if expected.path.starts_with("media/") {
            actual_media += 1;
        } else if expected.path.starts_with("quizzes/") && expected.path.ends_with(".json") {
            actual_quizzes += 1;
        }
    }

    check_manifest_counts(&manifest, actual_notes, actual_media, actual_quizzes)?;
    Ok(StreamingVerifiedBundle {
        manifest,
        archive,
        name_to_index,
        limits: limits.clone(),
    })
}

pub fn verify_bundle_file(
    path: &Path,
    trust_store: &TrustStore,
    limits: &BundleLimits,
    current_version_code: Option<u64>,
) -> Result<VerifiedBundle, BundleError> {
    let file = fs::File::open(path)?;
    let file_len = file.metadata()?.len();
    if file_len > limits.max_archive_bytes {
        return Err(BundleError::new(
            BundleErrorCode::LimitsExceeded,
            format!(
                "archive exceeds max_archive_bytes ({})",
                limits.max_archive_bytes
            ),
        ));
    }
    let archive = ZipArchive::new(BufReader::new(file))
        .map_err(|e| BundleError::new(BundleErrorCode::InvalidArchive, e.to_string()))?;
    verify_archive(archive, trust_store, limits, current_version_code)
}

pub fn verify_bundle_bytes(
    bytes: &[u8],
    trust_store: &TrustStore,
    limits: &BundleLimits,
    current_version_code: Option<u64>,
) -> Result<VerifiedBundle, BundleError> {
    if bytes.len() as u64 > limits.max_archive_bytes {
        return Err(BundleError::new(
            BundleErrorCode::LimitsExceeded,
            format!(
                "archive exceeds max_archive_bytes ({})",
                limits.max_archive_bytes
            ),
        ));
    }
    let archive = ZipArchive::new(Cursor::new(bytes))
        .map_err(|e| BundleError::new(BundleErrorCode::InvalidArchive, e.to_string()))?;
    verify_archive(archive, trust_store, limits, current_version_code)
}

fn verify_archive<R: Read + Seek>(
    mut archive: ZipArchive<R>,
    trust_store: &TrustStore,
    limits: &BundleLimits,
    current_version_code: Option<u64>,
) -> Result<VerifiedBundle, BundleError> {
    let (manifest, name_to_index, header_bytes) =
        validate_archive_header(&mut archive, trust_store, limits, current_version_code)?;

    let mut total_uncompressed = header_bytes;
    let mut verified_entries = BTreeMap::new();
    let mut actual_notes = 0u32;
    let mut actual_media = 0u32;
    let mut actual_quizzes = 0u32;

    for expected in &manifest.files {
        let Some(&idx) = name_to_index.get(&expected.path) else {
            return Err(BundleError::new(
                BundleErrorCode::MissingEntry,
                format!("missing manifested entry: {}", expected.path),
            ));
        };
        let entry = archive
            .by_index(idx)
            .map_err(|e| BundleError::new(BundleErrorCode::InvalidArchive, e.to_string()))?;
        let comp = entry.compressed_size();
        let size = entry.size();
        let remaining = limits
            .max_total_uncompressed_bytes
            .saturating_sub(total_uncompressed);
        let cap = limits.max_entry_bytes.min(remaining);
        let (data, actual_sha) =
            read_bounded(entry, size, cap, comp, limits.max_compression_ratio, true)?;
        total_uncompressed = total_uncompressed.saturating_add(data.len() as u64);
        verify_size_and_hash(
            &expected.path,
            expected.size_bytes,
            &expected.sha256,
            data.len() as u64,
            &actual_sha,
        )?;
        if expected.path.starts_with("notes/") && expected.path.ends_with(".md") {
            actual_notes += 1;
        } else if expected.path.starts_with("media/") {
            actual_media += 1;
        } else if expected.path.starts_with("quizzes/") && expected.path.ends_with(".json") {
            actual_quizzes += 1;
        }
        verified_entries.insert(expected.path.clone(), data);
    }

    check_manifest_counts(&manifest, actual_notes, actual_media, actual_quizzes)?;
    Ok(VerifiedBundle {
        manifest,
        entries: verified_entries,
    })
}
