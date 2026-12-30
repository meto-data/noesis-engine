---
title: Math & Code Rendering
tags:
  - guides/math
  - latex
  - algorithms
created: 2026-01-17
updated: 2026-01-20
---

# Math & Code Rendering

`noesis-core` extracts inline math spans (`$...$`) and display math blocks (`$$...$$`) as dedicated AST nodes rather than leaving them to brittle post-processing passes. This guarantees that underscores, backslashes, and wikilink-like brackets inside formulas are never mangled by Markdown parsing.

## Graph Traversal Cost

For a vault graph $G = (V, E)$ with $|V|$ notes and $|E|$ resolved wikilinks, computing backlinks and connected components runs in linear time $O(|V| + |E|)$.

The PageRank-style centrality score of a note $u \in V$ with damping factor $d \in (0, 1)$ is given by:

$$
PR(u) = \frac{1 - d}{|V|} + d \sum_{v \in \mathcal{N}^{-}(u)} \frac{PR(v)}{\deg^{+}(v)}
$$

Where $\mathcal{N}^{-}(u)$ is the set of notes linking to $u$ and $\deg^{+}(v)$ is the outgoing link count of note $v$.

## Content Hashing & Incremental Builds

Each source artifact is fingerprinted with BLAKE3 for local incremental builds and SHA-256 inside `.noesis` bundles. Given two independent hashes over $n$-byte blocks, the probability of a random collision across $k$ notes is bounded by the birthday approximation:

$$
P(\text{collision}) \approx 1 - \exp\!\left(-\frac{k(k - 1)}{2 \cdot 2^{256}}\right)
$$

For any practical vault size ($k \le 10^6$), $P(\text{collision}) < 10^{-65}$.

## Deterministic Delta Sync

The snippet below illustrates how a client compares local note hashes against a verified bundle index to fetch only changed notes:

```rust
use std::collections::BTreeMap;

pub struct DeltaCounts {
    pub added: usize,
    pub changed: usize,
    pub removed: usize,
    pub unchanged: usize,
}

pub fn summarize_delta(
    local: &BTreeMap<String, String>,
    remote: &BTreeMap<String, String>,
) -> DeltaCounts {
    let mut counts = DeltaCounts {
        added: 0,
        changed: 0,
        removed: 0,
        unchanged: 0,
    };

    for (id, remote_hash) in remote {
        match local.get(id) {
            None => counts.added += 1,
            Some(local_hash) if local_hash == remote_hash => counts.unchanged += 1,
            Some(_) => counts.changed += 1,
        }
    }

    counts.removed = local.keys().filter(|id| !remote.contains_key(*id)).count();
    counts
}
```

> [!note] Zero-runtime syntax highlighting
> Code blocks are highlighted at compile time inside `noesis-web` without pulling in heavy C bindings or shipping client-side grammar packs.

## See Also

- [[architecture/graph-model|Knowledge Graph & Block References]]
- [[guides/offline-bundles|Signed Offline Bundles]]
