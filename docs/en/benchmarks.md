# Benchmarks & Comparison

English | [Türkçe](../tr/karsilastirma.md)

`noesis-engine` ships a deterministic benchmark harness under `bench/` so anyone can measure cold builds, incremental no-op rebuilds, peak memory consumption (RSS), output size, and toolchain footprint on their own hardware.

## Reproducing the Benchmarks

```bash
# 1. Generate synthetic vaults (100, 500, and 1,500 notes)
python3 bench/generate_corpus.py --count 500 --out /tmp/noesis-bench-500

# 2. Run the full suite (pass --quartz-dir <path> to include a Quartz comparison)
./bench/run_benchmark.sh
```

Each synthetic note includes YAML frontmatter, `[[wikilinks]]`, `#heading` links, `^block-id` references, callouts, Markdown tables, inline and display LaTeX expressions, Mermaid flowcharts, and hierarchical tags. Measurements use `/usr/bin/time -v` for peak RSS and monotonic wall-clock timers for build latency.

## Synthetic Corpus Results (Noesis vs. Quartz)

Measured on a 12-thread Linux workstation (`nice -n 15`, median of 3 cold runs, `os.wait4` `ru_maxrss`) comparing **Noesis 0.1.0** against **Quartz 4.5.1** on Node `v26.11.1`:

![Cold Full Build Time Scaling](../assets/benchmark-cold-build-en.svg)

![Incremental No-Op Build Scaling](../assets/benchmark-incremental-en.svg)

![Cold Peak Memory RSS Scaling](../assets/benchmark-memory-en.svg)

![Toolchain Footprint and Output Efficiency](../assets/benchmark-footprint-en.svg)

<details>
<summary>Show raw measured values (100 / 500 / 1,500 notes)</summary>

| Vault Size | Engine | Cold Build (ms) | Cold RSS (MiB) | Incremental No-op (ms) | Inc. RSS (MiB) | Output (MiB) |
| :--- | :--- | ---: | ---: | ---: | ---: | ---: |
| 100 notes | **Noesis** | **25.6** | **14.0** | **4.5** | **12.2** | **3.19** |
| 100 notes | Quartz | 4,830.1 | 373.3 | 5,624.4 | 368.4 | 117.14 |
| 500 notes | **Noesis** | **108.8** | **38.5** | **10.2** | **12.2** | **13.09** |
| 500 notes | Quartz | 11,484.4 | 1,113.3 | 8,450.6 | 1,189.8 | 158.88 |
| 1,500 notes | **Noesis** | **276.6** | **99.6** | **17.9** | **11.8** | **37.85** |
| 1,500 notes | Quartz | 17,166.1 | 1,568.7 | 17,276.5 | 1,644.6 | 263.24 |

| Vault Size | Cold Speedup | Incremental Speedup | Peak RSS Reduction |
| :--- | ---: | ---: | ---: |
| 100 notes | 189.0x | 1,258.2x | 26.6x |
| 500 notes | 105.5x | 832.6x | 29.0x |
| 1,500 notes | 62.1x | 962.5x | 15.7x |

</details>

> **Output-size methodology note:** The Quartz benchmark template includes ~105 MiB of baseline static assets in `quartz/static/`. Measuring marginal growth across `+1,400` additional notes (`100 -> 1,500`) isolates per-note output overhead: **+34.66 MiB** for Noesis vs. **+146.10 MiB** for Quartz (~**4.2x** smaller per note).

## Toolchain Footprint

| Metric | Noesis (`noesis` CLI) | Quartz (Node.js + `node_modules`) |
| :--- | :--- | :--- |
| Runtime dependencies | None (single native binary) | Node.js runtime + npm packages |
| Disk footprint | **6.78 MiB** (`7,106,808` bytes) | 339.77 MiB (`356,270,424` bytes `node_modules`, excl. Node runtime) — **50.1x** larger |
| Signed offline bundle (`.noesis`) | Built-in (`Ed25519` + `SHA-256`) | Not supported |
| Native mobile embeddability | Pure-Rust core/bundle/quiz crates | Not applicable |

## Anonymized Production-Vault Aggregate

Measurements from a real production vault compiled and packaged with `noesis build` and `noesis bundle`:

| Metric | Verified Measurement |
| :--- | :--- |
| Vault scale | 1,712 parsed notes (1,674 published, 38 drafts), 53 folders, 60 tags, 41 redirects |
| Media & quizzes | 101 media files synced (67 images WebP-optimized, 104 orphans skipped), 5 quiz modules |
| Cold first build (incl. 67 WebP encodes) | **9,258 ms** |
| Forced full rebuild (warm media cache) | **983 ms** |
| Incremental no-op rebuild (`unchanged=true`) | **108 ms** |
| Static site output size | **80.88 MiB** (`84,810,892` bytes) |
| Signed `.noesis` bundle build time | **1,008 ms** |
| Signed `.noesis` bundle size & contents | **7.48 MiB** (`7,841,999` bytes; 1,674 notes, 1,732 files, 52 embedded media, 18 external media hashes, 5 quizzes) |
