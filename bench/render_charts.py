#!/usr/bin/env python3
from pathlib import Path
import html
import sys


POINTS = [100, 500, 1500]
DATA = {
    "cold": {
        "noesis": [25.6, 108.8, 276.6],
        "quartz": [4830.1, 11484.4, 17166.1],
        "ymax": 19500.0,
        "ticks": [0, 5000, 10000, 15000],
        "unit": "ms",
    },
    "incremental": {
        "noesis": [4.5, 10.2, 17.9],
        "quartz": [5624.4, 8450.6, 17276.5],
        "ymax": 19500.0,
        "ticks": [0, 5000, 10000, 15000],
        "unit": "ms",
    },
    "memory": {
        "noesis": [14.0, 38.5, 99.6],
        "quartz": [373.3, 1113.3, 1568.7],
        "ymax": 1800.0,
        "ticks": [0, 500, 1000, 1500],
        "unit": "MiB",
    },
    "bars": [
        {"key": "footprint", "noesis": 6.78, "quartz": 339.77, "unit": "MiB", "ratio": "50.1x"},
        {"key": "marginal", "noesis": 34.66, "quartz": 146.10, "unit": "MiB", "ratio": "4.2x"},
        {"key": "inc_rss", "noesis": 11.8, "quartz": 1644.6, "unit": "MiB", "ratio": "139x"},
    ],
}

STRINGS = {
    "en": {
        "legend_noesis": "Noesis 0.1.0 (Rust binary)",
        "legend_quartz": "Quartz 4.5.1 (Node v26.11.1)",
        "x_label": "Vault size (number of notes)",
        "cold_title": "Cold Full Build Time Scaling",
        "cold_sub": "Median of 3 cold runs on 12-thread Linux (ms, lower is better)",
        "cold_badge": "62x - 189x faster",
        "inc_title": "Incremental No-Op Build Scaling",
        "inc_sub": "BLAKE3 cache skip vs full Node rebuild (ms, lower is better)",
        "inc_badge": "832x - 1,258x faster",
        "mem_title": "Cold Peak Memory (RSS) Scaling",
        "mem_sub": "Measured via os.wait4 ru_maxrss (MiB, lower is better)",
        "mem_badge": "15.7x - 29.0x less RAM",
        "foot_title": "Toolchain Footprint & Output Efficiency",
        "foot_sub": "Single native binary vs Node.js dependency tree and per-note growth (lower is better)",
        "foot_badge": "Zero runtime deps",
        "bar_labels": {
            "footprint": "Disk footprint (single binary vs node_modules)",
            "marginal": "Output growth across +1,400 notes (100 to 1,500)",
            "inc_rss": "Incremental no-op peak RSS at 1,500 notes",
        },
        "notes_suffix": "notes",
        "faster_word": "faster",
        "less_word": "less RAM",
        "smaller_word": "smaller",
    },
    "tr": {
        "legend_noesis": "Noesis 0.1.0 (Tek Rust ikilisi)",
        "legend_quartz": "Quartz 4.5.1 (Node v26.11.1)",
        "x_label": "Kasa boyutu (not sayısı)",
        "cold_title": "Soğuk Tam Derleme Ölçeklemesi",
        "cold_sub": "12 iş parçacıklı Linux, 3 soğuk koşu medyanı (ms, düşük daha iyi)",
        "cold_badge": "62x - 189x daha hızlı",
        "inc_title": "Artımlı Değişiklik Yok (No-op) Ölçeklemesi",
        "inc_sub": "BLAKE3 önbellek atlaması ve tam Node derlemesi (ms, düşük daha iyi)",
        "inc_badge": "832x - 1.258x daha hızlı",
        "mem_title": "Soğuk Tepe Bellek (RSS) Ölçeklemesi",
        "mem_sub": "os.wait4 ru_maxrss ölçümü (MiB, düşük daha iyi)",
        "mem_badge": "15,7x - 29,0x daha az RAM",
        "foot_title": "Araç Seti Ayak İzi ve Çıktı Verimliliği",
        "foot_sub": "Tek yerel ikili, node_modules boyutu ve not başına büyüme (düşük daha iyi)",
        "foot_badge": "Sıfır dış çalışma zamanı",
        "bar_labels": {
            "footprint": "Disk ayak izi (tek ikili vs node_modules)",
            "marginal": "+1.400 notta çıktı artışı (100'den 1.500'e)",
            "inc_rss": "1.500 notta artımlı no-op tepe RSS",
        },
        "notes_suffix": "not",
        "faster_word": "hızlı",
        "less_word": "az RAM",
        "smaller_word": "küçük",
    },
}


