# Configuration (`noesis.toml`)

English | [Türkçe](../tr/yapilandirma.md)

`noesis-engine` reads its configuration from a TOML file (commonly `noesis.toml`). A single config file can define shared `[site]`, `[media]`, and `[modules]` settings alongside one or more named `[profiles.<name>]` targets.

## Complete Example

```toml
[site]
title = "Noesis Demo Vault"
base_url = "https://example.com"
base_path = ""
locale = "en-US"
default_theme = "liquid-light"
default_dark_theme = "liquid-dark"

[media]
optimize_images = true
orphan_media = "prune"
transcode_wav = false
webp_quality = 84
max_width = 1600
inline_width = 800

[modules]
enabled = true
title = "Practice Modules"
subtitle = "Interactive multiple-choice practice and exam simulation"
institution = "Noesis"

[profiles.default]
vault_root = "./content"
output_dir = "./dist"
quizzes_dir = "./quizzes"
strip_link_prefixes = []
ignore_paths = [".obsidian", ".git"]
ignore_names = [".DS_Store", "Thumbs.db"]
ignore_name_prefixes = ["_"]
explorer_hidden_folders = ["assets", "media", "static"]
```

## Section Reference

### `[site]`

| Key | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `title` | string | `"Noesis"` | Site title shown in navigation headers, `<title>`, and RSS/PWA metadata. |
| `base_url` | string | `"https://example.com"` | Canonical site URL used for `sitemap.xml`, RSS feeds, and OpenGraph links. |
| `base_path` | string | `""` | Optional subpath prefix when deploying under a project subpath (e.g. `"/notes"`). Trailing slashes are stripped. |
| `locale` | string | `"en-US"` | HTML `lang` attribute and locale hint (e.g. `"en-US"`, `"tr-TR"`). |
| `default_theme` | string | `"liquid-light"` | Default light theme identifier. |
| `default_dark_theme` | string | `"liquid-dark"` | Default dark theme identifier. |
| `cloudflare_beacon_token` | string | none | Optional Cloudflare Web Analytics token (also read from the `CLOUDFLARE_BEACON_TOKEN` env var). |

### `[media]`

| Key | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `optimize_images` | bool | `true` | Generate responsive WebP variants for referenced raster images. |
| `orphan_media` | string | `"prune"` | Handling for media files not referenced by any published note (`"prune"` or `"keep"`). |
| `transcode_wav` | bool | `true` | Transcode WAV audio to OGG when `ffmpeg` is available (set `false` to skip). |
| `webp_quality` | integer | `84` | WebP quality setting clamped to `1..=100`. |
| `max_width` | integer | `1600` | Maximum pixel width for lightbox/full-resolution image variants. |
| `inline_width` | integer | `800` | Target pixel width for inline article image variants. |
| `cache_dir` | string | none | Optional custom directory for the media optimization cache (defaults to `.noesis-media-cache` beside `output_dir`). |

### `[modules]`

Controls the interactive quiz module hub rendered by `noesis-web`. When `quizzes_dir` contains zero quiz modules, the Modules navigation entry is automatically hidden.

| Key | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `enabled` | bool | `true` | Enable or disable interactive module navigation. |
| `title` | string | `"Modules"` | Heading displayed in the modules launcher and hub. |
| `subtitle` | string | `"Interactive Practice"` | Short subtitle shown under the hub title. |
| `institution` | string | `"Noesis"` | Optional organization or workspace label displayed in module headers. |
| `items` | array of tables | `[]` | Optional explicit `[[modules.items]]` metadata entries linking quiz modules to note folders. |

### `[profiles.<name>]`

Profiles let you build multiple vaults or publishing targets from one config file using `--profile <name>` (defaults to `default`, or falls back to the first declared profile if `default` is absent). Relative paths inside a profile are resolved cleanly relative to the config directory or working directory.

| Key | Type | Required | Description |
| :--- | :--- | :--- | :--- |
| `vault_root` | string | yes | Path to the Markdown vault root directory. |
| `output_dir` | string | yes | Destination directory for compiled static HTML and assets. |
| `quizzes_dir` | string | no | Directory containing normalized `*.json` quiz modules. |
| `static_modules_dir` | string | no | Optional directory of pre-built static sub-apps copied into `static/`. |
| `strip_link_prefixes` | array | no | Vault path prefixes stripped during wikilink resolution (e.g. `["notes/"]`). |
| `ignore_paths` | array | no | Vault-relative directories or files excluded from scanning. |
| `ignore_names` | array | no | Exact filenames ignored at any depth (e.g. `".DS_Store"`). |
| `ignore_name_prefixes` | array | no | Filename prefixes ignored at any depth (e.g. `"_"`). |
| `explorer_hidden_folders` | array | no | Folder names hidden from the left sidebar explorer tree. |

### `[dates]`

Controls the immutable content-hashed date ledger for notes that do not specify `created` or `updated` in YAML frontmatter. Frontmatter values always take precedence.

| Key | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `enabled` | bool | `true` | Lock first-seen filesystem creation dates and update `updated` only when the note's BLAKE3 content hash changes. |
| `ledger` | string | `".noesis-dates.json"` | Path to the JSON date ledger file (resolved relative to `noesis.toml`). |

To import older creation dates from an existing Git repository without overwriting frontmatter dates:

```bash
noesis dates --config ./noesis.toml --seed-git /path/to/previous-repo
```

### `[course_aliases]`

Optional key-value mapping from folder slugs or course names to canonical topic/course codes used for structured indexing across notes and quiz modules.

## Frontmatter Keys

`noesis-core::frontmatter` recognizes the following YAML fields inside each Markdown note:

| Field | Aliases | Behavior |
| :--- | :--- | :--- |
| `title` | `baslik`, `bslk` | Overrides the default filename-derived page title. |
| `tags` | `tag` | Space/comma-separated or YAML list of hierarchical tags (`a/b`). |
| `aliases` | `alias` | Additional wikilink lookup targets and HTML redirect stubs. |
| `permalink` | `slug` | Custom URL redirect pointing to the note. |
| `draft` | - | When `true`, excludes the note from published output and graph. |
| `publish` | - | When `false`, excludes the note even if `draft` is unset. |
| `created` | `date`, `tarih` | Normalized to `YYYY-MM-DD` (accepts `YYYY-MM-DD`, `YYYY/MM/DD`, `DD.MM.YYYY`). |
| `updated` | `modified`, `lastmod` | Normalized to `YYYY-MM-DD`. |
| `is_concept` | - | Grants a ranking boost in search when the query matches the title. |
| `cssclasses` | `cssclass` | Custom CSS classes attached to the rendered article container. |
| `interactive` | `etkilesim` | Enables interactive lexicon page marker when `true`/`evet`/`1`. |
| `audio` | - | Optional audio asset reference attached to the note header. |
| `prerequisites` | - | List of prerequisite note links or identifiers. |
| `recommended_order` | - | Numeric ordering hint for structured study sequences. |

## CLI Overrides

Several `noesis.toml` fields can be overridden per invocation without modifying the file:

```bash
noesis build --config ./noesis.toml --profile default --output ./public --base-path /docs --force
```

- `--output <dir>` overrides `output_dir`.
- `--base-path <path>` overrides `site.base_path`.
- `--force` bypasses `.noesis-cache.json` and rebuilds every output file.
- `--skip-static-modules` skips syncing `static_modules_dir`.
