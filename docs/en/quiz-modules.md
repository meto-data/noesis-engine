# Quiz Modules & Exam Simulation

English | [Türkçe](../tr/quiz-modulleri.md)

`noesis-quiz` is a standalone pure-Rust crate for normalizing multiple-choice question banks, deduplicating items, rendering interactive web practice apps via `noesis-web`, and packaging quizzes inside `.noesis` offline bundles.

## How Quiz Modules Fit In

1. Place normalized `*.json` module files inside the directory specified by `quizzes_dir` in `noesis.toml` (for example `./quizzes/demo-systems.json`).
2. During `noesis build`, `noesis-web` generates:
   - `static/<module_id>-module/index.html`: standalone interactive quiz UI.
   - `static/<module_id>-module/data.json`: normalized module payload.
   - Shared `static/quiz-engine/quiz.css` and `static/quiz-engine/quiz.js` assets.
3. During `noesis bundle --include-quizzes true`, every JSON file in `quizzes_dir` is embedded under `quizzes/<module_id>.json` and covered by the signed Ed25519 manifest.
4. When `quizzes_dir` is unset or empty, `noesis-web` omits quiz assets and hides the Modules entry automatically.

## Normalized `QuizModule` JSON Format

Each file `<module_id>.json` inside `quizzes_dir` deserializes directly into `noesis_quiz::QuizModule`:

```json
{
  "id": "demo-systems",
  "course_code": "CS 101",
  "title": "Systems & Knowledge Graph Fundamentals",
  "period_label": "Demo Module",
  "subtitle": "Five sample questions covering compilation, graphs, and security.",
  "icon_type": "cpu",
  "sections": [
    {
      "id": "s1",
      "title": "Compilation & Graph Architecture",
      "short_title": "Architecture",
      "group": "vize",
      "question_count": 3
    },
    {
      "id": "s2",
      "title": "Bundles, Security & Unicode",
      "short_title": "Security & Search",
      "group": "final",
      "question_count": 2
    }
  ],
  "questions": [
    {
      "id": "demo-systems-s1-q001",
      "section_id": "s1",
      "domain_name": "Compilation & Graph Architecture",
      "stem": "Why does a static vault compiler parse Markdown into a typed AST?",
      "options": [
        {
          "key": "A",
          "text": "To isolate wikilinks from code blocks and math spans.",
          "is_correct": true,
          "explanation": "A typed block tree prevents regex corruption inside fenced code or LaTeX."
        },
        {
          "key": "B",
          "text": "Because browsers require JavaScript to render anchor tags.",
          "is_correct": false,
          "explanation": "Plain HTML anchor links work with zero JavaScript."
        }
      ],
      "correct_key": "A",
      "overall_explanation": "Typed parsing keeps document structure deterministic.",
      "tooltips": {
        "AST": "Abstract Syntax Tree representing parsed document blocks."
      },
      "highlighted": false
    }
  ],
  "simulation": {
    "total_questions": 5,
    "core_question_count": 3,
    "core_section_ids": ["s1"],
    "advanced_section_ids": ["s2"]
  },
  "source_schema": "schema-a"
}
```

### Supported `icon_type` values

`oop`, `language`, `finance`, `web`, `ethics`, `cpu`, `briefcase`, `research`, `default`.

### Starter Template & JSON Schema

- Starter template: [examples/quiz-module-template.json](../../examples/quiz-module-template.json)
- Validation schema (Draft 2020-12): [schemas/quiz-module.schema.json](../../schemas/quiz-module.schema.json)
- Working demo module: [examples/demo-vault/quizzes/demo-systems.json](../../examples/demo-vault/quizzes/demo-systems.json)

### Option Explanation Guidelines

- Keep each option's `explanation` between 25 and 55 words.
- For the correct choice, explain why it answers the stem and how the underlying mechanism works.
- For every distractor, state both why it does not fit the stem and what that option actually refers to.
- Use `overall_explanation` to summarize the key contrast across options.

### Section Groups

The `sections[].group` enum accepts four lowercase values:

- `"vize"`: core/midterm sections (default core pool when `simulation` is omitted).
- `"final"`: advanced/final sections.
- `"karma"`: mixed review exams.
- `"ek"`: supplementary question sets.

## Raw Question Bank Ingestion (Schema A & Schema B)

`noesis-quiz` provides two ingestion normalizers (`normalize_schema_a_json` and `normalize_schema_b_json`) and SHA-256 content-based deduplication so duplicate questions across overlapping source files are removed deterministically.

- **Schema A** supports `question`, `options` (either key-value object `{"A": "...", "B": "..."}` or ordered array `["...", "..."]`), `correct_option`, `explanations`, `overall_explanation`, and `tooltips`.
- **Schema B** maps Turkish-keyed question datasets (prompt text, choice arrays, zero-based answer indexes, per-choice explanations, and highlight flags) while preserving inline Markdown emphasis markers.

## Deterministic Shuffling, Simulation & Grading

All runtime quiz operations in `noesis_quiz::engine` are deterministic and zero-dependency:

- **`shuffle_options(question, seed)`** uses an internal `SplitMix64` PRNG with unbiased rejection sampling to permute choices, reassign canonical option keys (`A`, `B`, `C`, ...), and update `correct_key` atomically.
- **`build_simulation_exam(module, selected_section_ids, total_questions, core_question_count, seed)`** balances core and advanced section pools, fills any shortfall from remaining unique questions, and emits a human-readable warning if the available pool is smaller than `total_questions`.
- **`evaluate_answers(module, answers)`** computes total answered/correct/wrong/unanswered counts, rounded overall accuracy, per-section `SectionScore` breakdowns, and `wrong_question_ids` for targeted review.

Inspect a complete working quiz module in [examples/demo-vault/quizzes/demo-systems.json](../../examples/demo-vault/quizzes/demo-systems.json) or copy the starter template from [examples/quiz-module-template.json](../../examples/quiz-module-template.json).
