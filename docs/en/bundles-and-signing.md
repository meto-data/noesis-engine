# Signed Offline Bundles & Verification

English | [Türkçe](../tr/paket-ve-imzalama.md)

The `.noesis` format packages a compiled Obsidian vault, its resolved knowledge graph, referenced media, and normalized quiz modules into a single Ed25519-signed ZIP archive designed for offline mobile readers and air-gapped distribution.

## Archive Structure

```text
archive.noesis (ZIP container, schema_version = 2)
├── manifest.json          # Signed metadata + SHA-256 & byte size of every file
├── manifest.sig           # 64-byte Ed25519 signature over raw manifest.json bytes
├── index.json             # BundleIndex: note metadata, headings, links, backlinks, VaultGraph
├── notes/
│   └── <note_id>.md       # UTF-8 Markdown source for each published note
├── media/
│   └── <asset_path>       # Embedded images (WebP in optimized-images mode)
└── quizzes/
    └── <module_id>.json   # Normalized QuizModule JSON files
```

### `manifest.json` Schema

| Field | Type | Description |
| :--- | :--- | :--- |
| `schema_version` | `u32` | Currently `2`. Verifiers reject unknown schema versions. |
| `bundle_id` | `string` | Logical archive identifier (e.g. `"atlas"`, `"demo"`). |
| `version_code` | `u64` | Strictly increasing monotonic version integer (commonly Unix epoch seconds). |
| `created_utc` | `string` | Strict RFC 3339 UTC timestamp (`YYYY-MM-DDTHH:MM:SSZ`). |
| `key_id` | `string` | Signing key identifier looked up in the client `TrustStore`. |
| `note_count` | `u32` | Exact count of `notes/*.md` entries in `files`. |
| `media_count` | `u32` | Exact count of `media/*` entries in `files`. |
| `quiz_count` | `u32` | Exact count of `quizzes/*.json` entries in `files`. |
| `course_index` | `map<string, vec<string>>` | Topic/course code to note ID mapping. |
| `quiz_index` | `map<string, string>` | Quiz module ID to topic/course code mapping. |
| `files` | `array<ManifestFileEntry>` | `{ path, sha256, size_bytes }` for every non-header archive entry. |
| `external_media` | `array<ExternalMediaEntry>` | Optional digests and MIME types for large non-image media kept external in `optimized-images` mode. |

## Key Management

Generate an Ed25519 signing keypair with `noesis keygen`:

```bash
noesis keygen \
  --private-out ~/.noesis/keys/publisher.key.json \
  --public-out ./public-key.json \
  --key-id pub-2026-1
```

- On Unix systems, `noesis keygen` creates the signing key file with mode `0600`.
- Never commit the signing key file to Git or embed it in client applications.
- `public-key.json` contains only two fields:

```json
{
  "key_id": "pub-2026-1",
  "public_key_base64": "<32-byte-base64-ed25519-public-key>"
}
```

`TrustStore::add_json_str` parses the JSON AST and refuses any payload containing secret key fields (`PrivateKeyRejected`), preventing accidental private-key leakage into client bundles.

## Creating and Publishing a Bundle

```bash
VER=$(date +%s)

noesis bundle \
  --config ./noesis.toml \
  --output ./dist/vault.noesis \
  --signing-key ~/.noesis/keys/publisher.key.json \
  --bundle-id vault \
  --version-code "$VER" \
  --media-mode optimized-images \
  --include-quizzes true \
  --manifest-out ./dist/latest.json \
  --bundle-url "https://example.com/vault.noesis"
```

### Media Modes

| Mode | Behavior |
| :--- | :--- |
| `none` | Omits all media files; produces the smallest text-and-graph bundle. |
| `optimized-images` | Embeds referenced images (transcoded to WebP when cached) and records non-image binaries (PDF, audio, video) in `external_media` with SHA-256 digests. |
| `full` | Embeds all referenced media files directly inside the archive (uses expanded archive size limits up to 2 GiB). |

### Remote Update Manifest (`latest.json`)

Passing `--manifest-out` and `--bundle-url` writes a lightweight pointer file (`latest.json`) suitable for HTTPS polling by mobile or desktop clients:

```json
{
  "bundle_id": "vault",
  "version_code": 1767091200,
  "bundle_url": "https://example.com/vault.noesis",
  "sha256": "<archive-sha256-hex>",
  "size_bytes": 1048576,
  "notes_count": 42,
  "quizzes_count": 1,
  "key_id": "pub-2026-1",
  "published_at": "2026-01-20T12:00:00Z"
}
```

Clients check `remote.version_code > local_version_code`, download the archive over HTTPS, verify the outer SHA-256 digest, and then pass the file to the Rust streaming Ed25519 verifier.

## Streaming Verification & Security Controls

`verify_bundle_streaming_file` enforces every security boundary before trusting a single byte of content:

| Control | Error Code | Default Limit / Rule |
| :--- | :--- | :--- |
| Archive size cap | `LimitsExceeded` | `64 MiB` (`2 GiB` in `full` mode) |
| Entry count cap | `LimitsExceeded` | `10,000` entries |
| Per-entry uncompressed cap | `LimitsExceeded` | `32 MiB` |
| Total uncompressed cap | `LimitsExceeded` | `256 MiB` |
| Manifest size cap | `LimitsExceeded` | `4 MiB` |
| Zip-bomb ratio guard | `ZipBombDetected` | Max `100x` expansion above `1 MiB` |
| Path traversal & drive letters | `PathTraversal` | Rejects `/`, `\`, `..`, `.`, `\0`, `C:` |
| Symlink entries | `SymlinkRejected` | Rejects Unix mode `0o120000` |
| Duplicate or unlisted entries | `DuplicateEntry` / `UnlistedEntry` | Every entry except header files must appear once in `manifest.json` |
| Cryptographic authenticity | `UntrustedKey` / `InvalidSignature` | Ed25519 verification over exact `manifest.json` bytes |
| Rollback prevention | `DowngradeRejected` | Rejects `manifest.version_code <= current_version_code` |
| Per-file integrity | `SizeMismatch` / `HashMismatch` | Streaming SHA-256 and byte count verification on every file |

Verify any bundle from the command line:

```bash
noesis verify \
  --bundle ./dist/vault.noesis \
  --public-key ./public-key.json \
  --min-version 1
```

## Incremental Delta Sync (`DeltaPlan`)

Once `StreamingVerifiedBundle` succeeds, clients read `index.json` and call `compute_delta(&local_hashes)` (comparing each note's `md_sha256` against local storage). The returned `DeltaPlan` partitions notes into `added_note_ids`, `changed_note_ids`, `removed_note_ids`, and `unchanged_note_ids` so only modified notes are extracted and re-indexed locally.