def fmt_num(val: float, lang: str, decimals: int = 1) -> str:
    raw = f"{val:,.{decimals}f}"
    if lang == "tr":
        raw = raw.replace(",", "_").replace(".", ",").replace("_", ".")
    return raw


def fmt_int(val: int, lang: str) -> str:
    raw = f"{val:,}"
    if lang == "tr":
        raw = raw.replace(",", ".")
    return raw


def svg_shell(width: int, height: int, title: str, subtitle: str, badge: str, badge_emerald: bool, lang: str, body: str) -> str:
    cfg = STRINGS[lang]
    bw = max(144, len(badge) * 7.2 + 28)
    bx = width - bw - 34
    badge_fill = "#ECFBF6" if badge_emerald else "#E3F2FD"
    badge_stroke = "#8AD6C4" if badge_emerald else "#9BD0FA"
    badge_ink = "#0B6658" if badge_emerald else "#102F52"
    return f'''<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {width} {height}" width="{width}" height="{height}" role="img" aria-label="{html.escape(title)}">
<defs>
  <linearGradient id="atmBg" x1="0" y1="0" x2="1" y2="1">
    <stop offset="0%" stop-color="#F2F7FC"/>
    <stop offset="55%" stop-color="#E8F1FA"/>
    <stop offset="100%" stop-color="#DFECF8"/>
  </linearGradient>
  <radialGradient id="iceGlow" cx="14%" cy="10%" r="60%">
    <stop offset="0%" stop-color="#7CC4FA" stop-opacity="0.28"/>
    <stop offset="100%" stop-color="#7CC4FA" stop-opacity="0"/>
  </radialGradient>
  <linearGradient id="glassCard" x1="0" y1="0" x2="0" y2="1">
    <stop offset="0%" stop-color="#FFFFFF" stop-opacity="0.88"/>
    <stop offset="100%" stop-color="#F5F9FF" stop-opacity="0.78"/>
  </linearGradient>
  <linearGradient id="glassRim" x1="0" y1="0" x2="0" y2="1">
    <stop offset="0%" stop-color="#FFFFFF" stop-opacity="0.95"/>
    <stop offset="100%" stop-color="#B8D0EA" stop-opacity="0.85"/>
  </linearGradient>
  <linearGradient id="gradQuartz" x1="0" y1="0" x2="0" y2="1">
    <stop offset="0%" stop-color="#D43B52" stop-opacity="0.20"/>
    <stop offset="100%" stop-color="#D43B52" stop-opacity="0.02"/>
  </linearGradient>
  <linearGradient id="gradNoesis" x1="0" y1="0" x2="0" y2="1">
    <stop offset="0%" stop-color="#2282DB" stop-opacity="0.26"/>
    <stop offset="100%" stop-color="#2282DB" stop-opacity="0.03"/>
  </linearGradient>
  <linearGradient id="navyBar" x1="0" y1="0" x2="1" y2="0">
    <stop offset="0%" stop-color="#102F52"/>
    <stop offset="100%" stop-color="#257CD4"/>
  </linearGradient>
  <linearGradient id="roseBar" x1="0" y1="0" x2="1" y2="0">
    <stop offset="0%" stop-color="#C83349"/>
    <stop offset="100%" stop-color="#E46578"/>
  </linearGradient>
  <filter id="cardShadow" x="-4%" y="-6%" width="108%" height="116%">
    <feDropShadow dx="0" dy="8" stdDeviation="10" flood-color="#102F52" flood-opacity="0.08"/>
  </filter>
  <style>
    text {{ font-family: "Plus Jakarta Sans", -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, Inter, Helvetica, Arial, sans-serif; }}
  </style>
</defs>
<rect x="0" y="0" width="{width}" height="{height}" rx="26" fill="url(#atmBg)"/>
<rect x="0" y="0" width="{width}" height="{height}" rx="26" fill="url(#iceGlow)"/>
<rect x="16" y="16" width="{width - 32}" height="{height - 32}" rx="22" fill="url(#glassCard)" stroke="url(#glassRim)" stroke-width="1.5" filter="url(#cardShadow)"/>
<text x="38" y="50" fill="#0E2440" font-size="18.5" font-weight="800" letter-spacing="-0.25">{html.escape(title)}</text>
<text x="38" y="70" fill="#4B627D" font-size="11.8" font-weight="500">{html.escape(subtitle)}</text>
<rect x="{bx:.1f}" y="30" width="{bw:.1f}" height="28" rx="14" fill="{badge_fill}" stroke="{badge_stroke}" stroke-width="1.2"/>
<text x="{bx + bw / 2:.1f}" y="48.5" text-anchor="middle" fill="{badge_ink}" font-size="11.5" font-weight="700">{html.escape(badge)}</text>
<rect x="38" y="84" width="12" height="12" rx="4" fill="url(#navyBar)"/>
<text x="56" y="94.5" fill="#0E2440" font-size="11.8" font-weight="600">{html.escape(cfg['legend_noesis'])}</text>
<rect x="278" y="84" width="12" height="12" rx="4" fill="url(#roseBar)"/>
<text x="296" y="94.5" fill="#0E2440" font-size="11.8" font-weight="600">{html.escape(cfg['legend_quartz'])}</text>
{body}
</svg>
'''


