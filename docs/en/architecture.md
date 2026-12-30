# Architecture

English | [Türkçe](../tr/mimari.md)

`noesis-engine` is organized as a five-crate Rust workspace where parsing, bundle cryptography, and quiz logic stay strictly decoupled from filesystem I/O, CLI orchestration, and web rendering.

## Workspace Dependency Graph

```mermaid
flowchart TD
    CLI["noesis-cli (Binary & Orchestration)"]
    WEB["noesis-web (Static HTML, CSS/JS, Indexes)"]
    BUNDLE["noesis-bundle (.noesis ZIP + Ed25519)"]
    QUIZ["noesis-quiz (Ingestion, Shuffle, Grading)"]
    CORE["noesis-core (AST, Graph, Resolver, FTS)"]

    CLI --> CORE
    CLI --> WEB
    CLI --> BUNDLE
    CLI --> QUIZ
    WEB --> CORE
    WEB --> QUIZ
    BUNDLE --> CORE
```

Every crate compiles with `#![forbid(unsafe_code)]`. `noesis-core`, `noesis-bundle`, and `noesis-quiz` depend exclusively on pure-Rust crates with zero C-sys bindings, making them directly embeddable in Android/iOS FFI libraries alongside the desktop CLI.

## Compilation Pipeline

A `noesis build` run progresses through five deterministic stages:

1. **Vault Scan & Fingerprinting (`noesis-cli::sync`)**
   Walks `vault_root` (ignoring symlinks and configured ignore patterns), normalizes relative paths to Unicode NFC with forward slashes, records `(size, mtime)` stamps, and computes a combined BLAKE3 hash covering source files, config, static assets, and quizzes. If nothing changed since the previous build in `.noesis-cache.json`, the build exits immediately as a no-op.
2. **Parsing & Frontmatter Extraction (`noesis-core::frontmatter`, `noesis-core::parser`)**
   Each note is split into YAML frontmatter (`yaml-rust2`) and Markdown body (`pulldown-cmark`). Rather than emitting HTML immediately, the parser builds a typed `Vec<NoteBlock>` AST:
   - Headings with Turkish-aware slugs (`slug_heading`) and legacy GitHub compatibility slugs (`legacy_github_slug`).
   - Inline spans with bold, italic, strikethrough, highlight (`==...==`), inline code, inline LaTeX (`$...$`), and wikilinks (`[[...]]`, `![[...]]`).
   - Block elements: paragraphs, ordered/unordered/task lists, callouts (`> [!tip]`), multi-column blocks, fenced code blocks, Mermaid blocks (with source sanitization), display math (`$$...$$`), and Markdown tables.
   - Trailing `^block-id` anchors attached to blocks and list items.
3. **Link Resolution & Graph Construction (`noesis-core::resolver`, `noesis-core::graph`)**
   Notes marked `draft: true` or `publish: false` are counted and excluded from the published graph. All outgoing wikilinks and embeds are resolved deterministically against published notes, aliases, heading anchors, block IDs, and media files. Unresolved targets emit typed `BuildWarning` diagnostics (`BrokenLink`, `HeadingMissing`, `AmbiguousTieBroken`, `InvalidFrontmatterDate`, `FrontmatterParseError`). Backlinks and the global `VaultGraph` (`nodes`, `edges`, `backlinks`) are then assembled in $O(|V| + |E|)$.
4. **Dual-Channel Search Indexing (`noesis-core::turkish`, `noesis-core::search`)**
   Every note's title and flattened plain text are indexed into two parallel channels:
   - **Turkish-normalized channel (`title_tr`, `body_tr`):** NFC-normalized with Turkish casing (`İ -> i`, `I -> ı`, stripping stray combining dot `U+0307`).
   - **ASCII-folded channel (`title_ascii`, `body_ascii`):** Diacritics folded (`ç -> c`, `ğ -> g`, `ı/î -> i`, `ö -> o`, `ş -> s`, `ü/û -> u`, `â -> a`) so users typing without Turkish diacritics still find exact notes while exact matches rank higher.
5. **Parallel Rendering & Incremental Sync (`noesis-web`, `noesis-cli`)**
   `noesis-web::render_site` renders note pages, folder listings, tag pages, alias/permalink redirects, `404.html`, `offline.html`, `sitemap.xml`, `index.xml` (RSS), `manifest.webmanifest`, `sw.js`, `_headers`, `.nojekyll`, `static/contentIndex.json`, `static/searchIndex.json`, `static/explorerTree.json`, and quiz web modules in parallel using `rayon`. Only files whose BLAKE3 output hash differs from disk are written, and stale generated files from prior runs are pruned automatically.

## Media Pipeline

When `optimize_images = true` in `noesis.toml`, `noesis-cli::media` filters media against the graph's referenced media set (`orphan_media = "prune"` by default), caches converted WebP variants in `.noesis-media-cache/`, and records responsive width/height metadata (`ImageAssetMeta`) so `noesis-web` emits `<picture>` elements without layout shift.

## Security & Robustness Invariants

- **Memory safety:** `#![forbid(unsafe_code)]` across all workspace crates.
- **Transclusion cycle guard:** Embedded notes (`![[target]]`) maintain an active expansion chain and a hard expansion budget to prevent infinite recursion.
- **Symlink rejection:** Both the vault scanner and the `.noesis` verifier reject symlinks.
- **HTML escaping:** Every user-controlled text span and attribute passes through strict HTML entity escaping (`&`, `<`, `>`, `"`, `'`).

## Related Documentation

- [Configuration (`noesis.toml`)](configuration.md)
- [Signed Bundles & Verification](bundles-and-signing.md)
- [Quiz Modules](quiz-modules.md)
- [Benchmarks](benchmarks.md)
