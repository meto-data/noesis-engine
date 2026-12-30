# Mimari ve crate tasarımı

[English](../en/architecture.md) | Türkçe

`noesis-engine` beş crate'ten oluşan bir Rust workspace'idir. Ayrıştırma, paket kriptografisi ve quiz mantığı dosya sistemi G/Ç işlemlerinden, CLI akışından ve HTML üretiminden ayrı tutulur.

## Bağımlılık grafiği

```mermaid
flowchart TD
    CLI["noesis-cli (İkili ve Orkestrasyon)"]
    WEB["noesis-web (Statik HTML, CSS/JS, İndeksler)"]
    BUNDLE["noesis-bundle (.noesis ZIP + Ed25519)"]
    QUIZ["noesis-quiz (Aktarım, Karıştırma, Puanlama)"]
    CORE["noesis-core (AST, Grafik, Çözümleyici, FTS)"]

    CLI --> CORE
    CLI --> WEB
    CLI --> BUNDLE
    CLI --> QUIZ
    WEB --> CORE
    WEB --> QUIZ
    BUNDLE --> CORE
```

Her crate `#![forbid(unsafe_code)]` bildirimiyle derlenir. `noesis-core`, `noesis-bundle` ve `noesis-quiz` C-sys bağımlılığı içermez. Bu yapı sayesinde aynı çekirdek kütüphaneler hem masaüstü CLI'da hem de Android ve iOS FFI katmanlarında çalışır.

## Derleme hattı

Bir `noesis build` çağrısı beş deterministik aşamadan geçer.

### 1. Kasa taraması ve parmak izi (`noesis-cli::sync`)

Tarayıcı `vault_root` dizinini gezerken sembolik bağlantıları ve yoksayma kurallarına uyan dosyaları atlar. Göreli yollar Unicode NFC biçimine ve eğik çizgi (`/`) ayrımına dönüştürülür. Ardından kaynak dosyaların `(boyut, mtime)` damgaları, yapılandırma, statik dosyalar ve quiz modülleri üzerinden birleşik bir BLAKE3 özeti çıkarılır. `.noesis-cache.json` kaydıyla tam eşleşme varsa derleme hiçbir dosya yazmadan sonlanır.

### 2. Ayrıştırma ve frontmatter çıkarımı (`noesis-core`)

Her not YAML frontmatter (`yaml-rust2`) ve Markdown gövdesi (`pulldown-cmark`) olarak ayrılır. Ayrıştırıcı doğrudan HTML üretmek yerine tipli bir `Vec<NoteBlock>` ağacı kurar.

- Başlıklar Türkçe uyumlu slug (`slug_heading`) ve eski GitHub uyumluluk slug'ı (`legacy_github_slug`) ile indekslenir.
- Satır içi öğeler kalın, italik, üstü çizili, vurgulama (`==...==`), satır içi kod, LaTeX (`$...$`) ve wikilink (`[[...]]`, `![[...]]`) olarak ayrıştırılır.
- Blok katmanında paragraflar, sıralı/sırasız/görev listeleri, callout'lar (`> [!tip]`), çok sütunlu yerleşimler, kod blokları, temizlenmiş Mermaid kaynakları, blok LaTeX (`$$...$$`) ve Markdown tabloları yer alır.
- Satır sonundaki `^block-id` etiketleri ilgili bloğa ya da liste öğesine bağlanır.

### 3. Bağlantı çözümü ve bilgi grafiği (`noesis-core::resolver`, `noesis-core::graph`)

`draft: true` veya `publish: false` taşıyan notlar sayılarak yayınlanan grafiğin dışında bırakılır. Kalan notlardaki tüm wikilink'ler ve gömmeler yayınlanan notlara, `aliases` kayıtlarına, başlık çapalarına, blok kimliklerine ve medya dosyalarına karşı deterministik biçimde çözülür. Çözülemeyen hedefler tipli `BuildWarning` uyarıları (`BrokenLink`, `HeadingMissing`, `AmbiguousTieBroken`, `InvalidFrontmatterDate`, `FrontmatterParseError`) üretir. Geri bağlantılar ve genel `VaultGraph` (`nodes`, `edges`, `backlinks`) $O(|V| + |E|)$ zamanda kurulur.

### 4. Çift kanallı Türkçe arama indeksi (`noesis-core::turkish`, `noesis-core::search`)

Her notun başlığı ve düzleştirilmiş gövdesi iki paralel kanalda saklanır.

- Türkçe kanal (`title_tr`, `body_tr`) NFC normalizasyonu uygular, `İ` harfini `i`, `I` harfini `ı` olarak küçültür ve artık birleştirici nokta (`U+0307`) karakterlerini temizler.
- ASCII katlanmış kanal (`title_ascii`, `body_ascii`) Türkçe karakterleri (`ç -> c`, `ğ -> g`, `ı/î -> i`, `ö -> o`, `ş -> s`, `ü/û -> u`, `â -> a`) eşleyerek aksansız yazılan sorguların da sonuç döndürmesini sağlar.

Sorgulama sırasında tam Türkçe eşleşmeler daha yüksek puan alır. Gezgin ağacı ve klasör listeleri ise Türk alfabesi sırasını ve sayısal önekleri gözeten `cmp_turkish_natural` karşılaştırıcısıyla sıralanır.

### 5. Paralel üretim ve artımlı yazım (`noesis-web`, `noesis-cli`)

`noesis-web::render_site` işlevi not sayfalarını, klasör dizinlerini, etiket sayfalarını, alias yönlendirmelerini, `404.html`, `offline.html`, `sitemap.xml`, `index.xml` (RSS), `manifest.webmanifest`, `sw.js`, `_headers`, `.nojekyll`, `static/contentIndex.json`, `static/searchIndex.json`, `static/explorerTree.json` ve quiz web modüllerini `rayon` ile paralel üretir. Diske yalnızca BLAKE3 çıktı özeti değişen dosyalar yazılır. Önceki derlemelerden kalan eski çıktılar otomatik olarak silinir.

## Medya işleme hattı

`noesis.toml` içinde `optimize_images = true` açık olduğunda `noesis-cli::media`, grafikte referans verilmeyen yetim medyaları varsayılan olarak (`orphan_media = "prune"`) eler. Referanslı görsellerin WebP sürümleri `.noesis-media-cache/` altında önbelleklenip boyut bilgileri (`ImageAssetMeta`) HTML üreticisine aktarılır. Böylece `<picture>` etiketleri sayfa kayması olmadan yüklenir.

## Güvenlik ve dayanıklılık sınırları

- Tüm workspace genelinde `#![forbid(unsafe_code)]` uygulanır.
- Gömülü notlar (`![[hedef]]`) aktif genişletme zincirini takip edip karşılıklı döngüleri ve aşırı iç içe genişletmeleri durdurur.
- Kasa tarayıcısı ve `.noesis` doğrulayıcısı sembolik bağlantıları reddeder.
- HTML üretiminde kullanıcı girdisinden gelen tüm karakterler (`&`, `<`, `>`, `"`, `'`) kaçış dizilerine çevrilir.

## İlgili dokümanlar

- [Yapılandırma (`noesis.toml`)](yapilandirma.md)
- [Paket formatı ve Ed25519 imzalama](paket-ve-imzalama.md)
- [Quiz modülleri ve simülasyon](quiz-modulleri.md)
- [Performans karşılaştırması](karsilastirma.md)
