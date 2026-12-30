# Performans karşılaştırması

[English](../en/benchmarks.md) | Türkçe

`noesis-engine`, soğuk derleme süresini, artımlı değişiklik yok (no-op) derleme süresini, tepe bellek kullanımını (Peak RSS), çıktı boyutunu ve araç seti ayak izini kendi donanımında ölçebilmen için `bench/` altında tekrarlanabilir bir test düzeneği barındırır.

## Ölçümleri tekrarlama

```bash
# 1. Sentetik kasa üret (100, 500 veya 1.500 not)
python3 bench/generate_corpus.py --count 500 --out /tmp/noesis-bench-500

# 2. Karşılaştırma paketini çalıştır (Quartz karşılaştırması için --quartz-dir <yol> ver)
./bench/run_benchmark.sh
```

Üretilen her sentetik not YAML frontmatter, `[[wikilink]]`, `#başlık` bağlantısı, `^block-id` çapası, callout, Markdown tablosu, satır içi ve blok LaTeX, Mermaid akış şeması ve hiyerarşik etiket içerir. Tepe bellek kullanımı `/usr/bin/time -v` ile, derleme süreleri ise monotonik duvar saatiyle ölçülür.

## Sentetik kasa sonuçları (Noesis ve Quartz)

Ölçümler 12 iş parçacıklı Linux ortamında (`nice -n 15`, 3 soğuk çalıştırmanın medyanı, `os.wait4` `ru_maxrss`) **Noesis 0.1.0** ile **Quartz 4.5.1** (Node `v26.11.1`) arasında yapıldı:

![Soğuk Tam Derleme Ölçeklemesi](../assets/benchmark-cold-build-tr.svg)

![Artımlı No-op Derleme Ölçeklemesi](../assets/benchmark-incremental-tr.svg)

![Soğuk Tepe Bellek RSS Ölçeklemesi](../assets/benchmark-memory-tr.svg)

![Araç Seti Ayak İzi ve Çıktı Verimliliği](../assets/benchmark-footprint-tr.svg)

<details>
<summary>Ham ölçüm değerlerini göster (100 / 500 / 1.500 not)</summary>

| Kasa boyutu | Motor | Soğuk derleme (ms) | Soğuk RSS (MiB) | Artımlı no-op (ms) | Artımlı RSS (MiB) | Çıktı (MiB) |
| :--- | :--- | ---: | ---: | ---: | ---: | ---: |
| 100 not | **Noesis** | **25,6** | **14,0** | **4,5** | **12,2** | **3,19** |
| 100 not | Quartz | 4.830,1 | 373,3 | 5.624,4 | 368,4 | 117,14 |
| 500 not | **Noesis** | **108,8** | **38,5** | **10,2** | **12,2** | **13,09** |
| 500 not | Quartz | 11.484,4 | 1.113,3 | 8.450,6 | 1.189,8 | 158,88 |
| 1.500 not | **Noesis** | **276,6** | **99,6** | **17,9** | **11,8** | **37,85** |
| 1.500 not | Quartz | 17.166,1 | 1.568,7 | 17.276,5 | 1.644,6 | 263,24 |

| Kasa boyutu | Soğuk derleme hızlanması | Artımlı hızlanma | Tepe RSS düşüşü |
| :--- | ---: | ---: | ---: |
| 100 not | 189,0x | 1.258,2x | 26,6x |
| 500 not | 105,5x | 832,6x | 29,0x |
| 1.500 not | 62,1x | 962,5x | 15,7x |

</details>

Çıktı boyutu ölçümünde Quartz test şablonunun `quartz/static/` dizinindeki yaklaşık 105 MiB sabit varlık tabanı toplam boyutu yükseltir. 100 nottan 1.500 nota (+1.400 not) marjinal artışa bakıldığında Noesis çıktısı `+34,66 MiB`, Quartz çıktısı ise `+146,10 MiB` büyür. Not başına çıktı yükü Noesis'te yaklaşık 4,2 kat küçüktür.

## Araç seti ayak izi

| Ölçüt | Noesis (`noesis` CLI) | Quartz (Node.js + `node_modules`) |
| :--- | :--- | :--- |
| Çalışma zamanı bağımlılığı | Yok (tek yerel ikili) | Node.js çalışma zamanı + npm paketleri |
| Disk ayak izi | **6,78 MiB** (`7.106.808` bayt) | 339,77 MiB (`356.270.424` bayt `node_modules`, Node hariç, 50,1x büyük) |
| İmzalı çevrimdışı paket (`.noesis`) | Yerleşik (`Ed25519` + `SHA-256`) | Desteklenmiyor |
| Yerel mobil gömülebilirlik | Saf Rust core/bundle/quiz crate'leri | Uygulanamaz |

## Anonimleştirilmiş gerçek kasa özeti

Gerçek bir üretim kasasında `noesis build` ve `noesis bundle` ile alınan doğrulanmış toplam ölçümler aşağıdadır:

| Ölçüt | Doğrulanmış ölçüm |
| :--- | :--- |
| Kasa ölçeği | 1.712 ayrıştırılan not (1.674 yayınlanan, 38 taslak), 53 klasör, 60 etiket, 41 yönlendirme |
| Medya ve quiz | 101 eşitlenen medya (67 görsel WebP optimize, 104 yetim dosya elendi), 5 quiz modülü |
| İlk soğuk derleme (67 WebP kodlaması dahil) | **9.258 ms** |
| Zorunlu tam yeniden derleme (sıcak medya önbelleği) | **983 ms** |
| Artımlı değişiklik yok derlemesi (`unchanged=true`) | **108 ms** |
| Statik site toplam boyutu | **80,88 MiB** (`84.810.892` bayt) |
| İmzalı `.noesis` paket oluşturma süresi | **1.008 ms** |
| İmzalı `.noesis` paket boyutu ve içeriği | **7,48 MiB** (`7.841.999` bayt; 1.674 not, 1.732 dosya, 52 gömülü medya, 18 harici medya özeti, 5 quiz) |
