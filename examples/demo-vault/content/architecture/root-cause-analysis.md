---
title: Root-Cause Analysis with Ishikawa Diagrams
tags:
  - architecture/diagnostics
  - mermaid
  - ishikawa
created: 2026-01-16
updated: 2026-01-20
---

# Root-Cause Analysis with Ishikawa Diagrams

Noesis renders `ishikawa-beta` fishbone diagrams natively as crisp, theme-aware SVGs inside the browser without waiting on heavy external layout plugins. Combined with structured Markdown tables, this makes postmortems and engineering design reviews easy to read both online and offline.

## Diagnosing Slow Static Vault Builds

```mermaid
ishikawa-beta
  Slow Vault Builds
    Parsing
      Regex-heavy HTML post-processing
      Repeated YAML re-parsing
    File I/O
      Full output directory rewrites
      Unfiltered orphan media copies
    Runtime Overhead
      Interpreter startup latency
      High GC heap pressure
    Graph Resolution
      Quadratic backlink scans
      Unbounded embed recursion
```

## Mitigation Mapping

| Cause Category | Failure Mode | Noesis Architectural Countermeasure |
| :--- | :--- | :--- |
| Parsing | Fragile regex over rendered HTML | Typed AST parser in `noesis-core` via `pulldown-cmark` |
| File I/O | Rewriting unchanged pages every run | BLAKE3 content hashing + `.noesis-cache.json` incremental skipping |
| Media Sync | Copying unreferenced assets into `dist/` | Referenced-media graph filter (`orphan_media = "prune"`) |
| Runtime Overhead | Slow startup and large memory footprint | Single native Rust binary with `rayon` parallel rendering |
| Graph Resolution | Infinite loops on mutual `![[note]]` embeds | Active transclusion stack and bounded expansion budget |

> [!tip] Native SVG rendering
> The `ishikawa-beta` block above uses indentation to express cause hierarchies: line 2 defines the effect head, top-level indented lines define primary bone categories, and deeper lines define contributing factors.

## Related Notes

- [[index|Demo Vault Home]]
- [[architecture/graph-model|Knowledge Graph & Block References]]
- [[guides/math-and-formulas|Math & Code Rendering]]
