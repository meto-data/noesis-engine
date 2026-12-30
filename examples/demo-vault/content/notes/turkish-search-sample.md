---
title: Türkçe Karakter Normalizasyonu ve İndeksleme
tags:
  - notes/unicode
  - search
  - turkce
aliases:
  - turkce-arama-ornegi
created: 2026-01-19
updated: 2026-01-20
---

# Türkçe Karakter Normalizasyonu ve İndeksleme

Türkçe karakterler (`İ`, `ı`, `ğ`, `ş`, `ö`, `ü`, `ç`) standart ASCII tabanlı arama motorlarında ve sıralama algoritmalarında sık sık yanlış eşleşme üretir. `noesis-core`, tüm başlık ve içerikleri çift kanallı (`title_tr` / `title_ascii` ve `body_tr` / `body_ascii`) yapıda indeksleyip bu sorunu derleme aşamasında çözer.

## Noktalı ve Noktasız I Ayrımı

Standart Unicode küçük harf dönüşümü, büyük `I` harfini noktalı `i` harfine çevirir ve büyük `İ` harfinden sonra birleştirici nokta karakteri (`U+0307`) bırakabilir. Noesis dönüşüm hattı önce NFC normalizasyonu uygular, ardından Türkçe kurallarına göre şu eşlemeyi yapar:

- `İ` karakteri `i` olarak küçültülür (`İstanbul` -> `istanbul`).
- `I` karakteri `ı` olarak küçültülür (`IŞIK` -> `ışık`).
- Arama sorgusunda aksan kullanılmadığında (`isik`, `ogrenci`, `cozum`, `dagitik`) ikinci kanal olan ASCII katlama devreye girer.

> [!tip] Çift kanallı puanlama
> Tam Türkçe eşleşme (`dağıtık`) daha yüksek puan alır, aksansız yazılan eşleşme (`dagitik`) ise ikinci kanaldan yakalanıp sonuç listesinde görünmeye devam eder.

## Örnek Arama Terimleri

Bu sayfa, istemci tarafı arama çubuğunu ve FTS5 sorgu üretecini test etmek için sık kullanılan Türkçe teknik kavramları barındırır:

| Orijinal Yazım | Türkçe Küçük Harf Kanalı | ASCII Katlanmış Kanal |
| :--- | :--- | :--- |
| `İndeksleme` | `indeksleme` | `indeksleme` |
| `Işık Hızı ve Gecikme` | `ışık hızı ve gecikme` | `isik hizi ve gecikme` |
| `Dağıtık Önbellek` | `dağıtık önbellek` | `dagitik onbellek` |
| `Şifreleme ve Bütünlük` | `şifreleme ve bütünlük` | `sifreleme ve butunluk` |
| `Çözümleme Ağacı` | `çözümleme ağacı` | `cozumleme agaci` |
| `Ölçeklenebilir Mimari` | `ölçeklenebilir mimari` | `olceklenebilir mimari` |

## Doğal Türkçe Sıralama

Dosya gezgini ve klasör dizinleri `cmp_turkish_natural` karşılaştırıcısını kullanır. Bu karşılaştırıcı:

1. Türk alfabesindeki sırayı (`c < ç < d`, `g < ğ < h`, `ı < i`, `o < ö < p`, `s < ş < t`, `u < ü < v`) gözetir.
2. Sayısal önekleri sayı değerine göre sıralar (`2-mimari.md`, `10-testler.md` dosyasından önce gelir).

## İlgili Notlar

- [[index|Demo ana sayfasına dön]]
- [[architecture/graph-model|Bilgi grafiği ve bağlantı çözümü]]
- [[guides/math-and-formulas|Matematiksel ifadeler ve kod blokları]]