def render_line_chart(metric_key: str, title: str, subtitle: str, badge: str, lang: str) -> str:
    cfg = STRINGS[lang]
    m = DATA[metric_key]
    noesis_vals = m["noesis"]
    quartz_vals = m["quartz"]
    y_max = m["ymax"]
    y_ticks = m["ticks"]
    unit = m["unit"]

    width, height = 880, 400
    px0, py0 = 86.0, 124.0
    pw, ph = 746.0, 212.0
    xs = [px0 + pw * frac for frac in (0.04, 0.34, 0.96)]

    def sy(v: float) -> float:
        return py0 + ph * (1.0 - min(v, y_max) / y_max)

    out = []
    out.append(
        f'<rect x="{px0 - 10:.1f}" y="{py0 - 10:.1f}" width="{pw + 22:.1f}" height="{ph + 20:.1f}" rx="16" '
        f'fill="#EFF5FC" fill-opacity="0.65" stroke="#D5E4F4" stroke-width="1"/>'
    )

    for tv in y_ticks:
        ty = sy(tv)
        out.append(
            f'<line x1="{px0:.1f}" y1="{ty:.1f}" x2="{px0 + pw:.1f}" y2="{ty:.1f}" '
            f'stroke="#C9DBEE" stroke-width="1" stroke-dasharray="4 5"/>'
        )
        out.append(
            f'<text x="{px0 - 18:.1f}" y="{ty + 4:.1f}" text-anchor="end" '
            f'fill="#4B627D" font-size="11.2" font-weight="600">{fmt_int(int(tv), lang)}</text>'
        )

    out.append(
        f'<line x1="{px0:.1f}" y1="{py0 + ph:.1f}" x2="{px0 + pw:.1f}" y2="{py0 + ph:.1f}" '
        f'stroke="#8FB2D6" stroke-width="1.4"/>'
    )

    for i, n_notes in enumerate(POINTS):
        tx = xs[i]
        out.append(
            f'<line x1="{tx:.1f}" y1="{py0:.1f}" x2="{tx:.1f}" y2="{py0 + ph:.1f}" '
            f'stroke="#D9E7F6" stroke-width="1"/>'
        )
        out.append(
            f'<text x="{tx:.1f}" y="{py0 + ph + 24:.1f}" text-anchor="middle" '
            f'fill="#0E2440" font-size="12" font-weight="700">{fmt_int(n_notes, lang)} {html.escape(cfg["notes_suffix"])}</text>'
        )

    out.append(
        f'<text x="{px0 + pw / 2:.1f}" y="{height - 22}" text-anchor="middle" '
        f'fill="#56708E" font-size="11" font-weight="600">{html.escape(cfg["x_label"])}</text>'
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
        f'<path d="{q_line}" fill="none" stroke="#C83349" stroke-width="3.2" '
        f'stroke-linecap="round" stroke-linejoin="round"/>'
    )
    out.append(
        f'<path d="{n_line}" fill="none" stroke="#102F52" stroke-width="3.4" '
        f'stroke-linecap="round" stroke-linejoin="round"/>'
    )

    for i in range(len(POINTS)):
        qx, qy = q_pts[i]
        nx, ny = n_pts[i]

        gap_px = ny - qy
        if gap_px > 68:
            gx = qx + (-24 if i == 2 else 26)
            mid_y = (qy + ny) / 2.0
            ratio = quartz_vals[i] / max(noesis_vals[i], 0.001)
            r_trunc = int(ratio * 10.0) / 10.0
            r_txt = f"{fmt_num(r_trunc, lang, 1 if r_trunc < 100 else 0)}x"
            out.append(
                f'<line x1="{gx:.1f}" y1="{qy + 12:.1f}" x2="{gx:.1f}" y2="{ny - 18:.1f}" '
                f'stroke="#257CD4" stroke-opacity="0.42" stroke-width="1.3" stroke-dasharray="3 3"/>'
            )
            pill_w = max(54, len(r_txt) * 7.6 + 18)
            out.append(
                f'<rect x="{gx - pill_w / 2:.1f}" y="{mid_y - 12:.1f}" width="{pill_w:.1f}" height="24" rx="12" '
                f'fill="#FFFFFF" stroke="#85C2F7" stroke-width="1.3"/>'
            )
            out.append(
                f'<text x="{gx:.1f}" y="{mid_y + 4.2:.1f}" text-anchor="middle" '
                f'fill="#102F52" font-size="11.2" font-weight="800">{r_txt}</text>'
            )

        out.append(f'<circle cx="{qx:.1f}" cy="{qy:.1f}" r="5.5" fill="#C83349" stroke="#FFFFFF" stroke-width="2.2"/>')
        out.append(f'<circle cx="{nx:.1f}" cy="{ny:.1f}" r="5.5" fill="#102F52" stroke="#FFFFFF" stroke-width="2.2"/>')

        q_anchor = "start" if i == 0 else ("end" if i == 2 else "middle")
        q_dx = 0 if i == 0 else (-4 if i == 2 else 0)
        q_dy = -16 if i == 0 else -14
        q_lbl = f"{fmt_num(quartz_vals[i], lang, 0 if quartz_vals[i] >= 1000 else 1)} {unit}"
        out.append(
            f'<text x="{qx + q_dx:.1f}" y="{qy + q_dy:.1f}" text-anchor="{q_anchor}" '
            f'fill="#A31D2D" font-size="11.8" font-weight="700">{q_lbl}</text>'
        )

        n_anchor = "start" if i == 0 else ("end" if i == 2 else "middle")
        n_dx = 4 if i == 0 else (-4 if i == 2 else 0)
        n_lbl = f"{fmt_num(noesis_vals[i], lang, 1)} {unit}"
        out.append(
            f'<text x="{nx + n_dx:.1f}" y="{ny - 12:.1f}" text-anchor="{n_anchor}" '
            f'fill="#102F52" font-size="11.8" font-weight="800">{n_lbl}</text>'
        )

    return svg_shell(width, height, title, subtitle, badge, False, lang, "\n".join(out))


