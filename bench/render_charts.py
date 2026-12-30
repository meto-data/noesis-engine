#!/usr/bin/env python3
from pathlib import Path
import html
import sys


POINTS = [100, 500, 1500]
DATA = {
    "cold_ms": {"noesis": [25.6, 108.8, 276.6], "quartz": [4830.1, 11484.4, 17166.1]},
    "inc_ms": {"noesis": [4.5, 10.2, 17.9], "quartz": [5624.4, 8450.6, 17276.5]},
    "rss_mib": {"noesis": [14.0, 38.5, 99.6], "quartz": [373.3, 1113.3, 1568.7]},
    "bars": [
        {"key": "footprint", "noesis": 6.78, "quartz": 339.77, "unit": "MiB", "ratio": "50.1x"},
        {"key": "marginal", "noesis": 34.66, "quartz": 146.10, "unit": "MiB", "ratio": "4.2x"},
        {"key": "inc_rss", "noesis": 11.8, "quartz": 1644.6, "unit": "MiB", "ratio": "139x"},
    ],
}

STRINGS = {
    "en": {
        "title": "Noesis 0.1.0 vs Quartz 4.5.1 - Vault Scaling Benchmarks",
        "subtitle": "12-thread Linux | Median of 3 cold runs | os.wait4 ru_maxrss | Synthetic corpus (100 to 1,500 notes) | Lower is better",
        "legend_noesis": "Noesis 0.1.0 (Rust binary)",
        "legend_quartz": "Quartz 4.5.1 (Node v26.11.1)",
        "p1_title": "Cold Full Build Time (ms)",
        "p1_badge": "62x to 189x faster",
        "p2_title": "Incremental No-Op Build (ms)",
        "p2_badge": "832x to 1,258x faster",
        "p3_title": "Cold Peak Memory / RSS (MiB)",
        "p3_badge": "15.7x to 29.0x lower RAM",
        "p4_title": "Footprint & Efficiency Ratios",
        "p4_badge": "Zero runtime deps",
        "x_label": "Vault size (notes)",
        "bar_labels": {
            "footprint": "Toolchain disk footprint (binary vs node_modules)",
            "marginal": "Output growth across +1,400 notes (100 to 1,500)",
            "inc_rss": "Incremental no-op peak RSS at 1,500 notes",
        },
        "footer": "Reproduce locally: ./bench/run_benchmark.sh  |  Real 1,712-note vault: 983 ms rebuild, 108 ms no-op, 7.48 MiB signed .noesis bundle",
        "num_sep": ",",
        "dec_sep": ".",
    },
    "tr": {
        "title": "Noesis 0.1.0 ve Quartz 4.5.1 - Kasa Olcekleme Olcumleri",
        "subtitle": "12 is parcali Linux | 3 soguk kosu medyani | os.wait4 ru_maxrss | Sentetik kasa (100, 500, 1.500 not)",
        "legend_noesis": "Noesis 0.1.0 (Tek Rust ikilisi)",
        "legend_quartz": "Quartz 4.5.1 (Node v26.11.1)",
        "p1_title": "Soguk Tam Derleme Suresi (ms, dusuk daha iyi)",
        "p1_badge": "62x - 189x daha hizli",
        "p2_title": "Artimli Degisiklik Yok (No-op) Suresi (ms, dusuk daha iyi)",
        "p2_badge": "832x - 1.258x daha hizli",
        "p3_title": "Soguk Tepe Bellek / RSS (MiB, dusuk daha iyi)",
        "p3_badge": "15,7x - 29,0x daha az RAM",
        "p4_title": "Ayak Izi ve Verimlilik Karsilastirmasi (dusuk daha iyi)",
        "p4_badge": "Sifir calisma zamani",
        "x_label": "Kasa boyutu (not sayisi)",
        "bar_labels": {
            "footprint": "Arac seti disk ayak izi (tek ikili / node_modules)",
            "marginal": "+1.400 notta cikti artisi (100'den 1.500'e)",
            "inc_rss": "1.500 notta artimli no-op tepe RSS",
        },
        "footer": "Tekrar calistir: ./bench/run_benchmark.sh  |  Gercek 1.712 notluk kasa: 983 ms derleme, 108 ms no-op, 7,48 MiB imzali .noesis",
        "num_sep": ".",
        "dec_sep": ",",
    },
}

