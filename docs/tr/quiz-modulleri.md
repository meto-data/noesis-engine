# Quiz modülleri ve sınav simülasyonu

[English](../en/quiz-modules.md) | Türkçe

`noesis-quiz`, çoktan seçmeli soru bankalarını normalize edip tekrarları temizleyen, `noesis-web` üzerinden etkileşimli alıştırma sayfaları üreten ve bu modülleri `.noesis` çevrim dışı paketlerine ekleyen saf Rust crate'idir.

## Çalışma akışı

1. Normalize edilmiş `*.json` modül dosyalarını `noesis.toml` içindeki `quizzes_dir` dizinine yerleştir (`./quizzes/demo-systems.json` gibi).
2. `noesis build` sırasında `noesis-web` şu çıktıları üretir:
   - `static/<module_id>-module/index.html` bağımsız quiz web arayüzü.
   - `static/<module_id>-module/data.json` normalize modül verisi.
   - Ortak `static/quiz-engine/quiz.css` ve `static/quiz-engine/quiz.js` dosyaları.
3. `noesis bundle --include-quizzes true` komutu `quizzes_dir` içindeki her JSON dosyasını `quizzes/<module_id>.json` yoluna gömüp Ed25519 manifestine dahil eder.
4. `quizzes_dir` tanımlı değilse veya boşsa `noesis-web` quiz varlıklarını üretmez ve üst menüdeki Modüller düğmesini gizler.

## Normalize `QuizModule` JSON biçimi

`quizzes_dir` içindeki `<module_id>.json` dosyaları doğrudan `noesis_quiz::QuizModule` yapısına okunur:

```json
{
  "id": "demo-systems",
  "course_code": "CS 101",
  "title": "Systems & Knowledge Graph Fundamentals",
  "period_label": "Demo Module",
  "subtitle": "Derleme, bilgi grafiği ve güvenlik üzerine örnek soru bankası.",
  "icon_type": "cpu",
  "sections": [
    {
      "id": "s1",
      "title": "Derleme ve Grafik Mimarisi",
      "short_title": "Mimari",
      "group": "vize",
      "question_count": 3
    },
    {
      "id": "s2",
      "title": "Paketler, Güvenlik ve Unicode",
      "short_title": "Güvenlik",
      "group": "final",
      "question_count": 2
    }
  ],
  "questions": [
    {
      "id": "demo-systems-s1-q001",
      "section_id": "s1",
      "domain_name": "Derleme ve Grafik Mimarisi",
      "stem": "Statik bir kasa derleyicisi wikilink çözümünden önce Markdown içeriğini neden tipli AST olarak ayrıştırır?",
      "options": [
        {
          "key": "A",
          "text": "Wikilink çözümünü kod blokları ve LaTeX ifadelerinden izole etmek için.",
          "is_correct": true,
          "explanation": "Tipli blok ağacı, kod ve formül blokları içindeki köşeli parantezlerin yanlışlıkla bağlantıya dönüşmesini önler."
        },
        {
          "key": "B",
          "text": "Tarayıcılar bağlantı etiketlerini JavaScript olmadan çizemediği için.",
          "is_correct": false,
          "explanation": "Standart HTML bağlantıları JavaScript olmadan çalışır."
        }
      ],
      "correct_key": "A",
      "overall_explanation": "Tipli ayrıştırma belge yapısını deterministik tutar.",
      "tooltips": {
        "AST": "Ayrıştırılmış belge bloklarını ve satır içi öğeleri temsil eden soyut sözdizimi ağacı."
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

### Desteklenen `icon_type` değerleri

`oop`, `language`, `finance`, `web`, `ethics`, `cpu`, `briefcase`, `research`, `default`.

### Hazır şablon ve JSON Schema

- Başlangıç şablonu: [examples/quiz-module-template.json](../../examples/quiz-module-template.json)
- Doğrulama şeması (Draft 2020-12): [schemas/quiz-module.schema.json](../../schemas/quiz-module.schema.json)
- Çalışan demo modülü: [examples/demo-vault/quizzes/demo-systems.json](../../examples/demo-vault/quizzes/demo-systems.json)

### Gerekçelendirme (explanation) yazım standardı

- Her şıkkın `explanation` alanı en az 25-30 kelime, en fazla 50-55 kelime olmalıdır.
- Doğru şıkta `"Doğru."` ile başlayıp cevabın neden doğru olduğu ve mekanizması açıklanır.
- Yanlış şıkta `"Yanlış."` ile başlayıp yalnızca cevabın neden elendiği değil, o şıkkın gerçekte hangi kavramla veya işleve ilişkin olduğu da yazılır.
- `overall_explanation` alanı soruyu özetler ve çeldiriciler arasındaki temel ayrımı tek bakışta netleştirir.

### Bölüm grupları

`sections[].group` alanı dört küçük harfli değer kabul eder:

- `"vize"`: Temel bölümler (`simulation` alanı verilmediğinde varsayılan çekirdek havuzu oluşturur).
- `"final"`: İleri düzey bölümler.
- `"karma"`: Karma deneme sınavları.
- `"ek"`: Ek soru havuzları.

## Ham soru bankası aktarımı (Schema A ve Schema B)

`noesis-quiz`, farklı kaynak biçimlerini ortak sözleşmeye indirmek için iki dönüştürücü (`normalize_schema_a_json` ve `normalize_schema_b_json`) sunar. Aktarım sırasında soru kökleri ve seçenekler üzerinden SHA-256 içerik özeti çıkarılarak aynı sorular otomatik elenir.

- Schema A biçimi `question`, `options` (anahtar-değer nesnesi `{"A": "...", "B": "..."}` veya sıralı dizi `["...", "..."]`), `correct_option`, `explanations`, `overall_explanation` ve `tooltips` alanlarını okur.
- Schema B biçimi Türkçe anahtarlı ham soru kümelerini (soru kökü, seçenek dizisi, sıfır tabanlı doğru cevap indeksi, şık açıklamaları ve vurgu işareti) satır içi Markdown biçimlendirmesini koruyarak aynı modele çevirir.

## Deterministik karıştırma, simülasyon ve değerlendirme

`noesis_quiz::engine` içindeki çalışma zamanı işlevleri dış rastgelelik kaynağına bağlı kalmadan deterministik çalışır.

- `shuffle_options(question, seed)` işlevi dahili `SplitMix64` üreteciyle seçenekleri yansız biçimde karıştırır, anahtarları `A`, `B`, `C` sırasıyla yeniden atar ve `correct_key` alanını atomik olarak günceller.
- `build_simulation_exam(module, selected_section_ids, total_questions, core_question_count, seed)` işlevi çekirdek ve ileri bölüm havuzlarını dengeler. Havuz hedef soru sayısından küçükse kalan benzersiz sorulardan tamamlama yapıp açıklayıcı uyarı üretir.
- `evaluate_answers(module, answers)` işlevi toplam yanıtlanan, doğru, yanlış ve boş sayılarını, yuvarlanmış başarı yüzdesini, bölüm bazlı `SectionScore` dökümlerini ve tekrar çalışılacak `wrong_question_ids` listesini hesaplar.

Çalışan tam bir örnek için [examples/demo-vault/quizzes/demo-systems.json](../../examples/demo-vault/quizzes/demo-systems.json) dosyasına, boş başlangıç şablonu için [examples/quiz-module-template.json](../../examples/quiz-module-template.json) dosyasına bak.