def render_footprint_chart(lang: str) -> str:
    cfg = STRINGS[lang]
    width, height = 880, 412
    card_x = 38.0
    card_w = width - 76.0
    bar_x = 56.0
    bar_max_w = 576.0

    out = []
    row_y = 114.0
    row_h = 78.0
    row_gap = 12.0

    for item in DATA["bars"]:
        lbl = cfg["bar_labels"][item["key"]]
        n_val = item["noesis"]
        q_val = item["quartz"]
        unit = item["unit"]
        ratio = item["ratio"].replace(".", ",") if lang == "tr" else item["ratio"]
        max_v = max(n_val, q_val)
        q_w = max(16.0, bar_max_w * (q_val / max_v))
        n_w = max(10.0, bar_max_w * (n_val / max_v))

        out.append(
            f'<rect x="{card_x:.1f}" y="{row_y:.1f}" width="{card_w:.1f}" height="{row_h:.1f}" rx="16" '
            f'fill="#EFF5FC" fill-opacity="0.72" stroke="#D1E2F4" stroke-width="1.1"/>'
        )
        out.append(
            f'<text x="{bar_x:.1f}" y="{row_y + 22:.1f}" fill="#0E2440" font-size="12.5" font-weight="700">{html.escape(lbl)}</text>'
        )
        pill_w = 60.0
        px = card_x + card_w - pill_w - 16.0
        out.append(
            f'<rect x="{px:.1f}" y="{row_y + 8:.1f}" width="{pill_w:.1f}" height="22" rx="11" '
            f'fill="#FFFFFF" stroke="#85C2F7" stroke-width="1.2"/>'
        )
        out.append(
            f'<text x="{px + pill_w / 2:.1f}" y="{row_y + 23:.1f}" text-anchor="middle" '
            f'fill="#102F52" font-size="11.2" font-weight="800">{html.escape(ratio)}</text>'
        )

        out.append(f'<rect x="{bar_x:.1f}" y="{row_y + 33:.1f}" width="{bar_max_w:.1f}" height="14" rx="7" fill="#DCE8F6"/>')
        out.append(f'<rect x="{bar_x:.1f}" y="{row_y + 33:.1f}" width="{q_w:.1f}" height="14" rx="7" fill="url(#roseBar)"/>')
        out.append(
            f'<text x="{bar_x + bar_max_w + 14:.1f}" y="{row_y + 44.5:.1f}" fill="#A31D2D" font-size="11.8" font-weight="700">'
            f'Quartz: {fmt_num(q_val, lang, 1)} {unit}</text>'
        )

        out.append(f'<rect x="{bar_x:.1f}" y="{row_y + 53:.1f}" width="{bar_max_w:.1f}" height="14" rx="7" fill="#DCE8F6"/>')
        out.append(f'<rect x="{bar_x:.1f}" y="{row_y + 53:.1f}" width="{n_w:.1f}" height="14" rx="7" fill="url(#navyBar)"/>')
        out.append(
            f'<text x="{bar_x + bar_max_w + 14:.1f}" y="{row_y + 64.5:.1f}" fill="#102F52" font-size="11.8" font-weight="800">'
            f'Noesis: {fmt_num(n_val, lang, 2 if n_val < 10 else 1)} {unit}</text>'
        )

        row_y += row_h + row_gap

    return svg_shell(width, height, cfg["foot_title"], cfg["foot_sub"], cfg["foot_badge"], True, lang, "\n".join(out))


def main() -> int:
    root = Path(__file__).resolve().parent.parent
    out_dir = root / "docs" / "assets"
    out_dir.mkdir(parents=True, exist_ok=True)

    for old in ("benchmark-scaling-en.svg", "benchmark-scaling-tr.svg"):
        p = out_dir / old
        if p.exists():
            p.unlink()

    for lang in ("en", "tr"):
        cfg = STRINGS[lang]
        charts = {
            f"benchmark-cold-build-{lang}.svg": render_line_chart("cold", cfg["cold_title"], cfg["cold_sub"], cfg["cold_badge"], lang),
            f"benchmark-incremental-{lang}.svg": render_line_chart("incremental", cfg["inc_title"], cfg["inc_sub"], cfg["inc_badge"], lang),
            f"benchmark-memory-{lang}.svg": render_line_chart("memory", cfg["mem_title"], cfg["mem_sub"], cfg["mem_badge"], lang),
            f"benchmark-footprint-{lang}.svg": render_footprint_chart(lang),
        }
        for name, content in charts.items():
            target = out_dir / name
            target.write_text(content, encoding="utf-8")
            print(f"wrote {target} ({target.stat().st_size} bytes)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