STRINGS["tr"].update({
    "title": "Noesis 0.1.0 ve Quartz 4.5.1 - Kasa Ölçekleme Ölçümleri",
    "subtitle": "12 iş parçacıklı Linux | 3 soğuk koşu medyanı | os.wait4 ru_maxrss | Sentetik kasa (100, 500, 1.500 not) | Düşük daha iyi",
    "p1_title": "Soğuk Tam Derleme (ms)",
    "p1_badge": "62x - 189x daha hızlı",
    "p2_title": "Artımlı No-op Derleme (ms)",
    "p2_badge": "832x - 1.258x daha hızlı",
    "p3_title": "Soğuk Tepe Bellek / RSS (MiB)",
    "p3_badge": "15,7x - 29,0x daha az RAM",
    "p4_title": "Ayak İzi ve Verimlilik",
    "p4_badge": "Sıfır dış çalışma zamanı",
    "x_label": "Kasa boyutu (not sayısı)",
    "bar_labels": {
        "footprint": "Araç seti disk ayak izi (tek ikili vs node_modules)",
        "marginal": "+1.400 notta çıktı artışı (100'den 1.500'e)",
        "inc_rss": "1.500 notta artımlı no-op tepe RSS",
    },
    "footer": "Tekrar çalıştır: ./bench/run_benchmark.sh  |  Gerçek 1.712 notluk kasa: 983 ms derleme, 108 ms no-op, 7,48 MiB imzalı .noesis",
})


def fmt_num(val: float, lang: str, decimals: int = 1) -> str:
    cfg = STRINGS[lang]
    raw = f"{val:,.{decimals}f}"
    if lang == "tr":
        raw = raw.replace(",", "_").replace(".", cfg["dec_sep"]).replace("_", cfg["num_sep"])
    return raw


def fmt_int(val: int, lang: str) -> str:
    raw = f"{val:,}"
    if lang == "tr":
        raw = raw.replace(",", ".")
    return raw


