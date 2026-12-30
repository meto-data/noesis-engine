# Paket formatı ve Ed25519 imzalama

[English](../en/bundles-and-signing.md) | Türkçe

`.noesis` formatı bir Obsidian kasasını, çözülmüş bilgi grafiğini, referanslı medyaları ve quiz modüllerini tek bir Ed25519 imzalı ZIP arşivinde toplar. Çevrimdışı mobil okuyucular ve kapalı ağ ortamları için tasarlanmıştır.

## Arşiv yerleşimi

```text
arsiv.noesis (ZIP kabı, schema_version = 2)
├── manifest.json          # İmzalı üst veri + her dosyanın SHA-256 özeti ve bayt boyutu
├── manifest.sig           # manifest.json ham baytları üzerinden 64 baytlık Ed25519 imzası
├── index.json             # BundleIndex: not üst verileri, başlıklar, bağlantılar, VaultGraph
├── notes/
│   └── <note_id>.md       # Yayınlanan her notun UTF-8 Markdown kaynağı
├── media/
│   └── <dosya_yolu>       # Gömülü görseller (optimized-images modunda WebP)
└── quizzes/
    └── <module_id>.json   # Normalize edilmiş QuizModule JSON dosyaları
```

### `manifest.json` şeması

| Alan | Tür | Açıklama |
| :--- | :--- | :--- |
| `schema_version` | `u32` | Güncel şema sürümü `2`. Doğrulayıcı tanımadığı sürümleri reddeder. |
| `bundle_id` | `string` | Arşivin mantıksal kimliği (`"atlas"`, `"demo"` gibi). |
| `version_code` | `u64` | Kesin artan monotonik sürüm numarası (genellikle Unix epoch saniyesi). |
| `created_utc` | `string` | Katı RFC 3339 UTC zaman damgası (`YYYY-MM-DDTHH:MM:SSZ`). |
| `key_id` | `string` | İstemci `TrustStore` içinde aranan imza anahtarı kimliği. |
| `note_count` | `u32` | `files` dizisindeki `notes/*.md` girdilerinin tam sayısı. |
| `media_count` | `u32` | `files` dizisindeki `media/*` girdilerinin tam sayısı. |
| `quiz_count` | `u32` | `files` dizisindeki `quizzes/*.json` girdilerinin tam sayısı. |
| `course_index` | `map<string, vec<string>>` | Konu veya ders kodundan not kimliklerine eşleme. |
| `quiz_index` | `map<string, string>` | Quiz modül kimliğinden konu/ders koduna eşleme. |
| `files` | `array<ManifestFileEntry>` | Başlık dosyaları dışındaki her girdi için `{ path, sha256, size_bytes }`. |
| `external_media` | `array<ExternalMediaEntry>` | `optimized-images` modunda dışarıda bırakılan görsel dışı medyaların SHA-256 ve MIME kayıtları. |

## Anahtar yönetimi

Ed25519 anahtar çiftini `noesis keygen` komutuyla üretebilirsin:

```bash
noesis keygen \
  --private-out ~/.noesis/keys/publisher.key.json \
  --public-out ./public-key.json \
  --key-id pub-2026-1
```

- Unix sistemlerde imzalama anahtarı dosyası `0600` izinleriyle oluşturulur.
- İmzalama anahtarını Git deposuna ekleme ve istemci uygulamalarına gömme.
- Dağıtılacak `public-key.json` dosyası yalnızca iki alan içerir:

```json
{
  "key_id": "pub-2026-1",
  "public_key_base64": "<32-bayt-base64-ed25519-acik-anahtar>"
}
```

`TrustStore::add_json_str` işlevi JSON'ı ayrıştırıp içinde gizli anahtar alanı yakalarsa `PrivateKeyRejected` hatası döndürür. Bu denetim istemci yapılandırmalarına yanlışlıkla gizli anahtar sızmasını engeller.

## Paket üretme ve yayınlama

