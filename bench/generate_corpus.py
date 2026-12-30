#!/usr/bin/env python3
import argparse
import datetime
import random
import shutil
from pathlib import Path

FOLDERS = [
    "foundations",
    "algorithms",
    "systems",
    "networks",
    "research",
    "archive",
]

TOPICS = [
    "graph-theory",
    "indexing",
    "parsing",
    "compression",
    "cryptography",
    "scheduling",
    "consensus",
    "caching",
    "telemetry",
    "verification",
]

CALLOUT_KINDS = ["note", "tip", "important", "warning"]


def note_slug(idx: int) -> str:
    folder = FOLDERS[idx % len(FOLDERS)]
    return f"{folder}/note-{idx:04d}"


def build_note_content(idx: int, count: int, rng: random.Random) -> str:
    topic_a = TOPICS[idx % len(TOPICS)]
    topic_b = TOPICS[(idx * 7 + 3) % len(TOPICS)]
    callout = CALLOUT_KINDS[idx % len(CALLOUT_KINDS)]
    base_date = datetime.date(2025, 1, 1) + datetime.timedelta(days=idx % 365)
    updated_date = base_date + datetime.timedelta(days=rng.randint(1, 30))

    neighbors = []
    if count > 2:
        for _ in range(4):
            target = rng.randrange(1, count)
            if target != idx and target not in neighbors:
                neighbors.append(target)
    if not neighbors and count > 2:
        neighbors.append(1 if idx != 1 else 2)

    wiki_links = " | ".join(
        f"[[{note_slug(n)}|Note {n:04d}]]" for n in neighbors[:2]
    )
    heading_link = (
        f"[[{note_slug(neighbors[0])}#analysis|Analysis {neighbors[0]:04d}]]"
        if neighbors
        else "[[index|Index]]"
    )
    block_ref = (
        f"[[{note_slug(neighbors[-1])}#^{'blk'}-{neighbors[-1]:04d}|Block {neighbors[-1]:04d}]]"
        if neighbors
        else "[[index|Index]]"
    )

    edge_a = f"S{idx % 5}"
    edge_b = f"S{(idx + 1) % 5}"
    edge_c = f"S{(idx + 2) % 5}"
    coeff = (idx % 9) + 2
    exponent = (idx % 3) + 1

    lines = [
        "---",
        f'title: "Synthetic Note {idx:04d}"',
        f"created: {base_date.isoformat()}",
        f"updated: {updated_date.isoformat()}",
        "draft: false",
        "aliases:",
        f'  - "entry-{idx:04d}"',
        "tags:",
        f"  - topic/{topic_a}",
        f"  - topic/{topic_b}",
        "  - bench",
        "---",
        "",
        f"# Synthetic Note {idx:04d}",
        "",
        f"Related entries: {wiki_links}.",
        f"Section pointer: {heading_link}.",
        f"Inline complexity is $O(n \\log^{{{exponent}}} n)$ with factor ${coeff}$ under #{topic_a}.",
        "",
        f"> [!{callout}] Summary {idx:04d}",
        f"> Deterministic benchmark record covering `{topic_a}` and `{topic_b}`.",
        f"> Cross-check {block_ref} during graph traversal.",
        "",
        "## Analysis",
        "",
        f"Key metric anchor for deterministic block resolution. ^blk-{idx:04d}",
        "",
        "$$",
        f"T_{{{idx}}}(n) = {coeff} T(n/2) + n^{{{exponent}}} \\log n",
        "$$",
        "",
        "| Stage | Complexity | Latency (ms) | Status |",
        "| --- | --- | --- | --- |",
        f"| Parse | $O(n)$ | {coeff * 2} | ok |",
        f"| Resolve | $O(n \\log n)$ | {coeff * 3} | ok |",
        f"| Emit | $O(n)$ | {coeff} | ok |",
        "",
        "## Workflow",
        "",
        "```mermaid",
        "flowchart LR",
        f"    {edge_a}[Input {idx:04d}] --> {edge_b}[Transform {topic_a}]",
        f"    {edge_b} --> {edge_c}[Output {topic_b}]",
        "```",
        "",
        "## References",
        "",
    ]
    for target in neighbors:
        lines.append(f"- [[{note_slug(target)}]]")
    lines.append(f"- Tags: #{topic_a} #{topic_b} #bench")
    lines.append("")
    return "\n".join(lines)


def build_index_content(count: int) -> str:
    links = [f"- [[{note_slug(i)}|Synthetic Note {i:04d}]]" for i in range(1, min(count, 25))]
    lines = [
        "---",
        'title: "Benchmark Corpus Index"',
        "created: 2025-01-01",
        "updated: 2025-01-02",
        "draft: false",
        "tags:",
        "  - bench",
        "  - index",
        "---",
        "",
        "# Benchmark Corpus Index",
        "",
        f"Deterministic corpus with {count} Markdown notes.",
        "",
        "## Sample Entries",
        "",
        *links,
        "",
    ]
    return "\n".join(lines)


def generate_corpus(out_dir: Path, count: int, seed: int, clean: bool) -> None:
    if count < 1:
        raise ValueError("count must be >= 1")
    if clean and out_dir.exists():
        shutil.rmtree(out_dir)
    out_dir.mkdir(parents=True, exist_ok=True)
    for folder in FOLDERS:
        (out_dir / folder).mkdir(parents=True, exist_ok=True)

    rng = random.Random(seed + count)
    (out_dir / "index.md").write_text(build_index_content(count), encoding="utf-8")
    for idx in range(1, count):
        path = out_dir / f"{note_slug(idx)}.md"
        path.write_text(build_note_content(idx, count, rng), encoding="utf-8")


def main() -> None:
    parser = argparse.ArgumentParser(description="Generate deterministic Markdown benchmark corpus")
    parser.add_argument("--count", type=int, default=100)
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--seed", type=int, default=20260101)
    parser.add_argument("--clean", action="store_true")
    args = parser.parse_args()
    generate_corpus(args.out, args.count, args.seed, args.clean)
    print(f"generated {args.count} notes in {args.out}")


if __name__ == "__main__":
    main()
