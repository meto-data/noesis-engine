# noesis-engine

[English](README.md) | Türkçe

[![CI](https://github.com/meto-data/noesis-engine/actions/workflows/ci.yml/badge.svg)](https://github.com/meto-data/noesis-engine/actions/workflows/ci.yml)
[![Lisans: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

Obsidian kasalarını statik web sitelerine ve Ed25519 imzalı çevrimdışı paketlere derleyen saf Rust motoru.

`noesis-engine`, Markdown notlarını bilgi grafiği, geri bağlantılar, çift kanallı Türkçe arama indeksi ve etkileşimli quiz modülleriyle birlikte tek adımda üretir. Çıktı sıfır dış bağımlılıkla GitHub Pages, Cloudflare Pages ya da herhangi bir statik sunucuda çalışır. Mobil ve çevrimdışı istemciler için ise bütünlüğü kriptografik olarak doğrulanan `.noesis` arşivleri oluşturur.

## Temel özellikler

Proje, Obsidian çalışma düzenini ve çevrimdışı dağıtım gereksinimlerini tek çatı altında toplar.

- Workspace'teki her crate `#![forbid(unsafe_code)]` kuralıyla derlenir. `noesis-core`, `noesis-bundle` ve `noesis-quiz` C bağımlılığı barındırmadığı için masaüstü CLI'ın yanında mobil FFI katmanlarına da doğrudan gömülebilir.
- Parser katmanı YAML frontmatter, `[[wikilink]]`, `#başlık` bağlantıları, `^block-id` çapaları, döngü korumalı `![[gömme]]` blokları, callout'lar, çok sütunlu yerleşimler, Mermaid diyagramları (yerleşik `ishikawa-beta` SVG çizimi dahil) ve satır içi/blok LaTeX ifadelerini tipli AST olarak işler.
- Arama motoru Unicode NFC normalizasyonu uygulayıp `İ -> i` ve `I -> ı` dönüşümlerini doğru yürütür. Çift kanallı indeks sayesinde tam Türkçe eşleşmeler üst sıraya çıkar, aksansız aramalar da sonuç döndürür.
- Artımlı derleme katmanı BLAKE3 parmak izlerini `.noesis-cache.json` dosyasında tutarak değişmeyen sayfaları yeniden yazmaz ve eski çıktıları temizler.
- Çevrimdışı `.noesis` paketleri akış tabanlı Ed25519 imza doğrulaması, dosya bazlı SHA-256 kontrolü, zip-bomb koruması, yol aşımı (path traversal) engeli ve monotonik `version_code` sürüm düşürme koruması uygular.
- Quiz motoru JSON soru bankalarını normalize edip hem statik web modülleri hem de çevrimdışı paket girdileri olarak sunar.

## Workspace mimarisi

| Crate | Görevi | Bağımlılık profili |
| :--- | :--- | :--- |
| `noesis-core` | Markdown AST ayrıştırıcı, YAML frontmatter, wikilink çözümleyici, grafik ve geri bağlantılar, Türkçe normalizasyon, çift kanallı FTS arama | Saf Rust |
| `noesis-bundle` | `.noesis` arşiv yazıcı, akış tabanlı Ed25519 doğrulayıcı, `TrustStore`, sürüm düşürme koruması, `DeltaPlan` fark hesabı | Saf Rust |
| `noesis-quiz` | Schema A/B soru aktarımı, tekrar temizliği, deterministik SplitMix64 karıştırma, sınav simülasyonu ve puanlama | Saf Rust |
| `noesis-web` | `rayon` ile paralel HTML üretimi, söz dizimi renklendirme, JSON arama/gezgin indeksleri, PWA manifesti, service worker ve quiz arayüzü | Saf Rust |
| `noesis-cli` | `noesis` ikilisi: `init`, `build`, `watch`, `serve`, `check`, `dates`, `parity-diff`, `keygen`, `bundle`, `verify`, `quiz-import` | CLI ikilisi |

## Hızlı başlangıç

Derleme için Rust `1.89` veya üstü (Edition 2024) gerekir.

### 1. Kaynaktan kurulum

```bash
git clone https://github.com/meto-data/noesis-engine.git
cd noesis-engine
cargo install --path crates/noesis-cli
```

### 2. Hazır demo kasasını derleme

Depo içinde tüm özellikleri gösteren örnek bir kasa bulunur.

```bash
cd examples/demo-vault
noesis build --config ./noesis.toml
noesis serve --dir ./dist --port 4173
```

Tarayıcıda `http://127.0.0.1:4173` adresini açıp bilgi grafiğini, Mermaid ve Ishikawa diyagramlarını, LaTeX formüllerini, Türkçe arama örneğini ve quiz modülünü inceleyebilirsin.

### 3. Yeni kasa başlatma

```bash
noesis init --dir ./kasam
noesis watch --config ./kasam/noesis.toml --serve --port 4173
```

### 4. İmzalı çevrimdışı paket üretme ve doğrulama

Önce Ed25519 anahtar çiftini oluştur, ardından kasayı paketleyip doğrula.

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

`publisher.key.json` dosyasını Git deposunun dışında ve `0600` izinleriyle sakla. İstemcilere dağıtılabilecek tek dosya `public-key.json` dosyasıdır.

## Karşılaştırma ve ölçümler

`bench/generate_corpus.py`, `bench/run_benchmark.sh` ve `bench/render_charts.py` betikleriyle 12 iş parçacıklı Linux makinede (3 soğuk çalıştırmanın medyanı, `os.wait4` `ru_maxrss`) **Noesis 0.1.0** ile **Quartz 4.5.1** (Node v26.11.1) ölçüldü:

![Soğuk Tam Derleme Ölçeklemesi](docs/assets/benchmark-cold-build-tr.svg)

![Artımlı No-op Derleme Ölçeklemesi](docs/assets/benchmark-incremental-tr.svg)

![Soğuk Tepe Bellek RSS Ölçeklemesi](docs/assets/benchmark-memory-tr.svg)

![Araç Seti Ayak İzi ve Çıktı Verimliliği](docs/assets/benchmark-footprint-tr.svg)

- Kasa 100 nottan 1.500 nota büyürken soğuk derlemede 62-189 kat, artımlı no-op derlemede 832-1.258 kat daha hızlı çalışır.
- Tepe bellek kullanımında 15,7-29,0 kat daha az RAM tüketir; 1.500 notta Quartz 1,5 GiB sınırını aşarken Noesis 100 MiB altında kalır.
- Disk ayak izinde 50,1 kat daha küçük: 6,78 MiB tek ikiliye karşılık 339,77 MiB `node_modules` (Node.js hariç).
- Anonimleştirilmiş 1.712 notluk gerçek kasada (1.674 yayınlanan not, 5 quiz modülü, 67 WebP görsel) tam yeniden derleme 983 ms, artımlı no-op 108 ms, Ed25519 imzalı 7,48 MiB `.noesis` paketinin üretimi ise 1.008 ms sürdü.

Metodoloji, not başına çıktı artışı analizi ve ham ölçüm kayıtları için [docs/tr/karsilastirma.md](docs/tr/karsilastirma.md) dosyasına bak.

## Dokümantasyon

| Konu | Türkçe | English |
| :--- | :--- | :--- |
| Mimari ve crate tasarımı | [docs/tr/mimari.md](docs/tr/mimari.md) | [docs/en/architecture.md](docs/en/architecture.md) |
| Yapılandırma (`noesis.toml`) | [docs/tr/yapilandirma.md](docs/tr/yapilandirma.md) | [docs/en/configuration.md](docs/en/configuration.md) |
| Paket formatı ve Ed25519 imzalama | [docs/tr/paket-ve-imzalama.md](docs/tr/paket-ve-imzalama.md) | [docs/en/bundles-and-signing.md](docs/en/bundles-and-signing.md) |
| Quiz modülleri ve simülasyon | [docs/tr/quiz-modulleri.md](docs/tr/quiz-modulleri.md) | [docs/en/quiz-modules.md](docs/en/quiz-modules.md) |
| Performans karşılaştırması | [docs/tr/karsilastirma.md](docs/tr/karsilastirma.md) | [docs/en/benchmarks.md](docs/en/benchmarks.md) |

## Lisans

MIT Lisansı. Ayrıntılar [LICENSE](LICENSE) dosyasında yer alır.
