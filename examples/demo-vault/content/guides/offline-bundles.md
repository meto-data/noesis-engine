---
title: Signed Offline Bundles
tags:
  - guides/bundles
  - security
  - ed25519
created: 2026-01-18
updated: 2026-01-20
---

# Signed Offline Bundles

Static HTML works well in a browser, but mobile readers and air-gapped environments need a self-contained, tamper-evident archive. Noesis packages notes, graph metadata, optimized images, and interactive quizzes into a single `.noesis` file signed with Ed25519[^1].

## Archive Layout

Every `.noesis` archive is a ZIP container with strict structural invariants:

- `manifest.json` lists schema version, bundle identifier, monotonic `version_code`, UTC creation timestamp, `key_id`, asset counts, and exact SHA-256 digests + byte sizes for every entry.
- `manifest.sig` carries the 64-byte Ed25519 signature computed over the exact bytes of `manifest.json`.
- `index.json` stores parsed note metadata, headings, links, backlinks, and the global vault graph.
- `notes/<note_id>.md` contains UTF-8 source Markdown for each published note.
- `media/...` stores referenced images (optionally transcoded to WebP in `optimized-images` mode).
- `quizzes/<module_id>.json` bundles normalized quiz modules when `--include-quizzes true` is enabled.

> [!important] Complete manifest coverage
> Any ZIP entry not listed in `manifest.json` (other than `manifest.json` and `manifest.sig`) causes verification to fail with `UnlistedEntry`. Symlinks, duplicate paths, path traversal (`..`), and drive prefixes are rejected before decompression begins.

## Verification Pipeline

Streaming verification validates an entire archive with bounded memory[^2]:

1. Enforce `max_archive_bytes` and `max_entry_count` before reading entries.
2. Scan central directory paths for traversal attempts, symlinks, and duplicates.
3. Read `manifest.json` and `manifest.sig` under tight byte caps.
4. Check `schema_version`, strict RFC 3339 UTC timestamp format, and trusted `key_id`.
5. Verify the Ed25519 signature over `manifest.json` using the pinned public key.
6. Reject downgrades if `manifest.version_code <= current_version_code`.
7. Stream each manifested file through a SHA-256 hasher while enforcing `max_entry_bytes`, `max_total_uncompressed_bytes`, and `max_compression_ratio` (zip-bomb guard).

> [!warning] Public key hygiene
> The public key JSON distributed to clients contains only `key_id` and `public_key_base64`. `TrustStore` actively rejects JSON documents containing raw signing secrets.

## CLI Workflow

```bash
noesis keygen --private-out ./publisher.key.json --public-out ./public-key.json --key-id demo-pub-1
noesis bundle --config ./noesis.toml --output ./dist/demo.noesis --signing-key ./publisher.key.json --bundle-id demo --version-code 1
noesis verify --bundle ./dist/demo.noesis --public-key ./public-key.json
```

[^1]: Ed25519 verification runs via the pure-Rust `ed25519-compact` crate with `#![forbid(unsafe_code)]`, keeping mobile and desktop verification identical.
[^2]: `verify_bundle_streaming_file` streams entries into `std::io::sink()` during validation so large media bundles never exhaust mobile heap limits.

## Related Reading

- [[architecture/graph-model|Knowledge Graph & Block References]]
- [[architecture/root-cause-analysis|Root-Cause Analysis with Ishikawa Diagrams]]
