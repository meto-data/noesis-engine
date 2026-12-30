---
title: Knowledge Graph & Block References
tags:
  - architecture/graph
  - wikilinks
  - mermaid
aliases:
  - graph-model
created: 2026-01-16
updated: 2026-01-20
is_concept: true
---

# Knowledge Graph & Block References

`noesis-core` parses every Markdown file in a vault into a typed abstract block tree before resolving outgoing wikilinks, computing backlinks, and emitting the global graph index.

Every published note receives a deterministic identifier derived from its normalized vault path so downstream tools and mobile clients can compute delta updates without fragile auto-increment keys. ^deterministic-ids

> [!note] Typed intermediate representation
> Instead of running regex replacements over raw HTML, `noesis-core` preserves headings, callouts, lists, tables, code blocks, math spans, and wikilinks as structured Rust values.

## Pipeline Overview

```mermaid
flowchart LR
    subgraph Input["Vault Input"]
        MD["Markdown Notes"]
        FM["YAML Frontmatter"]
        MEDIA["Media Assets"]
    end

    subgraph Core["noesis-core"]
        PARSE["Block Parser"]
        RESOLVE["Wikilink Resolver"]
        GRAPH["Graph & Backlinks"]
        FTS["Dual-Channel Index"]
    end

    subgraph Output["Targets"]
        HTML["Static HTML (noesis-web)"]
        BUNDLE["Signed .noesis Bundle"]
    end

    MD --> PARSE
    FM --> PARSE
    PARSE --> RESOLVE
    MEDIA --> RESOLVE
    RESOLVE --> GRAPH
    PARSE --> FTS
    GRAPH --> HTML
    GRAPH --> BUNDLE
    FTS --> HTML
    FTS --> BUNDLE
```

## Resolution Order

When a note contains `[[Target#Heading]]` or `[[Target#^block-id|Custom Label]]`, the resolver inspects candidates deterministically:

1. Exact vault-relative path match after stripping any configured prefix.
2. Case-insensitive and Unicode NFC-normalized path match.
3. Unique basename match across folders, with deterministic tie-breaking warnings when multiple notes share a filename.
4. Frontmatter `aliases` lookup when no direct filename matches.

> [!tip] Heading anchors
> Heading slugs use Turkish-aware lowercase normalization, so `[[architecture/graph-model#Resolution Order]]` and headings containing `İ` or `I` map cleanly without broken fragments.

> [!important] Transclusions and cycle guards
> Embedded notes (`![[note#section]]`) track an active expansion chain and enforce a bounded expansion budget, preventing infinite recursion on mutual embeds.

> [!warning] Draft isolation
> Notes marked with `draft: true` or `publish: false` are excluded from the published graph. Links pointing to unpublished drafts surface as `BrokenLink` diagnostics during `noesis check`.

## Related Notes

- Return to [[index|the demo home page]].
- See how graph snapshots are packaged in [[guides/offline-bundles#Verification Pipeline|Offline Bundles]].
- Inspect complexity bounds in [[guides/math-and-formulas#Graph Traversal Cost|Math & Formulas]].