def line_panel(
    x: float,
    y: float,
    w: float,
    h: float,
    title: str,
    badge: str,
    noesis_vals: list[float],
    quartz_vals: list[float],
    y_max: float,
    y_ticks: list[float],
    unit: str,
    lang: str,
) -> str:
    pad_l, pad_r, pad_t, pad_b = 58.0, 26.0, 54.0, 44.0
    pw = w - pad_l - pad_r
    ph = h - pad_t - pad_b
    px0 = x + pad_l
    py0 = y + pad_t

    xs = [px0 + pw * frac for frac in (0.04, 0.34, 0.96)]

    def sy(v: float) -> float:
        return py0 + ph * (1.0 - min(v, y_max) / y_max)

    out = []
    out.append(
        f'<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="18" '
        f'fill="#101E33" stroke="#223B5E" stroke-width="1.2"/>'
    )
    out.append(
        f'<text x="{x + 18}" y="{y + 28}" fill="#F1F7FF" font-size="13.5" '
        f'font-weight="700">{html.escape(title)}</text>'
    )
    bw = max(116, len(badge) * 6.8 + 18)
    bx = x + w - bw - 14
    out.append(
        f'<rect x="{bx:.1f}" y="{y + 11}" width="{bw:.1f}" height="22" rx="11" '
        f'fill="#0EA5E9" fill-opacity="0.16" stroke="#38BDF8" stroke-opacity="0.45" stroke-width="1"/>'
    )
    out.append(
        f'<text x="{bx + bw / 2:.1f}" y="{y + 25.5}" text-anchor="middle" '
        f'fill="#7DD3FC" font-size="10.8" font-weight="700">{html.escape(badge)}</text>'
    )

    for tv in y_ticks:
        ty = sy(tv)
        out.append(
            f'<line x1="{px0:.1f}" y1="{ty:.1f}" x2="{px0 + pw:.1f}" y2="{ty:.1f}" '
            f'stroke="#1F3554" stroke-width="1" stroke-dasharray="3 4"/>'
        )
        lbl = fmt_int(int(tv), lang)
        out.append(
            f'<text x="{px0 - 8:.1f}" y="{ty + 3.5:.1f}" text-anchor="end" '
            f'fill="#7E9EC2" font-size="10.5">{lbl}</text>'
        )

    out.append(
        f'<line x1="{px0:.1f}" y1="{py0 + ph:.1f}" x2="{px0 + pw:.1f}" y2="{py0 + ph:.1f}" '
        f'stroke="#31527C" stroke-width="1.2"/>'
    )

    for i, n_notes in enumerate(POINTS):
        tx = xs[i]
        out.append(
            f'<text x="{tx:.1f}" y="{py0 + ph + 18:.1f}" text-anchor="middle" '
            f'fill="#9BB8D8" font-size="11" font-weight="600">{fmt_int(n_notes, lang)}</text>'
        )
    out.append(
        f'<text x="{px0 + pw / 2:.1f}" y="{y + h - 8:.1f}" text-anchor="middle" '
        f'fill="#6F90B5" font-size="10">{html.escape(STRINGS[lang]["x_label"])}</text>'
    )

    q_pts = [(xs[i], sy(quartz_vals[i])) for i in range(len(POINTS))]
    n_pts = [(xs[i], sy(noesis_vals[i])) for i in range(len(POINTS))]

    q_area = (
        f'M {q_pts[0][0]:.1f} {py0 + ph:.1f} '
        + " ".join(f'L {px:.1f} {py:.1f}' for px, py in q_pts)
        + f' L {q_pts[-1][0]:.1f} {py0 + ph:.1f} Z'
    )
    n_area = (
        f'M {n_pts[0][0]:.1f} {py0 + ph:.1f} '
        + " ".join(f'L {px:.1f} {py:.1f}' for px, py in n_pts)
        + f' L {n_pts[-1][0]:.1f} {py0 + ph:.1f} Z'
    )
    out.append(f'<path d="{q_area}" fill="url(#gradQuartz)"/>')
    out.append(f'<path d="{n_area}" fill="url(#gradNoesis)"/>')

    q_line = "M " + " L ".join(f'{px:.1f} {py:.1f}' for px, py in q_pts)
    n_line = "M " + " L ".join(f'{px:.1f} {py:.1f}' for px, py in n_pts)
    out.append(
        f'<path d="{q_line}" fill="none" stroke="#FB7185" stroke-width="2.8" '
        f'stroke-linecap="round" stroke-linejoin="round"/>'
    )
    out.append(
        f'<path d="{n_line}" fill="none" stroke="#38BDF8" stroke-width="3.0" '
        f'stroke-linecap="round" stroke-linejoin="round"/>'
    )

    for i in range(len(POINTS)):
        qx, qy = q_pts[i]
        nx, ny = n_pts[i]
        out.append(f'<circle cx="{qx:.1f}" cy="{qy:.1f}" r="4.5" fill="#FB7185" stroke="#0B1524" stroke-width="1.8"/>')
        out.append(f'<circle cx="{nx:.1f}" cy="{ny:.1f}" r="4.5" fill="#38BDF8" stroke="#0B1524" stroke-width="1.8"/>')

        q_anchor = "start" if i == 0 else ("end" if i == 2 else "middle")
        q_dx = 2 if i == 0 else (-2 if i == 2 else 0)
        q_dy = -13
        q_lbl = f"{fmt_num(quartz_vals[i], lang, 0 if quartz_vals[i] >= 1000 else 1)} {unit}"
        out.append(
            f'<text x="{qx + q_dx:.1f}" y="{qy + q_dy:.1f}" text-anchor="{q_anchor}" '
            f'fill="#FDA4AF" font-size="10.5" font-weight="700">{q_lbl}</text>'
        )

        n_anchor = "start" if i == 0 else ("end" if i == 2 else "middle")
        n_dx = 2 if i == 0 else (-2 if i == 2 else 0)
        n_lbl = f"{fmt_num(noesis_vals[i], lang, 1)} {unit}"
        out.append(
            f'<text x="{nx + n_dx:.1f}" y="{ny - 10:.1f}" text-anchor="{n_anchor}" '
            f'fill="#7DD3FC" font-size="10.8" font-weight="700">{n_lbl}</text>'
        )

        if i == 2:
            mid_y = (qy + ny) / 2.0
            ratio = quartz_vals[i] / max(noesis_vals[i], 0.001)
            r_trunc = int(ratio * 10.0) / 10.0
            r_txt = f"{fmt_num(r_trunc, lang, 1 if r_trunc < 100 else 0)}x"
            out.append(
                f'<line x1="{qx - 24:.1f}" y1="{qy + 8:.1f}" x2="{nx - 24:.1f}" y2="{ny - 8:.1f}" '
                f'stroke="#38BDF8" stroke-opacity="0.45" stroke-width="1.2" stroke-dasharray="3 3"/>'
            )
            out.append(
                f'<rect x="{qx - 48:.1f}" y="{mid_y - 11:.1f}" width="48" height="22" rx="11" '
                f'fill="#0B1524" stroke="#38BDF8" stroke-width="1.2"/>'
            )
            out.append(
                f'<text x="{qx - 24:.1f}" y="{mid_y + 3.8:.1f}" text-anchor="middle" '
                f'fill="#7DD3FC" font-size="10.8" font-weight="800">{r_txt}</text>'
            )

    return "\n".join(out)


