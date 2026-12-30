---
title: Noesis Demo Vault
tags:
  - noesis
  - demo
  - knowledge-graph
aliases:
  - home
  - overview
created: 2026-01-15
updated: 2026-01-20
is_concept: true
---

# Noesis Demo Vault

Welcome to the sample vault shipped with `noesis-engine`. Every note in this directory exercises a distinct part of the pure-Rust compilation pipeline, from wikilink resolution and diagram rendering to LaTeX typesetting, cryptographic offline bundles, and Unicode-aware Turkish search.

> [!tip] Quick local build
> Run `noesis build --config ./noesis.toml` from `examples/demo-vault`, then preview the static output with `noesis serve --dir ./dist`.

## Explore the Vault

- [[architecture/graph-model|Knowledge Graph & Block References]] covers wikilinks, `#heading` anchors, `^block-id` references, Mermaid flowcharts, and Obsidian callouts.
- [[architecture/root-cause-analysis|Root-Cause Analysis with Ishikawa Diagrams]] demonstrates native `ishikawa-beta` fishbone rendering alongside structured Markdown tables.
- [[guides/math-and-formulas|Math & Code Rendering]] shows inline and display LaTeX expressions paired with syntax-highlighted code blocks.
- [[guides/offline-bundles|Signed Offline Bundles]] walks through Ed25519 `.noesis` archives, streaming verification, and footnotes.
- [[notes/turkish-search-sample|Türkçe Karakter Normalizasyonu ve İndeksleme]] tests diacritic-aware and ASCII-folded full-text search across `İ/ı/ğ/ş/ö/ü/ç`.

## Direct Deep Links

You can jump straight into a specific section or anchored block in another note:

1. Read about [[architecture/graph-model#Resolution Order|link resolution order]] before restructuring large vaults.
2. Inspect the [[architecture/graph-model#^deterministic-ids|deterministic note ID guarantee]] used for incremental delta sync.
3. Review the [[guides/offline-bundles#Verification Pipeline|bundle verification pipeline]] for offline clients.

## Feature Matrix

| Capability | Demonstrated In |
| :--- | :--- |
| YAML frontmatter, aliases, and tags | [[index]] |
| Wikilinks, `#heading`, and `^block-id` | [[architecture/graph-model]] |
| Mermaid `flowchart LR` with `subgraph` | [[architecture/graph-model]] |
| Native `ishikawa-beta` fishbone diagram | [[architecture/root-cause-analysis]] |
| Inline and display LaTeX math | [[guides/math-and-formulas]] |
| Callouts and footnotes | [[guides/offline-bundles]] |
| Dual-channel Turkish Unicode search | [[notes/turkish-search-sample]] |
| Interactive quiz module | `quizzes/demo-systems.json` |
