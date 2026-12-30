# Yapılandırma (`noesis.toml`)

[English](../en/configuration.md) | Türkçe

`noesis-engine` ayarlarını TOML biçimindeki yapılandırma dosyasından (`noesis.toml`) okur. Tek bir dosya içinde ortak `[site]`, `[media]` ve `[modules]` bloklarıyla birlikte birden fazla `[profiles.<ad>]` hedefi tanımlayabilirsin.

## Tam örnek

```toml
[site]
title = "Noesis Demo Vault"
base_url = "https://example.com"
base_path = ""
locale = "tr-TR"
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
title = "Uygulama Modülleri"
subtitle = "Etkileşimli çoktan seçmeli alıştırma ve sınav simülasyonu"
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

## Bölüm referansı

### `[site]`

| Anahtar | Tür | Varsayılan | Açıklama |
| :--- | :--- | :--- | :--- |
| `title` | string | `"Noesis"` | Üst çubuk, `<title>` etiketi, RSS ve PWA manifestinde kullanılan site başlığı. |
| `base_url` | string | `"https://example.com"` | `sitemap.xml`, RSS akışı ve OpenGraph bağlantıları için temel URL. |
| `base_path` | string | `""` | Alt dizin dağıtımlarında kullanılan yol öneki (örneğin `"/notlar"`). Sondaki `/` otomatik kırpılır. |
| `locale` | string | `"en-US"` | HTML `lang` özniteliği ve yerel dil ipucu (`"tr-TR"`, `"en-US"`). |
| `default_theme` | string | `"liquid-light"` | Varsayılan açık tema kimliği. |
| `default_dark_theme` | string | `"liquid-dark"` | Varsayılan koyu tema kimliği. |
| `cloudflare_beacon_token` | string | yok | İsteğe bağlı Cloudflare Web Analytics anahtarı (`CLOUDFLARE_BEACON_TOKEN` ortam değişkeninden de okunur). |

### `[media]`

| Anahtar | Tür | Varsayılan | Açıklama |
| :--- | :--- | :--- | :--- |
| `optimize_images` | bool | `true` | Referanslı görseller için duyarlı WebP sürümleri üretir. |
| `orphan_media` | string | `"prune"` | Hiçbir notta referans verilmeyen medya dosyalarının işlenme biçimi (`"prune"` veya `"keep"`). |
| `transcode_wav` | bool | `true` | `ffmpeg` kuruluysa WAV dosyalarını OGG biçimine dönüştürür (`false` ile kapatılır). |
| `webp_quality` | tamsayı | `84` | `1-100` aralığına sınırlanan WebP kalite değeri. |
| `max_width` | tamsayı | `1600` | Tam ekran önizleme görsellerinin azami piksel genişliği. |
| `inline_width` | tamsayı | `800` | Yazı içi görsel sürümlerinin hedef piksel genişliği. |
| `cache_dir` | string | yok | Medya önbellek dizini. Tanımlanmazsa `output_dir` yanında `.noesis-media-cache` kullanılır. |

### `[modules]`

`noesis-web` arayüzündeki quiz modülleri merkezini kontrol eder. `quizzes_dir` içinde hiç modül yoksa gezinme menüsündeki Modüller düğmesi otomatik olarak gizlenir.

| Anahtar | Tür | Varsayılan | Açıklama |
| :--- | :--- | :--- | :--- |
| `enabled` | bool | `true` | Modül merkezini açar veya kapatır. |
| `title` | string | `"Modules"` | Modül penceresinde ve menüde görünen başlık. |
| `subtitle` | string | `"Interactive Practice"` | Modül başlığının altında yer alan kısa açıklama. |
| `institution` | string | `"Noesis"` | Modül üst bilgisinde görünen kurum veya çalışma alanı etiketi. |
| `items` | tablo dizisi | `[]` | Quiz modüllerini not klasörlerine bağlayan isteğe bağlı `[[modules.items]]` girdileri. |

### `[profiles.<ad>]`

Profiller aynı yapılandırma dosyasından farklı kasaları veya yayın hedeflerini derlemeyi kolaylaştırır. `--profile <ad>` belirtilmezse `default` profili seçilir, yoksa dosyadaki ilk profil kullanılır.

| Anahtar | Tür | Zorunlu | Açıklama |
| :--- | :--- | :--- | :--- |
| `vault_root` | string | evet | Markdown kasasının kök dizini. |
| `output_dir` | string | evet | Üretilen statik HTML ve varlıkların yazılacağı hedef dizin. |
| `quizzes_dir` | string | hayır | Normalize edilmiş `*.json` quiz modüllerini barındıran dizin. |
| `static_modules_dir` | string | hayır | `static/` altına kopyalanacak hazır statik alt uygulamalar dizini. |
| `strip_link_prefixes` | dizi | hayır | Wikilink çözümünde yol başından kaldırılacak önekler (örneğin `["notlar/"]`). |
| `ignore_paths` | dizi | hayır | Taramadan hariç tutulacak göreli dizin ve dosyalar. |
| `ignore_names` | dizi | hayır | Her derinlikte yoksayılacak tam dosya adları (örneğin `".DS_Store"`). |
| `ignore_name_prefixes` | dizi | hayır | Her derinlikte yoksayılacak dosya adı önekleri (örneğin `"_"`). |
| `explorer_hidden_folders` | dizi | hayır | Sol kenar çubuğundaki dosya ağacında gizlenecek klasör adları. |

### `[dates]`

YAML frontmatter içinde `created` veya `updated` alanı bulunmayan notlar için içerik özetine (BLAKE3) bağlı değişmez tarih defterini yönetir. Frontmatter içinde tanımlı tarihler her zaman önceliklidir.

| Anahtar | Tür | Varsayılan | Açıklama |
| :--- | :--- | :--- | :--- |
| `enabled` | bool | `true` | İlk görülen oluşturma tarihini deftere kilitler, `updated` alanını yalnızca notun BLAKE3 içerik özeti değiştiğinde günceller. |
| `ledger` | string | `".noesis-dates.json"` | JSON tarih defterinin dosya yolu (`noesis.toml` dizinine göre çözülür). |

Eski bir Git deposundaki ilk eklenme tarihlerini frontmatter değerlerini ezmeden deftere aktarmak için:

```bash
noesis dates --config ./noesis.toml --seed-git /eski/depo/yolu
```

### `[course_aliases]`

Klasör adlarını veya konu başlıklarını kanonik konu/ders kodlarına eşleyen isteğe bağlı sözlük.

## Frontmatter alanları

`noesis-core::frontmatter` modülü her Markdown dosyasının başındaki YAML bloğundan şu alanları okur:

| Alan | Takma adlar | Davranış |
| :--- | :--- | :--- |
| `title` | `baslik`, `bslk` | Dosya adından türetilen varsayılan sayfa başlığını değiştirir. |
| `tags` | `tag` | Boşlukla, virgülle veya YAML listesiyle verilen hiyerarşik etiketler (`a/b`). |
| `aliases` | `alias` | Ek wikilink çözüm hedefleri ve HTML yönlendirme sayfaları üretir. |
| `permalink` | `slug` | Nota yönlenen özel URL yolu tanımlar. |
| `draft` | - | `true` olduğunda notu yayınlanan çıktıdan ve grafikten çıkarır. |
| `publish` | - | `false` olduğunda `draft` alanı boş olsa bile notu gizler. |
| `created` | `date`, `tarih` | `YYYY-MM-DD` biçimine normalize edilir (`YYYY/MM/DD` ve `DD.MM.YYYY` desteklenir). |
| `updated` | `modified`, `lastmod` | `YYYY-MM-DD` biçimine normalize edilir. |
| `is_concept` | - | Sorgu başlıkla eşleştiğinde arama sıralamasında ek puan verir. |
| `cssclasses` | `cssclass` | Üretilen makale kapsayıcısına özel CSS sınıfları ekler. |
| `interactive` | `etkilesim` | `true`, `evet` veya `1` değerinde etkileşimli sözlük işaretleyicisini açar. |
| `audio` | - | Sayfa üst bilgisine bağlanacak ses dosyası yolu. |
| `prerequisites` | - | Ön koşul not bağlantılarının listesi. |
| `recommended_order` | - | Sıralı çalışma akışları için sayısal öncelik değeri. |

## CLI geçersiz kılmaları

Dosyayı değiştirmeden tek seferlik değer geçmek için CLI bayraklarını kullanabilirsin:

```bash
noesis build --config ./noesis.toml --profile default --output ./public --base-path /docs --force
```

- `--output <dizin>` `output_dir` ayarını geçersiz kılar.
- `--base-path <yol>` `site.base_path` değerini geçersiz kılar.
- `--force` `.noesis-cache.json` önbelleğini atlayıp tüm çıktıları yeniden üretir.
- `--skip-static-modules` `static_modules_dir` eşitlemesini atlar.