def bars_panel(x: float, y: float, w: float, h: float, lang: str) -> str:
    cfg = STRINGS[lang]
    out = []
    out.append(
        f'<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="18" '
        f'fill="#101E33" stroke="#223B5E" stroke-width="1.2"/>'
    )
    out.append(
        f'<text x="{x + 18}" y="{y + 28}" fill="#F1F7FF" font-size="13.5" '
        f'font-weight="700">{html.escape(cfg["p4_title"])}</text>'
    )
    badge = cfg["p4_badge"]
    bw = max(124, len(badge) * 6.8 + 18)
    bx = x + w - bw - 14
    out.append(
        f'<rect x="{bx:.1f}" y="{y + 11}" width="{bw:.1f}" height="22" rx="11" '
        f'fill="#10B981" fill-opacity="0.16" stroke="#34D399" stroke-opacity="0.45" stroke-width="1"/>'
    )
    out.append(
        f'<text x="{bx + bw / 2:.1f}" y="{y + 25.5}" text-anchor="middle" '
        f'fill="#6EE7B7" font-size="10.8" font-weight="700">{html.escape(badge)}</text>'
    )

    bar_x = x + 22
    bar_max_w = w - 134
    row_y = y + 60
    row_step = 74

    for item in DATA["bars"]:
        lbl = cfg["bar_labels"][item["key"]]
        n_val = item["noesis"]
        q_val = item["quartz"]
        unit = item["unit"]
        ratio = item["ratio"]
        max_v = max(n_val, q_val)
        q_w = max(12.0, bar_max_w * (q_val / max_v))
        n_w = max(8.0, bar_max_w * (n_val / max_v))

        out.append(
            f'<text x="{bar_x}" y="{row_y}" fill="#C7DCF2" font-size="11.2" font-weight="600">{html.escape(lbl)}</text>'
        )
        out.append(
            f'<rect x="{x + w - 66}" y="{row_y - 12}" width="48" height="19" rx="9.5" '
            f'fill="#0EA5E9" fill-opacity="0.18" stroke="#38BDF8" stroke-opacity="0.5" stroke-width="1"/>'
        )
        out.append(
            f'<text x="{x + w - 42}" y="{row_y + 1.2}" text-anchor="middle" '
            f'fill="#7DD3FC" font-size="10.4" font-weight="800">{html.escape(ratio)}</text>'
        )

        out.append(f'<rect x="{bar_x}" y="{row_y + 9}" width="{bar_max_w}" height="12" rx="6" fill="#172A45"/>')
        out.append(f'<rect x="{bar_x}" y="{row_y + 9}" width="{q_w:.1f}" height="12" rx="6" fill="#FB7185" fill-opacity="0.88"/>')
        out.append(
            f'<text x="{bar_x + bar_max_w + 8}" y="{row_y + 19}" fill="#FDA4AF" font-size="10.5" font-weight="700">'
            f'{fmt_num(q_val, lang, 1)} {unit}</text>'
        )

        out.append(f'<rect x="{bar_x}" y="{row_y + 27}" width="{bar_max_w}" height="12" rx="6" fill="#172A45"/>')
        out.append(f'<rect x="{bar_x}" y="{row_y + 27}" width="{n_w:.1f}" height="12" rx="6" fill="#38BDF8"/>')
        out.append(
            f'<text x="{bar_x + bar_max_w + 8}" y="{row_y + 37}" fill="#7DD3FC" font-size="10.5" font-weight="700">'
            f'{fmt_num(n_val, lang, 2 if n_val < 10 else 1)} {unit}</text>'
        )

        row_y += row_step

    return "\n".join(out)


