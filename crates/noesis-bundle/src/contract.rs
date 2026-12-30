#![forbid(unsafe_code)]

use base64::Engine as _;
use ed25519_compact::{KeyPair, PublicKey, Seed, Signature};
use noesis_core::{BacklinkRef, HeadingEntry, NoteLink, VaultGraph};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;
use std::io::Read;
use thiserror::Error;

pub const BUNDLE_SCHEMA_VERSION: u32 = 2;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BundleErrorCode {
    InvalidArchive,
    PathTraversal,
    SymlinkRejected,
    DuplicateEntry,
    UnlistedEntry,
    MissingEntry,
    ZipBombDetected,
    LimitsExceeded,
    MissingManifest,
    MissingSignature,
    InvalidManifest,
    InvalidSignature,
    UntrustedKey,
    PrivateKeyRejected,
    HashMismatch,
    SizeMismatch,
    DowngradeRejected,
    InvalidTimestamp,
    Io,
}

#[derive(Debug, Error)]
#[error("{code:?}: {message}")]
pub struct BundleError {
    pub code: BundleErrorCode,
    pub message: String,
}

impl BundleError {
    pub fn new(code: BundleErrorCode, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
        }
    }
}

impl From<std::io::Error> for BundleError {
    fn from(err: std::io::Error) -> Self {
        Self::new(BundleErrorCode::Io, err.to_string())
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ManifestFileEntry {
    pub path: String,
    pub sha256: String,
    pub size_bytes: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ExternalMediaEntry {
    pub path: String,
    pub sha256: String,
    pub size_bytes: u64,
    pub mime: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BundleManifest {
    pub schema_version: u32,
    pub bundle_id: String,
    pub version_code: u64,
    pub created_utc: String,
    pub key_id: String,
    pub note_count: u32,
    pub media_count: u32,
    #[serde(default)]
    pub quiz_count: u32,
    pub course_index: BTreeMap<String, Vec<String>>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub quiz_index: BTreeMap<String, String>,
    pub files: Vec<ManifestFileEntry>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub external_media: Vec<ExternalMediaEntry>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BundleNoteMeta {
    pub note_id: String,
    pub vault_path: String,
    pub slug: String,
    pub simple_slug: String,
    pub title: String,
    pub course_codes: Vec<String>,
    pub tags: Vec<String>,
    pub aliases: Vec<String>,
    pub headings: Vec<HeadingEntry>,
    pub outgoing_links: Vec<NoteLink>,
    pub backlinks: Vec<BacklinkRef>,
    pub word_count: u32,
    pub md_sha256: String,
    pub updated: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BundleIndex {
    pub schema_version: u32,
    pub notes: Vec<BundleNoteMeta>,
    pub graph: VaultGraph,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BundleLimits {
    pub max_archive_bytes: u64,
    pub max_entry_count: u32,
    pub max_entry_bytes: u64,
    pub max_total_uncompressed_bytes: u64,
    pub max_compression_ratio: u32,
    pub max_manifest_bytes: u64,
}

impl Default for BundleLimits {
    fn default() -> Self {
        Self {
            max_archive_bytes: 64 * 1024 * 1024,
            max_entry_count: 10_000,
            max_entry_bytes: 32 * 1024 * 1024,
            max_total_uncompressed_bytes: 256 * 1024 * 1024,
            max_compression_ratio: 100,
            max_manifest_bytes: 4 * 1024 * 1024,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PublicKeyRecord {
    pub key_id: String,
    pub public_key_base64: String,
}

impl PublicKeyRecord {
    pub fn from_json_str(raw: &str) -> Result<Self, BundleError> {
        let val: Value = serde_json::from_str(raw)
            .map_err(|e| BundleError::new(BundleErrorCode::InvalidManifest, e.to_string()))?;
        reject_private_fields(&val)?;
        let rec: Self = serde_json::from_value(val)
            .map_err(|e| BundleError::new(BundleErrorCode::InvalidManifest, e.to_string()))?;
        rec.decode_public_key()?;
        Ok(rec)
    }

    pub fn decode_public_key(&self) -> Result<PublicKey, BundleError> {
        let bytes = base64::engine::general_purpose::STANDARD
            .decode(self.public_key_base64.trim())
            .map_err(|e| BundleError::new(BundleErrorCode::InvalidSignature, e.to_string()))?;
        PublicKey::from_slice(&bytes)
            .map_err(|e| BundleError::new(BundleErrorCode::InvalidSignature, e.to_string()))
    }
}

fn reject_private_fields(val: &Value) -> Result<(), BundleError> {
    match val {
        Value::Object(map) => {
            for (k, v) in map {
                let lower = k.to_ascii_lowercase();
                if matches!(lower.as_str(), "seed" | "secret" | "secret_key" | "private")
                    || lower.contains("seed")
                    || lower.contains("secret")
                    || (lower.contains("private") && lower.contains("key"))
                {
                    return Err(BundleError::new(
                        BundleErrorCode::PrivateKeyRejected,
                        format!("forbidden key field in public key json: {k}"),
                    ));
                }
                reject_private_fields(v)?;
            }
        }
        Value::Array(arr) => {
            for item in arr {
                reject_private_fields(item)?;
            }
        }
        _ => {}
    }
    Ok(())
}

#[derive(Debug, Clone, Default)]
pub struct TrustStore {
    keys: BTreeMap<String, PublicKey>,
}

impl TrustStore {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_record(&mut self, record: &PublicKeyRecord) -> Result<(), BundleError> {
        let pk = record.decode_public_key()?;
        self.keys.insert(record.key_id.clone(), pk);
        Ok(())
    }

    pub fn add_json_str(&mut self, raw: &str) -> Result<(), BundleError> {
        let rec = PublicKeyRecord::from_json_str(raw)?;
        self.add_record(&rec)
    }

    pub fn get(&self, key_id: &str) -> Option<&PublicKey> {
        self.keys.get(key_id)
    }
}

pub struct SigningKeyPair {
    pub key_id: String,
    pair: KeyPair,
}

impl SigningKeyPair {
    pub fn generate(key_id: impl Into<String>) -> Self {
        Self {
            key_id: key_id.into(),
            pair: KeyPair::generate(),
        }
    }

    pub fn from_seed_bytes(key_id: impl Into<String>, seed: [u8; 32]) -> Self {
        Self {
            key_id: key_id.into(),
            pair: KeyPair::from_seed(Seed::new(seed)),
        }
    }

    pub fn seed_bytes(&self) -> [u8; 32] {
        let mut out = [0u8; 32];
        out.copy_from_slice(self.pair.sk.seed().as_ref());
        out
    }

    pub fn public_record(&self) -> PublicKeyRecord {
        PublicKeyRecord {
            key_id: self.key_id.clone(),
            public_key_base64: base64::engine::general_purpose::STANDARD
                .encode(self.pair.pk.as_ref()),
        }
    }

    pub fn sign_bytes(&self, payload: &[u8]) -> [u8; 64] {
        let sig: Signature = self.pair.sk.sign(payload, None);
        let mut out = [0u8; 64];
        out.copy_from_slice(sig.as_ref());
        out
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct DeltaPlan {
    pub added_note_ids: Vec<String>,
    pub changed_note_ids: Vec<String>,
    pub removed_note_ids: Vec<String>,
    pub unchanged_note_ids: Vec<String>,
}

pub fn compute_delta_from_index(
    index: &BundleIndex,
    local_hashes: &BTreeMap<String, String>,
) -> DeltaPlan {
    let mut plan = DeltaPlan::default();
    let mut remote_map = BTreeMap::new();
    for meta in &index.notes {
        remote_map.insert(meta.note_id.as_str(), meta.md_sha256.as_str());
    }
    for (note_id, remote_hash) in &remote_map {
        match local_hashes.get(*note_id) {
            None => plan.added_note_ids.push((*note_id).to_owned()),
            Some(local_hash) if local_hash.as_str() == *remote_hash => {
                plan.unchanged_note_ids.push((*note_id).to_owned())
            }
            Some(_) => plan.changed_note_ids.push((*note_id).to_owned()),
        }
    }
    for local_id in local_hashes.keys() {
        if !remote_map.contains_key(local_id.as_str()) {
            plan.removed_note_ids.push(local_id.clone());
        }
    }
    plan
}

pub(crate) const HEX: &[u8; 16] = b"0123456789abcdef";

pub(crate) fn digest_to_hex(digest: &[u8]) -> String {
    let mut hex = String::with_capacity(digest.len() * 2);
    for &b in digest {
        hex.push(HEX[(b >> 4) as usize] as char);
        hex.push(HEX[(b & 0x0f) as usize] as char);
    }
    hex
}

pub fn sha256_hex(bytes: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    digest_to_hex(&Sha256::digest(bytes))
}

pub fn sha256_reader<R: Read>(mut reader: R) -> Result<(String, u64), BundleError> {
    use sha2::{Digest, Sha256};
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 32 * 1024];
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
    }
    Ok((digest_to_hex(&hasher.finalize()), total))
}

pub fn validate_utc_timestamp(ts: &str) -> Result<(), BundleError> {
    let b = ts.as_bytes();
    let fmt_ok = b.len() == 20
        && b[0..4].iter().all(u8::is_ascii_digit)
        && b[4] == b'-'
        && b[5..7].iter().all(u8::is_ascii_digit)
        && b[7] == b'-'
        && b[8..10].iter().all(u8::is_ascii_digit)
        && b[10] == b'T'
        && b[11..13].iter().all(u8::is_ascii_digit)
        && b[13] == b':'
        && b[14..16].iter().all(u8::is_ascii_digit)
        && b[16] == b':'
        && b[17..19].iter().all(u8::is_ascii_digit)
        && b[19] == b'Z';
    let bounds_ok = if fmt_ok {
        let year = ts[0..4].parse::<u32>().unwrap_or(0);
        let month = ts[5..7].parse::<u32>().unwrap_or(0);
        let day = ts[8..10].parse::<u32>().unwrap_or(0);
        let hour = ts[11..13].parse::<u32>().unwrap_or(99);
        let min = ts[14..16].parse::<u32>().unwrap_or(99);
        let sec = ts[17..19].parse::<u32>().unwrap_or(99);
        let leap =
            year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400));
        let max_day = match month {
            1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
            4 | 6 | 9 | 11 => 30,
            2 if leap => 29,
            2 => 28,
            _ => 0,
        };
        year >= 1 && (1..=max_day).contains(&day) && hour <= 23 && min <= 59 && sec <= 59
    } else {
        false
    };
    if fmt_ok && bounds_ok {
        Ok(())
    } else {
        Err(BundleError::new(
            BundleErrorCode::InvalidTimestamp,
            format!("expected RFC3339 UTC timestamp YYYY-MM-DDTHH:MM:SSZ, got: {ts}"),
        ))
    }
}

pub(crate) fn validate_quiz_module_id(module_id: &str) -> Result<(), BundleError> {
    if module_id.is_empty()
        || !module_id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
    {
        return Err(BundleError::new(
            BundleErrorCode::PathTraversal,
            format!("invalid quiz module_id: {module_id}"),
        ));
    }
    Ok(())
}
