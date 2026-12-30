# noesis-engine

English | [Türkçe](README.tr.md)

[![CI](https://github.com/meto-data/noesis-engine/actions/workflows/ci.yml/badge.svg)](https://github.com/meto-data/noesis-engine/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

**A pure-Rust static compiler, knowledge-graph indexer, and Ed25519-signed offline bundle engine for Obsidian vaults.**

`noesis-engine` compiles Obsidian Markdown vaults into fast, dependency-free static websites (compatible with GitHub Pages, Cloudflare Pages, and any static host) and tamper-evident `.noesis` offline archives for mobile and air-gapped readers.

## Why Noesis?

- **Pure Rust, zero `unsafe`:** Every crate enforces `#![forbid(unsafe_code)]`. Core, bundle, and quiz crates have zero C dependencies and compile cleanly for desktop and mobile targets.
- **Full Obsidian dialect:** YAML frontmatter, `[[wikilinks]]`, `#heading` fragments, `^block-id` references, `![[transclusions]]` with cycle protection, callouts, multi-column layouts, Mermaid (including native `ishikawa-beta` SVG rendering), and inline/display LaTeX.
- **Dual-channel Unicode & Turkish search:** NFC normalization, proper `İ -> i` / `I -> ı` casing, diacritic-aware scoring paired with ASCII-folded recall, and natural Turkish alphabetical sorting.
- **Incremental builds:** BLAKE3 content fingerprints and `.noesis-cache.json` skip unchanged files and prune stale outputs automatically.
- **Cryptographic offline bundles (`.noesis`):** Streaming Ed25519 signature verification, per-file SHA-256 checks, zip-bomb and path-traversal guards, monotonic `version_code` rollback protection, and `DeltaPlan` incremental sync.
- **Interactive quiz modules:** Normalize JSON question banks into static practice web pages and offline bundle entries with deterministic option shuffling and exam simulation.

## Workspace Architecture

| Crate | Purpose | Native / Mobile Clean |
| :--- | :--- | :--- |
| `noesis-core` | Markdown AST parser, YAML frontmatter, wikilink resolver, graph/backlinks, Turkish normalization, dual-channel FTS search | Pure Rust |
| `noesis-bundle` | `.noesis` archive writer, streaming Ed25519 verifier, `TrustStore`, rollback guard, `DeltaPlan` delta calculator | Pure Rust |
| `noesis-quiz` | Schema A/B quiz ingestion, deduplication, deterministic SplitMix64 shuffling, exam simulation & grading | Pure Rust |
| `noesis-web` | Parallel HTML renderer (`rayon`), syntax highlighting, JSON search/explorer indexes, PWA manifest, service worker, quiz web UI | Pure Rust |
| `noesis-cli` | `noesis` binary: `init`, `build`, `watch`, `serve`, `check`, `dates`, `parity-diff`, `keygen`, `bundle`, `verify`, `quiz-import` | CLI binary |

## Quick Start

### 1. Install from Source

Requires Rust `1.89+` (Edition 2024):

```bash
git clone https://github.com/meto-data/noesis-engine.git
cd noesis-engine
cargo install --path crates/noesis-cli
```

### 2. Build the Included Demo Vault

```bash
cd examples/demo-vault
noesis build --config ./noesis.toml
noesis serve --dir ./dist --port 4173
```

Open `http://127.0.0.1:4173` in your browser to inspect the compiled graph, Mermaid/Ishikawa diagrams, LaTeX math, Turkish Unicode search, and interactive quiz module.

### 3. Initialize a New Vault

```bash
noesis init --dir ./my-vault
noesis watch --config ./my-vault/noesis.toml --serve --port 4173
```

### 4. Package and Verify a Signed Offline Bundle

```bash
noesis keygen \
  --private-out ./publisher.key.json \
  --public-out ./public-key.json \
  --key-id pub-1

noesis bundle \
  --config ./examples/demo-vault/noesis.toml \
  --output ./demo.noesis \
  --signing-key ./publisher.key.json \
  --bundle-id demo \
  --version-code 1 \
  --manifest-out ./latest.json \
  --bundle-url "https://example.com/demo.noesis"

noesis verify --bundle ./demo.noesis --public-key ./public-key.json
```

> Keep `publisher.key.json` outside your Git repository with `0600` permissions. Only `public-key.json` is safe to distribute.

## Benchmarks

Measured with the reproducible harness in `bench/generate_corpus.py`, `bench/run_benchmark.sh`, and `bench/render_charts.py` comparing **Noesis 0.1.0** against **Quartz 4.5.1** (Node v26.11.1, 12-thread Linux, median of 3 cold runs, `os.wait4` `ru_maxrss`):

![Cold Full Build Time Scaling](docs/assets/benchmark-cold-build-en.svg)

![Incremental No-Op Build Scaling](docs/assets/benchmark-incremental-en.svg)

![Cold Peak Memory RSS Scaling](docs/assets/benchmark-memory-en.svg)

![Toolchain Footprint and Output Efficiency](docs/assets/benchmark-footprint-en.svg)

- **62x-189x faster** cold builds and **832x-1,258x faster** incremental no-op rebuilds as vault size scales from 100 to 1,500 notes.
- **15.7x-29.0x lower** peak memory consumption (staying under `100 MiB` at 1,500 notes while Quartz exceeds `1.5 GiB`).
- **50.1x smaller** toolchain footprint: `6.78 MiB` single binary vs. `339.77 MiB` `node_modules` (excluding Node.js).
- On a real anonymized 1,712-note vault (1,674 published, 5 quiz modules, 67 WebP-optimized images), forced rebuild takes **983 ms**, incremental no-op takes **108 ms**, and packaging a signed **7.48 MiB** `.noesis` offline bundle takes **1,008 ms**.

See [docs/en/benchmarks.md](docs/en/benchmarks.md) for methodology, marginal output growth notes, and full raw data.

## Documentation

| Topic | English | Türkçe |
| :--- | :--- | :--- |
| Architecture & Crate Design | [docs/en/architecture.md](docs/en/architecture.md) | [docs/tr/mimari.md](docs/tr/mimari.md) |
| Configuration (`noesis.toml`) | [docs/en/configuration.md](docs/en/configuration.md) | [docs/tr/yapilandirma.md](docs/tr/yapilandirma.md) |
| Signed Bundles & Verification | [docs/en/bundles-and-signing.md](docs/en/bundles-and-signing.md) | [docs/tr/paket-ve-imzalama.md](docs/tr/paket-ve-imzalama.md) |
| Quiz Modules & Simulation | [docs/en/quiz-modules.md](docs/en/quiz-modules.md) | [docs/tr/quiz-modulleri.md](docs/tr/quiz-modulleri.md) |
| Benchmarks & Comparison | [docs/en/benchmarks.md](docs/en/benchmarks.md) | [docs/tr/karsilastirma.md](docs/tr/karsilastirma.md) |

## License

MIT License — see [LICENSE](LICENSE).