def render_svg(lang: str) -> str:
    cfg = STRINGS[lang]
    width, height = 1080, 720
    pw, ph = 510, 274
    gap = 20
    left_x, right_x = 20, 20 + pw + gap
    top_y, bot_y = 94, 94 + ph + gap

    p1 = line_panel(
        left_x, top_y, pw, ph,
        cfg["p1_title"], cfg["p1_badge"],
        DATA["cold_ms"]["noesis"], DATA["cold_ms"]["quartz"],
        20500.0, [0, 6000, 12000, 18000], "ms", lang,
    )
    p2 = line_panel(
        right_x, top_y, pw, ph,
        cfg["p2_title"], cfg["p2_badge"],
        DATA["inc_ms"]["noesis"], DATA["inc_ms"]["quartz"],
        20500.0, [0, 6000, 12000, 18000], "ms", lang,
    )
    p3 = line_panel(
        left_x, bot_y, pw, ph,
        cfg["p3_title"], cfg["p3_badge"],
        DATA["rss_mib"]["noesis"], DATA["rss_mib"]["quartz"],
        1850.0, [0, 500, 1000, 1500], "MiB", lang,
    )
    p4 = bars_panel(right_x, bot_y, pw, ph, lang)

    return f'''<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {width} {height}" width="{width}" height="{height}" role="img" aria-label="{html.escape(cfg['title'])}">
<defs>
  <linearGradient id="bgCanvas" x1="0" y1="0" x2="1" y2="1">
    <stop offset="0%" stop-color="#07111F"/>
    <stop offset="100%" stop-color="#0D1C31"/>
  </linearGradient>
  <linearGradient id="gradQuartz" x1="0" y1="0" x2="0" y2="1">
    <stop offset="0%" stop-color="#FB7185" stop-opacity="0.28"/>
    <stop offset="100%" stop-color="#FB7185" stop-opacity="0.02"/>
  </linearGradient>
  <linearGradient id="gradNoesis" x1="0" y1="0" x2="0" y2="1">
    <stop offset="0%" stop-color="#38BDF8" stop-opacity="0.34"/>
    <stop offset="100%" stop-color="#38BDF8" stop-opacity="0.03"/>
  </linearGradient>
  <style>
    text {{ font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, Inter, Helvetica, Arial, sans-serif; }}
  </style>
</defs>
<rect x="0" y="0" width="{width}" height="{height}" rx="22" fill="url(#bgCanvas)" stroke="#1E3656" stroke-width="1.5"/>
<text x="24" y="36" fill="#F8FBFF" font-size="19" font-weight="800" letter-spacing="-0.2">{html.escape(cfg['title'])}</text>
<text x="24" y="56" fill="#8BA8C9" font-size="11.5">{html.escape(cfg['subtitle'])}</text>
<rect x="24" y="66" width="12" height="12" rx="4" fill="#38BDF8"/>
<text x="42" y="76" fill="#E2F2FF" font-size="11.5" font-weight="600">{html.escape(cfg['legend_noesis'])}</text>
<rect x="252" y="66" width="12" height="12" rx="4" fill="#FB7185"/>
<text x="270" y="76" fill="#FFE4E8" font-size="11.5" font-weight="600">{html.escape(cfg['legend_quartz'])}</text>
{p1}
{p2}
{p3}
{p4}
<text x="{width / 2:.0f}" y="{height - 14}" text-anchor="middle" fill="#7D9EC2" font-size="11">{html.escape(cfg['footer'])}</text>
</svg>
'''


def main() -> int:
    root = Path(__file__).resolve().parent.parent
    out_dir = root / "docs" / "assets"
    out_dir.mkdir(parents=True, exist_ok=True)
    for lang in ("en", "tr"):
        target = out_dir / f"benchmark-scaling-{lang}.svg"
        target.write_text(render_svg(lang), encoding="utf-8")
        print(f"wrote {target} ({target.stat().st_size} bytes)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
