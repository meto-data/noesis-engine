#![forbid(unsafe_code)]

pub mod contract;
pub mod verifier;
pub mod writer;

pub use contract::{
    BUNDLE_SCHEMA_VERSION, BundleError, BundleErrorCode, BundleIndex, BundleLimits, BundleManifest,
    BundleNoteMeta, DeltaPlan, ExternalMediaEntry, ManifestFileEntry, PublicKeyRecord,
    SigningKeyPair, TrustStore, compute_delta_from_index, sha256_hex, sha256_reader,
    validate_utc_timestamp,
};
pub use verifier::{
    StreamingVerifiedBundle, VerifiedBundle, verify_bundle_bytes, verify_bundle_file,
    verify_bundle_streaming_file,
};
pub use writer::{
    BundleMediaInput, BundleMediaSource, BundleQuizInput, BundleWriteInput, write_bundle_atomic,
    write_bundle_bytes, write_bundle_to_writer,
};