```bash
VER=$(date +%s)

noesis bundle \
  --config ./noesis.toml \
  --output ./dist/vault.noesis \
  --signing-key ~/.noesis/keys/publisher.key.json \
  --bundle-id vault \
  --version-code "$VER" \
  --media-mode optimized-images \
  --include-quizzes true \
  --manifest-out ./dist/latest.json \
  --bundle-url "https://example.com/vault.noesis"
```

### Medya modları

| Mod | Davranış |
| :--- | :--- |
| `none` | Tüm medya dosyalarını dışarıda bırakıp en küçük boyutlu arşivi üretir. |
| `optimized-images` | Referanslı görselleri (önbellekte varsa WebP olarak) gömer, PDF/ses/video gibi büyük dosyaları SHA-256 özetleriyle `external_media` listesine yazar. |
| `full` | Referanslı tüm medyaları doğrudan arşive gömer (2 GiB arşiv üst sınırıyla). |

### Uzak güncelleme manifesti (`latest.json`)

`--manifest-out` ve `--bundle-url` bayrakları verildiğinde istemcilerin HTTPS üzerinden denetleyebileceği hafif bir `latest.json` dosyası yazılır:

```json
{
  "bundle_id": "vault",
  "version_code": 1767091200,
  "bundle_url": "https://example.com/vault.noesis",
  "sha256": "<arsiv-sha256-hex>",
  "size_bytes": 1048576,
  "notes_count": 42,
  "quizzes_count": 1,
  "key_id": "pub-2026-1",
  "published_at": "2026-01-20T12:00:00Z"
}
```

İstemci önce `remote.version_code > local_version_code` koşulunu kontrol eder. Ardından arşivi HTTPS ile indirip dış SHA-256 özetini doğrular ve dosyayı Rust akış doğrulayıcısına verir.

## Akış doğrulama ve güvenlik kontrolleri

`verify_bundle_streaming_file`, tek bir içerik baytını bile güvenmeden önce tüm güvenlik sınırlarını denetler:

| Kontrol | Hata kodu | Varsayılan sınır / kural |
| :--- | :--- | :--- |
| Arşiv boyutu üst sınırı | `LimitsExceeded` | `64 MiB` (`full` modunda `2 GiB`) |
| Girdi sayısı üst sınırı | `LimitsExceeded` | `10.000` girdi |
| Tekil açılmış dosya sınırı | `LimitsExceeded` | `32 MiB` |
| Toplam açılmış boyut sınırı | `LimitsExceeded` | `256 MiB` |
| Manifest boyut sınırı | `LimitsExceeded` | `4 MiB` |
| Zip-bomb oranı koruması | `ZipBombDetected` | `1 MiB` üstünde azami `100x` genişleme |
| Yol aşımı ve sürücü öneki | `PathTraversal` | `/`, `\`, `..`, `.`, `\0`, `C:` reddedilir |
| Sembolik bağlantı girdileri | `SymlinkRejected` | Unix modu `0o120000` reddedilir |
| Yinelenen veya kayıtsız girdi | `DuplicateEntry` / `UnlistedEntry` | Başlık dosyaları dışındaki her girdi `manifest.json` içinde tek kez geçmeli |
| Kriptografik doğrulama | `UntrustedKey` / `InvalidSignature` | `manifest.json` ham baytları üzerinden Ed25519 kontrolü |
| Sürüm düşürme koruması | `DowngradeRejected` | `manifest.version_code <= current_version_code` reddedilir |
| Dosya bazlı bütünlük | `SizeMismatch` / `HashMismatch` | Her girdi akış hâlinde SHA-256 ve bayt uzunluğu yönünden doğrulanır |

Komut satırından doğrulama yapmak için:

```bash
noesis verify \
  --bundle ./dist/vault.noesis \
  --public-key ./public-key.json \
  --min-version 1
```

## Artımlı fark eşitlemesi (`DeltaPlan`)

Doğrulama tamamlandığında istemci `index.json` dosyasını okuyup yerel özet haritasıyla `compute_delta(&local_hashes)` işlevini çağırır. Dönen `DeltaPlan` yapısı notları `added_note_ids`, `changed_note_ids`, `removed_note_ids` ve `unchanged_note_ids` listelerine ayırır. Böylece yerel veri tabanı yalnızca değişen notları açıp yeniden indeksler.
